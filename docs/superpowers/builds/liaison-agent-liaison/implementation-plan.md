---
schema: gc.build.plan.v1
workflow:
  id: liaison-agent-2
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
      hash: sha256:25b269c21a397c28743d67af540b103d8db568a7d4b48f3819b8e2acfb57e947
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

# weforge-method implementation plan: the liaison (liaison-agent, part 2)

## Summary

8 tasks in one chain. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-15-liaison-agent.md` (weforge-method), Part 2, with the plan's Global Constraints and Decisions.

## Current System

The pack declares one agent, `hand`. The Mayor is the city's own agent, template `mayor`, whose channel is the city's hand-written `.mcp.json`; `weforge-channel serve` offers `escalate` to `GC_TEMPLATE=mayor` alone, and `send_with` writes the escalation bead and pings the carrier. The watchdog's third condition delivers any open escalation without `pinged_at`, reports the operator's comments and closes to the Mayor, reminds and passes. The Mayor's fragment has no section on a liaison. The pack's skills are `ship`, `reshape`, `radicle` and `documentation`. The settings are environment variables of the orders, set in the city's `city.toml`.

## Proposed Implementation

1. Task 2.1 (R1, R7): `agents/liaison/`, `tests/liaison.rs`, `tests/capacity_pipeline.rs`; commit `Give the WeForge pack the liaison's agent, its prompt and its channel`.
2. Task 2.2 (R2): `skills/leave-note/`, `skills/fresh-start/`, `skills/handover/`, `skills/README.md`, `tests/skills.rs`; commit `Add the liaison's two commands and the skill for writing a handover`.
3. Task 2.3 (R3): `template-fragments/weforge-method-mayor.template.md`, `tests/fragment.rs`; commit `Tell the Mayor of the liaison: its word is the what, and a proposal reaches it first`.
4. Task 2.4 (R4): `src/channel/liaison.rs`, `src/channel/mod.rs`, `src/channel/store.rs`, `tests/channel_send.rs`, `commands/escalate/help.md`; commit `Send the Mayor's proposal to a running liaison first, and to the carrier at once when none runs`.
5. Task 2.5 (R5): `src/channel/mcp.rs`, `src/channel/mod.rs`, `src/channel/message.rs`, `tests/channel_mcp.rs`; commit `Give the liaison its button: deliver a proposal once, record it, or record it put in conversation`.
6. Task 2.6 (R6): `src/watchdog.rs`, `tests/watchdog_lifecycle.rs`, `orders/watchdog.toml`; commit `Have the watchdog deliver a proposal a running liaison has not taken within the bound`.
7. Task 2.7 (R8): `README.md`, `docs/roadmap.md`, `docs/delivery.md`, `tests/pack.rs`; commit `Describe the liaison, its switch and its bound in the README, the roadmap and the delivery document`.
8. Task 2.8 (R8): ADR 0029, ADR 0021 and ADR 0028's Status lines; commit `Record the liaison's mechanism as built, and the two records it amends`.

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

No change to the Mayor's handoff, its briefing or any passage of the fragment the spec does not name; no change to the wake, the formulas, the hand's prompt or the city's files.

## Verification

Task 2.1: `cargo test --test liaison --test capacity_pipeline --test pack --test links`. Task 2.2: `cargo test --test skills --test links`. Task 2.3: `cargo test --test fragment`. Task 2.4: `cargo test --test channel_send --test channel_mcp --test channel_command`. Task 2.5: `cargo test --test channel_mcp --test channel_send --test channel_store`. Task 2.6: `cargo test --test watchdog_lifecycle --test watchdog --test order`. Task 2.7: `cargo test --test pack --test links`. Task 2.8: `cargo test --test links`, then `nix flake check` detached with its log under `/var/mnt/scratch/liaison-agent/`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` where it touches Rust, and each new test seen failing before its change. Preflight: `nix flake check`. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR=/var/mnt/scratch/liaison-agent/target`.
