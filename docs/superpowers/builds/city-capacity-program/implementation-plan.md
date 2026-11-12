---
schema: gc.build.plan.v1
workflow:
  id: city-capacity-1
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
      hash: sha256:280327a1e16894d81d143cf075b0d83eeb9032164238422bc61fbdee475eec35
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

# weforge-method implementation plan: the program (city-capacity, part 1)

## Summary

Eight tasks in one chain: the table and the readings file; the readers, `meter` and its order; the burn; the pipeline from the stores, with the wake's resolution shared; `route` with the routes file and the proofs; `card`; `models` and its check; the two records and the documents. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-12-city-capacity.md` (weforge-method), Part 1, with the plan's Global Constraints and Decisions.

## Current System

The crate builds eleven programs (thirteen where clean close's part 1 has landed) from `src/bin/`, each run with an explicit environment through `src/process.rs`; `src/channel/carrier.rs` reaches HTTPS with `curl --config -` so that a credential is never an argument. `src/wake.rs` resolves a workflow step to its build root and a build to its change's slug. The pack's orders are TOML files under `orders/` checked by `tests/order.rs`, its commands shims under `commands/`, its checks under `doctor/` checked by `tests/doctor.rs`. Tests run programs against `src/bin/test_double.rs` in answers mode, which reads `curl --config -`. `toml` is a dev-dependency. `tests/pack.rs` requires every installed program in the README's and `docs/delivery.md`'s lists.

## Proposed Implementation

1. Task 1.1 (R1): `src/capacity.rs`, `src/capacity/table.rs`, `src/capacity/readings.rs`, `src/bin/capacity.rs`, `Cargo.toml`, `src/lib.rs`, the program lists; commit `Add weforge-capacity with the city's capacity table and its readings file`.
2. Task 1.2 (R2): `src/capacity/readers.rs`, `src/capacity/meter.rs`, `orders/capacity-meter.toml`, `tests/capacity_meter.rs`, `tests/order.rs`; commit `Record every provider's gauges hourly with weforge-capacity meter and its order`.
3. Task 1.3 (R3): `src/capacity/burn.rs`; commit `Work each meter's burn from its readings by the window's rate and the last day's`.
4. Task 1.4 (R4): `src/workflow.rs`, `src/wake.rs`, `src/capacity/pipeline.rs`, `tests/capacity_pipeline.rs`, fixtures; commit `Read the pipeline, each line's progress and the limits from every scope, sharing the wake's resolution of a build's change`.
5. Task 1.5 (R5): `src/capacity/routes.rs`, `commands/route/`, `tests/capacity_route.rs`; commit `Add weforge-capacity route, which moves a group within its range to a proven model and runs a proof, run as gc weforge-method route`.
6. Task 1.6 (R6): `src/capacity/card.rs`, `commands/capacity/`, `tests/capacity_card.rs`; commit `Add weforge-capacity card, which prints the capacity card from the stores, the readings and the routes, run as gc weforge-method capacity`.
7. Task 1.7 (R7): `src/capacity/models.rs`, `doctor/models-current/`, `tests/capacity_models.rs`, `tests/doctor.rs`; commit `Add the models-current check, which warns when a provider offers a newer model than the city's table names`.
8. Task 1.8 (R8): two records, ADR 0024's amendment line, `README.md`, `docs/delivery.md`, `docs/roadmap.md`; commit `Record that a city's capacity is its subscriptions' burn and that a route's proof belongs to a pair, and describe weforge-capacity`.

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

No change to the fragment, the hand's prompt or any formula; no change to the wake's behaviour; no city configuration; no controller acting on the burn; no new crate.

## Verification

Task 1.1: `cargo test --test capacity_table --test pack`. Task 1.2: `cargo test --test capacity_meter --test order`. Task 1.3: `cargo test --lib capacity::burn`. Task 1.4: `cargo test --test capacity_pipeline --test wake`. Task 1.5: `cargo test --test capacity_route`. Task 1.6: `cargo test --test capacity_card`. Task 1.7: `cargo test --test capacity_models --test doctor`. Task 1.8: `cargo test --test links --test pack`, then `nix flake check` detached with its log under `/var/mnt/scratch/city-capacity/`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`, and each new test seen failing before its change. Preflight: `nix flake check`. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR=/var/mnt/scratch/city-capacity/target`.
