---
schema: gc.build.plan.v1
workflow:
  id: parking-recovery-1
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
      hash: sha256:0d434ed6c686b9848a1028bc52616905d76a30899514c237fe19c09f380eba8d
      ids: [R1, R2, R3, R4, R5, R6, R7]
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
    - id: R7
      status: covered
---

# weforge-method implementation plan: the neutral pack (parking-recovery, part 3)

## Summary

Five tasks in one chain: the publish helper takes the worktree record, and parks and resumes; the drain's prompts, the stacked retry and the convoy review's hold; `weforge-stop`; claims are gc's, the bridge and the fragment; ADR 0023, ADR 0020's amendment, the README and delivery. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-09-parking-recovery.md` (weforge-method), Part 3.

## Current System

`assets/workflows/publish/propose.md` step 2 reads the final report's `git:<sha>` trace entries for each item's commits; `merge.md`'s terminal failure handler closes the iteration failed, so `open-pr`'s gate (`max_attempts = 1`) closes failed and the helper root after it. `assets/workflows/do-work/prepare-stacked-worktree.md` reuses an existing worktree when the base is an ancestor of its HEAD. No `prepare-review` shadow exists; the base's prompt records the implementation summary path and validates the review suffix's inputs. `gc convoy delete --force` closes a root and its steps and releases no drain reservation, and only the drain's own terminal handlers release its members' `gc.exclusive_drain_reservation`. `src/bridge.rs` runs `bd reclaim --older-than 16h` after each push. The fragment says "An expired claim is ready again through the store's reclaim or the city's hook recovery". Programs are Rust bins in `src/bin/`, called by `commands/<name>/run.sh` shims, tested against `src/bin/test_double.rs` through `tests/support/mod.rs`; prompt tests squash a prompt's text and assert phrases (`tests/publish.rs`). ADRs 0001 to 0022 are Proposed. In this city a step closed failed holds nothing, since bd's readiness counts any closed blocker; a step in bd's `blocked` status holds its dependants, its scope check, loop and finalizer, and nothing in gc reopens it.

## Proposed Implementation

1. Task 3.1 (R1, R2): `propose.md`, `merge.md`, `tests/publish.rs`; commit `Take a build's commits from each item's worktree record, and park the publish helper rather than end it`.
2. Task 3.2 (R3, R4): `prepare-stacked-worktree.md`, new `build-from-convoy-base/prepare-review.md`, `tests/do_work.rs`, `tests/publish.rs` (the `refs/` rule), new `tests/convoy_review.rs`; commit `Keep a parked task's work at a ref when its retry starts from the base, and hold the convoy review on a failed drain`.
3. Task 3.3 (R5): `src/stop.rs`, `src/bin/stop.rs`, `Cargo.toml`, `src/lib.rs`, `commands/stop/`, `tests/stop.rs`; commit `Add weforge-stop, which closes a build with its publish helper and item workflows and releases its tasks`.
4. Task 3.4 (R6): `src/bridge.rs`, `tests/bridge.rs`, `src/bin/test_double.rs`, the fragment, `tests/fragment.rs`; commit `Leave claims to gc: the bridge reclaims nothing, and the Mayor's fragment resumes parks and checks the chain`.
5. Task 3.5 (R7): ADR 0023, ADR 0020, `README.md`, `docs/delivery.md`; commit `Record that a failure outside the code parks the work and resumes in place, and describe weforge-stop and the bridge`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |
| R6 | covered |
| R7 | covered |

## Final Report

This build publishes through the pack the city pins at its sling, whose `propose` reads each item's commits from the final report's trace entries whose `path` is `git:<sha>`. So the final report's `trace.upstream`, after the entries for the build inputs and reviews, lists one entry per convoy item in convoy order: `path: git:<the item's head>` and `hash: git:<the item's head>`, the head being `git -C <work_dir> rev-parse HEAD` for the `work_dir` its source anchor records, a full 40-character commit, with `ids` the item's requirement IDs from `tasks.md`. Record nothing else differently.

## Non-Goals

No change to `weforge-forge`, the merged check, the hand, the channel or the watchdog; no change to the integration pack or to any upstream file; no new crate.

## Verification

Task 3.1: `cargo test --test publish --test merged`. Task 3.2: `cargo test --test do_work --test publish --test convoy_review`. Task 3.3: `cargo test --test stop`. Task 3.4: `cargo test --test bridge --test bridge_dolt --test order --test fragment`. Task 3.5: `cargo test --test links --test pack --test skills`, then `nix flake check` detached with its log under `/var/mnt/scratch/parking-recovery/`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`. Preflight: `nix flake check`. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR=/var/mnt/scratch/parking-recovery/target`.
