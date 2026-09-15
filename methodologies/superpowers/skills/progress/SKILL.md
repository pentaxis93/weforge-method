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
from observed facts. Report any mismatch after interruption; do not repair it in
this command. If no authoritative record exists, report that and point to scope.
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
- Blockers and remaining dependency, verification or delivery work.
- One exact manual next action for the active harness, including unit or known
  target, required decision answer or bounded recovery observation.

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
