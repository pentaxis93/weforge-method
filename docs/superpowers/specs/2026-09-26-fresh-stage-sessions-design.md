# Each Superpowers stage starts in a fresh session

## Outcome

A Superpowers run under the WeForge integration moves through stages whose
outputs are written to be read cold. Brainstorming commits a spec, writing-plans
writes a plan "assuming the engineer has zero context" and names the spec it
argues from, and subagent-driven development keeps a ledger because its
controller's memory does not survive compaction. Each of these artifacts is meant
to carry everything the next stage needs, yet the stages all run in one session
whose context fills with every earlier stage's conversation, file reads and
reports.

The integration makes the artifact the only thing that crosses a stage boundary.
The session where brainstorming runs stays with the caller and supervises the
run. Each later stage starts in a fresh session that receives the worktree and
its artifact, and nothing else. The caller keeps one conversation, as before;
every stage works with an empty context; and each stage writes its artifact
knowing that it is all the next stage will have.

## Stage boundaries

| Boundary | Next stage | What crosses |
|---|---|---|
| Spec committed | writing-plans | the worktree and the spec |
| Plan committed | subagent-driven development, through finishing | the worktree, the plan and the spec it names |
| Patch open | ship | the worktree and the patch |

The development session runs until the patch is open. Subagent-driven
development's final whole-branch review and its fix wave belong to it upstream,
and finishing-a-development-branch needs the base branch and the rulings that
session holds, so finishing stays in the session that ran the plan.

Ship runs in one session. Its merge step returns to its review rule whenever the
target has moved, and merge and delivery need only the patch, its recorded review
and the project's delivery procedure; a separate landing session would cost a
start-up without relieving any context.

Bounded work has no spec or plan. It is designed, implemented and finished in the
brainstorming session, as upstream has it, and ship runs in a fresh session from
the patch.

## Supervision

The supervising session creates the worktree during brainstorming and commits the
spec there. At each boundary it launches the next stage through the worker skill
for its own harness, claude-worker or codex-worker, with its own model and the
effort the stage needs, and the worktree as the stage's working directory. When
the supervising session cannot establish its own model, it reports that rather
than choosing another. The brief names the stage's skill and its artifact: the
spec path, the plan path or the patch ID. A codex-worker launch resolves the
Superpowers skills it needs as that worker skill describes. A stage session ends
with its stage and reports back without starting another; only the supervising
session starts the next stage.

The supervisor waits for the stage as the worker skill describes, reads its
report, relays what the caller needs from it, and launches the next stage. A stage
that stops on a question, because the intent is unclear, a decision is a genuine
trade-off or one of subagent-driven development's stop conditions holds, reports
the question and exits. The supervisor puts it to the caller and starts the stage
again with the question and its answer in the brief. Each stage resumes from its
own record: writing-plans from the plan file, subagent-driven development from its
ledger, ship by inspecting the patch, the target and the delivery target.

## What the patch carries

Two things the development session knows would otherwise end with it.

**Rulings.** Subagent-driven development ends by reporting every ruling it made on
the partner's behalf, then deletes its ledger. The rulings go in the patch
description, where the ship session, reviewers and later readers find them. The
supervisor relays them from the stage's report as well.

**Final review.** Ship skips its own review only when an upstream final review
already covered the change as opened. Today it relies on the session knowing
this, which a fresh ship session never does. Radicle records reviews against a
specific revision, with a verdict and a message, and `rad patch show -v` reads
them back beside the revision's range. When subagent-driven development's final
whole-branch review has run, finishing records it as an accepting review of the
revision the patch opened with, its message summarising the reviewer's assessment
and any findings parked with rulings.

## Ship reads the review from the patch

Ship's review rule becomes: review the change with the project's review practice
unless the patch records an accepting review of a revision whose change has the
current fingerprint. The fingerprint is computed from each reviewed revision's
range as the patch reports it, exactly as it is computed now. A rebase that
needed conflict resolution is new content and is always reviewed; a clean rebase,
reordering or rewording keeps the fingerprint and the recorded review.

After its own review, with findings handled through the receiving practice and
fixes published, ship records an accepting review of the revision it has
reviewed, its message summarising the review and the fixes. An interrupted ship
then resumes without reviewing the same change twice, and a moved target that
rebases cleanly needs no second review in any session.

