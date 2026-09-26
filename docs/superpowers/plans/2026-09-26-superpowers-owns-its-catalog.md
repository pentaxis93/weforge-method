# Superpowers Owns Its Catalog Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Move the capability catalog into the Superpowers integration with tiers named for Superpowers' model levels, and make the harness workers launch a caller-supplied model and effort.

**Architecture:** The catalog moves from `config/agent-types.toml` to `methodologies/superpowers/agent-types.toml` (installed at `~/.config/weforge/superpowers/agent-types.toml`) with tiers `cheap`, `standard`, `most_capable`. A new integration check owns catalog validation and ties the tiers to the standing answers. Worker skills stop reading any catalog. ADR 0010 records the decision.

**Tech Stack:** TOML, Python 3.11+ standard library (`tomllib`), Markdown.

**Spec:** `docs/superpowers/specs/2026-09-26-superpowers-owns-its-catalog-design.md`

## Global Constraints

- Source path: `methodologies/superpowers/agent-types.toml`; `config/` is removed.
- Installed path: `~/.config/weforge/superpowers/agent-types.toml`.
- Tiers, exactly: `cheap` (codex, `gpt-5.6-luna`), `standard` (codex, `gpt-6-sol`), `most_capable` (claude, `claude-opus-5-5`). No fixed effort.
- Catalog format unchanged: `format_version = 1`, fields `description`, `harness`, `model`, optional `effort`.
- Accepted ADRs are not edited except their status lines.
- Maintained text states current behavior; it does not narrate what changed.
- Checks: `python3 checks/check.py` from the worktree root.

## Review Focus

- A catalog with an extra tier (such as a leftover `long_running`) must fail the integration check.
- A catalog missing one of the three tiers must fail the integration check.
- Standing answers naming the old installed path `~/.config/weforge/agent-types.toml` must fail the integration check.
- The root check must still run the catalog validation (through the package check), so `python3 checks/check.py` alone covers it.
- Worker skills must not name any catalog path, so a second methodology's catalog works with them unchanged.

---

### Task 1: The integration's catalog, check and standing answers

**Files:**
- Create: `methodologies/superpowers/checks/check.py`
- Create: `methodologies/superpowers/agent-types.toml` (by `git mv config/agent-types.toml`)
- Modify: `checks/check.py`
- Modify: `methodologies/superpowers/README.md` (Install list, standing-answers block, Delegation section)
- Modify: `AGENTS.md` (Delegation and Authoring answers)

**Interfaces:**
- Produces: `methodologies/superpowers/checks/check.py`, runnable standalone and listed in the root `PACKAGE_CHECKS`.

- [ ] **Step 1: Write the integration check**

Create `methodologies/superpowers/checks/check.py`:

```python
#!/usr/bin/env python3
"""Check the Superpowers integration's capability catalog and standing answers."""
from copy import deepcopy
from pathlib import Path
import re
import tomllib
import unicodedata

ROOT = Path(__file__).resolve().parents[1]
INSTALLED = "~/.config/weforge/superpowers/agent-types.toml"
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
    readme = (ROOT / "README.md").read_text()
    blocks = re.findall(r"^```text\n(.*?)^```", readme, re.S | re.M)
    assert len(blocks) == 1, "README needs exactly one standing-answers block"
    answer = re.search(r"^- Delegation:(.*?)(?=^- |\Z)", blocks[0], re.S | re.M)
    assert answer, "standing answers need a Delegation answer"
    words = " ".join(answer.group(1).split())
    assert f"({INSTALLED})" in words, "Delegation answer must name the installed catalog"
    for tier in sorted(TIERS):
        assert re.search(rf"\b{tier}\b", words), f"Delegation answer must name {tier}"
    print("Validated the Delegation answer against the catalog")


if __name__ == "__main__":
    check_catalog()
    check_answers()
```

- [ ] **Step 2: Run it to verify it fails**

Run: `python3 methodologies/superpowers/checks/check.py`
Expected: FAIL with `FileNotFoundError` for `methodologies/superpowers/agent-types.toml`.

