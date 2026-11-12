---
schema: gc.build.requirements.v1
workflow:
  id: clean-close-5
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

# weforge-method requirements: the callers (clean-close, part 5)

## Problem Statement

The change `clean-close` makes the step that confirms a merge remove what the work left, by the pack's `weforge-close`, which part 1 built and parts 2 and 3 delivered to Babbie, and makes the city's pin follow the pack by the `pin` order. This part brings the callers to it: publish proposes the stacked worktree's last head instead of assembling a second copy, which created some of the leftovers; the merge step only confirms the merge; the pointers close the build as their last act; `ship`, the hand's prompt and the `radicle` skill end a hand's work with `close hand`; the Mayor's fragment carries the closure and no longer moves the pin; and the help and documents describe the pack as it is. The spec is `docs/superpowers/specs/2026-11-12-clean-close-design.md`; the plan, `docs/superpowers/plans/2026-11-12-clean-close.md`, Part 5, carries each task's complete brief into its bead.

## W6H

Who: the city's Superpowers implementer per task. What: `assets/workflows/publish/propose.md` and `merge.md`, the two publish pointers, `skills/ship/SKILL.md`, `skills/radicle/SKILL.md`, `agents/hand/prompt.template.md`, the Mayor's fragment, the `move-parts` help, the bridge order's comment, the README, `docs/delivery.md` and the roadmap, with their tests. Why: so that every merge, a dispatched part's or a hand's, ends with the close, and publish makes one tree for a part. Where: the pack's prompts, skills, fragment and documents. When: after part 4 has moved the pin and run the sweep. How: as the five briefs say, in one chain, the prompt tests squashing the text.

## User Stories

As the Mayor, every merge of a part or a hand ends with nothing left of it, and my instructions say who closes what and that the pin follows by itself.

As a hand that ships its own work, I mail my outcome and then run `close hand`.

## Technical Stories

As publish's `push`, I propose the last item's head from a detached delivery worktree, rebase only there and only when the target moved, and keep no copy.

As a publish pointer, I run `close build` after the confirmed merge and record what it printed, and its failure never fails me.

## Behavior Requirements

- R1: Publish's `push` checks the chain of the items' records, makes the delivery worktree detached at the last item's head with no branch, rebases inside it only when the forge's default branch moved past the first item's base, commits the evidence last, runs the checks there, and replaces a rebuilt delivery worktree instead of keeping it; the cherry-pick, the item-commit list, the delivery branch, the preserved assembly and the same-session paragraphs are gone. `open-pr` confirms and records the merge and neither closes the part nor removes the worktree.
- R2: Each publish pointer, on its success path after copying the helper's records, runs `gc weforge-method close build <build root>` and records its output and status on the build root; a failure of it never changes the step's passing close.
- R3: `ship` ends with `gc weforge-method close hand` after delivery or the merge, a hand shipping its own work mailing its outcome first; the hand's prompt says how a hand ends and to work from `pwd -P`; the `radicle` skill names `close hand --discard` for a hand's patch decided against.
- R4: The Mayor's fragment carries the merge form ending with `close hand`, the discard on a recorded decision, publish closing a merged part and whoever closes a left-open part's last task closing the part, the pin following the pack with its waiting and failed tasks and its route audit, the sweep after `gc rig remove`, and the `left-behind` check before a change's epic closes; it no longer moves the pin.
- R5: The `move-parts` help and the bridge order's comment describe the pack as it is, and one test keeps `gascity-pilot` out of every prompt, help file, order and check help.
- R6: The README, `docs/delivery.md` and the roadmap describe `weforge-close`, `weforge-pin`, `delete-ref` and `branches`, the `pin` order and its rule with the programs' paths, the two checks and a rig's removal.

## Example Mapping

Given a part of three stacked items and an unmoved target, then `push` proposes the third item's head plus the evidence commit, from a detached worktree, with no cherry-pick. Given a moved target, then it rebases in the delivery worktree and the items' worktrees are untouched. Given a confirmed merge, then the pointer runs `close build` and records `weforge.close.output`; given `close build` exiting 1, then the pointer still closes passing. Given the fragment, then it holds `close hand`, `--discard`, `close sweep` and `left-behind` and no instruction to move the pin.

## Acceptance Criteria

R1 to R6 hold under the tests the briefs name, each written to fail before its change; `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the proposed tree at the preflight.

## Out Of Scope

The programs (part 1); the pointer's wait on `gc session wait`, which stays as it is; the GitHub adapter's edits to the same prompts, applied by its own plan to the text this part leaves; the city's and weforge-commons' documents (parts 6 and 7); any upstream change.

## Open Questions

None.
