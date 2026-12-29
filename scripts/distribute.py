"""Package and verify release assets. No credentials, uploads or tag creation."""
import argparse
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
from tempfile import TemporaryDirectory
import tomllib
from urllib.parse import quote
from urllib.request import urlopen
import xml.etree.ElementTree as ET
from zipfile import ZipFile, ZIP_DEFLATED

from version import ROOT, check

TOOL_VERSION = "1.18.3"
TOOL_HASH = "a099cfa1543f55593bc2ed16a70a7c67fe54b1747bb7301f37fdfd6d91028e29"
NAMESPACE = "{http://schemas.android.com/apk/res/android}"
APP_ID = "io.github.cosciblog.strigisreader"
OUTPUTS = ROOT / "src-tauri/gen/android/app/build/outputs"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def checksum_list(digests: dict[Path, str]) -> str:
    return "".join(f"{digests[path]}  {path.name}\n" for path in sorted(digests))


def github_assets(folder: Path, downloads: dict[Path, str], *, stage: bool) -> None:
    """Keep the upload directory separate from the complete local release."""
    manifest = folder / "SHA256SUMS.txt"
    expected = {path.name for path in downloads} | {manifest.name}
    if folder.exists():
        require({p.name for p in folder.iterdir()} <= expected, "Unexpected GitHub release files")
    if stage:
        folder.mkdir(parents=True, exist_ok=True)
        with TemporaryDirectory(dir=folder.parent) as tmp:
            for source, digest in downloads.items():
                copy = Path(tmp) / source.name
                shutil.copyfile(source, copy)
                require(sha(copy) == digest, f"Changed release file: {source.name}")
            staged = Path(tmp) / manifest.name
            staged.write_text(checksum_list(downloads), encoding="utf-8", newline="\n")
            for source in downloads:
                (Path(tmp) / source.name).replace(folder / source.name)
            staged.replace(manifest)
    require({p.name for p in folder.iterdir()} == expected, "Missing or unexpected GitHub release files")
    for source, digest in downloads.items():
        require(sha(folder / source.name) == digest, f"GitHub asset mismatch: {source.name}")
    require(manifest.read_bytes() == checksum_list(downloads).encode(), "GitHub checksum mismatch")


def bundletool(*args):
    jar = ROOT / f".tools/bundletool-all-{TOOL_VERSION}.jar"
    if not jar.exists():
        jar.parent.mkdir(exist_ok=True)
        url = f"https://github.com/google/bundletool/releases/download/{TOOL_VERSION}/{jar.name}"
        with urlopen(url, timeout=120) as stream:
            data = stream.read()
        require(hashlib.sha256(data).hexdigest() == TOOL_HASH, "Bad bundletool download")
        jar.write_bytes(data)
    require(sha(jar) == TOOL_HASH, "Bad bundletool hash")
    return subprocess.check_output(["java", "-jar", jar, *args], encoding="utf-8")


def inventory():
    with (ROOT / "docs/dependencies.csv").open(encoding="utf-8") as file:
        return list(csv.DictReader(file))


def purl(row):
    name = quote(row["Component"], safe="/:")
    version = quote(row["Version"], safe="")
    source = {"Maven": "maven", "crates.io": "cargo", "npm": "npm"}[row["Registry"]]
    return "pkg:" + source + "/" + name.replace(":", "/") + "@" + version


def sbom(version):
    components = []
    for row in inventory():
        components.append({
            "type": "library", "name": row["Component"], "version": row["Version"],
            "bom-ref": purl(row), "purl": purl(row),
            "licenses": [{"license": {"name": row["SPDX"]}}],
            "externalReferences": [{"type": "distribution", "url": row["Source"]}],
        })
    return {
        "bomFormat": "CycloneDX", "specVersion": "1.6", "version": 1,
        "metadata": {"component": {"type": "application", "name": "Strigis Reader",
                                   "version": version,
                                   "description": "Locked build inventory including tools and alternative platforms"}},
        "components": components,
    }


