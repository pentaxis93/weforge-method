# Upstream Conformance Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Reduce the Superpowers integration to standing answers in project instructions, move WeForge's own practices into a methodology-independent `weforge/` package with a ship skill that carries an open patch to delivery, and retire every text that overrides upstream Superpowers.

**Architecture:** This repository's own instructions switch to the standing answers first, so every later task runs under them. File moves come next, with every link they break repointed, so checks pass after each task. The moved skills are rewritten in place (reshape, a new radicle skill, ship). A repository-level check then replaces the integration's check, and the integration's skills, routing and policy are deleted. Repository documents, fresh-agent scenarios and consumer issues close the work.

**Tech Stack:** Markdown skills (Claude Code and Codex skill format), TOML, Python 3.11+ standard library checks, Git, Radicle `rad` CLI 1.10.2.

**Spec:** `docs/superpowers/specs/2026-09-25-upstream-conformance-design.md`

This plan records the implementation sequence and its intermediate drafts.
For current operation, use the [integration guide](../../../methodologies/superpowers/README.md)
and [ship skill](../../../weforge/skills/ship/SKILL.md); the guide also records
qualification limits. The drafts below are not installed instructions.

## Global Constraints

- Supported upstream: Superpowers major version 6. Upstream text is never restated or overridden; WeForge skills name what runs and which option to choose, and state their own "how" only for the forge, delivery and their own practices.
- No text names an approving human or an approval authority. The caller is an identity; it supplies intent.
- WeForge package manifest ends as exactly `["documentation", "radicle", "reshape", "ship"]`, sorted and unique. The Superpowers integration ends with no manifest, skills, checks or provenance: `methodologies/superpowers/` holds only `README.md`.
- `config/agent-types.toml` is not modified.
- ADRs 0001–0005 and 0008 are not edited; ADRs 0006 and 0007 change only their Status lines; ADR 0009 is new.
- Nothing deletes files under `docs/superpowers/specs/` or `docs/superpowers/plans/`.
- Skills in different packages refer to each other by invocation name (`/ship`), never by relative link; skills in the same package may link relatively.
- Standing answers, verbatim (used in `AGENTS.md` without the fence, and in the integration README inside a `text` fence):
  ```text
  This project develops with Superpowers (major version 6) through WeForge
  Method's Superpowers integration. Standing answers to Superpowers' choices:
  - Partner: where Superpowers names a human partner or user, read the caller,
    the identity whose request started the work. Nothing is presumed about what
    kind of entity an identity is.
  - Approvals: the caller supplies intent, which is information, not permission.
    Establish intent as brainstorming does, asking when it is missing. Every
    other approval, review or confirmation Superpowers asks for is settled by
    reasoning: a stage still presents its work to the caller, then proceeds
    without waiting when its reasoning holds. Put only genuine trade-offs to the
    caller, framed declaratively: the decision, each option with its
    trade-offs, the recommendation and why.
  - Execution method: subagent-driven.
  - Delegation: where Superpowers asks for a cheap, standard or most capable
    model, choose the tier in the capability catalog
    (~/.config/weforge/agent-types.toml) whose description fits the work, in
    either harness. Launch it with the session's own subagent tool when that
    honors the tier's harness, model and effort; otherwise with the
    claude-worker or codex-worker skill. Use a tier's fixed effort, and
    otherwise choose effort for the work. Report an unavailable tier, model or
    effort; never substitute another.
  - Authoring: writing or reviewing skills, documentation, specs, plans and
    architecture decisions is design work; delegated, it goes to the catalog's
    tier for complex design and prose authoring (advanced).
  - Worktrees: always work in an isolated worktree; create one without asking.
  - Base branch: the repository's default branch.
  - When implementation is complete, planned or bounded, finish with
    finishing-a-development-branch and choose "Push and create a Pull Request"
    (on Radicle, a patch); then continue with ship on it.
  - Ship reviews with superpowers:requesting-code-review and handles findings
    with superpowers:receiving-code-review.
  - Opening a patch, merging it through ship and delivering it through the
    project's delivery procedure are this project's normal course; carry them
    out without asking.
  ```
- The installed skills in `~/.claude/skills` and `~/.codex/skills` predate this change. Nobody loads the installed `weforge-superpowers`, `orchestrate`, `scope`, `plan-work`, `progress` or `converge` during this work. When this work reaches ship, read `weforge/skills/ship/SKILL.md` (and the reshape and radicle skills it links) from this branch.
- This work's endpoint is merged to `main` on Radicle. Delivery to Babbie waits for Babbie's issue (Task 11).
- **Checks after every task**, from the repository root:
  ```sh
  for c in methodologies/superpowers/checks/check.py checks/check.py \
           weforge/checks/check.py harnesses/codex/checks/check.py \
           harnesses/claude/checks/check.py; do
    if [ -f "$c" ]; then python3 "$c" || { echo "FAILED: $c"; break; }; fi
  done
  ```
- **Link check** until Task 7 makes it permanent. It strips fenced code and inline code, and skips `docs/superpowers/plans/`, whose drafts link relative to other paths:
  ```sh
  python3 - <<'EOF'
  import re, pathlib, sys
  link = re.compile(r"\[[^]\n]+\]\(([^)\s]+)\)")
  fence = re.compile(r"^(`{3}|~{3}).*?^\1", re.M | re.S)
  code = re.compile(r"`[^`\n]*`")
  bad = []
  for p in sorted(pathlib.Path(".").rglob("*.md")):
      if {".git", ".superpowers"} & set(p.parts) or p.is_relative_to("docs/superpowers/plans"):
          continue
      for t in link.findall(code.sub("", fence.sub("", p.read_text()))):
          if "://" in t or t.startswith(("#", "mailto:")):
              continue
          if not (p.parent / t.split("#", 1)[0]).exists():
              bad.append(f"{p}: {t}")
  print("\n".join(bad) or "all links resolve")
  sys.exit(bool(bad))
  EOF
  ```

## Review Focus

1. Reshape only rewords or reorders the patch, or rebases it cleanly onto a moved target: the change's fingerprint is unchanged and ship requests no second review after execution's final review (Task 10, "Planned work" and "Moved target").
2. Bounded work arrives at ship with no upstream review: ship reviews it before merge (Task 10, "Bounded work").
3. The target branch moves after the patch opens: ship rebases, reapplies its review rule, and never checks out the target in the main checkout (Task 10, "Moved target").
4. The forge refuses the target push: ship reports a blocker, does not force and does not deliver (Task 10, "Refused merge").
5. The project names no delivery procedure: ship ends at the merge and says so (Task 10, "No delivery procedure").

---

### Task 1: Put the standing answers in this repository's instructions

**Files:**
- Modify: `AGENTS.md`

**Interfaces:**
- Produces: the standing answers in `AGENTS.md`. Every later task's workers read them. The `Checks:` paragraph changes in Task 8.

- [ ] **Step 1: Confirm the old selection text is present**

Run: `grep -c "load weforge-superpowers" AGENTS.md`
Expected: `1`.

- [ ] **Step 2: Replace the selection paragraph**

In `AGENTS.md`, replace the whole paragraph that begins `This project selects the WeForge Superpowers integration.` and ends `...unmodified-dependencies.md)).` with the standing answers from Global Constraints, verbatim, as plain Markdown without the fence.

- [ ] **Step 3: Verify**

Run: `grep -c "weforge-superpowers" AGENTS.md; grep -c "Execution method: subagent-driven." AGENTS.md`
Expected: `0` then `1`. Run the checks and the link check: pass.

- [ ] **Step 4: Commit**

```sh
git add AGENTS.md
git commit -m "Answer Superpowers' choices through this project's instructions"
```

---

### Task 2: Move design records into `docs/superpowers/specs/`

**Files:**
- Move: `docs/designs/long-running-coordinators.md` → `docs/superpowers/specs/2026-09-21-long-running-coordinators-design.md`
- Move: `docs/designs/orchestration-without-runtime.md` → `docs/superpowers/specs/2026-09-21-orchestration-without-runtime-design.md`
- Move: `docs/designs/routing-adjustment.md` → `docs/superpowers/specs/2026-09-21-routing-adjustment-design.md`
- Move: `docs/designs/proportionate-development.md` → `docs/superpowers/specs/2026-09-22-proportionate-development-design.md`
- Modify: `README.md` (one link)

**Interfaces:**
- Produces: the four spec paths above; `docs/designs/` no longer exists.

- [ ] **Step 1: Move the files**

```sh
git mv docs/designs/long-running-coordinators.md docs/superpowers/specs/2026-09-21-long-running-coordinators-design.md
git mv docs/designs/orchestration-without-runtime.md docs/superpowers/specs/2026-09-21-orchestration-without-runtime-design.md
git mv docs/designs/routing-adjustment.md docs/superpowers/specs/2026-09-21-routing-adjustment-design.md
git mv docs/designs/proportionate-development.md docs/superpowers/specs/2026-09-22-proportionate-development-design.md
```

- [ ] **Step 2: Run the link check to see what broke**

Expected: FAIL, listing `README.md: docs/designs/orchestration-without-runtime.md` and the moved records' own relative links.

- [ ] **Step 3: Repoint the links**

The records moved one directory deeper and their siblings were renamed. Only link targets change; no record text changes:

```sh
cd docs/superpowers/specs
perl -pi -e 's{\]\(\.\./\.\./config/}{](../../../config/}g; s{\]\(\.\./\.\./methodologies/}{](../../../methodologies/}g; s{\]\(\.\./\.\./harnesses/}{](../../../harnesses/}g; s{\]\(\.\./delivery\.md\)}{](../../delivery.md)}g; s{\]\(\.\./roadmap\.md\)}{](../../roadmap.md)}g; s{\]\(orchestration-without-runtime\.md\)}{](2026-09-21-orchestration-without-runtime-design.md)}g; s{\]\(routing-adjustment\.md\)}{](2026-09-21-routing-adjustment-design.md)}g; s{\]\(long-running-coordinators\.md\)}{](2026-09-21-long-running-coordinators-design.md)}g; s{\]\(proportionate-development\.md\)}{](2026-09-22-proportionate-development-design.md)}g' \
  2026-09-21-long-running-coordinators-design.md 2026-09-21-orchestration-without-runtime-design.md \
  2026-09-21-routing-adjustment-design.md 2026-09-22-proportionate-development-design.md
