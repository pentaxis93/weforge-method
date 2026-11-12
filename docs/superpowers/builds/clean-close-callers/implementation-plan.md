---
schema: gc.build.plan.v1
workflow:
  id: clean-close-5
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
      hash: sha256:fdbbaa8ac893581e0484d8f1a1e85c75684e3ec5a6f3875d26586896f8eb0455
      ids: [R1, R2, R3, R4, R5, R6]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
    - id: R3
      status: covered
    - id: R4
      status: covered
    - id: R5
      status: covered
    - id: R6
      status: covered
---

# weforge-method implementation plan: the callers (clean-close, part 5)

## Summary

Five tasks in one chain: `push` re-poured; the merge step confirming and the pointers closing the build; `ship`, the hand's prompt and the `radicle` skill; the fragment; the help, the order's comment and the documents. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-12-clean-close.md` (weforge-method), Part 5, with the plan's Global Constraints and Decisions.

## Current System

Publish's `push` (`assets/workflows/publish/propose.md`) assembles a second copy of the part by cherry-picking each item's commits onto a new branch `publish-<helper root id>` in a new worktree, records `weforge.publish.item_commits`, and preserves an earlier assembly by renaming it; it carries two paragraphs on an unqualified `one-proposal=same-session` mode. `open-pr` (`merge.md`) closes the part when no task is open and removes the delivery worktree and branch. The pointers (`assets/workflows/build-base/publish.md`, `build-from-review-base/publish.md`) launch the helper, wait for it and copy its records. `ship` removes a patch's worktree and branch by hand; the `radicle` skill does the same for a patch decided against; the hand's prompt says nothing of how a hand ends. The fragment tells the Mayor that publish closes the part and does not name `close`, and the route audit's three acts are the Mayor's. The `move-parts` help and the bridge order's comment name the pilot. Prompt, skill and fragment tests squash the text and assert phrases (`tests/publish.rs`, `tests/skills.rs`, `tests/hand.rs`, `tests/fragment.rs`).

## Proposed Implementation

1. Task 5.1 (R1): `assets/workflows/publish/propose.md`, `tests/publish.rs`; commit `Propose the stacked worktree's last head in publish, and keep no assembled copy`.
2. Task 5.2 (R1, R2): `assets/workflows/publish/merge.md`, `assets/workflows/build-base/publish.md`, `assets/workflows/build-from-review-base/publish.md`, `tests/publish.rs`; commit `Have the publish pointers close the build after a confirmed merge, and leave the merge step to confirm it`.
3. Task 5.3 (R3): `skills/ship/SKILL.md`, `agents/hand/prompt.template.md`, `skills/radicle/SKILL.md`, `tests/skills.rs`, `tests/hand.rs`; commit `End a hand's work with close hand in ship, the hand's prompt and the radicle skill`.
4. Task 5.4 (R4): `template-fragments/weforge-method-mayor.template.md`, `tests/fragment.rs`; commit `Write the closure above the part, the discard and the pin's order into the Mayor's fragment`.
5. Task 5.5 (R5, R6): `commands/move-parts/help.md`, `orders/bridge.toml`, `tests/do_work.rs`, a framing test, `README.md`, `docs/delivery.md`, `docs/roadmap.md`; commit `Describe the close and the pin's order in the README, the delivery procedure and the roadmap, and keep the pilot out of runtime text`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |
| R6 | covered |

## Non-Goals

No change to the programs; no change to the pointer's wait; no change to publish's parks, evidence or recovery beyond what the briefs name; no GitHub adapter text.

## Verification

Task 5.1: `cargo test --test publish`. Task 5.2: `cargo test --test publish`. Task 5.3: `cargo test --test skills --test hand --test links`. Task 5.4: `cargo test --test fragment`. Task 5.5: `cargo test --test links --test pack --test fragment`, then `nix flake check` detached with its log under `/var/mnt/scratch/clean-close/`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`, and each new test seen failing before its change. Preflight: `nix flake check`. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR=/var/mnt/scratch/clean-close/target`.