def covered_sources():
    # Preserve the exact registry archives for MPL-covered Cargo files and
    # their upstream notices. Match lockfile hashes before redistribution.
    cache = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")) / "registry/cache"
    lock = tomllib.loads((ROOT / "src-tauri/Cargo.lock").read_text())["package"]
    hashes = {(p["name"], p["version"]): p["checksum"] for p in lock if "checksum" in p}
    for row in inventory():
        if row["Registry"] != "crates.io" or "MPL-2.0" not in row["SPDX"]:
            continue
        name, version = row["Component"], row["Version"]
        filename = f"{name}-{version}.crate"
        archive = next((f for f in cache.glob("*/" + filename) if sha(f) == hashes[name, version]), None)
        require(archive, f"Missing locked source {filename}")
        yield archive


def notice_files():
    files = {name: ROOT / name for name in ("LICENSE", "CREDITS.md", "THIRD_PARTY_NOTICES.md",
                                            "docs/dependencies.csv", "RELEASE_NOTES.md")}
    for path in sorted((ROOT / "docs/licenses").glob("*.txt")):
        files["docs/licenses/" + path.name] = path
    files["NOTICES.txt"] = ROOT / "src/generated/NOTICES.txt"
    return files


def notice_bytes(name, files):
    source = files[name]
    if name not in ("CREDITS.md", "THIRD_PARTY_NOTICES.md"):
        return source.read_bytes()

    def link(match):
        label, target = match.groups()
        if target.startswith("https://") or target in files:
            return match[0]
        if target.endswith("/") and any(p.startswith(target) for p in files):
            return match[0]
        # Source artwork and the security review live only in the checkout.
        require((ROOT / target).is_file(), f"Unknown notice reference {target}")
        return f"{label} (repository file `{target}`)"

    text = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", link, source.read_text(encoding="utf-8"))
    return text.encode("utf-8")


def add_notices(z):
    files = notice_files()
    for name in files:
        z.writestr(name, notice_bytes(name, files))


def single(directory, pattern):
    matches = list(directory.glob(pattern))
    require(len(matches) == 1, f"Expected exactly one {pattern} under {directory}")
    return matches[0]


def verify_windows_revision(exe, revision):
    require(re.fullmatch(r"[0-9a-f]{12}", revision), "Invalid Windows revision")
    value = revision.encode("ascii")
    # The pinned x64 release compiler can inline this 12-byte string as
    # mov rcx, imm64 / mov [rax], rcx / mov dword ptr [rax+8], imm32.
    # Match the entire sequence, never two independent partial hashes.
    inline = b"\x48\xb9" + value[:8] + b"\x48\x89\x08\xc7\x40\x08" + value[8:]
    require(value in exe or inline in exe, "Stale portable executable")


def verify_elf(lib):
    require(lib[:5] == b"\x7fELF\x02" and struct.unpack_from("<H", lib, 18)[0] == 183,
            "Expected ELF64 AArch64")
    offset = struct.unpack_from("<Q", lib, 32)[0]
    size, count = struct.unpack_from("<HH", lib, 54)
    loads = [offset + i * size for i in range(count)
             if struct.unpack_from("<I", lib, offset + i * size)[0] == 1]
    require(loads and all(struct.unpack_from("<Q", lib, p + 48)[0] >= 16384 for p in loads),
            "ELF load segment below 16 KiB alignment")


def certificate_pin():
    pin = Path(__file__).with_name("android-cert.sha256").read_text(encoding="ascii").strip()
    require(re.fullmatch("[0-9a-f]{64}", pin), "Invalid certificate fingerprint")
    return pin


def verify_signer(report):
    require(re.search(r"^Number of signers: 1$", report, re.M) and
            re.search(r"Verified using v[23] scheme .*: true", report), "Expected one modern APK signer")
    digests = re.findall(r"certificate SHA-256 digest: ([0-9a-fA-F]+)", report)
    require({d.lower() for d in digests} == {certificate_pin()}, "Unexpected APK signing certificate")


