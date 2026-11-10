---
schema: gc.build.requirements.v1
workflow:
  id: parking-recovery-1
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

# weforge-method requirements: the neutral pack (parking-recovery, part 3)

## Problem Statement

The city's loop wastes work and cannot finish when something outside the code fails. A lane on a host that cannot build iterates its review; a failed drain still runs the convoy review; a failed item has no resume but a new run; closing a build's root leaves its item workflows alive, and a forced delete leaves every task reserved to the closed drain, so a re-sling's drain refuses it; publish refuses a valid build because it reads an item's commits only from `git:<sha>` trace entries, which no producer writes; a refused or failed merge has no way back; the bridge silently reclaims claims; and the Mayor's fragment does not say that a part's tasks must form one chain or what to do with a session that never started. The change `parking-recovery` makes the loop park instead of iterate, stop instead of run on, resume instead of restart, and finish instead of refuse. This part is the WeForge pack's share, methodology-neutral. The spec is `docs/superpowers/specs/2026-11-09-parking-recovery-design.md`; the plan, `docs/superpowers/plans/2026-11-09-parking-recovery.md`, Part 3, carries each task's complete brief into its bead. A park, everywhere in this part, is the step held in bd's `blocked` status with `gc.work_outcome=blocked` and a reason, its assignee cleared and one mail to the Mayor; it is never a close.

## W6H

Who: the city's Superpowers implementer per task. What: the publish helper's `propose.md` and `merge.md`; the stacked `prepare-worktree` prompt; a new `assets/workflows/build-from-convoy-base/prepare-review.md`; a new program `weforge-stop` with its command; the bridge; the Mayor's fragment; ADR 0023 and ADR 0020; the README and `docs/delivery.md`; their tests. Why: so that a valid build publishes, a parked merge resumes, a retried task starts from its base, a failed drain holds before review, a build stops whole, and claims are gc's alone. Where: the pack's root. When: after part 2's deploy of a gc carrying #7497. How: as the five briefs say, in one chain, test first.

## User Stories

As the Mayor, a park's mail names the rig, task, step and reason, and one `gc bd update` resumes it in place.

As the Mayor, `gc weforge-method stop <build root>` closes a build, its publish helper and its item workflows, releases the tasks from its drain, and leaves the tasks and convoy for a re-sling.

## Technical Stories

As the publish helper, I take each item's commits from its source anchor's `work_dir` and `weforge.worktree.base`, whatever the traces say.

## Behavior Requirements

- R1: `propose.md` takes each convoy item's own commits as `git -C <work_dir> rev-list --reverse <base>..HEAD` from its source anchor's record, fails with `worktree_record_missing`, `worktree_missing`, `base_not_ancestor`, `empty_range` or `stack_mismatch`, and checks any `git:<sha>` trace entry against the commits found (`trace_disagrees`).
- R2: the publish helper parks rather than ends: a terminal failure of `push` or of `open-pr`'s iteration sets that bead `blocked` with `gc.work_outcome=blocked`, a reason and no assignee, records `gc.build.publish_status=parked` on the helper root and mails the Mayor once; a resume merges at most once per `weforge.publish.resumed_at`, and `push` updates the same proposal with `weforge-forge propose --id` when the target moved.
- R3: the stacked `prepare-worktree` reuses a worktree only when its HEAD is the base and its tree is clean; otherwise it keeps the worktree's commits and uncommitted state at `refs/weforge/parked/<source anchor id>/<UTC>`, records it on the source anchor and resets to the base.
- R4: `assets/workflows/build-from-convoy-base/prepare-review.md` does the base's duties on a passing drain, and on a failed one records the failed items on the build root, mails the Mayor once and holds the step `blocked`, running no review.
- R5: `weforge-stop <build-root> [--rig <rig>] [--city <path>]`, run as `gc weforge-method stop`, deletes with `gc convoy delete --force` the build root, then the open helper root, then the open item roots in reverse manifest order, sweeps what is left open, releases each task's `gc.exclusive_drain_reservation` that names the drain it closed and touches the tasks and the input convoy in no other way, prints `closed:`, `left:`, `released:` and `session:` lines, and exits 0, 1 or 2.
- R6: the bridge runs no `bd reclaim`; the Mayor's fragment names gc's orphan sweep and lease recovery, gives the resume rule with its one command, the chain constraint and the never-started session.
- R7: ADR 0023 is in the series and amends ADR 0020; the README and `docs/delivery.md` describe the park, `weforge-stop` and eight programs.

## Example Mapping

Given a stacked item whose base differs from its blocker's HEAD, then propose fails `stack_mismatch`. Given an item whose `work_dir` HEAD equals its base, then propose fails `empty_range`. Given `open-pr` refused as `target-moved`, then its iteration is `blocked`, the helper root says `parked`, and the gate has not closed. Given a parked task's worktree holding an uncommitted test, then the retry records it at a parked ref and starts from the base. Given a build with three item roots, then `weforge-stop` deletes the root, the helper, item 3, item 2, item 1, in that order. Given a task reserved to the stopped drain and one reserved to another, then `weforge-stop` releases the first and leaves the second.

## Acceptance Criteria

R1 to R7 hold; each task's tests, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the assembled tree at the preflight.

## Out Of Scope

The integration pack's parking paragraph (part 4); the gc build and its deploy (parts 1, 2); delivering `weforge-stop` to Babbie (part 5); the city's pin and record (part 6); the drill (part 7); any upstream change or contribution.

## Open Questions

None.
