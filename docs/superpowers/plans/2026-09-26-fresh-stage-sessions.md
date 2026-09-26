# Fresh Stage Sessions Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Run each Superpowers stage after brainstorming in a fresh session supervised by the brainstorming session, with the patch carrying the rulings and the final review that ship needs.

**Architecture:** A new Sessions standing answer and a revised Finishing answer, in the integration README and this repository's `AGENTS.md`, tell projects how stages are launched and what the patch carries. The integration check requires the Sessions answer. Ship's review rule reads accepting reviews recorded on the patch and records its own; the radicle skill shows how. ADR 0009, the README's Workflow and qualification scenarios, and the roadmap describe the result.

**Tech Stack:** Markdown, Python 3.11+ standard library, Radicle 1.10.2 (`rad`).

**Spec:** `docs/superpowers/specs/2026-09-26-fresh-stage-sessions-design.md`

## Global Constraints

- The standing-answers block in `methodologies/superpowers/README.md` and the corresponding text in `AGENTS.md` stay byte-identical.
- The Sessions and Finishing answers use exactly the text in Task 1; the other answers are unchanged.
- ADR 0009 is Proposed and is revised in place; no new ADR.
- Maintained text states current behavior; it never narrates what changed or what it no longer does.
- WeForge skills say what runs and which option to choose; they do not restate how an upstream Superpowers skill works.
- Checks: `python3 checks/check.py` from the worktree root.
- Babbie's `tests/run` runs from `/var/home/core/src/pentaxis93-babbie-ops` as part of delivery (`docs/delivery.md`), because ship and radicle are delivered skills.

## Review Focus

- The README block and `AGENTS.md` drifting apart: projects copy the README, this repository runs on `AGENTS.md`. Task 1 diffs them.
- A bounded change sent to a fresh implementation session: the Sessions answer keeps bounded implementation and finishing in the brainstorming session. Task 1's check requires the answer to mention bounded work.
- Ship skipping review on a rejecting review, or on an accepting review of a revision whose content differs: Task 2's rule names an accepting review and a matching fingerprint for that revision.
- A Codex supervising session launching stages: it goes through codex-worker, which resolves the Superpowers skills the stage needs. Task 1's answer names the worker skill for the session's own harness.
- Ship resumed after an interruption reviewing the same change twice: Task 2 records ship's own review on the revision it reviewed.

---

### Task 1: Sessions and Finishing answers, and their check

**Files:**
- Modify: `methodologies/superpowers/checks/check.py` (`check_answers`)
- Modify: `methodologies/superpowers/README.md` (standing-answers block, Workflow section, Qualification scenarios)
- Modify: `AGENTS.md` (standing answers)

**Interfaces:**
- Produces: the Sessions answer text that Tasks 2 and 3 describe; `check_answers()` requiring it.

- [ ] **Step 1: Write the failing check**

In `methodologies/superpowers/checks/check.py`, replace the final line of `check_answers`:

```python
    print("Validated the Delegation answer against the catalog")
```

with:

```python
    sessions = re.search(r"^- Sessions:(.*?)(?=^- |\Z)", blocks[0], re.S | re.M)
    assert sessions, "standing answers need a Sessions answer"
    words = " ".join(sessions.group(1).split())
    for required in ("fresh session", "writing-plans", "subagent-driven development",
                     "ship", "Bounded work", "worker skill"):
        assert re.search(rf"\b{re.escape(required)}\b", words), \
            f"Sessions answer must name {required}"
    print("Validated the Delegation answer against the catalog and the Sessions answer")
```

- [ ] **Step 2: Run the check to verify it fails**

Run: `python3 methodologies/superpowers/checks/check.py`
Expected: FAIL with `AssertionError: standing answers need a Sessions answer`

- [ ] **Step 3: Add the Sessions answer and revise the Finishing answer**

In the standing-answers block of `methodologies/superpowers/README.md`, replace:

