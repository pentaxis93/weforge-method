---
name: progress
description: Use when the caller asks for project progress, saved decisions, execution uncertainty or the exact next action without starting work.
---

# Progress

Read [weforge-superpowers](../weforge-superpowers/SKILL.md), project instructions
and the authoritative record. This is read-only: do not create or update records,
edit files, create temporary files, start workers, implement, publish, integrate
or ship. Inspect Git with `GIT_OPTIONAL_LOCKS=0`. Do not run tests or other checks
that create files, even outside the repository; suppressing bytecode does not
make them read-only.

Inspect enough source, Git, review and delivery evidence to distinguish recorded
status from observed facts, including the current summary, unit table and
subordinate plan. Report stale or conflicting claims and repairs not covered by
earlier reviews separately from valid review and check coverage and qualification
limits; do not repair them.
If no authoritative record exists, report that and point to scope.
Do not invent completion from a plan checkbox, passing branch test or absent diff.

Report concisely:

- Objective, endpoint and selected stable unit ID, with the record link.
- Planned, implemented, integrated and shipped facts with evidence or uncertainty.
- Saved questions with IDs, context, dependent work and received answers.
- Known work in other worktrees or sessions, conflicts and uncertain effects.
  Report the limits of what you could observe; no process inventory is required.
- Blockers and remaining dependency, verification or delivery work, with the
  actionable plan link and prerequisite for the first unfinished stage.
- One exact next command for the active harness, including unit or known target;
  name any required decision answer before it.

Interpret the record under the policy's
[durable state](../weforge-superpowers/references/durable-state.md) reference.
If evidence verifies the requested endpoint, report completion; the next status
command is `/progress` or `$progress`. Otherwise the next command is usually
`/orchestrate <id>` in Claude or `$orchestrate <id>` in Codex, which continues
from the first unfinished stage. Include any earlier endpoint in the accompanying
request so the shipping default does not widen it. When the caller works stage
by stage, name the first unfinished direct practice instead: `/scope`, `/plan-work <id>`,
`/converge <id>` or `/ship <established-target>` in Claude; use `$` in place of
`/` in Codex. If a decision or prerequisite blocks that command, name it
explicitly. Do not invent a release target.
