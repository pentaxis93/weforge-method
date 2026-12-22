---
schema: gc.build.plan.v1
workflow:
  id: factory-definition-4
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
      hash: sha256:a72252e8560230905b02908f497f85a6ce30f5d706219fec5174a0771cd62d48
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

# weforge-method implementation plan: the city's side (factory-definition, part 4)

## Summary

4 tasks in one chain: the Mayor in the pack, its prompt and its channel; WeForge's defaults and the template's two copies; the programs' state and a build's evidence in Gas City's directory for the pack; the doctor's three checks of a city. Each task's bead carries its complete brief from the feature's plan, `docs/superpowers/plans/2026-11-13-factory-definition.md` (weforge-method), Part 4, with the plan's Global Constraints and Decisions.

## Current System

`flake.nix` builds the pack's programs (`weforge-method`, Rust 1.98.1) and checks them, with `bd` and Dolt from `nix/beads.nix`; Gas City, the harnesses and the supervisor's unit are built in pentaxis93-nix-config, which weforge-infra pins into Babbie. A city imports the pack pinned through `packs.lock`; its Mayor's prompt and `.mcp.json` are its own; the pack's integrations are set as order overrides in its `[orders]`; the forge program merges every proposal it is asked to, the watchdog passes a proposal at silence after 72 hours, and the bridge publishes the scopes a variable or an argument names; clean close's `weforge-pin` and its order move the city's pin by rewriting versions and committing to the city's `main`; the Mayor's text and the card give a feature a deploy phase; the prompts cite weforge-commons for how the work runs.

## Proposed Implementation

1. Task 4.1 (R1): Create: `agents/mayor/agent.toml`, `agents/mayor/prompt.template.md`, `agents/mayor/mcp/weforge-channel.toml`, `methodologies/superpowers/template-fragments/weforge-methodology.template.md`, `tests/mayor.rs`; Create also: `upstream-gascity.toml`; Modify: `src/channel/mcp.rs` (`is_mayor`), `src/watchdog.rs` (the Mayor's session), `src/channel/message.rs` (the line that says where to attach to the Mayor), `flake.nix` (`GASCITY_SRC` in the `programs` check), `tests/channel_mcp.rs`, `tests/watchdog.rs`, `tests/channel_message.rs`, `tests/superpowers_pack.rs` (the integration's own fragment beside its recorded copy), `tests/upstream.rs`, `tests/fragment.rs` if it pins the fragment's caller; commit `Give the WeForge pack the Mayor's agent, its prompt with its slots, and its channel in a directory of its own`.
2. Task 4.2 (R2): Create: `factory/template/{city.toml,pack.toml,overrides.toml,routes.toml,capacity.toml,.gitignore,template-fragments/README.md}`, `factory/providers/{claude,codex}.toml`, `factory/defaults/{city,claude,codex}.toml`, `nix/template.nix`, `tests/template.rs`; Modify: `flake.nix`, `src/capacity/routes.rs` (where it writes `routes.toml`), `tests/capacity_route.rs`; commit `Add WeForge's defaults and the template a city is made from, in a Claude and a Codex copy`. Verify the effective daemon, fallback nudge, sweep, and dispatch values in each copy and exercise a full-table city override, checking its changed and sibling values. Check the real order mix and bursts, and document the sweep recovery bound.
3. Task 4.3 (R3): Create: `src/state.rs`, `tests/state.rs`; Modify: `src/lib.rs`, `src/evidence.rs`, `src/bin/evidence_check.rs`, `assets/workflows/publish/write-evidence.md`, `assets/workflows/publish/propose.md` (where it names the evidence's place), `tests/evidence.rs`, `tests/publish.rs`; commit `Write a build's evidence in Gas City's own state directory for the pack, which holds still across generations`.
4. Task 4.4 (R4): Create: `doctor/factory-remainder/{doctor.toml,run.sh,help.md}`, `doctor/template-names/{doctor.toml,run.sh,help.md}`, `doctor/feature-type/{doctor.toml,run.sh,help.md}`, and the three verbs of `weforge-settings` they run, as Decisions "The autonomy command and the settings check" gives them; Modify: `src/bin/settings.rs`, `tests/doctor.rs`, `README.md` (the check list); commit `Add the doctor's checks of a city's copied lines, of a template nothing calls, and of a bead typed feature`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |

## Non-Goals

No new crate dependency; no strategy tool's slot, which is `personal-pack`'s; no unit, profile or upgrade in this part; no change to the city's files or Babbie.

## Verification

Task 4.1: `cargo test --test mayor --test channel_mcp --test watchdog --test channel_message --test fragment --test links --test superpowers_pack --test upstream`. Task 4.2: `cargo test --test template --test capacity_route --test capacity_table`, `nix build .#checks.x86_64-linux.template`. Task 4.3: `cargo test --test state --test evidence --test publish`. Task 4.4: `cargo test --test doctor`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` where it touches Rust, each new test seen failing before its change; long runs detached, their logs under `/var/mnt/scratch/factory-definition/`. Preflight: `nix flake check`. On Babbie `cargo` is the compute pool's client; set `CARGO_TARGET_DIR=/var/mnt/scratch/factory-definition/target`.
