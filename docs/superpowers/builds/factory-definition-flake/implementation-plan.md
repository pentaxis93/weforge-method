---
schema: gc.build.plan.v1
workflow:
  id: factory-definition-2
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
      hash: sha256:6b91432b21489a6d593a815388e3b98e3a55d921a232d4a7726b886d4f13ae65
      ids: [R1, R2, R3, R4]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
    - id: R3
      status: covered
    - id: R4
      status: covered
---

# weforge-method implementation plan: the flake (factory-definition, part 2)

## Summary

4 tasks in one chain: Gas City, `bd` and Dolt pinned once in the flake; the tools, the harnesses and the wrappers; one version, read from `Cargo.toml`; the packs as an output, with Python bound. Each task's bead carries its complete brief from the feature's plan, `docs/superpowers/plans/2026-11-13-factory-definition.md` (weforge-method), Part 2, with the plan's Global Constraints and Decisions.

## Current System

`flake.nix` builds the pack's programs (`weforge-method`, Rust 1.98.1) and checks them, with `bd` and Dolt from `nix/beads.nix`; Gas City, the harnesses and the supervisor's unit are built in pentaxis93-nix-config, which weforge-infra pins into Babbie. A city imports the pack pinned through `packs.lock`; its Mayor's prompt and `.mcp.json` are its own; the pack's integrations are set as order overrides in its `[orders]`; the forge program merges every proposal it is asked to, the watchdog passes a proposal at silence after 72 hours, and the bridge publishes the scopes a variable or an argument names; clean close's `weforge-pin` and its order move the city's pin by rewriting versions and committing to the city's `main`; the Mayor's text and the card give a feature a deploy phase; the prompts cite weforge-commons for how the work runs.

## Proposed Implementation

1. Task 2.1 (R1): Create: `nix/gascity.nix`, `nix/gascity-7497.patch`; Modify: `nix/beads.nix`, `flake.nix`, `tests/pack.rs` if it pins the flake's text; commit `Pin Gas City with its patch, bd and Dolt once in the flake`.
2. Task 2.2 (R2): Create: `nix/tools.nix`, `nix/gc-wrapper.sh`; Modify: `flake.nix`, `flake.lock`, `src/forge.rs` (the fallback directories), `tests/forge.rs`; commit `Pin the harnesses and the tools they call, and wrap gc with the delegation for the account's own home alone`.
3. Task 2.3 (R3): Modify: `flake.nix`, `nix/tools.nix`, `src/version.rs`, `src/bin/*.rs` (each clap `version`), `tests/version.rs`, `tests/pack.rs`; commit `Read the definition's one version from the root Cargo.toml and print it beside each program's commit`.
4. Task 2.4 (R4): Create: `nix/packs.nix`; Modify: `flake.nix`, `flake.lock`, `tests/upstream.rs`, `src/derive.rs` (the Python it runs upstream's script with), `tests/derive.rs`, `docs/delivery.md` (the bump of gascity-packs); commit `Ship every pack a city imports as a directory of the factory, with Python bound in upstream's copies`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |

## Non-Goals

No new crate dependency; no installer, release, cache or box; no change to upstream's source; no settings file, template, upgrade or text of the pack in this part; no change to the city's files or Babbie.

## Verification

Task 2.1: `nix build .#gc-unwrapped .#bd .#dolt` and `nix build .#checks.x86_64-linux.pins`. Task 2.2: `nix build .#gc .#bd .#dolt .#claude .#codex .#gh .#radicle-node .#checks.x86_64-linux.pins`, `cargo test --test forge`. Task 2.3: `cargo test --test version --test pack`; `nix build .#weforge-method` and `result/bin/weforge-forge --version`. Task 2.4: `nix build .#packs .#checks.x86_64-linux.python-bound`, `cargo test --test upstream --test derive`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` where it touches Rust, each new test seen failing before its change; long runs detached, their logs under `/var/mnt/scratch/factory-definition/`. Preflight: `nix flake check`. On Babbie `cargo` is the compute pool's client; set `CARGO_TARGET_DIR=/var/mnt/scratch/factory-definition/target`.