def verify_mobile(path, record, revision, signed=False):
    aab = path.suffix == ".aab"
    tools = Path(os.environ["ANDROID_HOME"]) / "build-tools/37.0.0"
    version, code = record["version"], str(record["androidCode"])
    with ZipFile(path) as z:
        require(z.testzip() is None, "Corrupt mobile archive")
        prefix = "base/" if aab else ""
        libs = [f for f in z.namelist() if f.endswith(".so") and f.startswith(prefix + "lib/")]
        require(libs == [prefix + "lib/arm64-v8a/libstrigis_reader_lib.so"], "Unexpected ABI")
        lib = z.read(libs[0])
        verify_elf(lib)
        require(revision.encode() in lib and b"CloudJob_doSync" in lib, "Wrong revision or missing JNI")
        dex = b"".join(z.read(f) for f in z.namelist() if f.endswith(".dex"))
        for name in (b"StoragePlugin", b"ReadingPlugin", b"CloudJob"):
            require(name in dex, f"Missing {name!r}")
        if not signed:
            require(not any(re.match(r"META-INF/.*\.(RSA|DSA|EC|SF)$", s, re.I)
                            for s in z.namelist()), "Unexpected signing material")
    if aab:
        bundletool("validate", f"--bundle={path}")
        xml = ET.fromstring(bundletool("dump", "manifest", f"--bundle={path}", "--module=base"))
        require(xml.get("package") == APP_ID and xml.get(NAMESPACE + "versionCode") == code
                and xml.get(NAMESPACE + "versionName") == version, "Bundle identity mismatch")
        sdk = xml.find("uses-sdk")
        require(sdk.get(NAMESPACE + "minSdkVersion") == "30" and
                sdk.get(NAMESPACE + "targetSdkVersion") == "37", "Bundle SDK mismatch")
        app = xml.find("application")
        require(app.get(NAMESPACE + "debuggable", "false") == "false" and
                app.get(NAMESPACE + "usesCleartextTraffic") == "false" and
                app.get(NAMESPACE + "allowBackup") == "false", "Insecure bundle flags")
        permissions = {p.get(NAMESPACE + "name") for p in xml.findall("uses-permission")}
    else:
        info = subprocess.check_output([tools / "aapt2.exe", "dump", "badging", path], encoding="utf-8")
        for value in (f"name='{APP_ID}'", f"versionCode='{code}'", f"versionName='{version}'",
                      "minSdkVersion:'30'", "targetSdkVersion:'37'", "native-code: 'arm64-v8a'"):
            require(value in info, f"APK missing {value}")
        permissions = set(re.findall(r"uses-permission: name='([^']+)'", info))
        require("application-debuggable" not in info, "Debuggable release APK")
        subprocess.run([tools / "zipalign.exe", "-c", "-P", "16", "4", path], check=True)
        signature = subprocess.run(["java", "-jar", tools / "lib/apksigner.jar", "verify",
                                    "--verbose", "--print-certs", path], capture_output=True, text=True)
        if signed:
            require(signature.returncode == 0, "Invalid APK signature")
            verify_signer(signature.stdout)
        else:
            require(signature.returncode != 0 and b"APK Sig Block 42" not in path.read_bytes(),
                    "Expected unsigned APK")
    allowed = {"android.permission.INTERNET", "android.permission.ACCESS_NETWORK_STATE",
               APP_ID + ".DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION"}
    allowed.add("android.permission.ACCESS_LOCAL_NETWORK")
    allowed.add("android.permission.REQUEST_INSTALL_PACKAGES")
    require("android.permission.REQUEST_INSTALL_PACKAGES" in permissions, "Missing update permission")
    require(permissions <= allowed, f"Review unexpected permissions {permissions - allowed}")
    print(path.name, "verified", sorted(permissions))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("task", choices=["portable", "windows", "android", "finish", "verify", "github"])
    parser.add_argument("--unsigned", "--unsigned-ci", action="store_true")
    args = parser.parse_args()
    task, signed = args.task, not args.unsigned
    require(signed or task != "github", "Unsigned builds cannot be staged for GitHub")
    record = check()
    version = record["version"]
    head = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    out = ROOT / os.environ.get("STRIGIS_RELEASE_ROOT", "artifacts") / version
    out.mkdir(parents=True, exist_ok=True)
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "src-tauri/target")) / "release"
    prefix = f"Strigis-Reader-{version}-"
    setup = out / (prefix + "windows-x64-setup.exe")
    portable = out / (prefix + "windows-x64-portable.zip")
    apk = out / (prefix + ("android-arm64-signed.apk" if signed else "android-arm64-unsigned.apk"))
    notices = out / (prefix + "notices.zip")
    bom = out / (prefix + "sbom.cdx.json")
    notes = out / "RELEASE_NOTES.md"
    checksums = out / "SHA256SUMS.txt"
    metadata = out / "build.json"
    downloads = [setup, portable, apk, notices]
    assets = [*downloads, bom, notes, metadata]
    identity = {"androidReleaseSigned": signed, "androidCertificateSha256": certificate_pin() if signed else None}
    if task in ("verify", "github"):
        build = json.loads(metadata.read_text(encoding="utf-8"))
        require(identity.items() <= build.items(), "Signing metadata mismatch")
        require(build["version"] == version and build["androidCode"] == record["androidCode"],
                "Wrong build metadata")
        head = build["commit"]
        require(re.fullmatch(r"[a-f0-9]{40}", head), "Invalid revision")
        subprocess.run(["git", "merge-base", "--is-ancestor", head, "HEAD"], cwd=ROOT, check=True)
    revision = head[:12]

    if task == "portable":
        with ZipFile(portable, "w", ZIP_DEFLATED) as z:
            z.write(target / "strigis-reader.exe", "Strigis-Reader.exe")
            add_notices(z)
    elif task == "windows":
        shutil.copyfile(single(target / "bundle/nsis", f"*_{version}_x64-setup.exe"), setup)
    elif task == "android":
        source = single(OUTPUTS / "apk/universal/release", "*.apk")
        verify_mobile(source, record, revision)
        verify_mobile(single(OUTPUTS / "bundle/universalRelease", "*.aab"), record, revision)
        if signed:
            subprocess.run(["pwsh", "-NoProfile", "-File", ROOT / "scripts/sign-android.ps1",
                            "-InputApk", source, "-OutputApk", apk], check=True)
            verify_mobile(apk, record, revision, signed=True)
        else:
            shutil.copyfile(source, apk)
    else:
        if task == "finish":
            with ZipFile(notices, "w", ZIP_DEFLATED) as z:
                add_notices(z)
                for source in covered_sources():
                    z.write(source, "source/" + source.name)
            bom.write_text(json.dumps(sbom(version), indent=2) + "\n", encoding="utf-8", newline="\n")
            shutil.copyfile(ROOT / "RELEASE_NOTES.md", notes)
            metadata.write_text(json.dumps({**record, "commit": head, "windows": "x86_64",
                                           "android": "arm64-v8a", **identity},
                                          indent=2) + "\n", encoding="utf-8", newline="\n")
        require(set(out.iterdir()) - {checksums} == set(assets), "Missing or unexpected release files")
        require(notes.read_bytes() == (ROOT / "RELEASE_NOTES.md").read_bytes(), "Stale notes")
        require(json.loads(bom.read_text(encoding="utf-8")) == sbom(version), "Bill of materials mismatch")
        for path in (portable, notices):
            with ZipFile(path) as z:
                require(z.testzip() is None and "NOTICES.txt" in z.namelist(), "Invalid ZIP")
                files = notice_files()
                for name in files:
                    require(z.read(name) == notice_bytes(name, files), f"Stale notice {name}")
                if path == portable:
                    verify_windows_revision(z.read("Strigis-Reader.exe"), revision)
        verify_mobile(apk, record, revision, signed=signed)
        digests = {path: sha(path) for path in assets}
        data = checksum_list(digests)
        if task == "finish":
            checksums.write_text(data, encoding="utf-8", newline="\n")
        require(checksums.read_text() == data, "Checksum mismatch")
        print(data)
        folder = out.parent / "github" / version
        if signed and (task != "verify" or folder.exists()):
            github_assets(folder, {path: digests[path] for path in downloads}, stage=task != "verify")
            print(f"Verified GitHub upload directory: {folder}")


if __name__ == "__main__":
    main()
