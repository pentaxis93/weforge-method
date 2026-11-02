#!/usr/bin/env python3
"""Check the WeForge package's skill definitions and local links."""
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
LINK = re.compile(r"\[[^]\n]+\]\(([^)\s]+)\)")


def check_links(root):
    count = 0
    for path in root.rglob("*.md"):
        for target in LINK.findall(path.read_text()):
            if "://" in target or target.startswith("#"):
                continue
            target = target.split("#", 1)[0]
            assert (path.parent / target).exists(), f"{path}: missing {target}"
            count += 1
    return count


def check_skills():
    names = sorted(p.name for p in (ROOT / "skills").iterdir() if p.is_dir())
    assert names, "the package must hold skills"
    for name in names:
        assert re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", name), name
        path = ROOT / "skills" / name / "SKILL.md"
        text = path.read_text()
        assert text.startswith("---\n"), path
        front = text.split("---", 2)[1]
        assert re.search(r"^name: " + re.escape(name) + r"$", front, re.M), path
        assert re.search(r"^description: .+", front, re.M), path
        assert text.split("---", 2)[2].strip(), path
    print(f"Validated {len(names)} skill definitions and {check_links(ROOT)} local links")


def check_artifacts():
    """Reshape keeps a methodology's committed artifacts, which merge like any other file."""
    text = " ".join((ROOT / "skills/reshape/SKILL.md").read_text().split())
    required = ("A methodology's committed artifacts, such as Superpowers' specs and plans, are "
                "part of the selected work and stay where the methodology puts them.")
    assert required in text, f"reshape must say: {required}"
    print("Validated that reshape keeps a methodology's committed artifacts")


def check_merge_comment():
    """The merge comment on an issue names the slug and the merge commit."""
    text = " ".join((ROOT / "skills/radicle/SKILL.md").read_text().split())
    required = ('rad issue comment "$ISSUE" -m "Resolved as \\`$SLUG\\` by patch $PATCH, '
                'merged as $HEAD."')
    assert required in text, f"radicle must say: {required}"
    print("Validated that radicle's merge comment names the slug")


if __name__ == "__main__":
    check_skills()
    check_artifacts()
    check_merge_comment()
