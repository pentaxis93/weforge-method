---
schema: gc.build.plan.v1
workflow:
  id: factory-definition-1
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
      hash: sha256:d983f3f465565e0810090160bc8c90ddaecf0f4849de3ee7894012996e968d19
      ids: [R1, R2, R3, R4, R5, R6, R7, R8, R9, R10, R11, R12, R13, R14, R15, R16]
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
    - id: R9
      status: covered
    - id: R10
      status: covered
    - id: R11
      status: covered
    - id: R12
      status: covered
    - id: R13
      status: covered
    - id: R14
      status: covered
    - id: R15
      status: covered
    - id: R16
      status: covered
---

# weforge-method implementation plan: the factory (factory-definition, part 1)

## Summary

Sixteen tasks in one chain: Gas City, `bd` and Dolt pinned once; the tools, harnesses and wrappers; one version; the packs with Python bound; the settings file; one state directory for each city; the Mayor in the pack; the defaults and the template's two copies; what the template is free of; the remainder check; the unit, the account contract and the factory; the machine module and the VM check; `weforge-pin` re-aimed; its rollback, route audit and check, and capacity's pins; the fragment's seam; the documents and records. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-13-factory-definition.md` (weforge-method), Part 1, with the plan's Global Constraints and Decisions.

## Current System

`flake.nix` builds the pack's programs (`weforge-method`, Rust 1.98.1) and checks them, with `bd` and Dolt from `nix/beads.nix`; Gas City, the harnesses and the supervisor's unit are built in pentaxis93-nix-config, which weforge-infra pins into Babbie. The city imports the pack pinned through `packs.lock`, with core, `bd` and the gascity packs from Gas City's bundle or GitHub. The city's Mayor prompt and `.mcp.json` are the city's own; the pack's optional integrations are set as order overrides in the city's `[orders]`; the watchdog and the wake keep state in `GC_PACK_STATE_DIR`. Clean close's `weforge-pin` moves the city's pin by rewriting versions and committing to the city's `main`.

## Proposed Implementation

1. Task 1.1 (R1): `nix/gascity.nix`, `nix/gascity-7497.patch`, `nix/beads.nix`, `flake.nix`; commit `Pin Gas City with its patch, bd and Dolt once in the flake`.
2. Task 1.2 (R2): `nix/tools.nix`, `flake.nix`, `flake.lock`, `src/forge.rs`, `tests/forge.rs`; commit `Pin the harnesses and the tools they call, and wrap gc, bd, Dolt and the harnesses`.
3. Task 1.3 (R3): `flake.nix`, `nix/tools.nix`, `src/version.rs`, `tests/version.rs`, `tests/pack.rs`; commit `Read the definition's one version from the root Cargo.toml and print it beside each program's commit`.
4. Task 1.4 (R4): `nix/packs.nix`, `flake.nix`, `flake.lock`, `tests/upstream.rs`, `docs/delivery.md`; commit `Ship every pack a city imports as a directory of the factory, with Python bound in upstream's copies`.
5. Task 1.5 (R5): `src/settings.rs`, `factory/weforge.example.toml`, the four programs and their tests, `tests/settings.rs`; commit `Read the pack's optional integrations from the city's weforge.toml, and ship its example`.
6. Task 1.6 (R6): `src/state.rs`, `src/watchdog.rs`, `src/wake.rs`, `tests/state.rs`; commit `Keep the watchdog's and the wake's state in one directory for each city, carried once from the pack's`.
7. Task 1.7 (R7): `agents/mayor/`, `methodologies/superpowers/template-fragments/weforge-methodology.template.md`, `tests/mayor.rs`; commit `Give the WeForge pack the Mayor's agent, its prompt and its channel, in a directory of its own`.
8. Task 1.8 (R8): `factory/template/`, `factory/providers/`, `factory/defaults/`, `nix/template.nix`, `tests/template.rs`; commit `Add WeForge's defaults and the template a city is made from, in a Claude and a Codex copy`.
9. Task 1.9 (R9): `tests/template_free.rs` and the lines it finds; commit `Test that the template, the defaults and the pack's text name no path, host, secret's path, forge or provider`.
10. Task 1.10 (R10): `doctor/factory-remainder/`, its reader, `tests/doctor.rs`; commit `Add the factory-remainder check, which names a city's copied lines that differ from the installed template`.
11. Task 1.11 (R11): `factory/weforge-factory.service.in`, `factory/manifest.toml`, `nix/factory.nix`, `tests/factory.rs`; commit `Build the factory as one environment, with the supervisor's unit and the account contract`.
12. Task 1.12 (R12): `nix/module.nix`, `nix/checks/account.nix`, `flake.nix`; commit `Add the machine module and the check that an account given the factory makes a city from each copy of the template`.
13. Task 1.13 (R13): `src/pin.rs`, `src/bin/pin.rs`, `commands/pin/help.md`, `tests/pin.rs`; commit `Re-aim weforge-pin at the factory's profile: check every registered city, then switch once at a seam`.
14. Task 1.14 (R14): `src/pin.rs`, `doctor/pin-level/`, `src/capacity/routes.rs`, `tests/pin.rs`, `tests/doctor.rs`, `tests/capacity_route.rs`; commit `Add the pin's rollback, read the route audit and pin-level from the factory's revision, and read capacity's pins through the link`.
15. Task 1.15 (R15): `template-fragments/weforge-method-mayor.template.md`, `tests/fragment.rs`; commit `Tell the Mayor how to make a seam for the factory's switch, and describe the pin as it is`.
16. Task 1.16 (R16): `README.md`, `docs/delivery.md`, `docs/roadmap.md`, `AGENTS.md`, two records in `docs/adr/`; commit `Describe the factory, its install and its delivery, and record that the pack is installed with the factory and a city's integrations are its own`.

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
| R9 | covered |
| R10 | covered |
| R11 | covered |
| R12 | covered |
| R13 | covered |
| R14 | covered |
| R15 | covered |
| R16 | covered |

## Non-Goals

No new crate dependency; no installer, release, cache or box; no change to upstream's source; no change to the city's files, Babbie's install or the cutover in this part; no claim that a change is delivered on Codex alone.

## Verification

Each task's `Verify:` line in the plan: the smaller `cargo test --test ...` runs, each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` where it touches Rust, and `nix build .#<output>` or `.#checks.x86_64-linux.<check>` where it touches Nix; each new test seen failing before its change. Task 1.12's VM check and Task 1.16's `nix flake check` run detached, their logs under `/var/mnt/scratch/factory-definition/`. Preflight: `nix flake check`. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR=/var/mnt/scratch/factory-definition/target`.
