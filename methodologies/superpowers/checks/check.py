#!/usr/bin/env python3
"""Check the Superpowers integration's capability catalog, instructions and skills."""
from copy import deepcopy
from pathlib import Path
import json
import re
import tomllib
import unicodedata

ROOT = Path(__file__).resolve().parents[1]
CATALOG = "agent-types.toml in the integration's directory, which the header above names"
TIERS = {"cheap", "standard", "most_capable"}
HARNESSES = {"codex", "claude"}
EFFORTS = {"low", "medium", "high", "xhigh"}
VALID_TIER = {"description": "Fixture.", "harness": "codex", "model": "fixture"}
LIBRARY_CONFIG = "~/.config/weforge/superpowers/library.toml"
LINK = re.compile(r"\[[^]\n]+\]\(([^)\s]+)\)")
# What the library skill must keep saying; each line pins a behavior a
# consulting agent relies on (see the skill's own sections).
LIBRARY_RULES = (
    LIBRARY_CONFIG,
    "format_version = 1",
    "catalogue = ",
    "$HOME/",
    "No reference library is configured",
    "report the problem to the caller and continue without the library",
    "Definition or fact",
    "Technique",
    "Decision or trade-off",
    "Understanding the discipline",
    "move up a row",
    "Read the original passage before relying on it",
    "state the depth actually read",
    "nothing adequate",
    "`standard` tier",
)


def validate_catalog(catalog):
    assert isinstance(catalog, dict) and set(catalog) == {"format_version", "tiers"}, \
        "catalog needs only format_version and tiers"
    assert type(catalog["format_version"]) is int and catalog["format_version"] == 1, \
        "unsupported catalog format_version"
    tiers = catalog["tiers"]
    assert isinstance(tiers, dict) and set(tiers) == TIERS, \
        "catalog tiers must be exactly cheap, standard and most_capable"
    for name, tier in tiers.items():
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
    catalog = tomllib.loads((ROOT / "agent-types.toml").read_text())
    tiers = validate_catalog(catalog)
    # Small independent mutations exercise the schema; None removes the field.
    cases = [
        (("format_version",), 2),
        (("format_version",), True),
        (("extra",), "unknown"),
        (("tiers",), {}),
        (("tiers",), []),
        (("tiers", "long_running"), VALID_TIER),
        (("tiers", "cheap"), None),
        (("tiers", "most_capable"), "not a table"),
        (("tiers", "most_capable", "extra"), True),
        (("tiers", "most_capable", "description"), "  "),
        (("tiers", "most_capable", "harness"), "unknown"),
        (("tiers", "most_capable", "model"), ""),
        (("tiers", "most_capable", "model"), "-option"),
        (("tiers", "most_capable", "model"), "two tokens"),
        (("tiers", "most_capable", "model"), "model\x00"),
        (("tiers", "most_capable", "effort"), "max"),
        (("tiers", "most_capable", "effort"), []),
        (("tiers", "most_capable", "model"), None),
    ]
    for path, value in cases:
        bad = deepcopy(catalog)
        target = bad
        for key in path[:-1]:
            target = target[key]
        if value is None:
            del target[path[-1]]
        else:
            target[path[-1]] = deepcopy(value)
        try:
            validate_catalog(bad)
        except AssertionError:
            continue
        raise AssertionError(f"accepted invalid catalog: {path}")
    print(f"Validated catalog with {len(tiers)} tiers and {len(cases)} negative fixtures")


def check_answers():
    instructions = (ROOT / "instructions.md").read_text()
    assert instructions.startswith("# Developing with Superpowers\n"), \
        "instructions must start with their heading"
    answer = re.search(r"^- Delegation:(.*?)(?=^- |\Z)", instructions, re.S | re.M)
    assert answer, "instructions need a Delegation answer"
    words = " ".join(answer.group(1).split())
    assert CATALOG in words, "Delegation answer must place the catalog in the integration's directory"
    listed = words.split(CATALOG, 1)[1]
    for tier in sorted(TIERS):
        assert re.search(rf"\b{tier}\b", listed), f"Delegation answer must name {tier}"
    sessions = re.search(r"^- Sessions:(.*?)(?=^- |\Z)", instructions, re.S | re.M)
    assert sessions, "instructions need a Sessions answer"
    words = " ".join(sessions.group(1).split())
    for required in ("fresh session", "writing-plans", "subagent-driven development",
                     "ship", "Bounded work", "worker skill"):
        assert re.search(rf"\b{re.escape(required)}\b", words), \
            f"Sessions answer must name {required}"
    research = re.search(r"^- Design research:(.*?)(?=^- |\Z)", instructions, re.S | re.M)
    assert research, "instructions need a Design research answer"
    words = " ".join(research.group(1).split())
    assert f"({LIBRARY_CONFIG})" in words, "Design research answer must name the library configuration"
    assert "library skill" in words, "Design research answer must name the library skill"
    worktrees = re.search(r"^- Worktrees:(.*?)(?=^- |\Z)", instructions, re.S | re.M)
    assert worktrees, "instructions need a Worktrees answer"
    words = " ".join(worktrees.group(1).split())
    for required in ("isolated worktree", "without asking", "Workspace section", "`git worktree add`",
                     "EnterWorktree with `path`", "by its path", "inside the clone"):
        assert required in words, f"Worktrees answer must say: {required}"
    print("Validated the instructions' Delegation, Sessions, Design research and Worktrees answers")


def check_skills():
    names = json.loads((ROOT / "skills.json").read_text())
    assert isinstance(names, list) and names and all(isinstance(n, str) for n in names), \
        "skills.json must be a nonempty list of names"
    assert names == sorted(set(names)), "skills.json must be sorted and unique"
    assert set(names) == {p.name for p in (ROOT / "skills").iterdir() if p.is_dir()}, \
        "skills.json must name exactly the skill directories"
    for name in names:
        assert re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", name), f"unsafe skill name {name}"
        text = (ROOT / "skills" / name / "SKILL.md").read_text()
        parts = text.split("---", 2)
        assert len(parts) == 3 and not parts[0], f"{name}: missing frontmatter"
        front, body = parts[1:]
        assert re.search(rf"^name: {re.escape(name)}$", front, re.M), f"{name}: wrong name"
        description = re.search(r"^description: (.+)$", front, re.M)
        assert description and description.group(1).startswith("Use when "), \
            f"{name}: description must start 'Use when '"
        assert ": " not in description.group(1), f"{name}: description must not contain ': '"
        assert body.strip(), f"{name}: empty body"
        for target in LINK.findall(body):
            if "://" in target or target.startswith("#"):
                continue
            assert (ROOT / "skills" / name / target.split("#", 1)[0]).exists(), \
                f"{name}: missing {target}"
    library = " ".join((ROOT / "skills/library/SKILL.md").read_text().split())
    for rule in LIBRARY_RULES:
        assert rule in library, f"library skill must say: {rule}"
    print(f"Validated {len(names)} integration skill(s) and the library skill's rules")


if __name__ == "__main__":
    check_catalog()
    check_answers()
    check_skills()
