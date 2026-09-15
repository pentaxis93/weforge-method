#!/usr/bin/env python3
"""Check integration packaging and local references; behavioral trials are separate."""
from pathlib import Path
import json
import re

ROOT = Path(__file__).resolve().parents[1]

def main():
    names = json.loads((ROOT / "skills.json").read_text())
    assert isinstance(names, list) and names and all(isinstance(n, str) for n in names)
    assert names == sorted(set(names)), "Manifest must be sorted and unique"
    assert set(names) == {p.name for p in (ROOT / "skills").iterdir() if p.is_dir()}
    for name in names:
        assert re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", name), name
        path = ROOT / "skills" / name / "SKILL.md"
        text = path.read_text()
        assert text.startswith("---\n"), path
        front = text.split("---", 2)[1]
        assert re.search(r"^name: " + re.escape(name) + r"$", front, re.M), path
        assert re.search(r"^description: .+", front, re.M), path
        assert text.split("---", 2)[2].strip(), path
    links = 0
    for path in ROOT.rglob("*.md"):
        for target in re.findall(r"\[[^]\n]+\]\(([^)]+)\)", path.read_text()):
            if "://" in target or target.startswith("#"):
                continue
            target = target.split("#", 1)[0]
            assert (path.parent / target).exists(), f"{path}: missing {target}"
            links += 1
    print(f"Validated {len(names)} skill definitions and {links} local links")

if __name__ == "__main__":
    main()
