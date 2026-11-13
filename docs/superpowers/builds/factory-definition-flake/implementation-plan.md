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
      hash: sha256:d569de0a5c78d7193b4bb2ce9c5e4cf82d56df75f05f4f4f55bc294ddbb760a1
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

# weforge-method implementation plan: the flake (factory-definition, part 1)

## Summary

4 tasks in one chain: Gas City, `bd` and Dolt pinned once in the flake; the tools, the harnesses and the wrappers; one version, read from `Cargo.toml`; the packs as an output, with Python bound. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-13-factory-definition.md` (weforge-method), Part 1, with the plan's Global Constraints and Decisions.

## Current System

`flake.nix` builds the pack's programs (`weforge-method`, Rust 1.98.1) and checks them, with `bd` and Dolt from `nix/beads.nix`; Gas City, the harnesses and the supervisor's unit are built in pentaxis93-nix-config, which weforge-infra pins into Babbie. The city imports the pack pinned through `packs.lock`; its Mayor's prompt and `.mcp.json` are its own; the pack's optional integrations are set as order overrides in its `[orders]`; the watchdog and the wake keep state in `GC_PACK_STATE_DIR`; clean close's `weforge-pin` moves the city's pin by rewriting versions and committing to the city's `main`.

## Proposed Implementation

1. Task 1.1 (R1): Create: `nix/gascity.nix`, `nix/gascity-7497.patch`; Modify: `nix/beads.nix`, `flake.nix`, `tests/pack.rs` if it pins the flake's text; commit `Pin Gas City with its patch, bd and Dolt once in the flake`.
2. Task 1.2 (R2): Create: `nix/tools.nix`; Modify: `flake.nix`, `flake.lock`, `src/forge.rs` (the fallback directories), `tests/forge.rs`; commit `Pin the harnesses and the tools they call, and wrap gc and the harnesses`.
3. Task 1.3 (R3): Modify: `flake.nix`, `nix/tools.nix`, `src/version.rs`, `tests/version.rs`, `tests/pack.rs`; commit `Read the definition's one version from the root Cargo.toml and print it beside each program's commit`.
4. Task 1.4 (R4): Create: `nix/packs.nix`; Modify: `flake.nix`, `flake.lock`, `tests/upstream.rs`, `docs/delivery.md` (the pin bump's paragraph on upstream's copies); commit `Ship every pack a city imports as a directory of the factory, with Python bound in upstream's copies`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |

## Non-Goals

No new crate dependency; no installer, release, cache or box; no change to upstream's source; no change to the city's files, Babbie's install or the cutover in this part; no claim that a change is delivered on Codex alone.

## Verification

Task 1.1: `nix build .#gc-unwrapped .#bd .#dolt` and `nix build .#checks.x86_64-linux.pins`. Task 1.2: `nix build .#gc .#bd .#dolt .#claude .#codex .#gh .#radicle-node .#checks.x86_64-linux.pins`, `cargo test --test forge`. Task 1.3: `cargo test --test version --test pack`; `nix build .#weforge-method` and `result/bin/weforge-forge --version`. Task 1.4: `nix build .#packs .#checks.x86_64-linux.python-bound`, `cargo test --test upstream`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` where it touches Rust, each new test seen failing before its change; long runs detached, their logs under `/var/mnt/scratch/factory-definition/`. Preflight: `nix flake check`. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR=/var/mnt/scratch/factory-definition/target`.
