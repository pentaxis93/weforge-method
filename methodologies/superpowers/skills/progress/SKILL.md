---
name: progress
description: Use when the caller asks for project progress, an advance checkpoint, saved decisions, execution uncertainty or the exact next action without starting work.
---

# Progress

Read [weforge-superpowers](../weforge-superpowers/SKILL.md), project instructions
and the authoritative record. This is read-only: do not create or update records,
edit files, create temporary files, start workers, implement, publish, integrate
or ship. Inspect Git with `GIT_OPTIONAL_LOCKS=0`. Do not run tests or other checks
that create files, even outside the repository; suppressing bytecode does not
make them read-only. Do not perform the policy's record replacement procedure.

Inspect enough source/Git/review/delivery evidence to distinguish recorded status
from observed facts, including the current summary, unit table and subordinate
plan. Report stale or conflicting claims and later uncovered repairs separately
from dated review/check coverage and qualification limits; do not repair them.
If no authoritative record exists, report that and point to scope.
Do not invent completion from a plan checkbox, passing branch test or absent diff.

Report concisely:

- Objective, carried endpoint and selected stable unit ID, with the record link.
- Planned, implemented, integrated and shipped facts with evidence or uncertainty.
- Current invocation/checkpoint IDs, phase, assignment and return condition when
  present. Check the block's matching completion marker; report missing markers
  or mismatched results as uncertainty, without repairing them or inventing IDs.
- Last returned disposition and reason when available, distinguishing it from a
  newer prepared or in-progress attempt. A complete write does not establish
  completed work.
- Saved questions with IDs, context, dependent work and received answers.
- Known coordinator/worker observations, conflicts and uncertain effects. Report
  the limits of exposed status; no global process inventory is required.
- Blockers and remaining dependency, verification or delivery work, with the
  actionable plan link and prerequisite for the first unfinished stage.
- One exact next command for the active harness, including unit or known target;
  name any required decision answer or bounded recovery observation before it.

For an objective advance, interpret the checkpoint using the policy's
[advance state contract](../weforge-superpowers/references/advance-state.md#objective-context).
If evidence verifies the carried endpoint, report completion; the next status
command is `/progress` or `$progress`.
An actionable continuation uses `/orchestrate --once <id>` in Claude or
`$orchestrate --once <id>` in Codex. If a saved question or specific conflict
prevents it, give the answer/handoff or status observation needed first. Missing
or stale results require reconciliation; final prose or exit status is insufficient.

For direct practice work, select the first unfinished stage: `/scope`,
`/plan-work <id>`, `/orchestrate <id>`, `/converge <id>` or
`/ship <established-target>` in Claude;
use `$` in place of `/` in Codex. If a decision or prerequisite blocks that
command, name it explicitly. Do not invent a release target. If all requested
work is finished, say so; the next status command is `/progress` or `$progress`.

## Runtime-enabled checkouts

If the environment supplies the `weforge-run` runtime, discover its operational
records instead of remembering a path, following
[runtime coordination](../weforge-superpowers/references/runtime.md):

```sh
git rev-parse --absolute-git-dir
weforge-run inspect --workspace "$PWD" --body BODY --json
```

This stays read-only, like everything else in this command: create no directory,
lock, socket, repair state or bytecode. Invoke any inspection helper so it writes
no bytecode (`python3 -B`, with `sys.dont_write_bytecode` set on entry).

Report `execution_status` together with `unresolved_attempt` and `next_command`,
not the status alone. Treat `status_stale` with `recorded_execution_status` as a
status the cold path has not repaired yet, not as a live invocation, and say so.
Name `attempts[].reconciles` when a run has spent its single reconciliation.

Then give the exact next command for the observed state: the `resume` with
`--answers` after a saved decision, the `resume` that clears an explicit stop,
the new `start` an exhausted allowance requires, or the specific terminal
observation an unresolved worker handle needs before any affected work. If no
operational records exist for the body, say that it has no runtime participation
and give the sequential command instead.