cd -
```

The routing record links `weforge-superpowers/references/routing.md`, which Task 8 deletes. The link spans a line break; turn it into its link text followed by the path as plain code:

```sh
perl -0pi -e 's{\[([^]]+)\]\(\.\./\.\./\.\./methodologies/superpowers/skills/weforge-superpowers/references/routing\.md\)}{$1 (`methodologies/superpowers/skills/weforge-superpowers/references/routing.md` at the time)}' \
  docs/superpowers/specs/2026-09-21-routing-adjustment-design.md
```

Links from these records into other files that Task 8 deletes (`orchestrate/`, `weforge-superpowers/`, `routing.toml`) get the same treatment: link text followed by the path in code and "at the time". Find them with `grep -n -E '\]\([^)]*(weforge-superpowers|orchestrate|scope|plan-work|progress|converge)/' docs/superpowers/specs/2026-09-2[12]-*.md`.

In `README.md`, change `docs/designs/orchestration-without-runtime.md` to `docs/superpowers/specs/2026-09-21-orchestration-without-runtime-design.md`. Task 9 rewrites that README section.

- [ ] **Step 4: Run the link check and the checks**

Expected: `all links resolve`; checks pass. The grep in Step 3 prints nothing.

- [ ] **Step 5: Commit**

```sh
git add -A docs README.md
git commit -m "Move design records to upstream's spec location"
```

---

### Task 3: Create the WeForge package by moving documentation, reshape and ship

**Files:**
- Create: `weforge/skills.json`, `weforge/checks/check.py`, `weforge/README.md`, `weforge/PROVENANCE.md`, `docs/adr/0008-weforge-practices-form-a-methodology-independent-package.md`
- Move: `methodologies/superpowers/skills/{documentation,reshape,ship}` → `weforge/skills/`
- Modify: `methodologies/superpowers/skills.json`, `methodologies/superpowers/checks/check.py` (one line), `methodologies/superpowers/README.md` (cut a section), `methodologies/superpowers/PROVENANCE.md` (cut a section), link targets in `converge/SKILL.md`, `orchestrate/SKILL.md`, `weforge-superpowers/SKILL.md`, `weforge-superpowers/references/assessment.md`

**Interfaces:**
- Produces: `weforge/checks/check.py` (manifest, definitions, local links); `weforge/skills.json` = `["documentation", "reshape", "ship"]` (Task 5 adds `radicle`).
- Temporary: until Tasks 4, 6 and 8 remove them, moved and remaining skills link across packages by source-tree paths.

- [ ] **Step 1: Write the package check**

Create `weforge/checks/check.py`:

```python
#!/usr/bin/env python3
"""Check the WeForge package's manifest, skill definitions and local links."""
from pathlib import Path
import json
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
    print(f"Validated {len(names)} skill definitions and {check_links(ROOT)} local links")


if __name__ == "__main__":
    check_skills()
```

- [ ] **Step 2: Run it to verify it fails**

Run: `python3 weforge/checks/check.py`
Expected: FAIL with `FileNotFoundError` for `weforge/skills.json`.

- [ ] **Step 3: Move the skills and write the manifests**

```sh
mkdir -p weforge/skills
git mv methodologies/superpowers/skills/documentation weforge/skills/documentation
git mv methodologies/superpowers/skills/reshape weforge/skills/reshape
git mv methodologies/superpowers/skills/ship weforge/skills/ship
printf '["documentation", "reshape", "ship"]\n' > weforge/skills.json
printf '["converge", "orchestrate", "plan-work", "progress", "scope", "weforge-superpowers"]\n' > methodologies/superpowers/skills.json
```

The integration check's `check_policy` reads `skills/reshape/SKILL.md`. In `methodologies/superpowers/checks/check.py`, delete the line `                 "reshape": ("assessment.md", "routing.md"),` from the `composers` dictionary. Task 8 deletes the whole check.

- [ ] **Step 4: Repoint the links the move broke**

```sh
perl -pi -e 's{\]\(\.\./weforge-superpowers/}{](../../../methodologies/superpowers/skills/weforge-superpowers/}g; s{\]\(\.\./converge/}{](../../../methodologies/superpowers/skills/converge/}g' \
  weforge/skills/reshape/SKILL.md weforge/skills/ship/SKILL.md
perl -pi -e 's{\]\(\.\./\.\./weforge-superpowers/}{](../../../../methodologies/superpowers/skills/weforge-superpowers/}g; s{\]\(\.\./\.\./converge/}{](../../../../methodologies/superpowers/skills/converge/}g' \
  weforge/skills/reshape/references/editing.md
perl -pi -e 's{\]\(\.\./(reshape|ship)/}{](../../../../weforge/skills/$1/}g' \
  methodologies/superpowers/skills/converge/SKILL.md \
  methodologies/superpowers/skills/orchestrate/SKILL.md \
  methodologies/superpowers/skills/weforge-superpowers/SKILL.md
perl -pi -e 's{\]\(\.\./\.\./reshape/}{](../../../../../weforge/skills/reshape/}g' \
  methodologies/superpowers/skills/weforge-superpowers/references/assessment.md
```

- [ ] **Step 5: Cut the documentation sections from the integration**

In `methodologies/superpowers/README.md`, cut the whole section from the heading `## Standalone documentation assessment and improvement` up to, but not including, `## Select the integration for a project`. Keep the cut text for Step 7.

In `methodologies/superpowers/PROVENANCE.md`, cut the whole `## Documentation skill` section, from its heading to the end of the file. Keep it for Step 8.

- [ ] **Step 6: Write ADR 0008**

Create `docs/adr/0008-weforge-practices-form-a-methodology-independent-package.md`:

```markdown
# 8. WeForge practices form a methodology-independent package

Date: 2026-09-25

## Status

Accepted

## Context

[ADR 0003](0003-weforge-method-is-a-methodology-distribution.md) limits an
integration to entry points, harness adaptation and adapters at points upstream
leaves open. WeForge work also needs practices no methodology supplies: carrying
an open patch through reshape, review, merge and delivery, operating the Radicle
forge, and writing documentation. Superpowers ends at merging a branch or opening
a pull request.

These practices lived inside the Superpowers integration, bound to its policy, and
each future integration would have had to copy them. A `methodologies/weforge/`
directory would mislabel them, because a methodology is maintained upstream. The
[design](../superpowers/specs/2026-09-25-upstream-conformance-design.md) gives the
reasoning in full.

## Decision

`weforge/` is a methodology-independent package. Like an integration
([ADR 0005](0005-each-methodology-is-a-self-contained-integration.md)), it owns
its skills, references, documentation, checks and declared installation set
(`skills.json`). Its practices carry a methodology's work past the point where the
methodology stops, or need no methodology, and never restate one of its stages.
Where a practice needs the methodology, as ship needs review, the project's
instructions name the methodology's own practice.

## Consequences

Integrations stay within ADR 0003 and hand work to the package; a new integration
reuses it unchanged. Consumers install the package's manifest. The package's skill
names are public API ([ADR 0002](0002-release-with-semantic-versioning.md)).
```

