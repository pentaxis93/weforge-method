---
schema: gc.build.plan.v1
workflow:
  id: superpowers-integration-1
  formula: build-from-convoy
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
      hash: sha256:c840d932cd806cccb087ff941247ec4760a30ed01eac2644bd9798d564c696f0
      ids: [R1, R2, R3, R4, R5, R6, R7, R8]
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
    - id: R8
      status: covered
---

# weforge-method implementation plan: the neutral root and the Superpowers integration pack (superpowers-integration, parts 1 and 2)

## Summary

Eight tasks in one chain: the root pins its `do-work` copy by digest; the Mayor's fragment takes the continuation from the city; ADR 0022 and the records it changes; the root's documents; the integration pack with its check-path shadow; the continuation formula; the integration pack's doctor check; the prepared contributions. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-08-superpowers-integration.md` (weforge-method), Parts 1 and 2.

## Current System

The root's `pack.toml` imports `superpowers` from gascity-packs at `0b0d962`, and `tests/pack.rs` and `tests/do_work.rs` pin that import, the latter reading the `do-work` copy's commit from it. `formulas/do-work.toml` is gascity's `do-work` with its `prepare-worktree` prompt's path changed, under a header naming the commit. The Mayor's fragment slings `--on build-from-convoy`, pinned by `tests/fragment.rs`. ADRs 0001 to 0021 are Proposed; ADR 0019 keeps `methodologies/superpowers/` as material, which is ten files the retired loader read. The crate's tests read the tree under `CARGO_MANIFEST_DIR`, run in `nix flake check` with `--include-ignored`, and use `tests/support/mod.rs`'s harness with the test double for `gc`; the root's doctor check `doctor/formulas-win/run.sh` is the model for a doctor check. The plan's spike settled: a `file://` subdirectory import is `file://<checkout>//<dir>` at the same commit; bound as `weforge-superpowers` the integration pack sorts above `superpowers` and its copies win; the compiled continuation drains `superpowers-development`, expands `superpowers-code-review` and routes `finalize` to `superpowers.finisher`; the shadow's check paths compile to gascity's scripts; and the four copies' pristine digests.

## Proposed Implementation

1. Task 1.1 (R1): `upstream.toml`, the copy's header, `tests/upstream.rs`, `tests/do_work.rs`; commit `Pin the pack's do-work copy by digest in a record of its own`.
2. Task 1.2 (R2): the fragment and `tests/fragment.rs`; commit `Take the continuation formula's name from the city's prompt in the Mayor's fragment`.
3. Task 1.3 (R3): ADR 0022 and nine amendment lines, ADR 0019's paragraph; commit `Record that the WeForge pack names no methodology, and that a methodology's integration is a pack beside it`.
4. Task 1.4 (R4): `README.md`, `docs/roadmap.md`, `skills/README.md`, `AGENTS.md`, `docs/delivery.md`; commit `Describe the WeForge pack as naming no methodology`.
5. Task 2.1 (R5): the root's import removed and `tests/pack.rs`; the material removed; the integration pack's `pack.toml`, `upstream.toml`, `README.md` and four copies; `tests/superpowers_pack.rs`, `tests/upstream.rs`; commit `Found the Superpowers integration pack in place of the material, and drop the root's Superpowers import`.
6. Task 2.2 (R6): `methodologies/superpowers/formulas/superpowers-build-from-convoy.formula.toml` and its tests; commit `Add superpowers-build-from-convoy, the Superpowers continuation from a convoy`.
7. Task 2.3 (R7): `methodologies/superpowers/doctor/formulas-win/`, `tests/superpowers_doctor.rs`; commit `Check in every rig that the Superpowers integration's formulas win`.
8. Task 2.4 (R8): `docs/upstream/` and its two documents, the pointers in `docs/delivery.md` and the integration's README; commit `Prepare the Superpowers integration's two upstream contributions, and list the older proposals`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |
| R6 | covered |
| R7 | covered |
| R8 | covered |

## Non-Goals

No change to the pack's programs, `publish`, its pointers, the bridge, the hand, the channel or the watchdog; no prompt copied into the integration pack; nothing filed upstream; the city's configuration is part 3's.

## Verification

Task 1.1: `cargo test --test upstream --test do_work`. Task 1.2: `cargo test --test fragment`. Task 1.3: `cargo test --test links` and the record checks its brief names. Task 1.4: `cargo test --test links --test skills --test pack` and its grep. Task 2.1: `cargo test --test superpowers_pack --test upstream --test pack --test links` and `gc lint methodologies/superpowers`. Task 2.2: `cargo test --test superpowers_pack` and `gc lint methodologies/superpowers`. Task 2.3: `cargo test --test superpowers_doctor --test doctor`. Task 2.4: `cargo test --test links` and its grep. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` where code changed. Preflight: `nix flake check` on the assembled tree. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR=/var/mnt/scratch/superpowers-integration/target`.
