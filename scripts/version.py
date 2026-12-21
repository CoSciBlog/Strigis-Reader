"""Synchronize tracked release metadata. Run from any directory with Python 3.11+."""
import argparse
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
# Restrict portable filenames and the four numeric Windows resource components.
NUMBER = r"(?:0|[1-9][0-9]*)"
IDENT = rf"(?:{NUMBER}|[0-9]*[A-Za-z-][A-Za-z0-9-]*)"
SEMVER = re.compile(rf"({NUMBER})\.({NUMBER})\.({NUMBER})(?:-({IDENT}(?:\.{IDENT})*))?")


def order(version):
    match = SEMVER.fullmatch(version)
    if not match:
        raise ValueError("Expected SemVer without build metadata")
    core = tuple(int(v) for v in match.groups()[:3])
    if max(core) > 65535:
        raise ValueError("Windows version component exceeds 65535")
    pre = match[4]
    parts = tuple((0, int(s)) if s.isdigit() else (1, s) for s in (pre or "").split("."))
    return core, pre is None, parts


def validate(record):
    if set(record) != {"version", "androidCode"}:
        raise ValueError("Unexpected release fields")
    order(record["version"])
    code = record["androidCode"]
    if type(code) is not int or not 1 <= code <= 2_100_000_000:
        raise ValueError("Invalid Android version code")
    return record


def advance(old, version, code=None):
    if order(version) <= order(old["version"]):
        raise ValueError("Version must increase")
    if code is None:
        code = old["androidCode"] + 1
    if code <= old["androidCode"]:
        raise ValueError("Android version code must increase")
    return validate({"version": version, "androidCode": code})


def projections(record, root=ROOT):
    version, code = record["version"], str(record["androidCode"])
    changes = {"release.json": json.dumps(record, indent=2) + "\n"}

    def replace(name, pattern, value):
        old = changes.get(name, (root / name).read_text(encoding="utf-8"))
        new, count = re.subn(pattern, lambda m: m[1] + value + m[2], old, flags=re.MULTILINE)
        if count != 1:
            raise ValueError(f"{name} expected one version field, found {count}")
        changes[name] = new

    for path in ["package.json", "src-tauri/tauri.conf.json"]:
        replace(path, r'^(  "version": ")[^"]+(",)$', version)
    for path in ["src-tauri/Cargo.toml", "src-tauri/Cargo.lock"]:
        replace(path, r'^(name = "strigis-reader"\nversion = ")[^"]+(")$', version)
    replace("src-tauri/tauri.conf.json", r'^(\s*"versionCode": )\d+(,?)$', code)
    gradle = "src-tauri/gen/android/app/build.gradle.kts"
    for field, value in [("Name", version), ("Code", code)]:
        replace(gradle, rf'(getProperty\("tauri.android.version{field}", ")[^"]+("\))', value)
    replace("RELEASE_NOTES.md", r"^(# Strigis Reader ).*()$", f"{version} · build {code}")
    return changes


def check(root=ROOT, tag=None):
    current = validate(json.loads((root / "release.json").read_text(encoding="utf-8")))
    if tag is not None and tag != "v" + current["version"]:
        raise ValueError("Tag does not match release.json")
    stale = [p for p, data in projections(current, root).items()
             if (root / p).read_text(encoding="utf-8") != data]
    if stale:
        raise ValueError("Stale version fields in " + ", ".join(stale))
    return current


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--set", dest="version")
    parser.add_argument("--code", type=int)
    parser.add_argument("--tag")
    args = parser.parse_args()
    if args.code is not None and not args.version:
        parser.error("--code requires --set")
    current = check(tag=args.tag)
    if args.version:
        updated = advance(current, args.version, args.code)
        for name, text in projections(updated).items():
            (ROOT / name).write_text(text, encoding="utf-8", newline="\n")
        current = check()
    print(current["version"], current["androidCode"])


if __name__ == "__main__":
    try:
        main()
    except ValueError as exc:
        sys.exit(str(exc))
