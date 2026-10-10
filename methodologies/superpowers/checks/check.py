#!/usr/bin/env python3
"""Check the Superpowers integration's capability catalog and instructions."""
from copy import deepcopy
from pathlib import Path
import re
import tomllib
import unicodedata

ROOT = Path(__file__).resolve().parents[1]
CATALOG = ("agent-types.toml in the integration's directory, which the header the route "
           "prints names")
FILE = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]*")
SKILL = re.compile(r"[a-z][a-z0-9-]*:[a-z][a-z0-9-]*")
ROUTING = {
    "format_version": 1,
    "now": "working.md",
    "skills": {
        "superpowers:brainstorming": "brainstorming.md",
        "superpowers:writing-plans": "planning.md",
        "superpowers:subagent-driven-development": "execution.md",
        "superpowers:finishing-a-development-branch": "finishing.md",
        "weforge:ship": "ship.md",
    },
}
# Each answer, in the file that holds it, and phrases it must contain.
ANSWERS = {
    "working.md": {
        "Partner": ("the caller",),
        "Approvals": ("present the work and continue once its reasoning holds",
                      "the intent is unclear", "a genuine trade-off",
                      "the recommendation with its reason"),
        "Worktrees": ("isolated worktree", "worktree you were given", "without asking",
                      "Workspace section the route prints", "`git worktree add`",
                      "EnterWorktree with `path`", "by its path", "inside the clone"),
        "Base branch": ("default branch",),
        "Discarded work": ("deleted, not archived", "Delete without asking"),
    },
    "brainstorming.md": {
        "Checkpoints": ("the end of design", "the end of planning", "wait for the reply"),
        "Design research": ("when a skill named `library` is available", "into the spec"),
        "Specs": ("working file", "work's branch", "`docs/superpowers/specs/`",
                  "does not reach the default branch"),
        "Sessions": ("stays with the caller", "fresh session", "writing-plans",
                     "subagent-driven development", "ship, the weforge:ship skill",
                     "Bounded work", "worker skill", "design checkpoint", "planning checkpoint"),
    },
    "planning.md": {
        "Planning checkpoint": ("the end of planning", "wait for the reply"),
        "Design research": ("when a skill named `library` is available", "into the plan"),
        "Plans": ("working file", "work's branch", "`docs/superpowers/plans/`",
                  "does not reach the default branch"),
        "Execution method": ("subagent-driven",),
        "Sessions": ("fresh session", "the spec", "committed the plan", "planning checkpoint",
                     "without starting another stage"),
    },
    "execution.md": {
        "Sessions": ("fresh session", "the plan", "finishing-a-development-branch",
                     "the patch is open", "without starting another stage"),
    },
    "finishing.md": {
        "Finishing": ("finishing-a-development-branch", "Push and create a Pull Request",
                      "rulings", "accepting review"),
        "Opening the patch": ("routine", "without stopping to ask"),
        "Sessions": ("subagent-driven development", "brainstorming", "the patch is open",
                     "without starting another stage"),
    },
    "ship.md": {
        "Specs and plans": ("`docs/superpowers/specs/`", "`docs/superpowers/plans/`",
                            "rewritten without them"),
        "Review in ship": ("superpowers:requesting-code-review",
                           "superpowers:receiving-code-review"),
        "Merging and delivering": ("routine", "without stopping to ask"),
        "Sessions": ("fresh session", "the patch", "without starting another stage"),
    },
}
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


def rejects_each(validate, valid, cases, kind):
    for path, value in cases:
        bad = deepcopy(valid)
        target = bad
        for key in path[:-1]:
            target = target[key]
        if value is None:
            del target[path[-1]]
        else:
            target[path[-1]] = deepcopy(value)
        try:
            validate(bad)
        except AssertionError:
            continue
        raise AssertionError(f"accepted invalid {kind}: {path}")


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
    rejects_each(validate_catalog, catalog, cases, "catalog")
    print(f"Validated catalog with {len(tiers)} tiers and {len(cases)} negative fixtures")


def validate_routes(routes):
    assert isinstance(routes, dict) and set(routes) == {"format_version", "now", "skills"}, \
        "routing needs format_version, now and skills, and nothing else"
    assert type(routes["format_version"]) is int and routes["format_version"] == 1, \
        "unsupported routing format_version"
    skills = routes["skills"]
    assert isinstance(skills, dict), "routing skills must be a table"
    named = [routes["now"]]
    for skill, file in skills.items():
        assert SKILL.fullmatch(skill), f"routing names an invalid skill {skill!r}"
        named.append(file)
    for file in named:
        assert isinstance(file, str) and FILE.fullmatch(file), \
            f"routing names an invalid file {file!r}"
        assert (ROOT / file).is_file(), f"routing names {file}, which does not exist"
    return named


def check_routes():
    routes = tomllib.loads((ROOT / "routes.toml").read_text())
    named = validate_routes(routes)
    assert routes == ROUTING, "routes.toml must route the files whose answers this check asserts"
    cases = [
        (("format_version",), 2),
        (("format_version",), True),
        (("extra",), 1),
        (("now",), None),
        (("now",), "../working.md"),
        (("now",), "missing.md"),
        (("skills",), "planning.md"),
        (("skills", "ship"), "ship.md"),
        (("skills", "weforge:ship"), "absent.md"),
        (("skills", "weforge:ship"), 7),
    ]
    rejects_each(validate_routes, routes, cases, "routing")
    print(f"Validated routing to {len(named)} files and {len(cases)} negative fixtures")


def answer(file, label):
    text = (ROOT / file).read_text()
    match = re.search(rf"^- {re.escape(label)}:(.*?)(?=^- |\Z)", text, re.S | re.M)
    assert match, f"{file} needs a {label} answer"
    return " ".join(match.group(1).split())


def check_answers():
    for file in [ROUTING["now"], *ROUTING["skills"].values()]:
        text = (ROOT / file).read_text()
        assert text.startswith("# "), f"{file} must open with its own heading"
        for positional in ("header above", "section below"):
            assert positional not in text.lower(), f"{file} points by position: {positional}"
    for file, answers in ANSWERS.items():
        for label, phrases in answers.items():
            words = answer(file, label)
            for phrase in phrases:
                assert phrase in words, f"{file}: the {label} answer must say: {phrase}"
    words = answer("working.md", "Delegation")
    assert CATALOG in words, "Delegation answer must place the catalog in the integration's directory"
    listed = words.split(CATALOG, 1)[1]
    for tier in sorted(TIERS):
        assert re.search(rf"\b{tier}\b", listed), f"Delegation answer must name {tier}"
    for worker in ("weforge:claude-worker", "weforge:codex-worker"):
        assert worker in words, f"Delegation answer must name {worker}"
    count = sum(len(answers) for answers in ANSWERS.values()) + 1
    print(f"Validated {count} answers in the files that hold them")


if __name__ == "__main__":
    check_catalog()
    check_routes()
    check_answers()
