---
schema: gc.build.plan.v1
workflow:
  id: mayor-channel-program-1
  formula: build-from-convoy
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
      hash: sha256:105158dd63c05bd426e1f6c8e4ab3ea43d6fb60b9008292cecb5fc0db00a3a08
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

# weforge-method implementation plan: the program (mayor-channel, part 1a)

## Summary

Five tasks in order: the message and UTC time; the store and bounded children; the carrier and the send; the command face; the MCP face. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-07-mayor-channel.md` (weforge-method), Part 1a.

## Current System

The crate builds five programs from `src/bin/` over modules in `src/` (`bridge.rs`, `forge.rs`, `hand.rs`, `merged.rs`, `move_parts.rs`), starting children through `process::run` with an explicit environment and finding `bd`, `git` and `gc` by name; its dependencies are clap, serde, serde_json, regex and libc, with tempfile and toml for tests. The flake's package builds every `[[bin]]` and removes only the test double; `nix flake check` runs the tests with `--include-ignored`, `bd` 1.3.2, Dolt and git as check inputs. `tests/support/mod.rs` gives a harness linking the test double by name; `tests/move_parts.rs` makes embedded bd stores; `commands/hand/run.sh` is the launcher form. No module speaks MCP or HTTP, and nothing formats UTC times. The spike (the plan's "What the spike settled") saw Claude Code 2.1.312 probe `server/discover` before `initialize`, pass its environment (`GC_TEMPLATE`) to a stdio server, and take a tool call only with permissions bypassed, as gc launches every session; Healthchecks takes `POST <url>` and `POST <url>/fail` with a body through `curl --config -`.

## Proposed Implementation

1. Task 1a.1 (R1, R2, R3): `src/clock.rs`, `src/channel/mod.rs`, `src/channel/message.rs`, `tests/channel_message.rs`; commit `Add the Mayor's proposal and its rendering`.
2. Task 1a.2 (R4, R8): `src/channel/store.rs`, `process::run_bounded` with standard input, `RealCity` in `tests/support/mod.rs`, `tests/channel_store.rs`; commit `Reach the city's store for the Mayor's proposals`.
3. Task 1a.3 (R4, R5, R8): `src/channel/carrier.rs`, the send in `src/channel/mod.rs`, `StubEndpoint` in `tests/support/mod.rs`, `curl` in `flake.nix`, `tests/channel_send.rs`; commit `Send the Mayor's proposal: the bead, the carrier and the record`.
4. Task 1a.4 (R6): `src/bin/channel.rs` with `escalate`, the `[[bin]]`, `commands/escalate/`, `tests/channel_command.rs`; commit `Add weforge-channel escalate, the command for the drills`.
5. Task 1a.5 (R7): `src/channel/mcp.rs`, the `serve` subcommand, `tests/channel_mcp.rs`; commit `Serve the Mayor's escalate tool over MCP`.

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

No watchdog, bridge, prompt, fragment or document change; no new crate; no change to the forge, move-parts, the merged check or the hand.

## Verification

Task 1a.1: `cargo test --test channel_message`. Task 1a.2: `cargo test --test channel_store --test channel_message`. Task 1a.3: `cargo test --test channel_send --test channel_store --test channel_message`. Task 1a.4: `cargo test --test channel_command --test pack`. Task 1a.5: `cargo test --test channel_mcp --test channel_command --test channel_send --test channel_message`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`. Store-backed tests are ignored outside nix; add `-- --include-ignored` where bd 1.3.2 and Dolt 2.6.2 are on `PATH`, as on Babbie. Preflight: `nix flake check` on the assembled tree. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR=/var/mnt/scratch/mayor-channel/target`.