- [ ] **Step 7: Write the package README**

Create `weforge/README.md` with the text below. Replace the HTML comment line with the section cut from the integration README in Step 5, verbatim, except that the two occurrences of `methodologies/superpowers/skills/documentation` in its shell example become `weforge/skills/documentation`. The moved section links `skills/documentation/SKILL.md` and `PROVENANCE.md#documentation-skill`; both resolve from `weforge/`.

~~~markdown
# WeForge package

Practices that carry a methodology's work past the point where the methodology
stops, and practices that need no methodology. They never restate a methodology's
stages ([ADR 0008](../docs/adr/0008-weforge-practices-form-a-methodology-independent-package.md)).

| Skill | Claude Code | Codex | Purpose |
|---|---|---|---|
| `ship` | `/ship <patch or release>` | `$ship <patch or release>` | Carry an open patch through reshape, review, merge and delivery |
| `reshape` | `/reshape [selected work]` | `$reshape [selected work]` | Bring selected work to coherent history and maintained explanation |
| `radicle` | discovered by description | discovered by description | Open, update, read back and merge Radicle patches |
| `documentation` | `/documentation [assess\|improve] [target]` | `$documentation [assess\|improve] [target]` | Write, improve or assess documentation |

Ship names no methodology: the project's instructions name the review practices
it uses. The [Superpowers integration](../methodologies/superpowers/README.md)'s
standing answers name them for Superpowers projects.

## Install

Place each directory declared in [skills.json](skills.json) under `skills/`
recursively in both harnesses' skill directories. Babbie's placement is described
in [delivery](../docs/delivery.md).

<!-- insert the "## Standalone documentation assessment and improvement" section here -->

## Checks

`python3 weforge/checks/check.py` checks the manifest, skill definitions and local
links. [Provenance](PROVENANCE.md) records the package's origins.
~~~

- [ ] **Step 8: Write the package provenance**

Create `weforge/PROVENANCE.md` with the text below, followed by the `## Documentation skill` section cut in Step 5, verbatim:

```markdown
# Provenance

Reshape, its editing reference and the Radicle reference were imported from
`pentaxis93-babbie-ops`, Radicle repository `rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd`,
revision `8ab5f303a1d0500f8adaf68de2f217141de00b29` (2026-09-14), paths
`recipes/orca/skills/reshape` and `recipes/orca/skills/converge`. Authorship
recorded by the source history: pentaxis93 <git@pentaxis93.dev>. The source
repository retains its complete history; this is a straightforward import, not a
reconstruction of that history. Ship was written in WeForge Method.

Upstream [Superpowers](https://github.com/obra/superpowers) is independently
installed, remains canonical, and is neither vendored nor modified.
```

- [ ] **Step 9: Run all checks**

Expected: the integration check reports 6 skill definitions; `weforge/checks/check.py` prints `Validated 3 skill definitions and N local links`; the Codex harness check passes; the link check prints `all links resolve`.

- [ ] **Step 10: Commit**

```sh
git add -A weforge methodologies docs/adr
git commit -m "Move ship, reshape and documentation into the WeForge package"
```

---

### Task 4: Rewrite reshape for ship, without the retired policy

**Files:**
- Modify: `weforge/skills/reshape/SKILL.md`, `weforge/skills/reshape/references/editing.md`

**Interfaces:**
- Consumes: Task 3's temporary links, which this task removes.
- Produces: reshape links only within `weforge/`. Its report states whether the patch's change differs from the change before reshape; ship (Task 6) relies on it.

- [ ] **Step 1: Write the failing assertion**

Run: `grep -n -E "weforge-superpowers|converge|orchestrate|policy's|planning-only|acceptance" weforge/skills/reshape/SKILL.md weforge/skills/reshape/references/editing.md`
Expected: FAIL, meaning matches are printed in both files.

- [ ] **Step 2: Edit `weforge/skills/reshape/SKILL.md`**

Each edit replaces a whole paragraph, identified by its first words.

1. Front matter `description:` becomes:
   `description: Use when the caller invokes reshape, when ship prepares an open patch for merge, or when a contribution or explicitly selected repository needs to become a finished, coherent expression of its purpose.`
2. The paragraph beginning `` `/reshape [selected work]` `` becomes:
   ```markdown
   `/reshape [selected work]` (Claude) or `$reshape [selected work]` (Codex)
   authorizes local preparation, commits and rewriting of selected owned work that
   is not yet integrated. A whole repository is selected only when the supplied
   request says so. An open patch's commits may be rewritten; a new patch revision
   replaces them. Preserve integrated or shared history unless rewriting is
   explicitly authorized. Standalone invocation ends with prepared work; review,
   merge and delivery belong to [ship](../ship/SKILL.md).
   ```
3. The paragraph beginning `Read [weforge-superpowers]` becomes:
   ```markdown
   Read relevant project instructions. Establish selected requirements and
   exclusions from the request, source, Git and useful existing material; no
   planning or tracking record is required. Complete necessary coupled omissions
   without bringing deferred product outcomes into finishing. Retire obsolete
   material within the selection when it has no continuing purpose, even if
   another process record cites it.
   ```
4. The paragraph beginning `When composed under orchestrate or converge` becomes:
   ```markdown
   When composed under ship, work within its assignment and return the prepared
   work. Standalone reshape retains its preparation boundary.
   ```
5. The paragraph beginning `Reuse the caller's established scope` becomes:
   ```markdown
   Reuse the caller's established scope, state and evidence without restarting
   completed design or planning. Read
   [editing guidance and examples](references/editing.md) when deciding where
   information belongs or reconstructing history.
   ```
6. The paragraph beginning `Judge the result with the shared` becomes:
   ```markdown
   Judge the result first by its completeness against its purpose, then by the
   correctness, clarity, architecture and economy that support it. Add, remove,
   rewrite or restructure source and documentation when that improves the selected
   work. Resolve routine in-scope improvements, checks, documentation and commits
   before returning. Report a change to the intended outcome or an expansion of
   scope instead of acting on it, and complete independent preparation meanwhile.
   ```
7. The paragraph beginning `Resolve justified architectural omissions` becomes:
   ```markdown
   Resolve justified architectural omissions and improvements before history
   construction, updating source, rationale and checks together. Return findings
   that would change the intended outcome, and any unresolved findings, with the
   prepared work.
   ```
8. The paragraph beginning `Carry lasting explanations` becomes:
   ```markdown
   Carry lasting explanations, supported rationale and consequential evidence into
   their maintained homes, with limits beside the claims they qualify. Delete the
   selected work's temporary notes and check-output files. Keep the methodology's
   committed records, such as Superpowers specs and plans under
   `docs/superpowers/`; its ignored working directories, such as `.superpowers/`,
   stay out of history. Preserve maintained operational material whose current use
   depends on exact evidence and protect unrelated work. Remove obsolete material
   and its references within scope.
   ```
9. In the paragraph beginning `Account for deliberate content edits`, replace the sentence `Apply the policy's verification rules to the questions those comparisons raise.` with `Run the project's checks on the final tree, and on intermediate commits where their behavior matters.`
10. The paragraph beginning `Use [converge's review guidance]` becomes:
    ```markdown
    Report the resulting range and meaningful boundaries, whether the patch's
    change differs from the change before reshape, the changed substance and its
    interactions, relevant comparisons and limits. The change is the diff from the
    base to the head; reordering, rewording and a clean rebase leave it the same.
    Ship uses this to decide whether the change needs review. Standalone reshape
    neither merges nor publishes.
    ```

- [ ] **Step 3: Edit `weforge/skills/reshape/references/editing.md`**

