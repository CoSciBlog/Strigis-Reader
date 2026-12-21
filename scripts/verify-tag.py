"""Accept only the annotated release tag on the checked-out, versioned commit."""
import os
import subprocess
from version import ROOT, check, advance
import json


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


tag = os.environ["GITHUB_REF_NAME"]
record = check(tag=tag)
ref = "refs/tags/" + tag
if os.environ["GITHUB_REF"] != ref or git("cat-file", "-t", ref) != "tag":
    raise ValueError("An annotated release tag is required")
if git("rev-parse", ref + "^{commit}") != git("rev-parse", "HEAD"):
    raise ValueError("Tag does not point to this checkout")
for prior in git("tag", "--merged", "HEAD", "--list", "v*").splitlines():
    if prior == tag:
        continue
    old = json.loads(git("show", f"refs/tags/{prior}:release.json"))
    advance(old, record["version"], record["androidCode"])
print("Verified", tag, git("rev-parse", "--short=12", "HEAD"))
