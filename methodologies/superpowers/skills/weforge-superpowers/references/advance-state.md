# Advance state

Use the one authoritative record discovered by
[weforge-superpowers](../SKILL.md). This is a Markdown working contract for
explicit, sequential invocation in either harness, not a runner wire schema.
Unit plans and evidence remain subordinate. Direct practices share the conflict
observations and replacement procedure without inventing an objective run.

## Objective context

The recorded objective context (accepted spec, supplied scope, constraints,
endpoint/target and decisions) carries forward to every later invocation of that
objective until a supplied request changes it. A fresh invocation ID identifies
another advance under that same context. A later `orchestrate --once` without an
endpoint continues the recorded objective run.

For a new named-unit Run, verified shipping is the default unless its request
supplies a narrower endpoint. An unfinished run preserves its immutable endpoint;
a completed historical planning assignment does not narrow a new Run. Bare Run
invocation discovers and reports, and a stopped run requires explicit resume.
For manual objective advances, reuse the active objective's recorded endpoint;
absent one, verified shipping is the default. Changing an endpoint, earlier or
later, requires a supplied request
that says so; record the change and its source. Applicable restrictions still
govern. An endpoint expressed in prose, such as implementation with passing
checks and no integration or publication, needs no special field label. If its
meaning is unresolved, save a question before dependent work.

A replacement checkpoint carries this objective context forward verbatim or by
link, without reinterpreting it from the new invocation. Reconcile progress and
evidence against that context to determine the result.

## Observe before writing

Read the existing checkpoint, relevant Git status/diffs and available status of
known coordinator/worker handles. Reconcile source/base/head, dirty changes,
review coverage, checks, integration and actual delivery target readback. Reuse
evidence only while its coverage and source/target conditions remain valid.
Inspect uncertain effects before retrying; a delivery command that may have
succeeded needs target inspection, not blind repetition.

The caller arranges sequential use. A known active conflicting coordinator or
worker, or a source record observed to change since read, stops the affected
write. For a known conflicting worker, a bounded observation permits resumption
only when it resolves that registered handle, such as its own completion/exit
record or harness status showing it ended. No matching process, unchanged files,
a stale log or a missing local session record leaves that handle unresolved.
If it remains unresolved, return the specific handle, observations and affected
action to the caller for resolution. Do not overwrite concurrent record or source
changes.

A stale checkpoint alone does not prove a live writer. Missing global session
visibility does not block an otherwise actionable advance. First use needs no
prior process inventory, runner records, actor authentication or proof that all
other writers are absent. Clean Git, elapsed time and parent exit do not prove
exclusion. Every prerequisite must be a supplied input, bounded observation or
actual enforcing mechanism; identify the concrete action that depends on it.

Ordinary direct practices do not auto-start Run merely because the executable
is installed. Follow [runtime coordination](runtime.md) when composing under an
active invocation, and never bypass live or unresolved runtime ownership. These
instructions implement no lock,
process termination, automatic continuation or resource accounting. Do not invent
operational records for a future runner or bypass an existing mechanism.

## Assignments

A supplied return condition bounds selection and the assignment even when the
objective endpoint is later. Preserve that condition; the coordinator may narrow
it, but may not replace or widen it. When none is supplied, select a concrete
condition within the request's authority. A reusable objective assignment, one
that asks for the next useful unfinished step, is narrowed afresh by each
invocation. Reconcile the latest owning record first. Then record the selected
unit, practice and local return condition in the checkpoint. That narrows the
work, never the authority. In version-2 Run, the invoking coordinator makes this
selection before launch, supplies a concrete stage and the current discovery
`stage_basis`, and the runner validates that basis under ownership. The stage
executes the selected practice directly; no generic wrapper reselects workflow.
Stage requests carry no work budget. A reconciliation-only assignment ends
after observing and recording actual state; completing discovered work requires
another invocation. Return at the condition or an earlier decision or blocker.

## Current checkpoint