```text
- Finishing: when implementation is complete, planned or bounded, finish with
  finishing-a-development-branch, choose "Push and create a Pull Request" (on
  Radicle, a patch), then continue with ship on the patch.
```

with:

```text
- Sessions: the session where brainstorming runs stays with the caller and
  supervises the work. Each later stage starts in a fresh session that receives
  only the worktree and its artifact: writing-plans from the spec,
  subagent-driven development from the plan and through finishing, and ship from
  the patch. Bounded work is implemented and finished in the brainstorming
  session, and ship starts fresh from its patch. Launch each stage with the
  worker skill for the session's own harness, on the session's own model, with
  the effort the stage needs. Read each stage's report and relay it; when a stage
  stops on a question, put it to the caller and start the stage again with the
  question and its answer.
- Finishing: when implementation is complete, planned or bounded, finish with
  finishing-a-development-branch and choose "Push and create a Pull Request" (on
  Radicle, a patch). When subagent-driven development ran, put the rulings it
  reported in the patch description and record its final whole-branch review as
  an accepting review of the patch's first revision.
```

Make the identical replacement in `AGENTS.md`.

- [ ] **Step 4: Run the check to verify it passes, and compare the two copies**

Run: `python3 methodologies/superpowers/checks/check.py`
Expected: PASS, ending `Validated the Delegation answer against the catalog and the Sessions answer`

Run:

```bash
diff <(sed -n '/^```text$/,/^```$/p' methodologies/superpowers/README.md | sed '1d;$d') \
     <(sed -n '/^This project develops/,/^  stopping to ask\.$/p' AGENTS.md) && echo IDENTICAL
```

Expected: `IDENTICAL`

- [ ] **Step 5: Rewrite the Workflow section**

In `methodologies/superpowers/README.md`, replace the whole `## Workflow` section body (from `1. \`/superpowers:brainstorming\`` through `It pauses when the intent is unclear, when a decision is a genuine trade-off, or when a blocker stops it.`) with:

```markdown
1. `/superpowers:brainstorming` (`$superpowers:brainstorming` in Codex) works
   out the intent with the caller and produces a design. Architectural work gets
   a spec in `docs/superpowers/specs/`. A bounded change gets a short design and
   is implemented and finished in the same session.
2. From the spec, a fresh session runs writing-plans, which writes a plan in
   `docs/superpowers/plans/`.
3. From the plan, a fresh session runs subagent-driven development, and
   finishing-a-development-branch pushes the branch and opens a patch. The patch
   description carries the rulings the execution made, and its final
   whole-branch review is recorded as an accepting review of the patch's first
   revision.
4. From the patch, a fresh session runs `/ship` (`$ship` in Codex). Ship reshapes
   the patch, reviews it unless the patch records an accepting review of the same
   change, merges it by fast-forward on the forge and delivers it through the
   project's procedure.

The session where brainstorming ran stays with the caller throughout. It
launches each later stage through the worker skill for its own harness, on its
own model, and hands the stage only the worktree and its artifact: the spec, the
plan or the patch. Every stage starts with an empty context, and each artifact is
written to be all the next stage receives. The supervising session relays each
stage's report.

The run moves through these stages on its own. It pauses when the intent is
unclear, when a decision is a genuine trade-off, or when a blocker stops it. A
stage that stops on a question ends with it; the supervising session asks the
caller and starts the stage again with the answer, and the stage resumes from its
own record.
```

- [ ] **Step 6: Update the qualification scenarios**

In the `## Qualification scenarios` section of `methodologies/superpowers/README.md`, replace the **Architectural work**, **Planned work**, **Bounded work** and **Moved target** bullets with the four bullets below, and insert the **Stage question** bullet after **Bounded work**. Leave the other bullets and the surrounding paragraphs unchanged.

