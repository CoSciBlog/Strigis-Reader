"""Verify that each Tauri package uses the frontend prepared by this release process."""
import hashlib
import os
from pathlib import Path
import sys


def fingerprint(folder):
    if not (folder / "index.html").is_file():
        raise ValueError("Missing frontend entry point")
    digest = hashlib.sha256()
    for path in sorted(folder.rglob("*")):
        if path.is_file():
            digest.update(path.relative_to(folder).as_posix().encode("utf-8") + b"\0")
            with path.open("rb") as stream:
                digest.update(hashlib.file_digest(stream, "sha256").digest())
    return digest.hexdigest()


if __name__ == "__main__":
    current = fingerprint(Path(__file__).resolve().parents[1] / "dist")
    if sys.argv[1:] == ["--record"]:
        print(current)
    elif current != os.environ.get("STRIGIS_FRONTEND_SHA256"):
        sys.exit("Frontend changed or was not built by the current release process")
    else:
        print("Verified release frontend", current[:12])