- [ ] **Step 3: Move and rewrite the catalog**

Run `git mv config/agent-types.toml methodologies/superpowers/agent-types.toml`, then replace its content with:

```toml
# The Superpowers integration's model levels, bound to harnesses and models.
format_version = 1

[tiers.cheap]
description = "Superpowers' fast, cheap model."
harness = "codex"
model = "gpt-5.6-luna"

[tiers.standard]
description = "Superpowers' standard model."
harness = "codex"
model = "gpt-6-sol"

[tiers.most_capable]
description = "Superpowers' most capable available model."
harness = "claude"
model = "claude-opus-5-5"
```

- [ ] **Step 4: Run it to verify the catalog passes and the answers fail**

Run: `python3 methodologies/superpowers/checks/check.py`
Expected: `Validated catalog with 3 tiers and 18 negative fixtures`, then FAIL with `Delegation answer must name the installed catalog`.

- [ ] **Step 5: Rewrite the standing answers in the README and AGENTS.md**

In both `methodologies/superpowers/README.md` (inside the ```` ```text ```` block) and `AGENTS.md`, replace the whole Delegation answer and the whole Authoring answer (from `- Delegation:` up to, not including, `- Worktrees:`) with:

```text
- Delegation: where Superpowers asks for a cheap, standard or most capable
  model, use the tier of that name in the capability catalog
  (~/.config/weforge/superpowers/agent-types.toml): cheap, standard or
  most_capable. Launch it with the session's own subagent tool when that
  honors the tier's harness, model and effort; otherwise pass its model and
  effort to the worker skill for its harness, claude-worker or codex-worker.
  Use a tier's fixed effort, and otherwise choose effort for the work. Report
  an unavailable tier, model or effort; never substitute another.
```

In `methodologies/superpowers/README.md`, replace the last Install bullet:

```markdown
- The harness worker skills, [claude-worker](../../harnesses/claude/skills/claude-worker/SKILL.md)
  and [codex-worker](../../harnesses/codex/skills/codex-worker/SKILL.md), in both
  harnesses, and the catalog at `~/.config/weforge/agent-types.toml`.
```

with:

```markdown
- The harness worker skills, [claude-worker](../../harnesses/claude/skills/claude-worker/SKILL.md)
  and [codex-worker](../../harnesses/codex/skills/codex-worker/SKILL.md), in both
  harnesses, and this integration's [capability catalog](agent-types.toml) at
  `~/.config/weforge/superpowers/agent-types.toml`.
```

Replace the body of the `## Delegation` section (both paragraphs, up to `## Qualification scenarios`) with:

```markdown
The standing answers bind Superpowers' cheap, standard and most capable models
to the tiers of those names in the integration's
[capability catalog](agent-types.toml), installed at
`~/.config/weforge/superpowers/agent-types.toml`. Each tier supplies a harness,
a model and optionally a fixed effort. Which work gets which level is upstream's
Model Selection in subagent-driven-development.

Use the session's own subagent tool when it honors the tier's harness, model and
effort. Otherwise pass the model and effort to `claude-worker` or `codex-worker`,
including when the tier belongs to the other harness. Use fixed effort when
configured and otherwise choose it for the work. Report unavailable settings
without substitution. A model change edits the catalog and reinstalls it.
```

- [ ] **Step 6: Move catalog validation out of the root check**

In `checks/check.py`: delete `validate_catalog`, `check_catalog`, the `HARNESSES` and `EFFORTS` constants, the `check_catalog()` call in `main`, and the now-unused imports `deepcopy`, `tomllib` and `unicodedata`. Change the docstring to `"""Check the repository: documentation links and each package."""`. Add the integration check to `PACKAGE_CHECKS`:

```python
PACKAGE_CHECKS = (
    "methodologies/superpowers/checks/check.py",
    "weforge/checks/check.py",
    "harnesses/codex/checks/check.py",
    "harnesses/claude/checks/check.py",
)
```

- [ ] **Step 7: Run all checks**

Run: `python3 checks/check.py`
Expected: all pass, including `Validated catalog with 3 tiers and 18 negative fixtures` and `Validated the Delegation answer against the catalog`. Confirm `config/` no longer exists: `test ! -e config && echo gone`.

- [ ] **Step 8: Commit**

```bash
git add -A methodologies/superpowers checks/check.py AGENTS.md config
git commit -m "Give the Superpowers integration its own catalog of model levels"
```

### Task 2: Workers launch the model and effort they are given

**Files:**
- Modify: `harnesses/claude/skills/claude-worker/SKILL.md:8-13`
- Modify: `harnesses/codex/skills/codex-worker/SKILL.md:8-12`
- Modify: `harnesses/claude/README.md:3-7`
- Modify: `harnesses/codex/README.md:3-8`

**Interfaces:**
- Consumes: the Delegation answer from Task 1, which passes a model and effort to the worker skill for the tier's harness.

- [ ] **Step 1: Rewrite claude-worker's opening**

Replace:

```markdown
Launch and observe a delegated assignment in a fresh Claude print-mode session.
Read the selected tier from `~/.config/weforge/agent-types.toml` and use its
harness and model exactly. Use its fixed effort when present; otherwise choose
`low`, `medium`, `high` or `xhigh` for the work. Report an unavailable tier,
model or effort; never substitute another. A Codex tier uses `codex-worker`.
A Claude worker invokes installed plugin skills normally.
```

with:

```markdown
Launch and observe a delegated assignment in a fresh Claude print-mode session.
The caller supplies the model and an effort of `low`, `medium`, `high` or
`xhigh`. Use both exactly; report a model or effort the harness refuses and
never substitute another. A model served by Codex uses `codex-worker`.
A Claude worker invokes installed plugin skills normally.
```

- [ ] **Step 2: Rewrite codex-worker's opening**

Replace:

```markdown
Launch and observe a delegated assignment in a fresh `codex exec` session.
Read the selected tier from `~/.config/weforge/agent-types.toml` and use its
harness and model exactly. Use its fixed effort when present; otherwise choose
`low`, `medium`, `high` or `xhigh` for the work. Report an unavailable tier,
model or effort; never substitute another. A Claude tier uses `claude-worker`.
```

with:

```markdown
Launch and observe a delegated assignment in a fresh `codex exec` session.
The caller supplies the model and an effort of `low`, `medium`, `high` or
`xhigh`. Use both exactly; report a model or effort the harness refuses and
never substitute another. A model served by Claude uses `claude-worker`.
```

- [ ] **Step 3: Rewrite the harness READMEs' opening paragraphs**

In `harnesses/claude/README.md`, replace:

```markdown
This package supplies `claude-worker` for launching and observing delegated
Claude Code sessions. The Superpowers standing answers and consumers such as
weforge-gazette use this launch path. Capability descriptions, models and fixed
effort live in the shared [agent catalog](../../config/agent-types.toml),
installed at `~/.config/weforge/agent-types.toml` for both harness profiles.
```

with:

```markdown
This package supplies `claude-worker` for launching and observing delegated
Claude Code sessions with the model and effort its caller selects. The
Superpowers standing answers select them from the integration's
[capability catalog](../../methodologies/superpowers/agent-types.toml); other
consumers, such as weforge-gazette, bring their own selection.
```

In `harnesses/codex/README.md`, replace:

```markdown
This package supplies `codex-worker` for launching and observing delegated Codex
sessions and resolving installed plugin skills. The Superpowers standing answers
and consumers such as weforge-gazette use this launch path. Capability
descriptions, models and fixed effort live in the shared
[agent catalog](../../config/agent-types.toml), installed at
`~/.config/weforge/agent-types.toml` for both harness profiles.
```

with:

```markdown
This package supplies `codex-worker` for launching and observing delegated Codex
sessions with the model and effort its caller selects, and for resolving
installed plugin skills. The Superpowers standing answers select the model and
effort from the integration's
[capability catalog](../../methodologies/superpowers/agent-types.toml); other
consumers, such as weforge-gazette, bring their own selection.
```

- [ ] **Step 4: Verify**

Run: `python3 checks/check.py && ! grep -rn "agent-types\|tier" harnesses/*/skills`
Expected: checks pass; grep prints nothing (worker skills name no catalog or tier).

- [ ] **Step 5: Commit**

```bash
git add harnesses
git commit -m "Launch workers with the model and effort their caller selects"
```

### Task 3: ADR 0010 and the repository's maintained documents

**Files:**
- Create: `docs/adr/0010-each-methodology-owns-its-capability-catalog.md`
- Modify status lines: `docs/adr/0005-*.md`, `docs/adr/0006-*.md`, `docs/adr/0007-*.md`, `docs/adr/0009-*.md`
- Modify: `README.md:39-43`, `docs/delivery.md`, `docs/roadmap.md:30-32`

**Interfaces:**
- Consumes: paths and tier names from Task 1; worker interface from Task 2.

- [ ] **Step 1: Write ADR 0010**

Create `docs/adr/0010-each-methodology-owns-its-capability-catalog.md`:

```markdown
# 10. Each methodology owns its capability catalog

Date: 2026-09-26

## Status

Accepted

## Context

[ADR 0007](0007-capability-tiers-separate-work-from-models.md) placed one catalog
at `config/agent-types.toml` for every methodology and consumer, with tiers
described by the work they suit. Each consumer translated its own vocabulary into
those descriptions. Superpowers' delegation points ask for a cheap, standard or
most capable model; translating them took a standing answer to choose the tier
whose description fits, and another sending delegated writing of skills,
documentation, specs, plans and architecture decisions to a prose-authoring
tier, which routed work upstream does in the session. Tiers that no selection
policy chose stayed in the catalog as public API. weforge-gazette selects tiers
for newsroom roles, a vocabulary unlike any methodology's.

A tier vocabulary serves a methodology best when it is that methodology's own.
Writing models into each project's standing answers was rejected: one installed
catalog lets a model change reach every project on a host with one edit. The
[design](../superpowers/specs/2026-09-26-superpowers-owns-its-catalog-design.md)
gives the reasoning in full.

## Decision

Each methodology owns its capability catalog at
`methodologies/<name>/agent-types.toml`, installed at
`~/.config/weforge/<name>/agent-types.toml`, in ADR 0007's format. Methodology
text names tiers, never models; a model change edits only the catalog.

The Superpowers integration's tiers are its model levels: `cheap`, `standard`
and `most_capable`. Its standing answers use the tier named for the level
Superpowers asks for and add no routing of their own.

Harness worker skills launch the model and effort their caller supplies. The
caller resolves its own catalog and reports an unavailable tier.

This supersedes ADR 0007. It amends the consequences of
[ADR 0005](0005-each-methodology-is-a-self-contained-integration.md), since the
catalog is each methodology's own material, and of
[ADR 0006](0006-harness-packages-are-separate-from-methodologies.md), since
worker skills read no catalog. It amends the delegation paragraph of
[ADR 0009](0009-the-superpowers-integration-answers-upstream-through-project-instructions.md).

## Consequences

A methodology's catalog changes with its vocabulary, and adding a methodology
adds its catalog. Consumers outside Method, such as weforge-gazette, keep their
own catalog and selection policy. Tier names and installed placement are public
API ([ADR 0002](0002-release-with-semantic-versioning.md)): Babbie places the
catalog at its new path and deletes `~/.config/weforge/agent-types.toml`, and
weforge-gazette needs its own catalog before its next cycle.
```

- [ ] **Step 2: Update ADR status lines**

Replace only the line under `## Status` in each:
- 0005: `Accepted; amended by [ADR 0010](0010-each-methodology-owns-its-capability-catalog.md)`
- 0006: `Accepted; amended by [ADR 0009](0009-the-superpowers-integration-answers-upstream-through-project-instructions.md) and [ADR 0010](0010-each-methodology-owns-its-capability-catalog.md)`
- 0007: `Superseded by [ADR 0010](0010-each-methodology-owns-its-capability-catalog.md)`
- 0009: `Accepted; amended by [ADR 0010](0010-each-methodology-owns-its-capability-catalog.md)`

- [ ] **Step 3: Update the root README**

In the Packages table, replace `| Standing answers to upstream's choice points |` with `| Standing answers to upstream's choice points and its capability catalog |`. Then replace:

```markdown
Agent types live in the shared [capability catalog](config/agent-types.toml),
with capability descriptions, harnesses, models and optional fixed effort.
The Superpowers standing answers bind upstream's model guidance to these tiers
across harnesses; consumers such as weforge-gazette use their own selection
policies and the harness worker skills.
```

with:

```markdown
Each methodology binds its model vocabulary to harnesses and models in its own
capability catalog; the Superpowers integration's is
[agent-types.toml](methodologies/superpowers/agent-types.toml). The harness
worker skills launch the model and effort a caller selects, for the standing
answers and for consumers such as weforge-gazette.
```

- [ ] **Step 4: Update the delivery procedure**

In `docs/delivery.md`:
- Replace ``and the shared
`config/agent-types.toml` catalog. Babbie places the catalog once in the
controller profile at `.config/weforge/agent-types.toml`, then the declared skills
in both harness profiles, and removes skills this repository no longer declares.`` with ``and the Superpowers integration's
`methodologies/superpowers/agent-types.toml` catalog. Babbie places the catalog
once in the controller profile at `.config/weforge/superpowers/agent-types.toml`
and deletes `.config/weforge/agent-types.toml`, then places the declared skills
in both harness profiles and removes skills this repository no longer declares.``
- In the host-destination paragraph, replace each `.config/weforge/agent-types.toml` with `.config/weforge/superpowers/agent-types.toml` (three occurrences: host path, Orca path, `~/` path).
- Append to the prerequisite paragraph (after `rejects a pin without it.`): `` The same Babbie revision places the catalog from
`methodologies/superpowers/agent-types.toml`.``
- In step 4, replace ``Compare exact catalog bytes and SHA-256 with the pinned
   `config/agent-types.toml`; verify catalog mode 0644 and its owned `weforge`
   directory mode 0700.`` with ``Compare exact catalog bytes and SHA-256 with the pinned
   `methodologies/superpowers/agent-types.toml`; verify catalog mode 0644, its
   owned `weforge` and `weforge/superpowers` directories mode 0700, and that
   `.config/weforge/agent-types.toml` is absent.``

- [ ] **Step 5: Update the roadmap**

In `docs/roadmap.md`, replace:

```markdown
- A shared capability catalog with tiers that separate work from models, used by
  the Superpowers standing answers and consumers with their own selection
  policies.
```

with:

```markdown
- The Superpowers integration's capability catalog, binding upstream's cheap,
  standard and most capable models to harnesses and models.
```

- [ ] **Step 6: Verify**

Run: `python3 checks/check.py && git grep -n "config/agent-types\|\.config/weforge/agent-types\|\badvanced\b\|long_running" -- . ':!docs/superpowers' ':!docs/adr'`
Expected: checks pass (links resolve); `git grep` prints only the two `docs/delivery.md` lines about deleting `.config/weforge/agent-types.toml` and confirming it absent.

- [ ] **Step 7: Commit**

```bash
git add docs README.md
git commit -m "Record that each methodology owns its capability catalog"
```

### Task 4: Tell Babbie what its adoption must place

Done by the coordinator after the Method patch merges, not by an implementer.

- [ ] **Step 1:** Comment on Babbie issue 4fb9daf (`rad issue comment 4fb9daf` from the Babbie checkout): the merged Method revision's catalog source is `methodologies/superpowers/agent-types.toml`, its destination is `.config/weforge/superpowers/agent-types.toml` in the controller profile, `.config/weforge/agent-types.toml` is deleted, and the tiers are `cheap`, `standard` and `most_capable`. Name the merged commit.
