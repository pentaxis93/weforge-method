---
schema: gc.build.plan.v1
workflow:
  id: factory-definition-5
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
      hash: sha256:7cd894804834aa2cab5a11971b47c458b9f3848ff0e7c217b60c7925f51b0992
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

# weforge-method implementation plan: the factory and its upgrade (factory-definition, part 5)

## Summary

5 tasks in one chain: the supervisor's unit, the account contract and the factory; the machine module and the account check; `weforge-upgrade` in place of `weforge-pin`; the rollback, the route audit, `upgrade-waits`, and capacity's pins; three phases, no deploy, and the seam for an upgrade. Each task's bead carries its complete brief from the feature's plan, `docs/superpowers/plans/2026-11-13-factory-definition.md` (weforge-method), Part 5, with the plan's Global Constraints and Decisions.

## Current System

`flake.nix` builds the pack's programs (`weforge-method`, Rust 1.98.1) and checks them, with `bd` and Dolt from `nix/beads.nix`; Gas City, the harnesses and the supervisor's unit are built in pentaxis93-nix-config, which weforge-infra pins into Babbie. A city imports the pack pinned through `packs.lock`; its Mayor's prompt and `.mcp.json` are its own; the pack's integrations are set as order overrides in its `[orders]`; the forge program merges every proposal it is asked to, the watchdog passes a proposal at silence after 72 hours, and the bridge publishes the scopes a variable or an argument names; clean close's `weforge-pin` and its order move the city's pin by rewriting versions and committing to the city's `main`; the Mayor's text and the card give a feature a deploy phase; the prompts cite weforge-commons for how the work runs.

## Proposed Implementation

1. Task 5.1 (R1): Create: `factory/weforge-factory.service.in`, `factory/weforge-supervisor.in`, `factory/manifest.toml`, `nix/factory.nix`, `tests/factory.rs`; Modify: `flake.nix`; commit `Build the factory as one environment, with the supervisor's unit and the account contract`.
2. Task 5.2 (R2): Create: `nix/module.nix`, `nix/checks/account.nix`; Modify: `flake.nix`; commit `Add the machine module and the account check that an account given the factory makes a city from each copy of the template and upgrades`.
3. Task 5.3 (R3): Create: `src/upgrade.rs` (from `src/pin.rs`), `src/bin/upgrade.rs` (from `src/bin/pin.rs`), `commands/upgrade/{help.md,run.sh}`, `tests/upgrade.rs` (from `tests/pin.rs`); Delete: `src/pin.rs`, `src/bin/pin.rs`, `commands/pin/`, `orders/pin.toml`, `tests/pin.rs`; Modify: `src/lib.rs`, `Cargo.toml` (the binary), `tests/order.rs`, `tests/pack.rs`, `README.md` and `docs/delivery.md` (the program list); commit `Replace weforge-pin with weforge-upgrade, which switches the account's factory at its owner's command, at a seam, after checking every city`.
4. Task 5.4 (R4): Create: `doctor/upgrade-waits/{doctor.toml,run.sh,help.md}`; Delete: `doctor/pin-level/`; Modify: `src/upgrade.rs`, `src/capacity/routes.rs`, `tests/upgrade.rs`, `tests/doctor.rs`, `tests/capacity_route.rs`; commit `Add the upgrade's rollback from its own root, the route audit by the generations' trees, upgrade-waits, and capacity's pins through the link`.
5. Task 5.5 (R5): Modify: `template-fragments/weforge-method-mayor.template.md`, `src/capacity/card.rs`, `src/capacity/pipeline.rs`, `commands/capacity/help.md`, `tests/fragment.rs`, `tests/capacity_card.rs`, `tests/capacity_pipeline.rs`; commit `Give a feature three phases and no deploy in the Mayor's text and the card, and tell the Mayor how to make a seam for an upgrade`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |

## Non-Goals

No new crate dependency; no installer, release, signature check or published cache; no order, timer or file that names a target; no deploy in the product; no change to the city's files or Babbie.

## Verification

Task 5.1: `cargo test --test factory`, `nix build .#factory .#checks.x86_64-linux.factory`. Task 5.2: `nix build .#account-check`, detached, with its log under `/var/mnt/scratch/factory-definition/`. Task 5.3: `cargo test --test upgrade --test order --test pack`. Task 5.4: `cargo test --test upgrade --test doctor --test capacity_route`. Task 5.5: `cargo test --test fragment --test capacity_card --test capacity_pipeline`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` where it touches Rust, each new test seen failing before its change; long runs detached, their logs under `/var/mnt/scratch/factory-definition/`. Preflight: `nix flake check`. On Babbie `cargo` is the compute pool's client; set `CARGO_TARGET_DIR=/var/mnt/scratch/factory-definition/target`.
