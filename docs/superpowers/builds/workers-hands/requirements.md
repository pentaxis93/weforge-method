---
schema: gc.build.requirements.v1
workflow:
  id: workers-hands-method-1
  formula: build-from-convoy
methodology:
  pack: weforge
  name: WeForge Method
producer:
  formula: planning-session
  stage: requirements
  attempt: 1
status: approved
trace:
  upstream: []
  coverage: []
---

# weforge-method requirements: the hand and its command (workers-hands, part 2)

## Problem Statement

The only session the weforge city starts for a person today is the core pack's pool worker, which claims routed work and drains. The change `workers-hands` gives the WeForge pack an agent `hand`: an interactive session for a person, or for a part of a repository no rig can take, declared without a scope so that a city that imports the pack gets `weforge-method.hand` and every rig `<rig>/weforge-method.hand`; and a command, `gc weforge-method hand <rig|city> <slug> [--repo <path>] [--no-attach]`, a Rust program `weforge-hand` in the pack's crate with the launcher `commands/hand/run.sh`, that makes the change's worktree on the slug's branch, starts the hand there with the slug as its alias and attaches, from inside the operator's own tmux. A spike in a scratch city settled how gc 1.5.1 lands a session in its worktree and what the manifest may carry; the plan (weforge-infra, `docs/superpowers/plans/2026-11-06-workers-hands.md`, Part 2, private) carries each task's complete brief into its bead.

## W6H

Who: a Sonnet 5.5 implementer per task. What: `agents/hand/`, `src/hand.rs`, `src/bin/hand.rs`, `commands/hand/`, their tests, the pack's documents. Why: so the city starts a session for a person with one command, lean and kept up. Where: the pack's crate and directories. When: after part 1's record is merged. How: as the task briefs say, tested as the pack's other prompts and programs are tested.

## User Stories

As the operator, from my own tmux seat I run `gc weforge-method hand <rig> <slug>` and a session opens in the change's worktree on the slug's branch, with the pack's skills and the rig's scope, waiting for my first message.

As the Mayor, I run the same with `--no-attach` for a part no rig can take and send the charge as the session's first message, addressed to the alias the command prints.

## Technical Stories

As a maintainer, `cargo test` pins the manifest's exact keys and the prompt's duties, and runs the command through its launcher against a test double for `gc` and `weforge-forge` and a real git repository.

## Behavior Requirements

- R1: `agents/hand/agent.toml` holds exactly `description`, `prompt_mode = "arg"` and `work_dir = "{{ if .RigRoot }}{{.RigRoot}}/worktrees{{ else }}{{.CityRoot}}/.gc/worktrees{{ end }}/{{.AgentBase}}"`, no `scope`, no `idle_timeout`, no `tmux_alias`.
- R2: `agents/hand/prompt.template.md` states the hand's duties: interactive; the charge in the first message after the prompt; until then it does nothing, loads no skill and answers in one line; it reads what the charge names whole before asking anything and starts from nothing else; it seeks no work, claims nothing, runs no formula, never drains, never runs `gc hook`, `drain-ack` or `request-restart`, sends nothing to `human`; the store by `gc bd` in a rig and `gc bd --city {{ .CityRoot }}` for the city's scope, pointing at CONTRIBUTING; its mail address `$GC_ALIAS`; the secret rule; the slug rule.
- R3: `tests/hand.rs` pins R1's keys and values and R2's sentences and absences, and `tests/pack.rs` accepts the `agents` directory.
- R4: `weforge-hand` resolves a rig by `gc rig list --json` or takes `--repo` with `city`; refuses a slug that is not a branch name or holds `/`, `--repo` with a rig, `city` without `--repo`, an unknown rig, and a directory at the worktree's path that is not a worktree (exit 2); makes the worktree `<worktrees>/weforge-method.<slug>` on the existing branch `<slug>` or on a new one from `weforge-forge default-branch`'s head, reusing an existing worktree; attaches to an existing open session of the alias instead of making another; otherwise runs `gc session new <target> --alias <slug> --title <slug> [--no-attach]` with `TMUX` removed from the child's environment; prints the worktree, branch, session and mail address lines; exits 0, 1 or 2 as the brief says.
- R5: `commands/hand/run.sh` is `#!/bin/sh` and `exec weforge-hand "$@"`, with `commands/hand/help.md` describing the forms, the inner client's prefix and the exit codes; `Cargo.toml` declares the `[[bin]]` so the flake's package installs it.
- R6: `tests/hand_command.rs` proves R4's behaviours through the launcher with the test double and real git, the eight scenarios of the brief.
- R7: `README.md`, `docs/delivery.md`, `docs/roadmap.md` and `AGENTS.md`'s Sessions section describe the hand, the command and the five programs, citing weforge-commons ADR 0015.

## Example Mapping

Given a rig with no branch `x` and no session, `gc weforge-method hand rig x --no-attach` makes `<rig>/worktrees/weforge-method.x` on branch `x` from the forge's head and calls `gc session new rig/weforge-method.hand --alias x --title x --no-attach` without `TMUX`. Given an open session of alias `x`, it attaches and makes nothing. Given a plain directory at the path, it refuses with exit 2 and no `gc` call. Given `city` with `--repo <path>`, the worktree is `<city>/.gc/worktrees/weforge-method.x` and the target `weforge-method.hand`.

## Acceptance Criteria

R1 to R7 hold; `cargo test` with the new tests, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the assembled tree at the preflight.

## Out Of Scope

The pack's Mayor fragment (the sixth change's); the city's pin and hooks (part 5); any change to the forge, the bridge, move-parts, the merged check or the formulas.

## Open Questions

None.
