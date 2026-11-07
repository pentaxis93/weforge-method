---
schema: gc.build.plan.v1
workflow:
  id: mayor-channel-watchdog-1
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
      hash: sha256:966c81acbf5ec7797627438aeb37d23c549b7170955309dd1645a2b836b683f6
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

# weforge-method implementation plan: the watchdog (mayor-channel, part 1b)

## Summary

Three tasks in order: the watchdog's checks and its order; the lifecycle's reports, delivery and quiet ping; its reminders, hold and pass. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-07-mayor-channel.md` (weforge-method), Part 1b.

## Current System

After part 1a the crate has `weforge_method::channel` (message, store, carrier, send, MCP) and `clock`, `process::run_bounded`, and the test support's `StubEndpoint` and `RealCity`. The pack's one order is `orders/bridge.toml` (city scope, no work gate, cooldown), pinned by `tests/order.rs`. gc 1.5.1, as the plan's spike read it: `gc session list --json` lists the Mayor with `template` `mayor` and `state` `active` while it runs and `suspended`, then `asleep`, after a suspend; `gc mail inbox <alias> --json` lists unread messages with `created_at`; `gc order list --json` lists each order with `enabled`; `gc order history <name> --json --limit 1` gives the last run's `executed`; an order runs under `sh -c` in the city with `BEADS_ACTOR=order:<name>` and `GC_PACK_STATE_DIR`, whose name changes at every pin move; a comment's author is the writer's `BEADS_ACTOR` and a close records no author.

## Proposed Implementation

1. Task 1b.1 (R1, R2, R3): `orders/watchdog.toml`, `src/watchdog.rs`, `src/bin/watchdog.rs`, the `[[bin]]`, `Healthchecks::down`, `tests/watchdog.rs`, the order's test in `tests/order.rs`; commit `Add the watchdog, the order that reaches the operator when the Mayor cannot`.
2. Task 1b.2 (R4, R6): condition 3's report, delivery and the carrier's `clear` in `src/watchdog.rs`, `tests/watchdog_lifecycle.rs`; commit `Report the operator's answers and keep the carrier quiet between proposals`.
3. Task 1b.3 (R2, R5): condition 3's hold, reminders and pass, condition 1's third clause; commit `Run lazy consensus's clock in the watchdog`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |
| R6 | covered |

## Non-Goals

No change to the channel's message, schema or send beyond `Healthchecks::down`; no bridge, prompt, fragment or document change.

## Verification

Task 1b.1: `cargo test --test watchdog --test order --test pack`. Tasks 1b.2 and 1b.3: `cargo test --test watchdog_lifecycle --test watchdog`, with `-- --include-ignored` where bd and Dolt are on `PATH`. Each with clippy and fmt. Preflight: `nix flake check`. `CARGO_TARGET_DIR=/var/mnt/scratch/mayor-channel/target`.
