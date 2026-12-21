"""Verify repository documents, their image paths and optional public HTTP destinations."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from html import unescape
from pathlib import Path
import re
from urllib.parse import unquote, urldefrag
from urllib.request import Request, urlopen

from version import ROOT


def visit(link):
    url, fragment = urldefrag(link)
    try:
        req = Request(url, headers={"User-Agent": "Mozilla/5.0 StrigisDocumentationCheck/1.0"})
        with urlopen(req, timeout=30) as response:
            if fragment and unquote(fragment) not in response.read(8_000_000).decode("utf-8", "replace"):
                return f"Review fragment {link}"
            if response.status >= 400:
                return f"{response.status} {link}"
    except Exception as err:
        return f"{link} {err}"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--online", action="store_true")
    args = parser.parse_args()
    errors, external, local = [], set(), 0
    docs = sorted(ROOT.glob("*.md")) + sorted((ROOT / "docs").rglob("*.md"))
    for doc in docs:
        source = doc.read_text(encoding="utf-8")
        for raw in re.findall(r'(?:\]\(|(?:src|href)=")([^)"\s]+)', source):
            target = unescape(raw)
            if target.startswith("https://"):
                external.add(target)
                continue
            name, fragment = urldefrag(target)
            file = (doc.parent / unquote(name)).resolve() if name else doc
            local += 1
            if not file.is_relative_to(ROOT) or not file.exists():
                errors.append(f"{doc.name} broken link {target}")
            elif fragment:
                lines = file.read_text(encoding="utf-8").splitlines()
                if fragment.startswith("L") and fragment[1:].isdigit():
                    if 0 < int(fragment[1:]) <= len(lines):
                        continue
                anchors = {re.sub(r"[^\w -]", "", l.lstrip("# ").lower()).replace(" ", "-")
                           for l in lines if l.startswith("#")}
                if unquote(fragment) not in anchors:
                    errors.append(f"{doc.name} unknown anchor {target}")
    print(f"{len(docs)} documents, {local} local references, {len(external)} unique web links")
    if args.online:
        with ThreadPoolExecutor(max_workers=5) as pool:
            errors.extend(filter(None, pool.map(visit, sorted(external))))
    if errors:
        raise SystemExit("\n".join(errors))


if __name__ == "__main__":
    main()
