#!/usr/bin/env python3
"""Check the repository: documentation links and each package."""
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
LINK = re.compile(r"\[[^]\n]+\]\(([^)\s]+)\)")
FENCE = re.compile(r"^(`{3}|~{3}).*?^\1", re.M | re.S)
CODE = re.compile(r"`[^`\n]*`")
# Specs and plans record their time; files they cite may have moved since.
SKIPPED = ("docs/superpowers/specs", "docs/superpowers/plans")
PACKAGE_CHECKS = (
    "loader/checks/check.py",
    "methodologies/superpowers/checks/check.py",
    "weforge/checks/check.py",
    "harnesses/codex/checks/check.py",
    "harnesses/claude/checks/check.py",
)


def documents():
    """Markdown files git tracks or would track, skipping what it ignores."""
    listed = subprocess.run(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard",
         "--deduplicate", "--", "*.md"],
        cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True).stdout
    return sorted(Path(name) for name in listed.split("\0") if name)


def check_links():
    count = 0
    for relative in documents():
        path = ROOT / relative
        if not path.exists() or \
                any(relative.is_relative_to(s) for s in SKIPPED):
            continue
        for target in LINK.findall(CODE.sub("", FENCE.sub("", path.read_text()))):
            if "://" in target or target.startswith(("#", "mailto:")):
                continue
            assert (path.parent / target.split("#", 1)[0]).exists(), \
                f"{relative}: missing {target}"
            count += 1
    print(f"Validated {count} documentation links")


def main():
    check_links()
    for relative in PACKAGE_CHECKS:
        subprocess.run([sys.executable, str(ROOT / relative)], check=True)


if __name__ == "__main__":
    main()
