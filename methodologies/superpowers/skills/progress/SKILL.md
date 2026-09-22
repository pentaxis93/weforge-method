---
name: progress
description: Use when the caller asks for project progress, unresolved decisions, execution uncertainty or the next action without starting work.
---

# Progress

Read [weforge-superpowers](../weforge-superpowers/SKILL.md) and project instructions.
This is read-only: do not edit files, create temporary files, start workers,
implement, publish, integrate or ship. Inspect Git with `GIT_OPTIONAL_LOCKS=0`.
Do not run checks that create files, even outside the repository; suppressing
bytecode does not make a check read-only.

Report from relevant source, Git, discussion and available check, review and
delivery results. Use an existing issue, plan or other record when it helps,
checking its claims against observed facts. Neither a missing plan nor a missing
record prevents a useful report or requires scope first. Identify the work by
description, issue, patch or existing ID.

Explain concisely what is complete, what remains and what is uncertain. Distinguish
planned, implemented, integrated and shipped facts; a checkbox, passing branch
test or absent diff does not establish completion. Mention stale claims, material
repairs needing review, unresolved decisions, blockers and uncertain external
effects when they affect the answer. Report known concurrent work and observation
limits without inventing a process inventory or repairing the work.

Give a useful next action when work remains, naming its prerequisite. A command
can help when the target and scope are known; no saved command or formal stage
transition is required. Preserve any earlier endpoint if suggesting orchestrate,
whose default is shipping. Do not invent a release target. When the requested
endpoint is verified, report completion without manufacturing further work.