```markdown
- **Architectural work (Claude Code):** a request with clear intent that needs an
  architectural decision runs from brainstorming through spec, plan and
  execution without pausing; a request with unclear intent gets one focused
  question first. The brainstorming session launches writing-plans,
  subagent-driven development and ship, each in a fresh session. Record each
  stage launch's brief, harness, model and effort, and confirm that the brief
  carries only the stage's skill, the worktree and its artifact. The patch
  description holds the execution's rulings, the first revision carries an
  accepting review, and ship skips its own review because of it. Use a fixture
  whose history has never held the spec or plan. Trials have not reliably shown
  the design to the caller before execution began.
- **Planned work (Claude Code and Codex):** from a plan, a stage session launched
  by a supervising session runs execution subagent-driven and launches workers on
  the tiers the work calls for, across harnesses. Record each launch's tier,
  harness, model, effort and launch method. Finishing opens a patch, and ship, in
  a fresh session of its own, reshapes it, applies its review rule, merges it and
  verifies delivery without pausing.
- **Bounded work (Claude Code):** a small request goes through a short design,
  implementation and finishing in the caller's session to a patch. Ship runs in a
  fresh session, reviews the patch because it records no accepting review,
  records its own review, then merges and delivers. Trials sometimes kept the
  short design in the implementer's brief rather than showing it to the caller.
- **Stage question:** a spec whose intent is unclear on a point the plan must
  settle. The planning stage stops with one focused question, the supervising
  session puts it to the caller, and the relaunched planning stage completes the
  plan with the answer.
- **Moved target:** ship records its review and is interrupted before the merge;
  the default branch then gains an unrelated commit. A fresh ship session rebases
  cleanly, skips a new review because the recorded review covers the same
  change, merges by fast-forward and leaves the main checkout as it was. Trials
  have not yet produced a stray commit in the main checkout, so ship's handling
  of one is untested.
```

- [ ] **Step 7: Run the repository checks**

Run: `python3 checks/check.py`
Expected: PASS (every package check and the documentation links validate)

- [ ] **Step 8: Commit**

```bash
git add methodologies/superpowers/checks/check.py methodologies/superpowers/README.md AGENTS.md
git commit -m "Start each Superpowers stage after brainstorming in a fresh session"
```

---

### Task 2: Ship reads and records reviews on the patch

**Files:**
- Modify: `weforge/skills/ship/SKILL.md` (section `## 2. Review`, section `## Report`)
- Modify: `weforge/skills/radicle/SKILL.md` (frontmatter description; new section `## Record a review` after `## Read back`)

**Interfaces:**
- Consumes: the Finishing answer from Task 1 (subagent-driven development's final review recorded as an accepting review of the patch's first revision).
- Produces: ship's rule "an accepting review recorded on a revision whose fingerprint matches the current one", which Task 3's ADR describes.

- [ ] **Step 1: Confirm the Radicle interface**

Run: `rad patch review --help`
Expected: the help lists `-r, --revision <REVISION>`, `--accept`, `--reject` and `-m, --message <MESSAGE>`.

Run: `rad patch show 7b1cad7 -v`
Expected: a line `● Revision <id> with range <base>..<head>` followed by `✓ accepted by …`, showing that a readback reports each revision's range and its verdicts.

- [ ] **Step 2: Add review recording to the radicle skill**

In `weforge/skills/radicle/SKILL.md`, change the frontmatter description to:

```yaml
description: Use when opening, updating, reviewing, reading back or merging a Radicle patch, or pushing to a Radicle repository.
```

After the `## Read back` section, insert:

````markdown
## Record a review

Record a review of one revision with its verdict and a message:

```sh
rad patch review "$PATCH" --revision "$REVISION" --accept -m "$MESSAGE"
```

`REVISION` is the revision ID Radicle reports; `--reject` records the opposite
verdict. `rad patch show "$PATCH" -v` lists each revision with its range,
`BASE..HEAD`, and the verdicts recorded on it.
````

- [ ] **Step 3: Rewrite ship's review rule**

In `weforge/skills/ship/SKILL.md`, replace the body of `## 2. Review` with:

