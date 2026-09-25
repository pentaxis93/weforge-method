#!/usr/bin/env python3
"""Check the repository: the shared catalog, documentation links and each package."""
from copy import deepcopy
from pathlib import Path
import re
import subprocess
import sys
import tomllib
import unicodedata

ROOT = Path(__file__).resolve().parents[1]
LINK = re.compile(r"\[[^]\n]+\]\(([^)\s]+)\)")
FENCE = re.compile(r"^(`{3}|~{3}).*?^\1", re.M | re.S)
CODE = re.compile(r"`[^`\n]*`")
HARNESSES = {"codex", "claude"}
EFFORTS = {"low", "medium", "high", "xhigh"}
# Plans carry drafts of files at other paths, whose links resolve there.
SKIPPED = ("docs/superpowers/plans",)
PACKAGE_CHECKS = (
    "weforge/checks/check.py",
    "harnesses/codex/checks/check.py",
    "harnesses/claude/checks/check.py",
)


def validate_catalog(catalog):
    assert isinstance(catalog, dict) and set(catalog) == {"format_version", "tiers"}, \
        "catalog needs only format_version and tiers"
    assert type(catalog["format_version"]) is int and catalog["format_version"] == 1, \
        "unsupported catalog format_version"
    tiers = catalog["tiers"]
    assert isinstance(tiers, dict) and tiers, "catalog needs at least one tier"
    for name, tier in tiers.items():
        assert re.fullmatch(r"[a-z][a-z0-9_]*", name), "invalid tier name"
        assert isinstance(tier, dict), f"tier {name} must be a table"
        assert {"description", "harness", "model"} <= set(tier), f"tier {name}: missing field"
        assert set(tier) <= {"description", "harness", "model", "effort"}, f"tier {name}: unknown field"
        for field in ("description", "harness", "model"):
            assert isinstance(tier[field], str) and tier[field].strip(), f"tier {name} needs {field}"
        assert tier["harness"] in HARNESSES, f"tier {name}: unsupported harness"
        if "effort" in tier:
            assert isinstance(tier["effort"], str) and tier["effort"] in EFFORTS, \
                f"tier {name}: unsupported effort"
        model = tier["model"]
        assert not model.startswith("-") and not any(
            c.isspace() or unicodedata.category(c) == "Cc" for c in model
        ), f"tier {name}: unsafe model"
    return tiers


def check_catalog():
    catalog = tomllib.loads((ROOT / "config/agent-types.toml").read_text())
    tiers = validate_catalog(catalog)
    # Small independent mutations exercise the schema; None removes the field.
    cases = [
        (("format_version",), 2),
        (("format_version",), True),
        (("extra",), "unknown"),
        (("tiers",), {}),
        (("tiers",), []),
        (("tiers", "Bad-name"), {}),
        (("tiers", "general"), "not a table"),
        (("tiers", "general", "extra"), True),
        (("tiers", "general", "description"), "  "),
        (("tiers", "general", "harness"), "unknown"),
        (("tiers", "general", "model"), ""),
        (("tiers", "general", "model"), "-option"),
        (("tiers", "general", "model"), "two tokens"),
        (("tiers", "general", "model"), "model\x00"),
        (("tiers", "general", "effort"), "max"),
        (("tiers", "general", "effort"), []),
        (("tiers", "general", "model"), None),
    ]
    for path, value in cases:
        bad = deepcopy(catalog)
        target = bad
        for key in path[:-1]:
            target = target[key]
        if value is None:
            del target[path[-1]]
        else:
            target[path[-1]] = value
        try:
            validate_catalog(bad)
        except AssertionError:
            continue
        raise AssertionError(f"accepted invalid catalog: {path}")
    print(f"Validated catalog with {len(tiers)} tiers and {len(cases)} negative fixtures")


def check_links():
    count = 0
    for path in sorted(ROOT.rglob("*.md")):
        relative = path.relative_to(ROOT)
        if {".git", ".superpowers"} & set(relative.parts) or \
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
    check_catalog()
    check_links()
    for relative in PACKAGE_CHECKS:
        subprocess.run([sys.executable, str(ROOT / relative)], check=True)


if __name__ == "__main__":
    main()