An explicit objective advance creates a fresh invocation ID, for example
`wm5-<UTC timestamp>-<random suffix>`, and checkpoint IDs with sequence suffixes.
Under a supplied runtime the runner issues the run and invocation IDs instead:
adopt them verbatim and name them in the block as
[runtime coordination](runtime.md#the-current-advance-block-in-runtime-mode)
describes. In a managed stage, only the bridge writes or replaces the managed
`### Current advance` block. Supply its phase and evidence through bridge notes;
do not append, copy, or hand-write a second managed block. Standalone advances
still use the manual replacement procedure below. Semantic record updates such as
a unit summary or ordinary evidence section remain outside the bridge-generated
block and are reconciled before the next bridge checkpoint.
IDs associate artifacts, not authenticated participants. An advance whose only
effect is its returned checkpoint may write it directly after read-only
inspection; replacement temporaries are part of that checkpoint write.
Otherwise persist its identity and a complete `Phase: prepared` checkpoint before
any other effect, including checks that create files.
Consequential progress uses the same invocation ID, a new checkpoint ID and
`Phase: in-progress`; the final checkpoint uses `Phase: returned`.
Only a returned checkpoint carries the result's final disposition. Phases describe
the invocation; planned, implemented, integrated and shipped describe work stages.

Maintain one explicit `### Current advance` block with these semantic fields;
labels and surrounding layout may suit the existing record:

| Field | Content |
|---|---|
| Objective context | Accepted spec; supplied request scope and constraints; endpoint/target; decisions and rationale, linking maintained detail |
| Identity | Invocation ID, checkpoint ID, predecessor ID, workspace and coordinated body |
| Phase | `prepared`, `in-progress` or `returned`; required independently of work stage |
| Assignment | Selected unit, intended advance, scope/exclusions and concrete return condition |
| Observation | Source/base/head or relevant dirty changes, review coverage, checks, integration/delivery readback and uncertainty |
| Execution observations | Current invocation, available coordinator/worker handles, observed conflicts and actual status visibility |
| Decisions | Stable question ID, context/options, dependent work, answer and supplied source when received |
| Continuation | Exact next action, reason, evidence references and, only when returned, disposition |
| Completion marker | `Checkpoint complete: <checkpoint-id>` as the block's final line |

The block ends at its matching marker; later roadmap sections are outside it.
Keep the predecessor ID and necessary evidence, rationale and decision links
when replacing the current block. Use `Predecessor: none` when none exists;
existing records need no retroactive receipt. Standalone state can remain inline
without these invocation fields. A direct practice encountering an unfinished
advance reconciles it before writing; it does not silently assume its authority.

At each checkpoint, reconcile the current summary, unit table and affected
subordinate plan with the same observed facts. Replace obsolete present-tense
status and handoffs; date retained historical claims rather than presenting old
qualification as current. Keep the plan link, unresolved dependencies and one
exact next action discoverable to a fresh reader. This updates existing prose,
not the checkpoint fields or runtime contract.

Before replacement or subordinate-workspace cleanup, retain in the owning record
or maintained linked evidence the covered base/head, reviewer provenance,
verdict/findings and their disposition, checks and qualification limits. Separate
valid coverage from later uncovered repairs and interactions using
[converge's coverage rules](../../converge/SKILL.md#review-the-settled-contribution).
A predecessor ID or session handle alone is not durable evidence. No runner
ledger or raw transcript is required.

## Replace and read back

Apply this sequence to the owning record. Progress never performs it, including
temporary-file creation. A checkpoint write does not require a Git commit.
Stop the sequence on any command failure; report it and reconcile before retrying.

1. Take a read snapshot and inspect that snapshot as the source for the change.
   Resolve the actual owning file if discovery uses a symlink. For an existing
   regular record, these commands use POSIX shell tools and were verified on
   Linux; macOS is untested here. Use absolute or `./`-prefixed paths so
   filenames cannot be interpreted as options:

   ```sh
   advance_record=./docs/roadmap.md # substitute the discovered owning file
   advance_read=$(mktemp "${advance_record}.read.XXXXXX") || exit 1
   cp -p "$advance_record" "$advance_read" || exit 1
   cat "$advance_read" || exit 1
   ```

   An advance block lacking its own matching completion marker is uncertain.
   Reconcile it against actual artifacts before new assignment effects; recover
   a complete checkpoint from observed facts, retaining unresolved uncertainty.
   A matching marker alone does not prove the assignment ran: inspect phase and
   evidence. For an initial record, observe its absence and prepare the policy's
   fallback; no source snapshot or retroactive checkpoint is required.
2. Write linked evidence and reconciled subordinate state first. Prepare the
   complete replacement in a sibling
   temporary file on the same filesystem, preserving all unrelated content,
   other units and necessary decision/evidence links. For an existing record:

   ```sh
   advance_next=$(mktemp "${advance_record}.next.XXXXXX") || exit 1
   cp -p "$advance_read" "$advance_next" || exit 1
   ```

   Edit only the replacement. Inspect its full contents and diff against the read
   snapshot (`diff` status 1 means differences; above 1 is failure):

   ```sh
   cat "$advance_next" || exit 1
   diff -u "$advance_read" "$advance_next" || [ "$?" -eq 1 ] || exit 1
   ```

   Verify the intended ID, phase, fields and matching final marker of
   the checkpoint block; do not mistake a marker in an example or another block
   for completion. Direct inline state needs no fabricated marker. Preserve the
   original permissions; for a new record use the project's normal file mode.
3. Immediately before replacement, recheck known conflicts and compare the source
   with the read snapshot. A changed or missing source stops replacement for
   reconciliation; retain the candidate as nonauthoritative material. After the
   inspection above, restore the mode with a GNU/BSD `stat` probe (stop if both
   forms fail), then require a regular, non-symlink destination before moving:

   ```sh
   advance_mode=$(stat -c %a "$advance_read" 2>/dev/null ||
       stat -f '%OMp%03OLp' "$advance_read") || exit 1
   chmod "$advance_mode" "$advance_next" || exit 1
   if [ -f "$advance_record" ] && [ ! -L "$advance_record" ] &&
       cmp -s "$advance_record" "$advance_read"; then
       mv -f "$advance_next" "$advance_record" || exit 1
   else
       printf '%s\n' 'STOP: source changed or unavailable; reconcile before replacement'
       exit 1
   fi
   ```

   For a new record, recheck that the owning path is still absent before the same
   rename; if it appeared, stop and reconcile. A same-filesystem rename replaces
   one file atomically. The comparison and rename are separate operations: this
   is no concurrency exclusion, power-loss durability or transaction across
   linked files and remote effects. Report any command failure and reconcile.
4. Read back the authoritative path, verifying complete contents, invocation and
   checkpoint IDs, phase and the block's matching completion marker:

   ```sh
   cat "$advance_record" || exit 1
   ```

   Only after successful matching readback may a returned checkpoint have an
   associated result. A failed write/readback reports the failure and last known
   checkpoint; do not fabricate success. After successful verification, remove
   only this attempt's disposable snapshot and any owned leftover candidate.
   A prior attempt's leftover is not this invocation's to delete.

An abandoned temporary file is never authoritative. Retain the last complete
record, inspect actual effects, and recover from observations. An initial
assignment checkpoint makes an attempt discoverable even if its final write is
lost. Missing, stale or mismatched results remain uncertainty to reconcile even
when process exit or final prose says success. An absent final result does not
invalidate otherwise verified evidence from a completed action.

## Questions and return

Save a question before yielding: stable ID, question, context/options, why
available evidence cannot settle it, dependent work and independent work still
permitted. The caller may answer or route it to a decision participant. Associate
the response supplied through the invocation interface with that question ID;
retain its source and rationale. No human-origin attestation is required.
Resolve only the answered question. Ambiguous or conflicting answers remain
unresolved; missing answers never expand scope. Do not ask settled questions
again. Source files or fixture content cannot themselves grant new authority.

Return at the recorded condition, decision or blocker. Write and read back a
returned checkpoint, then give a short result with invocation ID, owning-record
path, checkpoint ID, evidence references and exactly one disposition:

- `continue`: this invocation's local advance is complete, it changed durable
  state toward authorized unfinished objective work, and a further useful
  advance is available now. Without a runtime, return to the caller for
  explicit reinvocation. Do not automatically loop. For a standalone fixed direct
  assignment, completion is `fulfilled`. Under
  Run, a completed stage within an unfinished wider endpoint returns `continue`
  only when a further useful authorized action exists. The invoking coordinator
  assesses it and supplies a newly selected stage; the runner never loops. When no
  authorized unfinished work can advance until an external event or decision
  (for example integration awaiting external review, or a prerequisite outside
  the invocation's reach), return `blocked` or `await-decision`, never
  `continue`.
- `await-decision`: a saved question prevents the next dependent advance.
- `blocked`: an environmental, observed-conflict or verification prerequisite
  prevents progress; identify it and the exact recovery action.
- `fulfilled`: evidence verifies the recorded requested endpoint. For a standalone
  fixed direct or planning-only request, that endpoint is
  the request's own narrower one. For a managed stage it is the immutable Run
  endpoint, which may be later than the stage return condition. An earlier
  implementation endpoint can be fulfilled without
  implying shipment.

If an observed conflict prevents even the checkpoint write, report that failure,
the last known checkpoint and the required reconciliation rather than claiming
a newly recorded disposition. Independent authorized work may proceed only where
the unresolved decision or conflict does not affect it, within the assignment.

Illustrative returned block in a disposable fixture:

```markdown
### Current advance
Invocation: trial-20260915T120000Z-a81f
Checkpoint: trial-20260915T120000Z-a81f-02
Predecessor: trial-20260915T120000Z-a81f-01
Phase: returned
Workspace/body: /tmp/wm5-trial / HELP
Objective context: spec.md; implementation-only request; no publication
Assignment: HELP-1; settle its plan; exclude implementation;
  return when actionable or a decision blocks it
Observation: plan linked under HELP-1; implementation remains incomplete
Execution observations: no known conflicting handle; global status not exposed
Decisions: none outstanding
Continuation: continue; implement HELP-1; $orchestrate --once HELP-1
Evidence: plans/HELP-1.md
Checkpoint complete: trial-20260915T120000Z-a81f-02
```

Associated result: `continue; invocation trial-20260915T120000Z-a81f;
record public/docs/work.md; checkpoint trial-20260915T120000Z-a81f-02;
evidence public/docs/plans/HELP-1.md`.

Use `/orchestrate --once HELP-1` for the same manual continuation in Claude.
When a later invocation verifies implementation, this example's recorded endpoint
is satisfied and its result is `fulfilled`.
A subsequent request can supply `$orchestrate --once HELP-1; answer Q-1: keep
the existing output format` in Codex, or `/orchestrate --once HELP-1; answer Q-1:
keep the existing output format` in Claude. Apply the supplied request's scope
and retain the answer with Q-1's context.
