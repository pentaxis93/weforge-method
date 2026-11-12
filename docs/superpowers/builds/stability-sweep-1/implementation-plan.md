---
schema: gc.build.plan.v1
workflow:
  id: stability-sweep-1-1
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
      hash: sha256:befd42c063138b35c820b4febcde02d28d3c593b7f0f18238daa97d87a2050e4
      ids: [R1, R2, R3]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
    - id: R3
      status: covered
---

# weforge-method implementation plan: the watchdog, the wake and the hubs (stability-sweep-1, part 1)

## Summary

Three tasks in one chain: the watchdog's read bound and run budget; the wake's sweep reading each scope once; the bridge owning its hubs' maintenance. Each task's bead carries its complete brief from the change's plan, the city repository's `docs/superpowers/plans/2026-11-12-stability-sweep-1.md`, Part 1, with the plan's Global Constraints and Decisions.

## Current System

`src/watchdog.rs` bounds each `gc` read by `READ_BOUND` (20 s) and the store's by `STORE_BOUND` (60 s) within `BUDGET` (100 s) less `PING_RESERVE` (30 s), under `orders/watchdog.toml`'s `timeout = "2m"`; a read that runs out fails its condition, and any failed condition pings `/fail`. `src/wake.rs`'s `sweep` lists the city's scope and each other rig once per status, `open`, `in_progress` and `blocked`, and concatenates the rows. `src/bridge.rs` publishes each scope with `CALL DOLT_PUSH('origin', 'main')` through `bd sql`, then fetches the hub's Dolt ref into the scope's root; its hubs are bare repositories under `~/.local/share/weforge/beads/` (`hub.git`, `hubs/<rig>.git`) with git's defaults, so receive and maintenance repack them on their own; the bridge takes no lock, and its order sets `no_work_gate`. The watchdog keeps `watchdog.json` in the pack's state directory, whose name changes at a pin move; its timeout is pinned by `tests/order.rs` and its budget by ignored tests in `tests/watchdog.rs`. The pack's programs are tested against `src/bin/test_double.rs` in `tests/watchdog_lifecycle.rs`, `tests/wake.rs` and `tests/bridge.rs`.

## Proposed Implementation

1. Task 1.1 (R1): `src/watchdog.rs`, `orders/watchdog.toml`, `tests/order.rs` (its timeout assertion), `tests/watchdog.rs` (its budget tests), `tests/watchdog_lifecycle.rs`, `README.md`; commit `Give each of the watchdog's reads 45 seconds, so that a slow store does not page the operator`.
2. Task 1.2 (R2): `src/wake.rs`, `tests/wake.rs`; commit `List each scope once in the wake's sweep`.
3. Task 1.3 (R3): `src/bridge.rs`, `tests/bridge.rs`, `docs/adr/0020-the-bridge-mirrors-a-scope-s-hub-to-its-forge.md`, `README.md`; commit `Have the bridge own its hubs' maintenance, one run at a time, and fail a scope whose hub names a missing object`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |

## Non-Goals

No change to what the watchdog's conditions check; no repair of a hub by the bridge; no change to the city's settings or to Babbie; no new crate dependency.

## Verification

Task 1.1: `cargo test --test watchdog --test watchdog_lifecycle --test order -- --include-ignored`, with `curl` on `PATH`. Task 1.2: `cargo test --test wake`. Task 1.3: `cargo test --test bridge --test bridge_dolt`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`, and each new test seen failing before its change. Preflight: `nix flake check`, detached, its log under `/var/mnt/scratch/stability-sweep-1/`. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR=/var/mnt/scratch/stability-sweep-1/target`.
