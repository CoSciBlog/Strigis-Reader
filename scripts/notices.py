"""Assemble offline license texts from resolved package sources without running their code."""
from collections import defaultdict
import csv
from io import BytesIO
import json
import os
from pathlib import Path
import re
import subprocess
from zipfile import ZipFile

from version import ROOT

NAME = re.compile(r"(license|licence|copying|notice|copyright|unlicense|authors)([-_. ].*)?", re.I)


def license_texts(folder):
    for path in folder.iterdir():
        if NAME.fullmatch(path.name) and path.is_file() and path.stat().st_size <= 512_000:
            yield path.read_bytes()
        if path.name.lower() in ("licenses", "license") and path.is_dir():
            for child in path.iterdir():
                if child.is_file() and child.stat().st_size <= 512_000:
                    yield child.read_bytes()


def archive_texts(path, nested=True):
    with ZipFile(path) as archive:
        for entry in archive.infolist():
            if entry.file_size <= 512_000 and NAME.fullmatch(entry.filename.split("/")[-1]):
                yield archive.read(entry)
            if nested and entry.filename == "classes.jar" and entry.file_size <= 32_000_000:
                yield from archive_texts(BytesIO(archive.read(entry)), False)


def main():
    with (ROOT / "docs/dependencies.csv").open(encoding="utf-8") as f:
        inventory = list(csv.DictReader(f))
    allowed = {(r["Registry"], r["Component"], r["Version"]) for r in inventory}
    collected = defaultdict(set)
    covered = set()

    def add(key, data):
        if key not in allowed:
            raise ValueError(f"Unlisted dependency {key}")
        for raw in data:
            if b"\x00" in raw:
                continue
            text = raw.decode("utf-8-sig", "replace").replace("\r\n", "\n").strip()
            if text:
                collected[text].add(f"{key[0]} {key[1]} {key[2]}")
                covered.add(key)

    cargo = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1",
         "--manifest-path", str(ROOT / "src-tauri/Cargo.toml")]))
    for p in cargo["packages"]:
        if p["source"]:
            add(("crates.io", p["name"], p["version"]),
                license_texts(Path(p["manifest_path"]).parent))

    packages = ROOT / "node_modules/.pnpm"
    for folder in packages.glob("*/node_modules/*"):
        if folder.is_symlink() or folder.name.startswith("."):
            continue
        for manifest in (folder.glob("*/package.json") if folder.name.startswith("@")
                         else [folder / "package.json"]):
            if manifest.is_file():
                info = json.loads(manifest.read_text(encoding="utf-8"))
                key = "npm", info.get("name"), info.get("version")
                if key in allowed:
                    add(key, license_texts(manifest.parent))

    gradle = Path(os.environ.get("GRADLE_USER_HOME", Path.home() / ".gradle"))
    for source, name, version in sorted(allowed):
        if source != "Maven":
            continue
        path = gradle.joinpath("caches/modules-2/files-2.1", *name.split(":"), version)
        for file in path.glob("*/*"):
            if file.suffix in (".jar", ".aar") and not file.name.endswith(("-sources.jar", "-javadoc.jar")):
                add((source, name, version), archive_texts(file))

    texts = [f"Strigis Reader · resolved package notices\n\n"
             "Includes platform alternatives and build tools. See the accompanying inventory "
             "for author, exact source versions and redistribution notes.\n"]
    for text, keys in sorted(collected.items(), key=lambda item: (sorted(item[1]), item[0])):
        texts.append("\n".join(sorted(keys)) + "\n\n" + text)
    if len(covered) < 300:
        raise ValueError("Incomplete license cache")
    generated = ROOT / "src/generated"
    generated.mkdir(exist_ok=True)
    (generated / "NOTICES.txt").write_text("\n\n-----\n\n".join(texts), encoding="utf-8", newline="\n")
    missing = sorted(allowed - covered)
    (ROOT / ".tools").mkdir(exist_ok=True)
    (ROOT / ".tools/license-review.txt").write_text(
        "\n".join(" ".join(row) for row in missing), encoding="utf-8")
    print(f"Extracted {len(collected)} unique texts for {len(covered)} inventory entries")
    print(f"Inspect {len(missing)} other entries in .tools/license-review.txt before redistribution")


if __name__ == "__main__":
    main()
