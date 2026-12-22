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
      hash: sha256:411b42ff925079fbd435e6d1ad6f392ba52748dd4eb81e2b8dd59fef6866663b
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

# weforge-method implementation plan: the settings file and the factory's autonomy (factory-definition, part 3)

## Summary

5 tasks in one chain: the settings file, its example, and channels that expand nothing; a proposal with nothing configured, and the deadline's line; the merge held by `weforge-forge`, and the build that stops at its proposal; the stores published by the line alone; the skills' merge, the `autonomy` command and the Mayor's account of the table. Each task's bead carries its complete brief from the feature's plan, `docs/superpowers/plans/2026-11-13-factory-definition.md` (weforge-method), Part 3, with the plan's Global Constraints and Decisions.

## Current System

`flake.nix` builds the pack's programs (`weforge-method`, Rust 1.98.1) and checks them, with `bd` and Dolt from `nix/beads.nix`; Gas City, the harnesses and the supervisor's unit are built in pentaxis93-nix-config, which weforge-infra pins into Babbie. A city imports the pack pinned through `packs.lock`; its Mayor's prompt and `.mcp.json` are its own; the pack's integrations are set as order overrides in its `[orders]`; the forge program merges every proposal it is asked to, the watchdog passes a proposal at silence after 72 hours, and the bridge publishes the scopes a variable or an argument names; clean close's `weforge-pin` and its order move the city's pin by rewriting versions and committing to the city's `main`; the Mayor's text and the card give a feature a deploy phase; the prompts cite weforge-commons for how the work runs.

## Proposed Implementation

1. Task 3.1 (R1): Create: `src/settings.rs`, `src/bin/settings.rs`, `factory/weforge.example.toml`, `doctor/settings-valid/{doctor.toml,run.sh,help.md}`, `tests/settings.rs`; Modify: `src/lib.rs`, `Cargo.toml` (the binary), `tests/version.rs` (its program list), `src/watchdog.rs`, `src/channel/` (where it reads its ping), `src/wake.rs`, `agents/liaison/mcp/weforge-channel.template.toml` (renamed `weforge-channel.toml`), `tests/watchdog.rs`, `tests/wake.rs`, `tests/channel_send.rs`, `tests/channel_mcp.rs`, `tests/liaison.rs`, `tests/doctor.rs`, `README.md` and `docs/delivery.md` (the program list); commit `Read the city's integrations and autonomy from weforge.toml, ship its example, and expand no variable in the liaison's channel`.
2. Task 3.2 (R2): Modify: `src/channel/mod.rs`, `src/channel/mcp.rs`, `src/channel/message.rs`, `src/bin/channel.rs`, `src/watchdog.rs`, `commands/escalate/help.md`, `tests/channel_send.rs`, `tests/channel_mcp.rs`, `tests/channel_message.rs`, `tests/channel_command.rs`, `tests/watchdog.rs`, `tests/watchdog_lifecycle.rs`; commit `Record a proposal with nothing configured, and let one pass at silence only where the city sets proposal_deadline`.
3. Task 3.3 (R3): Modify: `src/bin/forge.rs`, `src/forge.rs` if the refusal's JSON needs it, `src/pin.rs`, `tests/pin.rs`, `assets/workflows/publish/merge.md`, `assets/workflows/publish/preflight.md`, `assets/workflows/publish/propose.md`, `template-fragments/weforge-method-mayor.template.md` (the park's passage and the sentence that no step waits for the operator), `tests/forge.rs`, `tests/publish.rs`, `tests/fragment.rs`; commit `Refuse the merge without the city's merge line, and park the build at its reviewed proposal for the operator`.
4. Task 3.4 (R4): Modify: `src/bridge.rs`, `src/bin/bridge.rs`, `src/bin/test_double.rs` (its copy of the commit identity), `orders/bridge.toml` (its comment), `tests/bridge.rs`, `tests/bridge_dolt.rs`; commit `Publish the stores the city's publish_stores names and no others, under the person's own git identity`.
5. Task 3.5 (R5): Create: `commands/autonomy/{help.md,run.sh}`; Modify: `src/bin/settings.rs` (the `autonomy` verb), `skills/ship/SKILL.md`, `skills/radicle/SKILL.md`, `template-fragments/weforge-method-mayor.template.md`, `agents/hand/prompt.template.md`, `tests/settings.rs`, `tests/skills.rs`, `tests/fragment.rs`, `tests/hand.rs`, `README.md` (the command list); commit `Merge through weforge-forge in ship and radicle, and give the Mayor the city's autonomy at every start`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |

## Non-Goals

No new crate dependency; no stage of its own for a build waiting for its owner's merge, no notice of the owner's merge and no resume with no hand, which are the feature `owner-merge`'s; no policy slot; no change to the city's files or Babbie.

## Verification

Task 3.1: `cargo test --test settings --test watchdog --test wake --test channel_send --test channel_mcp --test liaison --test doctor --test pack --test version`. Task 3.2: `cargo test --test channel_send --test channel_mcp --test channel_message --test channel_command --test watchdog --test watchdog_lifecycle`. Task 3.3: `cargo test --test forge --test pin --test publish --test fragment`. Task 3.4: `cargo test --test bridge --test bridge_dolt`. Task 3.5: `cargo test --test settings --test skills --test fragment --test hand --test pack`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` where it touches Rust, each new test seen failing before its change; long runs detached, their logs under `/var/mnt/scratch/factory-definition/`. Preflight: `nix flake check`. On Babbie `cargo` is the compute pool's client; set `CARGO_TARGET_DIR=/var/mnt/scratch/factory-definition/target`.
