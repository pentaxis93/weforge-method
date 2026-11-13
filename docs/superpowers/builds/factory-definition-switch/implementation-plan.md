---
schema: gc.build.plan.v1
workflow:
  id: factory-definition-3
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
      hash: sha256:4d8dca79e7a9c8a9a434b577506711597fbc0070b3fce40d3d1535d2e59c186b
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

# weforge-method implementation plan: the factory and its switch (factory-definition, part 3)

## Summary

6 tasks in one chain: the supervisor's unit, the account contract and the factory; the machine module and the account check; `weforge-pin` re-aimed: the switch; the rollback, the route audit and `pin-level`, and capacity's pins; the fragment's seam and the factory in the pack's words; the README, the delivery document, the roadmap and the records. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-13-factory-definition.md` (weforge-method), Part 3, with the plan's Global Constraints and Decisions.

## Current System

`flake.nix` builds the pack's programs (`weforge-method`, Rust 1.98.1) and checks them, with `bd` and Dolt from `nix/beads.nix`; Gas City, the harnesses and the supervisor's unit are built in pentaxis93-nix-config, which weforge-infra pins into Babbie. The city imports the pack pinned through `packs.lock`; its Mayor's prompt and `.mcp.json` are its own; the pack's optional integrations are set as order overrides in its `[orders]`; the watchdog and the wake keep state in `GC_PACK_STATE_DIR`; clean close's `weforge-pin` moves the city's pin by rewriting versions and committing to the city's `main`. Part 2 of this change has merged before this part's sling.

## Proposed Implementation

1. Task 3.1 (R1): Create: `factory/weforge-factory.service.in`, `factory/manifest.toml`, `nix/factory.nix`, `tests/factory.rs`; Modify: `flake.nix`; commit `Build the factory as one environment, with the supervisor's unit and the account contract`.
2. Task 3.2 (R2): Create: `nix/module.nix`, `nix/checks/account.nix`; Modify: `flake.nix`; commit `Add the machine module and the account check that an account given the factory makes a city from each copy of the template and switches`.
3. Task 3.3 (R3): Modify: `src/pin.rs`, `src/bin/pin.rs`, `commands/pin/help.md`, `tests/pin.rs`, `tests/order.rs` if the order's text changes; commit `Re-aim weforge-pin at the factory's profile: check every registered city, then switch once at a seam`.
4. Task 3.4 (R4): Modify: `src/pin.rs`, `doctor/pin-level/{run.sh,help.md}`, `src/capacity/routes.rs`, `tests/pin.rs`, `tests/doctor.rs`, `tests/capacity_route.rs`; commit `Add the pin's rollback, read the route audit and pin-level from the factory's revision, and read capacity's pins through the link`.
5. Task 3.5 (R5): Modify: `template-fragments/weforge-method-mayor.template.md`, `tests/fragment.rs`, `agents/hand/prompt.template.md` and `commands/*/help.md` where they describe the pin or the pack's delivery; commit `Tell the Mayor how to make a seam for the factory's switch, and describe the pin as it is`.
6. Task 3.6 (R6): Create: two records in `docs/adr/`; Modify: `README.md`, `docs/delivery.md`, `docs/roadmap.md`, `AGENTS.md` (its description of the repository), `docs/adr/0019-the-weforge-pack-is-the-method-in-the-city.md`, clean close's pin record; commit `Describe the factory, its install and its delivery, and record that the pack is installed with the factory and a city's integrations are its own`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |
| R6 | covered |

## Non-Goals

No new crate dependency; no installer, release, cache or box; no change to upstream's source; no change to the city's files, Babbie's install or the cutover in this part; no claim that a change is delivered on Codex alone.

## Verification

Task 3.1: `cargo test --test factory`, `nix build .#factory .#checks.x86_64-linux.factory`. Task 3.2: `nix build .#account-check`, detached, with its log under `/var/mnt/scratch/factory-definition/`. Task 3.3: `cargo test --test pin --test order`. Task 3.4: `cargo test --test pin --test doctor --test capacity_route`. Task 3.5: `cargo test --test fragment --test hand --test template_free`. Task 3.6: `cargo test --test links --test pack`, then `nix flake check` detached with its log under `/var/mnt/scratch/factory-definition/`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` where it touches Rust, each new test seen failing before its change; long runs detached, their logs under `/var/mnt/scratch/factory-definition/`. Preflight: `nix flake check`. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR=/var/mnt/scratch/factory-definition/target`.
