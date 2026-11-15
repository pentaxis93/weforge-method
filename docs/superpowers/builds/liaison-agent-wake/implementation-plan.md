---
schema: gc.build.plan.v1
workflow:
  id: liaison-agent-1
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
      hash: sha256:371d354051563123adbedd55ff5f3420c81348e06a03e543dbb259dfe7f2e988
      ids: [R1, R2]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
---

# weforge-method implementation plan: the wake (liaison-agent, part 1)

## Summary

1 task. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-15-liaison-agent.md` (weforge-method), Part 1, with the plan's Global Constraints and Decisions.

## Current System

`src/wake.rs` holds three cases: `closed`, `crashed` and `sweep`. The sweep reports a charged hand that has not started, is quiet or is gone, a charge whose time it cannot read, a blocked step no lane mailed and a health check that is down, and keeps its state in the pack's state directory; it mails and nudges the Mayor alone, through `gc mail send mayor --notify` and `gc session nudge mayor`. `tests/wake.rs` runs it against the test double.

## Proposed Implementation

1. Task 1.1 (R1, R2): `src/standing.rs`, `src/lib.rs`, `tests/standing.rs`, `src/wake.rs`, `tests/wake.rs`, `orders/wake-sweep.toml`, `README.md`, `docs/roadmap.md`; commit `Have the wake's sweep open an owed turn of an idle standing session for mail it left unread`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |

## Non-Goals

No change to the wake's other cases, its cursors or its mail to the Mayor; no change to the channel, the watchdog or any formula.

## Verification

Task 1.1: `cargo test --test standing --test wake --test order --test links`, with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`, each new test seen failing before its change. Preflight: `nix flake check`. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR=/var/mnt/scratch/liaison-agent/target`, and start `nix flake check` detached with its log under `/var/mnt/scratch/liaison-agent/`.