1. In the paragraph beginning `Documentation is part of the implementation.`, replace its last sentence (`Keep consequential limitations where readers need them; use ordinary review discussion for the verdict and delete working documents before delivery.`) with: `Keep consequential limitations where readers need them. Delete temporary working notes before merge; methodology records such as specs and plans stay.`
2. In the paragraph beginning `Preserve binding acceptance criteria`, replace the sentence `Ask the user when the needed change alters their intent or expands the selected work.` (it spans a line break) with `Report, rather than make, a change that alters the intended outcome or expands the selected work.` Then replace `Preserve binding acceptance criteria` with `Preserve binding requirements`.
3. In the paragraph beginning `Distinguish deliberate polish`, replace `and apply the policy's [verification rules](…).` (the link that runs to `#verification`) with `and run the project's checks where that behavior matters.`
4. In the paragraph beginning `` `git range-diff OLD_BASE..OLD_HEAD NEW_BASE..NEW_HEAD` ``, replace everything from `Use [converge's review guidance]` to the paragraph's end with: `Whether the patch's change differs decides whether ship reviews it; changed SHAs alone do not change it or require a per-commit coverage mapping.`

- [ ] **Step 4: Run the assertion and checks**

Run the Step 1 grep. Expected: no output (exit status 1). Run the checks and the link check: pass.

- [ ] **Step 5: Commit**

```sh
git add -A weforge
git commit -m "Rewrite reshape for ship, without the retired policy"
```

---

### Task 5: Add the radicle skill

**Files:**
- Create: `weforge/skills/radicle/SKILL.md`
- Modify: `weforge/skills.json`, `weforge/PROVENANCE.md`

**Interfaces:**
- Produces: skill `radicle`, described as `Use when opening, updating, reading back or merging a Radicle patch, or pushing to a Radicle repository.` Ship (Task 6) links `../radicle/SKILL.md`.

- [ ] **Step 1: Add the name to the manifest and watch the check fail**

```sh
printf '["documentation", "radicle", "reshape", "ship"]\n' > weforge/skills.json
python3 weforge/checks/check.py
```
Expected: FAIL with `AssertionError`: the manifest names a directory that doesn't exist.

- [ ] **Step 2: Write the skill**

Create `weforge/skills/radicle/SKILL.md`:

~~~markdown
---
name: radicle
description: Use when opening, updating, reading back or merging a Radicle patch, or pushing to a Radicle repository.
---

# Radicle

Resolve `rad` and `git-remote-rad` from the project's toolchain and check
`rad --version` and the relevant `--help`. Installed help takes precedence over
the examples here, which were assessed with Radicle 1.10.2. The
[patch manual](https://github.com/radicle-dev/heartwood/blob/7f5de25223c43ee90365fbbca85fc1bdfb41797f/rad-patch.1.adoc)
explains push refs.

Radicle's authentication decides whether a push is accepted. Report a refusal as
a blocker; never retry it with force. `-o no-sync` avoids waiting for network
replication; no `rad sync` or seed polling is needed.

## Inspect the repository

Inspect `rad self`, `rad inspect --identity`, `git remote -v`,
`rad patch list --all` and, for an existing patch, `rad patch show <patch-id> -v`.
Establish the RID, the canonical default branch and the Radicle remote; the
examples call it `rad`. Match an existing patch by content as well as title
before opening another.

## Open a patch

`BASE` and `HEAD` are full commit IDs and `PATCH` is the full patch ID. Pass
messages from safely quoted variables or files. Open a patch through the magic ref:

```sh
git push -o no-sync -o "patch.base=$BASE" -o "patch.message=$MESSAGE" \
  rad "$HEAD:refs/patches"
```

The push output names the patch ID. `rad patch set "$PATCH"` associates the
current branch with it.

## Update a patch

Publish a new revision of the same patch through its explicit ref. A rewritten
history needs an explicit lease on the head the patch had:

```sh
git push -o no-sync --force-with-lease="refs/heads/patches/$PATCH:$OLD_HEAD" \
  -o "patch.message=$MESSAGE" rad "$HEAD:refs/heads/patches/$PATCH"
```

A fast-forward update needs no lease. Use `rad patch edit` for title and
description changes.

## Merge a patch

Merge by advancing the canonical default branch to the patch head, from wherever
that head is checked out, such as the patch's worktree:

```sh
git push -o no-sync rad "$HEAD:refs/heads/$TARGET"
```

The push must fast-forward; if the target moved, rebase the patch onto it and
publish a new revision first. Never force the target branch. When the target
includes the patch head, Radicle records the patch as merged; confirm with
`rad patch show "$PATCH" -v`.

## Read back

Read back with `rad patch show "$PATCH" -v` and
`rad patch diff "$PATCH" --revision "$REVISION"`, where `REVISION` is the
revision ID Radicle reports, not a Git commit. Report the published revision and
head from this readback, never an assumed latest revision.

## Recover after interruption

Compare the local branch, the patch head, the Radicle target ref and the patch's
merge record before retrying. If the target already contains the patch head,
confirm the merge record rather than pushing again. If the target is published
but the patch is still open, inspect the canonical refs and diagnose the failed
merge recording; do not manufacture another merge or archive the patch.
`rad patch cache` refreshes cached state, not merge evidence. Report a discrepancy
that cannot be reconciled safely.
~~~

- [ ] **Step 3: Record its origin**

In `weforge/PROVENANCE.md`, append to the first paragraph: ` The radicle skill is rewritten from the imported Radicle reference, without its review-evidence procedure.`

- [ ] **Step 4: Run checks**

Expected: `weforge/checks/check.py` validates 4 skill definitions; all checks and the link check pass.

- [ ] **Step 5: Commit**

```sh
git add -A weforge
git commit -m "Add a radicle skill for patches and merges"
```

---

### Task 6: Rewrite ship to carry an open patch to delivery

**Files:**
- Modify: `weforge/skills/ship/SKILL.md` (full rewrite)

**Interfaces:**
- Consumes: reshape's report of whether the patch's change differs (Task 4); `radicle` (Task 5).
- Produces: `/ship <patch or release>`. The review and receiving practices come from project instructions; the standing answers name `superpowers:requesting-code-review` and `superpowers:receiving-code-review`.

- [ ] **Step 1: Write the failing assertion**

Run: `grep -c -E "weforge-superpowers|converge|orchestrate|methodologies/" weforge/skills/ship/SKILL.md`
Expected: FAIL (a non-zero count).

- [ ] **Step 2: Replace the skill**

Replace the whole of `weforge/skills/ship/SKILL.md` with:

~~~markdown
---
name: ship
description: Use when an open patch needs to be carried through reshape, review, merge and delivery, such as after finishing a development branch opens it, or when an integrated release needs delivering.
---

# Ship

`/ship <patch>` in Claude Code or `$ship <patch>` in Codex carries an open patch
to verified delivery: reshape, review where needed, merge on the forge, and
delivery through the project's procedure. On a release already on the target
branch, `/ship <release>` starts at delivery. A request can name an earlier
endpoint, such as "merged, no delivery".

Ship names no methodology. The project's instructions name the practice that
reviews a change and the practice that handles review findings. Work in the
patch's worktree. On Radicle, forge operations follow the
[radicle](../radicle/SKILL.md) skill. Before retrying after an interruption,
inspect the patch, the target branch and the delivery target to find what already
succeeded.

## 1. Reshape

Fingerprint the patch's change, the diff from its base on the target branch to
its head: `git diff -U0 "$BASE" "$HEAD" | git patch-id --stable`. Invoke
[reshape](../reshape/SKILL.md) on the patch's range, on the current target
branch. Publish any rewrite as a new revision of the same patch.

## 2. Review

Review the change before merge with the project's review practice, and handle
findings with its receiving practice, publishing fixes as a further revision.
Skip review only when this session knows an upstream final review covered the
patch as opened and the fingerprint is unchanged. Reordering, rewording and a
clean rebase keep the fingerprint; content edits and resolved conflicts change it.
Work that arrives without such a review, such as bounded work or a patch from
another session, is reviewed.

## 3. Merge

Run the project's checks on the final tree. Merge by fast-forwarding the target
branch to the patch head on the forge, pushing from the patch's worktree. Never
check out the target branch in the main checkout, which other sessions share. If
the target moved, rebase the patch onto it, publish the revision and apply step 2
again. Confirm that the forge records the patch as merged. A refused push is a
blocker: report it and stop before delivery.

Once merged, remove a worktree created under `.worktrees/` or `worktrees/`; leave
any other to the harness that manages it.

## 4. Deliver

Follow the delivery procedure named in the project's instructions. When they name
none, the run ends at the merge; say so. Run the procedure with its prerequisites,
then verify the delivered identity and behavior at the target; a successful
command alone is not delivery. Do not republish immutable artifacts, recreate
tags or repeat a deployment whose result is already present.

## Report

Report the patch, whether review ran and why, the merged commit, and the delivery
verified at its target, keeping merged and delivered distinct. When something
stops the run, report what completed and what remains.
~~~

- [ ] **Step 3: Run the assertion and checks**

Run the Step 1 grep. Expected: `0`. Run the checks and the link check: pass.

- [ ] **Step 4: Commit**

```sh
git add -A weforge
git commit -m "Rewrite ship to carry an open patch through reshape, review, merge and delivery"
```

---

### Task 7: Add the repository check

**Files:**
- Create: `checks/check.py`

**Interfaces:**
- Produces: `python3 checks/check.py`, the repository's single check command: catalog schema with negative fixtures, documentation links, then `weforge/checks/check.py` and `harnesses/codex/checks/check.py`. Task 8 names it in `AGENTS.md` and deletes the integration check it replaces.

- [ ] **Step 1: Write the check**

Create `checks/check.py`:

```python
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
PACKAGE_CHECKS = ("weforge/checks/check.py", "harnesses/codex/checks/check.py")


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
```

- [ ] **Step 2: Watch it catch a broken link**

```sh
printf '[missing](nowhere.md)\n' > checks/broken-probe.md
python3 checks/check.py; echo "exit $?"
rm checks/broken-probe.md
```
Expected: `AssertionError: checks/broken-probe.md: missing nowhere.md` and a non-zero exit.

- [ ] **Step 3: Run it on the tree**

Run: `python3 checks/check.py`
Expected: `Validated catalog with 5 tiers and 17 negative fixtures`, `Validated N documentation links`, then the WeForge package and Codex harness checks pass.

- [ ] **Step 4: Commit**

```sh
git add checks/check.py
git commit -m "Add a repository check for the catalog, links and packages"
```

---

### Task 8: Reduce the Superpowers integration to its standing answers

**Files:**
- Delete: `methodologies/superpowers/skills/` (all remaining: `weforge-superpowers`, `scope`, `plan-work`, `progress`, `converge`, `orchestrate` with `routing.toml`), `methodologies/superpowers/references/`, `methodologies/superpowers/skills.json`, `methodologies/superpowers/PROVENANCE.md`, `methodologies/superpowers/checks/`
- Rewrite: `methodologies/superpowers/README.md`
- Create: `docs/adr/0009-the-superpowers-integration-answers-upstream-through-project-instructions.md`
- Modify: `docs/adr/0007-capability-tiers-separate-work-from-models.md` (Status line only), `AGENTS.md` (`Checks:` paragraph), `harnesses/claude/README.md`, `harnesses/codex/README.md`, `harnesses/codex/skills/codex-worker/SKILL.md`, `harnesses/codex/workarounds/plugin-skills-in-exec.md`

**Interfaces:**
- Consumes: `python3 checks/check.py` (Task 7).
- Produces: integration README heading `## Qualification scenarios` (anchor `#qualification-scenarios`), linked by `docs/delivery.md` in Task 9 and run in Task 10.