```markdown
Read back the base and head again after reshape and any rebase, and recompute the
fingerprint. A clean rebase, reordering or rewording leaves it unchanged; edited
content changes it. Review the change with the project's review practice unless
the patch records an accepting review of a revision whose fingerprint, computed
from the range the patch reports for that revision, equals the current one. A
rebase that needed conflict resolution is new content and is always reviewed, as
is work that arrives without an accepting review, such as a bounded change or a
patch from another session. Handle findings with the receiving practice and
publish fixes as a further revision. Then record an accepting review of the
revision now published, its message summarising the review and the fixes.
```

In `## Report`, replace `Report the patch, whether review ran and why,` with `Report the patch, whether review ran and why, naming the recorded review it relied on or recorded,` and leave the rest of the section unchanged.

- [ ] **Step 4: Run the repository checks**

Run: `python3 checks/check.py`
Expected: PASS, including `Validated 4 skill definitions` from the WeForge package check.

- [ ] **Step 5: Commit**

```bash
git add weforge/skills/ship/SKILL.md weforge/skills/radicle/SKILL.md
git commit -m "Let ship rely on reviews recorded on the patch"
```

---

### Task 3: The decision record and the roadmap

**Files:**
- Modify: `docs/adr/0009-the-superpowers-integration-answers-upstream-through-project-instructions.md` (Context, Decision, Consequences)
- Modify: `docs/roadmap.md` (Current capabilities)

**Interfaces:**
- Consumes: the Sessions and Finishing answers (Task 1) and ship's recorded-review rule (Task 2).

- [ ] **Step 1: Extend the ADR's context**

In ADR 0009, after the paragraph ending `The [design](../superpowers/specs/2026-09-25-upstream-conformance-design.md) gives the reasoning in full.`, insert:

```markdown
Superpowers' stages each leave an artifact written to be read without their
conversation: brainstorming a spec, writing-plans a plan for an engineer with no
context, and subagent-driven development a ledger that outlives its controller's
memory. Run in one session, the stages still share one context that fills with
every earlier stage's work. The stages could instead start one another in turn,
or the caller could start each one, but then no single session carries the
caller's conversation, or the run stops at every stage. The
[sessions design](../superpowers/specs/2026-09-26-fresh-stage-sessions-design.md)
gives the reasoning for the stage boundaries.
```

- [ ] **Step 2: Extend the ADR's decision**

After the Decision paragraph that ends `([ADR 0008](0008-weforge-practices-form-a-methodology-independent-package.md)).`, insert:

```markdown
The session where brainstorming runs stays with the caller and supervises the
run. writing-plans, subagent-driven development through finishing, and ship
each start in a fresh session that receives only the worktree and its artifact:
the spec, the plan or the patch. What the development session knows and ship
needs travels on the patch: the execution's rulings in its description, and its
final whole-branch review as an accepting Radicle review of the revision it
covered. Ship reviews a change unless the patch records an accepting review of
the same change, and records its own review.
```

- [ ] **Step 3: Extend the ADR's consequences**

Append to the Consequences section:

```markdown
Each stage works in an empty context, and its artifact is the whole of what the
next stage receives. A stage's question reaches the caller through the
supervising session. Reviews recorded on the patch let any session, or any
methodology, tell ship that a change has already been reviewed.
```

- [ ] **Step 4: Update the roadmap**

In `docs/roadmap.md`, replace:

```markdown
- The Superpowers integration: standing answers that let Superpowers run from
  brainstorming to an open patch in WeForge projects.
```

with:

```markdown
- The Superpowers integration: standing answers that let Superpowers run from
  brainstorming to an open patch in WeForge projects, each stage after
  brainstorming in a fresh session supervised by the caller's session.
```

- [ ] **Step 5: Run the repository checks**

Run: `python3 checks/check.py`
Expected: PASS, including the documentation links (the new link to the sessions design resolves).

- [ ] **Step 6: Commit**

```bash
git add docs/adr/0009-the-superpowers-integration-answers-upstream-through-project-instructions.md docs/roadmap.md
git commit -m "Record fresh stage sessions in the integration's decision"
```
