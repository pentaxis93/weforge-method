---
name: progress
description: Use when the user asks for current project progress, blockers, or the next workflow command without starting work.
---

# Progress

Read [weforge-superpowers](../weforge-superpowers/SKILL.md), project instructions
and the authoritative record. This is read-only: do not create or update records,
edit files, start workers, implement, publish, integrate or ship.

Inspect enough source/Git/review/delivery evidence to distinguish recorded status
from observed facts. Report any mismatch after interruption; do not repair it in
this command. If no authoritative record exists, report that and point to scope.
Do not invent completion from a plan checkbox, passing branch test or absent diff.

Report concisely:

- Objective and selected stable unit ID, with the authoritative record link.
- Planned, implemented, integrated and shipped facts with evidence or uncertainty.
- Blockers and remaining dependency, verification or delivery work.
- One exact next command for the active harness, including unit or known target.

Select the first unfinished stage: `/scope`, `/plan-work <id>`,
`/orchestrate <id>`, `/converge <id>` or `/ship <established-target>` in Claude;
use `$` in place of `/` in Codex. If a decision or prerequisite blocks that
command, name it explicitly. Do not invent a release target. If all requested
work is finished, say so; the next status command is `/progress` or `$progress`.
