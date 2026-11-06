---
schema: gc.build.plan.v1
workflow:
  id: workers-hands-method-1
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
      hash: sha256:048b605e37efeaa08cfd52f22a0955ca2f7eb4eee591bc4dbc3f62a237d50ea8
      ids: [R1, R2, R3, R4, R5, R6, R7]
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
---

# weforge-method implementation plan: the hand and its command (workers-hands, part 2)

## Summary

Three tasks in order: the agent with its tests, the program with its launcher and tests, the documents. Each task's bead carries its complete brief from the change's plan (weforge-infra, `docs/superpowers/plans/2026-11-06-workers-hands.md`, Part 2).

## Current System

The pack has no `agents/` directory; `tests/pack.rs` lists the pack directories it owns and would report `agents` as shadowing a Method directory. The crate builds `weforge-forge`, `weforge-bridge`, `weforge-move-parts`, `weforge-merged-check` and the test double from `src/bin/`; `flake.nix`'s package builds every binary and removes only the test double, so a new `[[bin]]` is installed without a flake change. `commands/move-parts/run.sh` is the launcher form (`exec weforge-move-parts "$@"`). `tests/fragment.rs` pins a prompt's sentences after whitespace is collapsed; `tests/move_parts.rs` runs a command through its launcher; `tests/support/mod.rs` and `src/bin/test_double.rs` give a harness whose double answers `gc`, `git` and `weforge-forge` by name from a fixture (answers mode). Children start through `weforge_method::process::run` with an explicit environment. gc 1.5.1: a pack agent without `scope` exists at the city and in every rig; `work_dir` is a Go template over `.RigRoot`, `.CityRoot` and `.AgentBase` (`<binding>.<alias>` for a session started with `--alias`); an existing git worktree at the resolved `work_dir` is reused; `idle_timeout` restarts an idle session; a session's alias is qualified as `<rig>/<binding>.<alias>` and mail resolves that form; `gc session new` defers the start to the reconciler, so the caller's directory is irrelevant; tmux refuses nesting only within one server.

## Proposed Implementation

1. Task 2.1 (R1, R2, R3): `tests/hand.rs` first, then `agents/hand/agent.toml` and `prompt.template.md`, and `"agents"` in `tests/pack.rs`'s owned list; commit `Declare the hand, the pack's session for a person`.
2. Task 2.2 (R4, R5, R6): `tests/hand_command.rs` first; `src/hand.rs` with `pub fn run(args: Args, env: &HashMap<OsString, OsString>) -> i32` and the functions `resolve_target`, `ensure_worktree`, `find_session`, `start_or_attach`; `src/bin/hand.rs` with clap as `src/bin/move_parts.rs`; `pub mod hand;` in `src/lib.rs`; the `[[bin]]` in `Cargo.toml`; `commands/hand/run.sh` and `help.md`; commit `Add weforge-hand, the command that starts a hand in the change's worktree`.
3. Task 2.3 (R7): the four documents; commit `Describe the hand and its command`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |
| R6 | covered |
| R7 | covered |

## Non-Goals

No change to the forge, the bridge, move-parts, the merged check, the formulas, the Mayor fragment or the flake.

## Verification

Task 2.1: `cargo test --test hand --test pack --test skills --test links`. Task 2.2: `cargo test --test hand_command --test pack`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`. Task 2.3: `cargo test --test links --test skills`. Preflight: `nix flake check` on the assembled tree. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR` under `/var/mnt/scratch`.