The rule is methodology-independent: any practice that records an accepting
review on the patch lets ship rely on it. Reviews count when they come from the
running identity or a repository delegate, since any peer holding the repository
can record one; a counting rejecting review of the same content keeps the review
in place. Bounded work and patches opened outside a reviewing workflow arrive
without one and are reviewed.

## Standing answers

The standing-answers block gains a Sessions answer, and the Finishing answer
records what the patch carries:

```text
- Sessions: the session where brainstorming runs stays with the caller and
  supervises the work. Each later stage starts in a fresh session that receives
  only the worktree and its artifact: writing-plans from the spec,
  subagent-driven development from the plan and through finishing, and ship from
  the patch. Bounded work is implemented and finished in the brainstorming
  session, and ship starts fresh from its patch. The supervising session
  launches each stage with the worker skill for its own harness, on its own
  model, with the effort the stage needs and a brief naming the stage and its
  artifact. A Codex launch resolves the Superpowers skills its stage uses:
  writing-plans; subagent-driven-development and finishing-a-development-branch;
  or, for ship, requesting-code-review and receiving-code-review. A stage session
  ends with its stage, once it has committed the plan, the patch is open or
  ship has reported, and reports back without starting another stage. The
  supervising session relays each report; when a stage stops on a question, it
  puts the question to the caller and starts the stage again with the question
  and its answer.
- Finishing: when implementation is complete, planned or bounded, finish with
  finishing-a-development-branch and choose "Push and create a Pull Request" (on
  Radicle, a patch). When subagent-driven development ran, put the rulings it
  reported in the patch description and record its final whole-branch review as
  an accepting review of the patch's first revision, its message summarising the
  reviewer's assessment and the findings parked with rulings.
```

The other answers are unchanged. "Each later stage … receives only the worktree
and its artifact" is the statement that shapes the artifacts: brainstorming
already carries the agreed intent into the spec and writing-plans already writes
for a reader without context, and the Sessions answer makes that reader the
actual next stage.

## Changes

- `methodologies/superpowers/README.md`: the standing-answers block as above; the
  Workflow section describes the supervising session and the three boundaries;
  the qualification scenarios below.
- `AGENTS.md`: the same standing-answers text.
- `methodologies/superpowers/checks/check.py`: requires the Sessions answer, as
  it requires the Delegation answer.
- `weforge/skills/ship/SKILL.md`: step 2's rule reads the recorded review and
  records ship's own; the Report names the review record.
- `weforge/skills/radicle/SKILL.md`: recording a review of a revision
  (`rad patch review "$PATCH" --revision "$REVISION" --accept -m "$MESSAGE"`) and
  reading reviews back with their revision ranges.
- `docs/adr/0009-the-superpowers-integration-answers-upstream-through-project-instructions.md`:
  revised in place (it is Proposed), adding that the brainstorming session
  supervises and each later stage starts in a fresh session from its artifact,
  and that reviews are recorded on the patch.
- `docs/roadmap.md`: the Superpowers integration's entry under current
  capabilities says that each stage after brainstorming runs in a fresh session
  supervised by the caller's session.

Babbie's `tests/run` runs from its checkout, because the delivered ship and
radicle skills change.

## Qualification scenarios

- **Architectural work (Claude Code):** brainstorming runs in the caller's
  session; writing-plans, subagent-driven development and ship each run in a
  fresh session that the brainstorming session launched. Record each stage
  launch's brief, harness, model and effort: the brief names only the stage's
  skill, the worktree and the artifact. The patch description holds the rulings,
  the first revision carries an accepting review, and ship skips its own review
  because of it.
- **Stage question:** a spec whose intent is unclear on a point the plan must
  settle. The planning stage stops with one focused question, the supervisor
  puts it to the caller, and the relaunched planning stage completes the plan
  with the answer.
- **Bounded work:** implementation and finishing run in the caller's session;
  ship runs fresh, finds no recorded review, reviews, records its review, merges
  and delivers.
- **Moved target:** after ship's review is recorded, the default branch gains an
  unrelated commit. A fresh ship run rebases cleanly and skips review because of
  the recorded review.

The existing Planned work, Refused push, No delivery procedure and Codex trigger
scenarios stay, with the Planned work scenario's execution now launched by a
supervising session.

## Limits

The supervisor's report relay is prose; the patch, the plan and the ledger are
the records. A stage's served effort is unconfirmed in both harnesses, as the
worker skills describe. Whether a fresh stage session writes a better artifact
than a shared session did is judged in qualification trials, each a single
sample.
