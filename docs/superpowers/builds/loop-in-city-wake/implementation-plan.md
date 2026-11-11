---
schema: gc.build.plan.v1
workflow:
  id: loop-in-city-wake-1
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
      hash: sha256:ba502cd7cd9d4f7e05fb763a87d41a16c91a489d270636f6df384cec49183bca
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

# weforge-method implementation plan: the wake (loop-in-city, part 1)

## Summary

Five tasks in one chain: `weforge-wake`, its state, and `wake-crashed`; `wake-closed`, a build's end, merged or failed; `wake-sweep`, the waiting hand, the blocked step and the health check; the hand's sentence and the fragment's wake, charge and audit; ADR 0024, the README, the roadmap and delivery. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-11-loop-in-city.md` (weforge-method), Part 1, with the plan's Global Constraints and Decisions.

## Current System

The pack's programs are Rust bins in `src/bin/` over modules in `src/`, called by name from orders (`orders/bridge.toml`, `orders/watchdog.toml`: `scope = "city"`, `no_work_gate = true`, a cooldown) and from `commands/<name>/run.sh` shims, and tested against `src/bin/test_double.rs` through `tests/support/mod.rs`; `src/process.rs` starts children with an explicit environment, and the watchdog keeps its state in `$GC_PACK_STATE_DIR/watchdog.json`. The channel's carrier, `src/channel/carrier.rs`, is the only code that knows Healthchecks: it reads a ping file and pings with `curl`. Gas City's event orders are handed no event: the order runs when events of its type exist after its cursor, and its command reads `gc events` itself; `gc events --watch --type <t> --after <seq> --timeout <d>` prints every buffered event after the sequence number and exits, the bead nested under `payload.bead`, while the log file holds it flat. `bead.closed` carries the closed bead whole; a failure inside a loop carries `gc.attempt`, a loop's spent control (`gc.kind=ralph`) does not, and an item root names its drain control in `gc.drain_control_id`, the publish helper its build in `weforge.publish.caller_root`. `session.crashed` carries `session_id`, `template` and `reason`, and the pane in its message. Nothing in the pack mails on a failed close, a crash, a charged hand or a check. The fragment, `template-fragments/weforge-method-mayor.template.md`, is tested phrase by phrase in `tests/fragment.rs`; the hand's prompt, `agents/hand/prompt.template.md`, in `tests/hand.rs`. ADRs 0001 to 0023 are Proposed.

## Proposed Implementation

1. Task 1.1 (R1, R4): `src/wake.rs`, `src/bin/wake.rs`, `orders/wake-crashed.toml`, `tests/wake.rs`, `Cargo.toml`, `src/lib.rs`; commit `Add weforge-wake, which mails the Mayor once for each crashed session, and its order`.
2. Task 1.2 (R2, R4): `src/wake.rs`, `orders/wake-closed.toml`, `tests/fixtures/wake/`, `tests/wake.rs`, `tests/order.rs`; commit `Wake the Mayor once for a build that merges and once for one that fails, a failure being any failed step outside a loop`.
3. Task 1.3 (R3, R4): `src/wake.rs`, `src/channel/carrier.rs`, `orders/wake-sweep.toml`, `tests/wake.rs`, `tests/order.rs`; commit `Sweep for the stops Gas City fires no event for: a charged hand that has not started, is quiet or is gone, a blocked step no lane mailed, and a check that is down`.
4. Task 1.4 (R5): `agents/hand/prompt.template.md`, `tests/hand.rs`, the fragment, `tests/fragment.rs`; commit `Have the hand note its work on its bead, and give the Mayor the wake's answers, the charge's record and the route audit`.
5. Task 1.5 (R6): ADR 0024, `README.md`, `docs/roadmap.md`, `docs/delivery.md`; commit `Record that work that stops wakes the Mayor, and describe weforge-wake and its orders`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |
| R6 | covered |

## Non-Goals

No change to the formulas, the prompts on the build's route, the watchdog, the forge, the bridge or the integration pack; no new crate dependency; no delivery to Babbie in this part.

## Verification

Task 1.1: `cargo test --test wake --test order`. Task 1.2: the same. Task 1.3: `cargo test --test wake --test order --test watchdog`. Task 1.4: `cargo test --test fragment --test hand`. Task 1.5: `cargo test --test links --test pack --test skills`, then `nix flake check` detached with its log under `/var/mnt/scratch/loop-in-city/`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`. Preflight: `nix flake check`. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR=/var/mnt/scratch/loop-in-city/target`.