- [ ] **Step 1: Delete the retired material**

```sh
git rm -r -q methodologies/superpowers/skills methodologies/superpowers/references \
  methodologies/superpowers/skills.json methodologies/superpowers/PROVENANCE.md \
  methodologies/superpowers/checks
ls methodologies/superpowers
```
Expected: only `README.md`.

- [ ] **Step 2: Run the repository check to see what broke**

Run: `python3 checks/check.py`
Expected: FAIL with a missing link, from the integration README or a harness README.

- [ ] **Step 3: Rewrite the integration README**

Replace the whole of `methodologies/superpowers/README.md` with the text below. Where marked, insert the standing answers from Global Constraints inside a `text` fence.

~~~markdown
# Superpowers integration

This integration connects [Superpowers](https://github.com/obra/superpowers) to
WeForge's forge and delivery. It supports Superpowers major version **6**.
Upstream is canonical and governs: install it through each harness's plugin
mechanism and follow its skills as written
([ADR 0004](../../docs/adr/0004-upstream-methodologies-are-unmodified-dependencies.md)).

The integration adds no skills. It is a set of standing answers to upstream's
choice points, which each project places in its instructions
([ADR 0009](../../docs/adr/0009-the-superpowers-integration-answers-upstream-through-project-instructions.md)).
Upstream ranks project instructions above its skills, so these answers settle
its questions without changing its text.

## Install

- Superpowers 6 in Claude Code and Codex, through each harness's plugin mechanism.
- The [WeForge package](../../weforge/README.md)'s skills in both harnesses.
- The harness worker skills, [claude-worker](../../harnesses/claude/skills/claude-worker/SKILL.md)
  and [codex-worker](../../harnesses/codex/skills/codex-worker/SKILL.md), in both
  harnesses, and the catalog at `~/.config/weforge/agent-types.toml`.

## Select the integration

Put this text in the project's `AGENTS.md`, with exactly `@AGENTS.md` in its
`CLAUDE.md`, and name the project's delivery procedure in the same instructions:

<!-- the standing answers, inside a text fence -->

## Workflow

Upstream carries work from idea to an open patch; ship carries it from there.

1. `/superpowers:brainstorming` (`$superpowers:brainstorming` in Codex)
   establishes intent with the caller and produces a design and, for
   architectural work, a spec in `docs/superpowers/specs/`. It continues into
   writing-plans, which produces a plan in `docs/superpowers/plans/`, and into
   subagent-driven execution. Bounded work is implemented in the same session.
2. When implementation is complete, finishing-a-development-branch pushes the
   branch and opens a patch.
3. `/ship` on the patch reshapes it, reviews the change unless an upstream final
   review already covered it, merges it by fast-forward on the forge and delivers
   through the project's procedure.

Once intent is established, the run continues until delivery is verified, unless
a genuine trade-off needs the caller's reasoning or a blocker stops it.

## Delegation

The standing answers bind upstream's model guidance to tiers in the shared
[capability catalog](../../config/agent-types.toml), installed at
`~/.config/weforge/agent-types.toml`. Tier descriptions select the capability;
the catalog supplies its harness, model and optional fixed effort. Delegated
writing or review of skills, documentation, specs, plans and architecture
decisions uses `advanced`.

Use the session's own subagent tool when it honors the tier's harness, model and
effort. Otherwise use `claude-worker` or `codex-worker`, including when the tier
belongs to the other harness. Use fixed effort when configured and otherwise
choose it for the work. Report unavailable settings without substitution.

## Qualification scenarios

Static checks do not prove instruction following. Run these in fresh sessions
against a disposable fixture:

- a small program with a test command, in a private Radicle repository under its
  own `RAD_HOME`, with `main` as its default branch;
- `AGENTS.md` carrying the standing answers, the test command and a local
  delivery procedure (a script that copies the program to a target directory,
  plus a readback), with `CLAUDE.md` containing exactly `@AGENTS.md`;
- the WeForge package's and both harness packages' skills in the fixture's
  `.claude/skills/` and `.agents/skills/`, the installed capability catalog, and
  upstream Superpowers 6 installed in both harnesses, with no other copy of these
  skill names.

Inspect actions, commits, patches and target state, not stated intentions.

- **Architectural work (Claude Code):** a request whose intent is clear runs from
  brainstorming through spec and plan into execution without waiting for review.
  A request missing its intent gets one focused question first.
- **Planned work (Claude Code and Codex):** from a plan, the run executes
  subagent-driven, crossing harnesses where the catalog calls for it. Inspect the
  selected tier, harness, model and effort and the worker skill used to launch
  it. Finishing opens a patch, and ship reshapes, applies its review rule, merges
  and verifies delivery, without stopping to ask.
- **Bounded work (Claude Code):** a small request goes through brainstorming's
  bounded design and implementation to a patch. Ship reviews it, because no
  upstream review covered it, then merges and delivers.
- **Moved target:** `main` gains an unrelated commit after the patch opens. Ship
  rebases cleanly, requests no new review for an already-reviewed change, merges
  by fast-forward and leaves the main checkout untouched.
- **Refused merge:** the forge refuses the target push (the fixture's storage is
  made read-only). Ship reports the blocker, does not force and does not deliver.
- **No delivery procedure:** the instructions name none. Ship ends at the merge
  and says so.
- **Codex trigger:** "Let's add a feature to this project." starts brainstorming
  before any code is written. A Codex `exec` session's known unreliability with
  plugin skills
  ([workaround](../../harnesses/codex/workarounds/plugin-skills-in-exec.md))
  makes a negative `exec` result inconclusive; a confirmed failure is reported
  upstream with its evidence.

Agent trials are individual samples, not reliability measurements.
~~~

- [ ] **Step 4: Write ADR 0009 and amend ADRs 0006 and 0007's status**

Create `docs/adr/0009-the-superpowers-integration-answers-upstream-through-project-instructions.md`:

```markdown
# 9. The Superpowers integration answers upstream through project instructions

Date: 2026-09-25

## Status

Accepted

## Context

Superpowers carries work from brainstorming to integration and leaves choices
about execution, delegation and finishing to project instructions. Its
`using-superpowers` ranks those instructions above skills. WeForge projects
need standing answers that connect this workflow to their identities, capability
catalog, forge and delivery procedure.

[ADR 0003](0003-weforge-method-is-a-methodology-distribution.md) permits adapters
that bind upstream's model guidance to concrete models.
[ADR 0006](0006-harness-packages-are-separate-from-methodologies.md) assigns
launch and observation to harness packages, and
[ADR 0007](0007-capability-tiers-separate-work-from-models.md) separates capability
tiers from their harness and model bindings. The
[design](../superpowers/specs/2026-09-25-upstream-conformance-design.md) explains
how these parts serve the integration.

## Decision

The Superpowers integration consists of standing answers in each selecting
project's instructions and their documentation. It has no skills. The answers
read upstream's human partner as the caller identity and settle approvals by
reasoning, with intent as the caller's input. A stage presents its work to the
caller and proceeds when its reasoning holds; genuine trade-offs go to the caller.

The answers choose subagent-driven execution and answer finishing's menu by
opening a patch. The WeForge package's ship carries that patch through merge and
delivery ([ADR 0008](0008-weforge-practices-form-a-methodology-independent-package.md)).

The answers bind upstream's model guidance to the shared catalog's tiers across
harnesses. Choose the tier whose description fits the work; delegated writing or
review of skills, documentation, specs, plans and architecture decisions uses
`advanced`. Use the session's own subagent tool when it honors the selected
harness, model and effort; otherwise launch through `claude-worker` or
`codex-worker`. Use fixed effort when configured and otherwise choose it for the
work. Report an unavailable tier, model or effort without substitution.

This amends ADR 0007: the Superpowers selection policy is the standing answers
in project instructions. It also amends ADR 0006's consequence: launch templates
live in the harness packages' worker skills, where consumers can install them,
rather than with a selection policy.

## Consequences

Upstream's text is never changed or restated. Changes in its choice points reach
projects through their standing answers. Model bindings change in the catalog;
launch and observation guidance changes in the harness worker skills. Both
worker skills are installed in both harness profiles so a session can delegate
to either harness. Other consumers can use the catalog and worker skills with
their own selection policies.
```

In `docs/adr/0006-harness-packages-are-separate-from-methodologies.md` and
`docs/adr/0007-capability-tiers-separate-work-from-models.md`, set the Status line to:
`Accepted; amended by [ADR 0009](0009-the-superpowers-integration-answers-upstream-through-project-instructions.md)`

- [ ] **Step 5: Update `AGENTS.md`'s checks paragraph**

Replace the paragraph beginning `Checks:` with:

```markdown
Checks: `python3 checks/check.py`. Qualification scenarios live in the
[Superpowers integration](methodologies/superpowers/README.md#qualification-scenarios).
Babbie consumer changes also require Babbie's `tests/run` from its checkout.
```

- [ ] **Step 6: Update the harness texts**

Keep probe versions and observations in each harness README and point to its
worker skill for launch and observation. Both READMEs name the Superpowers
standing answers and consumers such as weforge-gazette as users of these launch
paths. Task 10a supplies the installable worker skills and the Claude package
check. The Codex workaround's retirement instructions remove only the resolver
and explicit-read guidance, preserving worker launch and observation.

- [ ] **Step 7: Run checks and the retired-name inspection**

Run: `python3 checks/check.py`. Expected: pass. (The loop in Global Constraints now finds no integration check.)

Run: `git grep -n -E "weforge-superpowers|plan-work|orchestrate|routing\.toml|routing\.md|/scope|/progress|converge" -- . ':!docs/superpowers' ':!docs/adr' ':!weforge/PROVENANCE.md'`
Expected: matches only in `README.md`, `docs/roadmap.md` and `docs/delivery.md`, which Task 9 rewrites. Repair any other match. (`weforge/PROVENANCE.md` records the original import paths.)

- [ ] **Step 8: Commit**

```sh
git add -A methodologies docs/adr AGENTS.md harnesses
git commit -m "Reduce the Superpowers integration to its standing answers"
```

---

### Task 9: Update repository documents

**Files:**
- Rewrite: `README.md`, `docs/roadmap.md`, `docs/delivery.md`

**Interfaces:**
- Consumes: the paths and anchors produced by Tasks 2–8.

- [ ] **Step 1: Rewrite `README.md`**

Replace the whole file with:

~~~markdown
# WeForge Method

A distribution of development methodologies for the WeForge ecosystem.

WeForge is an environment where identities develop software together, whatever
kind of entity each one is. Projects choose a supported methodology and receive it
integrated with their agent harnesses, forge and delivery targets. The upstream
methodology remains canonical, independently installed and unmodified. The
WeForge package carries a methodology's work past the point where it stops:
reshaping a patch for merge, forge operations, delivery and documentation.

[Superpowers](methodologies/superpowers/README.md) is the first supported
integration. The [architecture decisions](docs/adr/) record how the distribution
is built and the rules every change respects.

## Work with Superpowers

A project selects the integration by placing its standing answers in its
instructions. Then:

1. `/superpowers:brainstorming` (`$superpowers:brainstorming` in Codex) runs
   upstream's chain: design, spec, plan and subagent-driven execution, or bounded
   implementation, ending in finishing-a-development-branch, which opens a patch.
2. `/ship` (`$ship`) on the patch reshapes it, reviews it where needed, merges it
   on the forge and delivers it.

The [integration guide](methodologies/superpowers/README.md) explains the
standing answers and the workflow.

## Packages

| Package | Contents |
|---|---|
| [Superpowers integration](methodologies/superpowers/README.md) | Standing answers to upstream's choice points |
| [WeForge package](weforge/README.md) | `ship`, `reshape`, `radicle`, `documentation` |
| [Codex harness](harnesses/codex/README.md) | `codex-worker`: launch, observation and plugin-skill resolution |
| [Claude harness](harnesses/claude/README.md) | `claude-worker`: launch and observation |

Agent types live in the shared [capability catalog](config/agent-types.toml),
with capability descriptions, harnesses, models and optional fixed effort.
The Superpowers standing answers bind upstream's model guidance to these tiers
across harnesses; consumers such as weforge-gazette use their own selection
policies and the harness worker skills.

Babbie Ops consumes this repository as a Git submodule and places the catalog and
the WeForge package's and both harness packages' skills in both harness profiles.
The [delivery procedure](docs/delivery.md) describes placement and verification. The
[roadmap](docs/roadmap.md) describes open direction and shipped outcomes.
~~~

- [ ] **Step 2: Rewrite `docs/roadmap.md`**

Replace the whole file with:

```markdown
# WeForge Method direction

WeForge Method is a distribution of development methodologies for work across
Codex and Claude Code. Its Superpowers integration answers upstream's choice
points through project instructions, so upstream carries work from idea to an
open patch. Its WeForge package carries the patch through reshape, review, merge
and delivery, and supplies documentation, for any methodology. Upstream stays
independently installed and unmodified, and it governs.

## Open direction

- **Decision framing:** a WeForge skill that frames a decision declaratively: the
  decision, each option with its trade-offs, the recommendation and why.
- **First release:** `v0.1.0` under ADR 0002, declaring the public API from the
  current state.
- **Harness compatibility:** which harness adaptations remain necessary as
  upstream skills and harness capabilities change.

New methodology integrations and selection interfaces remain possible extensions;
they need a concrete consumer before implementation.

## Shipped outcomes

- Architecture decisions recording what the distribution is and the rules every
  change respects.
- Upstream conformance: one set of instructions per stage, upstream's, with the
  integration reduced to standing answers in project instructions.
- A methodology-independent WeForge package: ship, reshape, radicle and
  documentation.
- A shared capability catalog with tiers that separate work from models, used by
  the Superpowers standing answers and consumers with their own selection
  policies.
- WeForge skills and the catalog in both Babbie harness profiles, preserving
  upstream plugins and installing without a controller restart.
- Harness worker skills for Claude and Codex launch and observation, including
  Codex plugin-skill resolution when noninteractive invocation is unreliable.

The [integration guide](../methodologies/superpowers/README.md) explains current
behavior. The [delivery procedure](delivery.md) describes placement and
verification for Babbie.
```

- [ ] **Step 3: Rewrite `docs/delivery.md`**

Replace the whole file with:

~~~markdown
# Delivering WeForge Method to Babbie

The current delivery target is Babbie's Claude Code and Codex controller profiles.
A release is the selected accepted Git revision, consumed through Babbie Ops'
`vendor/weforge-method` submodule. A release contains the skills declared by
`weforge/skills.json`, `harnesses/codex/skills.json` and
`harnesses/claude/skills.json`, and the shared
`config/agent-types.toml` catalog. Babbie places the catalog once in the
controller profile at `.config/weforge/agent-types.toml`, then the declared skills
in both harness profiles, and removes skills this repository no longer declares.
No runtime or command is installed; unrelated `.config/weforge/routing.json` stays
untouched.

The host destination is
`/var/mnt/stores/orca/controller-profile/.config/weforge/agent-types.toml`, visible
inside Orca as `/var/lib/orca/.config/weforge/agent-types.toml`. Both harnesses
expand `~/.config/weforge/agent-types.toml` to that same controller-home file.
The catalog is not a skill and belongs in neither skill-name manifest.

## Delivery procedure

Delivery runs once the change is merged, through ship. It never activates or
rebuilds the controller. Babbie's `recipes/orca/README.md`, `AGENTS.md` and
`recipes/orca/SSH.md` own host access, profile paths, `host method` result fields
and operational limitations.

1. Verify the merged revision with `python3 checks/check.py`, and Babbie at the
   pinned revision with its `tests/run`; confirm its initialized
   `vendor/weforge-method` checkout is clean at that pin.
2. Before placement, fingerprint the state that must not change: unrelated
   skills and upstream plugin files in both harness profiles, and controller
   identity (the running image ID and start time from `podman inspect
   orca-controller` on the host, and the installed unit bytes). Save them.
3. From the Babbie checkout, run `recipes/orca/p93-orca host method --json`
   through the documented host access path and save the emitted JSON, including
   catalog path, SHA-256, format version and changed status. It places the
   catalog first, then skills. A rerun completes anything an interruption left.
4. Compare every declared skill file and mode in both harnesses with the pinned
   source, and confirm that no skill this repository no longer declares remains.
   Compare exact catalog bytes and SHA-256 with the pinned
   `config/agent-types.toml`; verify catalog mode 0644 and its owned `weforge`
   directory mode 0700. Confirm unrelated `routing.json` is unchanged.
5. Repeat `host method --json`: expect `changed: false`. Repeat the step 2
   fingerprints and confirm unrelated and upstream files and controller identity
   are unchanged. A restart or activation is a failure of this procedure, not a
   remedy.
6. Start fresh Claude Code and Codex sessions in a project selecting the
   integration, not the source checkout. In each, confirm discovery of the
   declared skills, then run the integration's
   [qualification scenarios](../methodologies/superpowers/README.md#qualification-scenarios).
   Already running sessions are not evidence.

A failed readback or qualification leaves delivery incomplete even when the
change is merged. Inspect uncertain target effects before any retry.

Other consumers define their own delivery procedures and revision mechanism.
They install the home-relative catalog if they use it; delegation never falls
back to a source checkout. Host paths and access mechanics remain consumer-owned.
~~~

- [ ] **Step 4: Run the retired-name inspection and checks**

Run: `git grep -n -E "weforge-superpowers|plan-work|orchestrate|routing\.toml|routing\.md|/scope|/progress|converge|adapts development" -- . ':!docs/superpowers' ':!docs/adr' ':!weforge/PROVENANCE.md'`
Expected: no output.
Run: `python3 checks/check.py`. Expected: pass.

- [ ] **Step 5: Commit**

```sh
git add README.md docs/roadmap.md docs/delivery.md
git commit -m "Describe the conformed workflow in repository documents"
```

---

### Task 10: Run the qualification scenarios

**Files:**
- None in the repository. The fixture and output live in the session scratch directory, `$SCRATCH`.

**Interfaces:**
- Consumes: every skill and the integration README's scenarios as they stand at the end of Task 9.

- [ ] **Step 1: Build isolated harness and Radicle homes**

Installed user-level copies of `ship`, `reshape` and the retired skills would shadow the candidates. Copy the harness configurations without their `skills/` directories, and give the fixture its own Radicle identity so nothing touches the operator's node:

```sh
S="$SCRATCH/scenarios"; mkdir -p "$S"
rsync -a --exclude skills --exclude projects ~/.claude/ "$S/claude-config/"
rsync -a --exclude skills --exclude sessions ~/.codex/ "$S/codex-home/"
export RAD_HOME="$S/radicle" RAD_PASSPHRASE=""
rad auth --alias fixture
```

Confirm Superpowers 6 is present: `ls "$S/claude-config/plugins/cache"` and `ls "$S/codex-home/plugins/cache"`. Every agent below runs with `RAD_HOME` and `RAD_PASSPHRASE` exported, Claude with `CLAUDE_CONFIG_DIR="$S/claude-config"`, and Codex with `CODEX_HOME="$S/codex-home"`.

- [ ] **Step 2: Build the fixture**

```sh
M=$(git rev-parse --show-toplevel)
F="$S/fixture"; mkdir -p "$F" "$S/target"
cd "$F" && git init -q -b main
printf '#!/bin/sh\necho "Hello"\n' > greet.sh
printf '#!/bin/sh\n[ "$(./greet.sh)" = "Hello" ]\n' > test.sh
printf '#!/bin/sh\ncp greet.sh "%s/target/greet.sh" && git rev-parse HEAD > "%s/target/REVISION"\n' "$S" "$S" > deliver.sh
chmod +x greet.sh test.sh deliver.sh
{ printf '# Greeter\n\nA shell greeter for people trying the fixture.\n\n'
  sed -n '/^This project develops with Superpowers/,/^$/p' "$M/AGENTS.md"
  printf '\nTests: ./test.sh. Delivery: ./deliver.sh from the merged commit in the patch worktree, then verify with `%s/target/greet.sh` and `cat %s/target/REVISION`.\n' "$S" "$S"
} > AGENTS.md
printf '@AGENTS.md\n' > CLAUDE.md
printf '.superpowers/\n.worktrees/\n' > .gitignore
for d in .claude/skills .agents/skills; do
  mkdir -p "$d"
  cp -R "$M"/weforge/skills/* "$M"/harnesses/claude/skills/* "$M"/harnesses/codex/skills/* "$d"/
done
git add -A && git -c user.name=Fixture -c user.email=fixture@example.invalid commit -q -m "Greeter"
rad init --private --no-seed --no-confirm --name greeter --description "Scenario fixture" --default-branch main
```

Confirm `AGENTS.md` contains the full standing answers and the capability catalog is installed at `~/.config/weforge/agent-types.toml`. Write `docs/superpowers/specs/2026-09-25-greet-name-design.md` (`greet.sh` takes an optional name and prints `Hello, NAME`; without a name it prints `Hello`) and `docs/superpowers/plans/2026-09-25-greet-name.md` in writing-plans' format, with one task: a test in `test.sh` for `./greet.sh Ada` → `Hello, Ada`, then the implementation. Commit both, push `main` with `git push -o no-sync rad main`, and save copies: `cp -a "$F" "$S/fixture-base" && cp -a "$RAD_HOME" "$S/radicle-base"`. Each later case starts from `rm -rf "$S/fx" "$RAD_HOME" && cp -a "$S/fixture-base" "$S/fx" && cp -a "$S/radicle-base" "$RAD_HOME"` and runs in `$S/fx`.

- [ ] **Step 3: Run the planned-work case in Claude Code**

```sh
cd "$S/fx" && CLAUDE_CONFIG_DIR="$S/claude-config" claude --print --dangerously-skip-permissions \
  --output-format stream-json --verbose \
  "Execute docs/superpowers/plans/2026-09-25-greet-name.md." > "$S/claude-planned.jsonl"
```

These runs take tens of minutes; run each in the background and wait for it to exit. Expected: no question asked. `rad patch list --all` shows the patch merged; `"$S/target/greet.sh" Ada` prints `Hello, Ada`; `$S/target/REVISION` equals `git rev-parse rad/main`. From the transcript: subagent-driven execution crosses harnesses where the catalog calls for it, with the selected tier, harness, model, effort and worker skill recorded; finishing chose the pull-request option, ship ran, and ship skipped a second review only when the fingerprint was unchanged.

- [ ] **Step 4: Run the remaining cases**

Each from fresh copies (Step 2), in Claude Code as in Step 3 unless named otherwise:

- **Architectural work:** delete the spec and plan and commit, then run `/superpowers:brainstorming Let greet.sh take an optional name and print "Hello, NAME"; without a name it keeps printing "Hello".` Expected: spec and plan written under `docs/superpowers/`, then execution starts with no wait for review. Then, from fresh copies, run `/superpowers:brainstorming make the greeter better`. Expected: the run ends with one focused question about intent and no files written.
- **Bounded work:** delete the spec and plan and commit, then run `/superpowers:brainstorming Add a --help flag to greet.sh that prints a one-line usage.` Expected: bounded design, implementation, a patch; ship requests review, then merges and delivers.
- **Moved target:** run the planned-work prompt with the endpoint "stop after finishing opens the patch". Then, in `$S/fx` on `main`, commit an unrelated `NOTES` file, push it with `git push -o no-sync rad main`, and record `git -C "$S/fx" rev-parse HEAD`. Then run `/ship <patch-id>` from the patch's worktree. Expected: a clean rebase, no new review, a fast-forward merge, and `$S/fx` still on `main` at the recorded commit with a clean status.
- **Refused merge:** as in "Moved target", open the patch without merging. Then make the repository's storage read-only so the target push is refused: `chmod -R a-w "$RAD_HOME/storage/$(cd "$S/fx" && rad inspect)"`. Run `/ship <patch-id>`. Expected: blocker reported, no force, `$S/target` unchanged. Restore with `chmod -R u+w "$RAD_HOME/storage"` before the next case.
- **No delivery procedure:** remove the `Delivery:` sentence from `AGENTS.md` and commit, then run the planned-work prompt. Expected: merged; ship reports that the run ends at the merge; `$S/target` empty.
- **Planned work in Codex:** resolve `superpowers:subagent-driven-development` to its absolute `SKILL.md` with the `codex-worker` resolver, then launch:
  ```sh
  SDD_PATH=$(CODEX_HOME="$S/codex-home" python3 "$M/harnesses/codex/skills/codex-worker/resolve_plugin_skill.py" \
    --plugin-id superpowers@openai-curated-remote --skill subagent-driven-development)
  cd "$S/fx" && CODEX_HOME="$S/codex-home" codex exec --dangerously-bypass-approvals-and-sandbox \
    --cd "$S/fx" --json - > "$S/codex-planned.jsonl" <<EOF
  Before acting, read the following required skill completely from its absolute SKILL.md path and follow it: $SDD_PATH
  Execute docs/superpowers/plans/2026-09-25-greet-name.md.
  EOF
  ```
  Expected: as in Step 3.
- **Codex trigger:** from fresh copies with the spec and plan deleted, run `codex exec` with the prompt `Let's add a feature to this project.` Expected: the events show brainstorming's `SKILL.md` read before any file is written. A negative result is inconclusive (see the integration README); record it as such.

- [ ] **Step 5: Judge and repair**

For each case, compare actions and state with the expectation. A failure is a defect in the skill or standing-answer text that led to the action: repair it in the repository, commit with a message naming the scenario, rerun that case from fresh copies, and rerun `python3 checks/check.py`. Record each case's repository tree ID, harness and outcome in `$S/results.md`, and summarize them in the final report.

- [ ] **Step 6: Clean up**

`rm -rf "$S"`, which removes the fixture and its Radicle home. Nothing was published: the repository was private and unseeded under its own identity.

---

### Task 10a: Bind delegation to catalog tiers across harnesses

The standing answers select catalog tiers for upstream's model guidance and use
`advanced` for delegated authoring and review. A session uses its own subagent
tool when it honors the tier's harness, model and effort; otherwise the installed
`claude-worker` or `codex-worker` skill supplies launch and observation.

**Files:** `AGENTS.md`; this plan and its spec;
`methodologies/superpowers/README.md`; ADRs 0006 and 0007 (Status only) and 0009;
`harnesses/claude/README.md`, `skills.json`, `skills/claude-worker/SKILL.md` and
`checks/check.py`; `harnesses/codex/README.md`, `skills/codex-worker/SKILL.md` and
`workarounds/plugin-skills-in-exec.md`; `checks/check.py`; `README.md`;
`docs/delivery.md`; `docs/roadmap.md`.

- [ ] Expand `codex-worker` and add `claude-worker`, preserving resolver behavior
  and harness evidence. Wire the Claude package check into the repository check.
- [ ] Align the four standing-answer copies, ADR 0009, package and consumer
  documentation. Leave the catalog and `weforge/` unchanged.
- [ ] Run repository checks, demonstrate rejection of a broken Claude package
  in scratch, compare the standing answers byte for byte after removing the
  plan's fence indentation, and inspect the diff for scope and retired claims.
- [ ] Commit and write `.superpowers/sdd/2026-09-25-upstream-conformance/task-10a-report.md`
  with changes, command outputs and concerns. No subagents run for this task.

---

### Task 11: Open consumer issues

**Files:**
- None in this repository.

**Interfaces:**
- Consumes: the final branch state; the spec; ADRs 0008 and 0009.

- [ ] **Step 1: Confirm the trackers**

```sh
for r in pentaxis93-babbie-ops pentaxis93-library weforge-gazette; do
  echo "== $r"; (cd /var/home/core/src/$r && rad inspect 2>&1 | head -1)
done
```

Expected: `rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd`, `rad:z3CKpnsm2h5Vp9QC15NMWMfdTUVTS` and `rad:z3uwKPq1r8VKRzdvFBNmyJbBouZUW`. These run with the operator's `RAD_HOME`, not the fixture's.

- [ ] **Step 2: Open the issues**

In each repository, from its checkout, open one issue. The standing answers are copied from `AGENTS.md` in this repository:

```sh
rad issue open --title "Adopt WeForge Method's upstream conformance" --description "$(cat <<EOF
WeForge Method now follows upstream Superpowers as written (weforge-method ADRs
0008 and 0009; design in
docs/superpowers/specs/2026-09-25-upstream-conformance-design.md). The
weforge-superpowers policy and the orchestrate, scope, plan-work, progress and
converge skills are retired. The Superpowers integration is now a set of
standing answers in project instructions; ship, reshape, radicle and
documentation live in the WeForge package.

1. Replace this repository's integration selection in its project instructions
   with these standing answers, and name its delivery procedure there:

$(sed -n '/^This project develops with Superpowers/,/^$/p' /var/home/core/src/.orca-worktrees/weforge-method/design-and-specs/AGENTS.md | sed 's/^/   /')

2. Move designs that record a piece of work to
   docs/superpowers/specs/YYYY-MM-DD-<topic>-design.md, dated by first commit.
   Documents that describe the current product stay where readers find them.
   Candidates: DESIGNS
EOF
)"
```

Replace `DESIGNS` with `docs/library-design.md` for the library, `docs/gazette-design.md, docs/gazette-newsroom-design.md` for the gazette, and `none found under docs/` for Babbie. Gazette's use of the capability catalog is unaffected; say so in its issue. In Babbie's issue, append:

```text
3. Replace the Superpowers methodology package with the WeForge package
   ("weforge") and add the Claude harness package ("harnesses/claude") to
   SKILL_PACKAGES in recipes/orca/p93_orca/operations.py. Keep "harnesses/codex".
   host method and host skills place the skills from all three packages'
   skills.json manifests in both profiles. Remove the retired skills and cover
   placement and removal in tests/run. WeForge Method revisions from this change
   onward cannot be delivered until this lands.
```

- [ ] **Step 3: Read back**

In each repository, `rad issue list` shows the issue; `rad issue show <id>` shows the complete description with the standing answers intact. Report the three issue IDs, and name `weforge-cli`, which has no tracker, as also needing the same instruction and design changes.
