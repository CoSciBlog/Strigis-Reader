"""Refresh the registry inventory and query OSV for the public dependencies only."""
import argparse
import concurrent.futures
import csv
import json
from pathlib import Path
import re
import subprocess
import urllib.request
import xml.etree.ElementTree as ET


def request(url, body=None):
    data = json.dumps(body).encode() if body else None
    headers = {"Content-Type": "application/json"}
    with urllib.request.urlopen(urllib.request.Request(url, data, headers), timeout=45) as response:
        return json.load(response)


def npm(spec):
    name, version = spec.rsplit("@", 1)
    meta = request(f"https://registry.npmjs.org/{name}/{version}")
    author = meta.get("author") or {}
    if isinstance(author, dict):
        author = author.get("name")
    return ("npm", name, version, f"https://www.npmjs.com/package/{name}/v/{version}",
            author, meta.get("license"))


def requirements(license):
    if not license:
        return "Review upstream license file before redistribution"
    if license == "MIT" or license in ("MIT OR Apache-2.0", "Apache-2.0 OR MIT"):
        return "Retain MIT copyright and permission notice"
    if license == "Apache-2.0":
        return "Include license, attribution, NOTICE if present and mark changes"
    if license.startswith("BSD"):
        return "Include copyright, conditions and disclaimer; respect endorsement restrictions"
    if license == "ISC":
        return "Preserve copyright and permission notice"
    return "Retain notices and license; review terms in THIRD_PARTY_NOTICES.md"


def android_coordinates():
    graph = Path(".tools/gradle-deps.log").read_text(encoding="utf-8")
    if "FAILED" in graph or "BUILD SUCCESSFUL" not in graph:
        raise ValueError("Incomplete Android dependency tree")
    coordinates = set()
    for group, name, ver, resolved in re.findall(
        r"--- ([\w.]+):([\w.-]+):(\S+)(?: -> (\S+))?", graph
    ):
        coordinates.add((group, name, resolved or ver))
    return coordinates


def android_packages():
    def maven(coordinate):
        group, name, version = coordinate
        host = "https://dl.google.com/dl/android/maven2" if group.startswith(("androidx.", "com.google.android.")) else "https://repo.maven.apache.org/maven2"
        url = f"{host}/{group.replace('.', '/')}/{name}/{version}/{name}-{version}.pom"
        with urllib.request.urlopen(url, timeout=30) as response:
            root = ET.parse(response)
        author = root.findtext(".//{*}organization/{*}name") or root.findtext(".//{*}developer/{*}name")
        license = root.findtext(".//{*}license/{*}name", "")
        if "apache" in license.lower() and "2" in license:
            license = "Apache-2.0"
        if group.startswith("com.fasterxml.jackson"):
            author = "FasterXML and Jackson contributors"
            license = "Apache-2.0"
        if group == "com.google.guava" and name == "listenablefuture":
            # Inherited from guava-parent 26.0-android.
            author = "Google and Guava contributors"
            license = "Apache-2.0"
        return ("Maven", f"{group}:{name}", version, url, author, license)

    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        yield from pool.map(maven, android_coordinates())


def npm_specs():
    lock = Path("pnpm-lock.yaml").read_text().split("\npackages:\n")[1].split("\nsnapshots:")[0]
    return re.findall(r"^  '?(\S+?@[^'\s]+)'?:$", lock, re.M)


def cargo_packages(offline=False):
    cargo = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--format-version", "1",
        *(["--offline"] if offline else []),
        "--manifest-path", "src-tauri/Cargo.toml",
    ]))
    for p in cargo["packages"]:
        if p["source"]:
            name, version = p["name"], p["version"]
            yield ("crates.io", name, version, f"https://crates.io/crates/{name}/{version}",
                   ", ".join(p["authors"]), p["license"])


def packages():
    yield from android_packages()
    with concurrent.futures.ThreadPoolExecutor(6) as pool:
        yield from pool.map(npm, npm_specs())
    yield from cargo_packages()


def check_local():
    expected = {("Maven", f"{g}:{n}", v) for g, n, v in android_coordinates()}
    expected.update(("npm", *spec.rsplit("@", 1)) for spec in npm_specs())
    expected.update(row[:3] for row in cargo_packages(offline=True))
    with Path("docs/dependencies.csv").open(encoding="utf-8") as stream:
        saved = [(r["Registry"], r["Component"], r["Version"]) for r in csv.DictReader(stream)]
    if expected != set(saved) or len(saved) != len(expected):
        raise ValueError("Dependency inventory mismatch. Review the locks and refresh the inventory.")
    print(f"Verified {len(expected)} local package identities")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check-local", action="store_true", help="Compare package identities offline")
    if parser.parse_args().check_local:
        return check_local()
    rows = sorted(packages())
    with Path("docs/dependencies.csv").open("w", encoding="utf-8", newline="") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(["Registry", "Component", "Version", "Source", "Author", "SPDX", "Redistribution"])
        for ecosystem, name, version, url, author, license in rows:
            author = re.sub(r"\s*<[^>]+>", "", author or "").strip()
            license = (license or "").replace("/", " OR ")
            writer.writerow([ecosystem, name, version, url, author or f"{name} contributors (see upstream)",
                             license or "NOASSERTION", requirements(license)])
    print(f"Recorded {len(rows)} packages")
    advisories = 0
    for start in range(0, len(rows), 200):
        batch = rows[start:start + 200]
        queries = [{"package": {"ecosystem": row[0], "name": row[1]}, "version": row[2]} for row in batch]
        results = request("https://api.osv.dev/v1/querybatch", {"queries": queries})
        for row, result in zip(batch, results["results"], strict=True):
            for vuln in result.get("vulns", []):
                advisories += 1
                print(row[:3], vuln["id"])
    if advisories:
        raise SystemExit("OSV returned advisories. Review before packaging.")


if __name__ == "__main__":
    main()
