# WM-16 source implementation note

Source-only implementation, 2026-09-19. This record does not claim fresh
installed-session qualification, Babbie integration, publication, or human
usability testing.

The bridge owns guarded, bridge-local checkpoint generation: a live managed
invocation, expected digest/recheck, pre-write candidate validation, atomic
replacement and exact-byte readback are required. A first managed checkpoint can
seed a record with no current block; a complete legacy standalone predecessor is
retained as history, while incomplete or ambiguous blocks are refused. Semantic
notes are one strict object of five single-line-string arrays. `submit` remains a
read-only result exchange. Runtime stage/worker environment context is explicit,
and optional progress emits only safe stderr observations while final machine
output remains stdout JSON.

## Diagnostic basis

The retained diagnostic summary is that historical investigation found
contradictory explanations of named Run entry and that a later fixture assessment
found gaps around prepared checkpoints, inherited managed review context, state
guidance and progress. These are historical diagnostic inputs, not claims about
the installed source or human usability. The coordinator's durable recovery
assessment then reproduced the remaining source gaps: first-use and legacy
checkpoint refusal, non-object notes accepting U+2028 structure, erased
standalone worker role, direct dispatch missing inherited context, incomplete
reader guidance and fixtures accidentally inheriting the outer stage context.

## Recovery assessment and repair

An independently routed managed established/high assessment (worker
`bf037b54-e806-4c02-b6ba-07f8b7462351`) inspected HEAD `99c4c06` against the
whole accepted plan. It found the recovery gaps above and judged the existing
bridge/parser, adapter/dispatch and supervisor seams still simplest sufficient;
no checkpoint framework or second dispatcher is warranted. This recovery repairs
those findings by accepting absent and complete standalone predecessors, enforcing
strict `--notes` validation before any write, comparing exact readback bytes,
retaining `WEFORGE_ROLE=worker` for standalone workers, sharing context resolution
between CLI and dispatch API, isolating fixture runtime context, and expanding the
root and integration reader path. The route/request/result/process artifacts are
retained under the active invocation rather than treated as delivery evidence.

## Verification boundary

## Review repair disposition

The scoped independent source review recorded five P0 findings. All are repaired
in this source worktree; this is a repair disposition, not integration or delivery
acceptance.

1. Checkpoint replacement now finds the same fence-aware complete block that the
   parser validates, and rejects a predecessor missing its runtime identity,
   phase or assignment fields.
2. Replacement applies the existing destination mode to its temporary file and
   rereads the source bytes after candidate fsync, immediately before rename, so
   a cooperating edit is refused rather than overwritten.
3. A role-less `WEFORGE_INVOCATION` is invalid. Bridge checkpoint and submit
   commands require a matching stage context when one is inherited; a stage
   cannot submit another invocation's result.
4. Detached `--progress` waits now observe committed status periodically and
   report route, status, elapsed time and the run log directory to stderr.
   Progress-sink failures are ignored and stdout remains the one final JSON
   document.
5. Both stage adapters and the runtime reference explicitly require bridge
   `prepared`, consequential `in-progress`, and `returned` checkpoints, with
   readback before submission.

Regression coverage directly exercises absent and standalone predecessors,
fenced-marker preservation, incomplete predecessors, strict notes including
Unicode line separators, mode preservation, the pre-rename cooperating-edit race,
all three generated phases, exact readback, role-less and mismatched contexts,
worker-context scrubbing, direct API context refusal, adapter/reference checkpoint
instructions, live detached progress, and a broken stderr sink. Fixtures clear
outer managed context only for the standalone coordinator they create; dedicated
worker tests retain and verify the real guards. The work preserves existing
protocol, request and receipt formats and the bridge's no-runner-import boundary.

## Checks recorded 2026-09-19

- `python3 -m unittest discover -s runtime/checks -p 'test_method_boundary.py'`
  — 54 passed under an explicit stage-role fixture environment.
- `python3 -m unittest discover -s runtime/checks -p 'test_supervisor.py'` — 8
  passed.
- `python3 methodologies/superpowers/checks/check.py` — passed: 1 Codex harness
  skill, 8 local links, 10 skill definitions/116 links, 7 policy payload files,
  Codex harness/resolver behavior, and 16 declared runtime distribution files.
- `env -u WEFORGE_INVOCATION WEFORGE_ROLE=stage python3 -m unittest discover -s runtime/checks -p 'test_*.py'`
  — 352 passed. The fixture explicitly owns this stage role; a delegated worker
  role is correctly refused from controlling its caller's run.

Live Babbie, installation, candidate lifecycle, integration, and shipping checks
were deliberately not run.

## Independent review

The first managed established/high source-completeness assessment (worker
`bf037b54-e806-4c02-b6ba-07f8b7462351`) found the recovery gaps. A managed
specified/high coherent review then found an explicit-invocation API ownership
bypass, malformed bridge input handling, one runtime-guide contradiction and
stale evidence counts; its fresh-reader walkthrough accepted the entry and
guidance path subject to those repairs. The managed specified/medium re-review
(worker `13f7a911-f8c3-438b-b469-566faffcf95e`) inspected the resulting current
source and documentation, found no blocking or important defect, and accepted
the first-use/strict-notes, worker-context and fresh-reader paths. All route,
request, result and process evidence is retained under the active invocation.
These reviews are source/documentation assessment by agents, not human-usability,
live lifecycle, integration or delivery evidence.

## Checkpoint-help and guidance recovery

The concrete recovery from the interrupted qualification is deliberately small:
`checkpoint --help` now names the ordered phases, all five strict semantic-note
arrays, and an inline JSON example generated from the bridge's own constants.
The runtime reference resolves the bridge below the installed
`weforge-superpowers/references/` directory, and both lifecycle prompts require
that installed reference and its help before a stage writes its first checkpoint.
The root README now gives a fresh reader concrete continue/resume, explicit-stop,
and saved-answer-by-ID examples, and distinguishes a real blocker from recorded
running or ownership-barred activity.

Managed specified/high reviewer `d8ce2658-f529-4ee9-92af-01ba3a7e2b2a` accepted
the exact uncommitted repair for private candidate freeze. Its retained result,
route, request, and observation are under
`/var/lib/orca/.cache/weforge/wm16/source-review.ShETuB/output/`. It found no
scope breach and no blocking or important defect; its only P2 finding was the
stale 53/351 count above, corrected here to the observed 54/352. The reviewer
also confirmed that this is source/documentation review, not proof of human
usability, fresh lifecycle behavior, integration, or delivery.
