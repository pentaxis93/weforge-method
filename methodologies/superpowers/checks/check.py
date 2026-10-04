#!/usr/bin/env python3
"""Check the Superpowers integration's capability catalog and instructions."""
from copy import deepcopy
from pathlib import Path
import re
import tomllib
import unicodedata

ROOT = Path(__file__).resolve().parents[1]
CATALOG = "agent-types.toml in the integration's directory, which the header above names"
TIERS = {"cheap", "standard", "most_capable"}
HARNESSES = {"codex", "claude"}
EFFORTS = {"low", "medium", "high", "xhigh"}
VALID_TIER = {"description": "Fixture.", "harness": "codex", "model": "fixture"}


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
    for worker in ("weforge:claude-worker", "weforge:codex-worker"):
        assert worker in words, f"Delegation answer must name {worker}"
    sessions = re.search(r"^- Sessions:(.*?)(?=^- |\Z)", instructions, re.S | re.M)
    assert sessions, "instructions need a Sessions answer"
    words = " ".join(sessions.group(1).split())
    for required in ("fresh session", "writing-plans", "subagent-driven development",
                     "ship, the weforge:ship skill", "Bounded work", "worker skill",
                     "design checkpoint", "planning checkpoint"):
        assert re.search(rf"\b{re.escape(required)}\b", words), \
            f"Sessions answer must name {required}"
    research = re.search(r"^- Design research:(.*?)(?=^- |\Z)", instructions, re.S | re.M)
    assert research, "instructions need a Design research answer"
    words = " ".join(research.group(1).split())
    assert "when a skill named `library` is available" in words, \
        "Design research answer must apply when a skill named library is available"
    worktrees = re.search(r"^- Worktrees:(.*?)(?=^- |\Z)", instructions, re.S | re.M)
    assert worktrees, "instructions need a Worktrees answer"
    words = " ".join(worktrees.group(1).split())
    for required in ("isolated worktree", "without asking", "Workspace section", "`git worktree add`",
                     "EnterWorktree with `path`", "by its path", "inside the clone"):
        assert required in words, f"Worktrees answer must say: {required}"
    approvals = re.search(r"^- Approvals:(.*?)(?=^- |\Z)", instructions, re.S | re.M)
    assert approvals, "instructions need an Approvals answer"
    words = " ".join(approvals.group(1).split())
    for required in ("two checkpoints", "the end of design", "the end of planning", "wait for the reply"):
        assert required in words, f"Approvals answer must say: {required}"
    records = re.search(r"^- Specs and plans:(.*?)(?=^- |\Z)", instructions, re.S | re.M)
    assert records, "instructions need a Specs and plans answer"
    words = " ".join(records.group(1).split())
    for required in ("working files", "work's branch", "`docs/superpowers/specs/`",
                     "`docs/superpowers/plans/`", "do not reach the default branch"):
        assert required in words, f"Specs and plans answer must say: {required}"
    print("Validated the instructions' Delegation, Sessions, Design research, Worktrees, "
          "Approvals and Specs and plans answers")


if __name__ == "__main__":
    check_catalog()
    check_answers()
