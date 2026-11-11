---
schema: gc.build.plan.v1
workflow:
  id: loop-in-city-wake-drill-1
  formula: superpowers-build-from-convoy
methodology:
  pack: weforge
  name: WeForge Method
producer:
  formula: planning-session
  stage: plan
  attempt: 1
status: approved
trace:
  upstream:
    - path: requirements.md
      hash: sha256:65174e7608fe42ab5837432269c77ed51e576cf0300bd49ef424f2f9c9f976f8
      ids: [R1]
  coverage:
    - id: R1
      status: covered
---

# weforge-method implementation plan: the wake's drill (loop-in-city, stage one)

## Summary

One task: leave the repository as it is. Its bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-11-loop-in-city.md` (weforge-method), Part 4, Task 4.2.

## Current System

The pack's `do-work` replaces `prepare-worktree` with the stacked prompt, which makes or reuses `$(pwd)/worktrees/<source anchor id>`; an existing worktree whose head does not descend from the base fails closed, changing nothing in it. The Mayor makes the task's worktree path such a worktree before the sling.

## Proposed Implementation

1. The task (R1): no file; no commit.

| ID | Status |
| --- | --- |
| R1 | covered |

## Non-Goals

Any change to the repository, a review, a publication.

## Verification

None runs: the build fails at its first item step by the pack's rule.
