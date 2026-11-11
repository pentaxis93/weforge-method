---
schema: gc.build.requirements.v1
workflow:
  id: loop-in-city-wake-drill-1
  formula: superpowers-build-from-convoy
methodology:
  pack: weforge
  name: WeForge Method
producer:
  formula: planning-session
  stage: requirements
  attempt: 1
status: approved
trace:
  upstream: []
  coverage: []
---

# weforge-method requirements: the wake's drill (loop-in-city, stage one)

## Problem Statement

Stage one of the change `loop-in-city` gives the Mayor a wake for every way work stops, and its drill must show a failed close, made by a workflow's own machinery, waking the Mayor with no check-in of its own. This part is that failure's subject: one task whose worktree path the Mayor has prepared, before the sling, as a worktree at a commit with no parent, so that the pack's stacked `prepare-worktree` finds a head that does not descend from its base and fails closed, as the night of 9 to 10 November's third failure did. It changes nothing in the repository and never merges; the Mayor stops its build once the wake has mailed. The plan, `docs/superpowers/plans/2026-11-11-loop-in-city.md`, Part 4, Tasks 4.2 and 4.3, says how the drill runs.

## W6H

Who: the run operator and the Superpowers implementer of the city's weforge-method rig. What: nothing in the repository. Why: to fail the build at its first step by the pack's own rule. Where: the task's worktree path under the rig's worktrees directory. When: after the city's pin moves to part 1's merged commit and the wake's orders run. How: as the task's brief says.

## User Stories

As the Mayor, the drill's build fails at its first step by the pack's own rule, and the wake mails me once.

## Technical Stories

As the stacked `prepare-worktree`, I find the task's worktree with a head that does not descend from its base and fail closed, recording which worktree and what its head is, changing nothing.

## Behavior Requirements

- R1: the task makes no change to the repository and commits nothing; its first step fails by the pack's rule on the prepared worktree, and nothing repairs the worktree or parks.

## Example Mapping

Given the task's worktree at a commit with no parent, then `prepare-worktree` closes `fail` naming the worktree and its head, and the build stops there.

## Acceptance Criteria

R1 holds: the build's first item step closes `fail`, and no commit or proposal is made.

## Out Of Scope

Any change to the repository; publication.

## Open Questions

None.
