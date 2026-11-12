---
schema: gc.build.plan.v1
workflow:
  id: city-capacity-5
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
      hash: sha256:744b228a0d2f4b09f18b5ec54586384dd2b00084a242c9f150f84a19177ff2e9
      ids: [R1, R2, R3, R4, R5]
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
---

# weforge-method implementation plan: the fragment (city-capacity, part 5)

## Summary

Three tasks in one chain: the Capacity section and the briefing's card; Standing proofs and a change opened at its brief; the hand's prompt on its phase bead. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-12-city-capacity.md` (weforge-method), Part 5, with the plan's Global Constraints and Decisions.

## Current System

The fragment (`template-fragments/weforge-method-mayor.template.md`) has Record first, which reads "the change epics at P1 in priority order"; The change and its phase beads, where the Mayor makes the epic when it opens a change; A new route is audited, then proven, with three acts and a proof at the moment a route changes; and The briefing, which opens with a position header naming "the change in the slot". The hand's prompt (`agents/hand/prompt.template.md`) says a hand notes its progress on its charge's bead and nothing of a phase bead. `tests/fragment.rs` and `tests/hand.rs` squash the text and assert phrases.

## Proposed Implementation

1. Task 5.1 (R1, R2): `template-fragments/weforge-method-mayor.template.md`, `tests/fragment.rs`; commit `Give the Mayor the capacity rule and open its briefing with the card`.
2. Task 5.2 (R3, R4): `template-fragments/weforge-method-mayor.template.md`, `tests/fragment.rs`; commit `Keep a standing set of proven routes in the Mayor's fragment, and open a change at its brief`.
3. Task 5.3 (R5): `agents/hand/prompt.template.md`, `tests/hand.rs`; commit `Have a hand set the phase bead of its charge in progress`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |

## Non-Goals

No change to the program, the formulas, the city's prompt or the hand's other duties.

## Verification

Task 5.1: `cargo test --test fragment`. Task 5.2: `cargo test --test fragment`. Task 5.3: `cargo test --test hand --test links`, then `nix flake check` detached with its log under `/var/mnt/scratch/city-capacity/`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`, and each new test seen failing before its change. Preflight: `nix flake check`. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR=/var/mnt/scratch/city-capacity/target`.
