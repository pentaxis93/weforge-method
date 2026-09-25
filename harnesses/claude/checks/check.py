#!/usr/bin/env python3
"""Validate the Claude harness manifest, skill definition and local links."""
import json
from pathlib import Path
import re


ROOT = Path(__file__).resolve().parents[1]


def main():
    names = json.loads((ROOT / "skills.json").read_text())
    assert names == ["claude-worker"], "expected only claude-worker in skills.json"
    definition = (ROOT / "skills/claude-worker/SKILL.md").read_text()
    parts = definition.split("---", 2)
    assert len(parts) == 3 and not parts[0].strip(), "missing skill front matter"
    frontmatter, body = parts[1:]
    assert re.search(r"^name: claude-worker$", frontmatter, re.M), "wrong skill name"
    assert re.search(r"^description: Use when \S.*$", frontmatter, re.M), "missing description"
    assert body.strip(), "empty skill body"

    links = 0
    for path in ROOT.rglob("*.md"):
        for target in re.findall(r"\[[^]\n]+\]\(([^)]+)\)", path.read_text()):
            if "://" in target or target.startswith(("#", "mailto:")):
                continue
            target = target.split("#", 1)[0]
            assert (path.parent / target).exists(), f"{path}: missing {target}"
            links += 1
    assert links
    print(f"Validated 1 Claude harness skill and {links} local links")


if __name__ == "__main__":
    main()
