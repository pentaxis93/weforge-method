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
      hash: sha256:5528ad9d3d50dceeb7034b4b0f27fd9fdb6acf851ea55d31ab63ffc8df36a614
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

# weforge-method implementation plan: the city's side (factory-definition, part 2)

## Summary

6 tasks in one chain: the settings file and its example; one state directory for each city; the Mayor in the pack, its prompt and its channel; WeForge's defaults and the template's two copies; what the template is free of; the doctor check of the copied remainder. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-13-factory-definition.md` (weforge-method), Part 2, with the plan's Global Constraints and Decisions.

## Current System

`flake.nix` builds the pack's programs (`weforge-method`, Rust 1.98.1) and checks them, with `bd` and Dolt from `nix/beads.nix`; Gas City, the harnesses and the supervisor's unit are built in pentaxis93-nix-config, which weforge-infra pins into Babbie. The city imports the pack pinned through `packs.lock`; its Mayor's prompt and `.mcp.json` are its own; the pack's optional integrations are set as order overrides in its `[orders]`; the watchdog and the wake keep state in `GC_PACK_STATE_DIR`; clean close's `weforge-pin` moves the city's pin by rewriting versions and committing to the city's `main`. Part 1 of this change has merged before this part's sling.

## Proposed Implementation

1. Task 2.1 (R1): Create: `src/settings.rs`, `factory/weforge.example.toml`, `tests/settings.rs`; Modify: `src/lib.rs`, `src/watchdog.rs`, `src/channel/` (where it reads its ping), `src/wake.rs`, `src/bridge.rs`, `tests/watchdog.rs`, `tests/wake.rs`, `tests/bridge.rs`, `tests/channel_send.rs` as each needs; commit `Read the pack's optional integrations from the city's weforge.toml, and ship its example`.
2. Task 2.2 (R2): Create: `src/state.rs`, `tests/state.rs`; Modify: `src/lib.rs`, `src/watchdog.rs`, `src/wake.rs`, `tests/watchdog.rs`, `tests/wake.rs`; commit `Keep the watchdog's and the wake's state in one directory for each city, carried once from the pack's`.
3. Task 2.3 (R3): Create: `agents/mayor/agent.toml`, `agents/mayor/prompt.template.md`, `agents/mayor/mcp/weforge-channel.toml`, `methodologies/superpowers/template-fragments/weforge-methodology.template.md`, `tests/mayor.rs`; Modify: `src/channel/mcp.rs` (`is_mayor`), `src/watchdog.rs` (the Mayor's session), `src/channel/` (the ping from the settings file, if Task 2.1 left it), `tests/channel_mcp.rs`, `tests/watchdog.rs`, `tests/fragment.rs` if it pins the fragment's caller; commit `Give the WeForge pack the Mayor's agent, its prompt and its channel, in a directory of its own`.
4. Task 2.4 (R4): Create: `factory/template/{city.toml,pack.toml,overrides.toml,routes.toml,capacity.toml,.gitignore}`, `factory/providers/{claude,codex}.toml`, `factory/defaults/{city,claude,codex}.toml`, `nix/template.nix`, `tests/template.rs`; Modify: `flake.nix`; commit `Add WeForge's defaults and the template a city is made from, in a Claude and a Codex copy`.
5. Task 2.5 (R5): Create: `tests/template_free.rs`; Modify: whatever the test finds in the pack's text: at least `template-fragments/weforge-method-mayor.template.md` (its sentence on the ping files under `/run/secrets/pings/`); commit `Test that the template, the defaults and the pack's text name no path, host, secret's path, forge or provider`.
6. Task 2.6 (R6): Create: `doctor/factory-remainder/{doctor.toml,run.sh,help.md}`, and the check's reader as a mode of an existing program or `src/remainder.rs` with `src/bin/remainder.rs` (`weforge-remainder`) if no program fits; Modify: `tests/doctor.rs`, `README.md` and `docs/delivery.md` (the program list, if a program is added), `Cargo.toml` if so; commit `Add the factory-remainder check, which names a city's copied lines that differ from the installed template`.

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

Task 2.1: `cargo test --test settings --test watchdog --test wake --test bridge --test channel_send`. Task 2.2: `cargo test --test state --test watchdog --test wake`. Task 2.3: `cargo test --test mayor --test channel_mcp --test watchdog --test fragment --test links`. Task 2.4: `cargo test --test template`, `nix build .#checks.x86_64-linux.template`. Task 2.5: `cargo test --test template_free --test fragment --test skills --test publish`. Task 2.6: `cargo test --test doctor`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` where it touches Rust, each new test seen failing before its change; long runs detached, their logs under `/var/mnt/scratch/factory-definition/`. Preflight: `nix flake check`. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR=/var/mnt/scratch/factory-definition/target`.
