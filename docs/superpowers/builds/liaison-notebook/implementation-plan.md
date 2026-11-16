---
schema: gc.build.plan.v1
workflow:
  id: liaison-notebook-1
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
      hash: sha256:5a7dd77fe317007f729cfa993d9f590c6e7dacf59443a69b398c5f713b28895f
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

# weforge-method implementation plan: the notebook's skill and the texts that start it (liaison-notebook, part 1)

## Summary

5 tasks in one chain. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-16-liaison-notebook.md` (weforge-method), Part 1, with the plan's Global Constraints and Decisions. The part is built on the texts `operator-intent`'s part 1 leaves on `main`; four briefs read a text that change rewrites, as the plan's "The order" lists.

## Current System

The liaison's prompt, as `operator-intent`'s Task 1.2 re-pours it with the operator's four fixes (the three doors, a proposal's deadline, nothing that matters living only in the conversation, every rule with its reason), keeps two standing duties, a decision on its bead and a standing decision on the bead of the operator's standing decisions, and on every start reads its unread mail from itself; it names no notebook, and nothing tells it when to read or write what it learns. `agents/liaison/agent.toml` declares the liaison city-scoped in `.gc/agents/liaison` with no `env`, so the harness's memory loads the folder the liaison shares with the Mayor. `leave-note` has three steps, the first placing what belongs to the city; `fresh-start` begins a liaison with no leave-note from the stores and the operator's own record alone. The README, the skills' README and the roadmap describe the liaison, its two commands and `weforge-method.handover`. Gas City 1.5.1 merges a pack agent's `env` with a city's patch, mails a session `context cycle` before a compaction and injects it into the next turn, and keeps a session's working directory across its restarts, as the plan's readings at the pin show (`/var/mnt/scratch/liaison-notebook/plan/pin-read.md`). The tests assert phrases of the prompts and skills as written; `tests/liaison.rs` holds that the prompt names no path, host or tool.

## Proposed Implementation

1. Task 1.1 (R1): `skills/notebook/SKILL.md`, `tests/notebook.rs`; commit `Give the liaison a notebook of its own, and a skill that says when to read and write it`.
2. Task 1.2 (R2): `agents/liaison/prompt.template.md`, `agents/liaison/agent.toml`, `tests/liaison.rs`; commit `Have the liaison keep its notebook, read it at every start, and turn its harness's memory off`.
3. Task 1.3 (R3): `skills/leave-note/SKILL.md`, `skills/fresh-start/SKILL.md`, `tests/skills.rs`; commit `Have leave-note make the notebook's pass, and a fresh start begin from the notebook`.
4. Task 1.4 (R4): `README.md`, `skills/README.md`, `docs/roadmap.md`, `tests/pack.rs`; commit `Describe the liaison's notebook, its skill and its setting in the README and the roadmap`.
5. Task 1.5 (R5): the record `docs/adr/0032-the-liaison-keeps-a-notebook-of-its-own-private-and-without-authority-and-its-instructions-change-only-with-the-operator-s-consent.md`, `tests/pack.rs`; commit `Record that the liaison keeps a notebook of its own, and changes its instructions only with the operator's consent`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |

## Non-Goals

No change to any program, to the Mayor's fragment, to `operator-intent`'s shared rule, to the liaison's description, to what the liaison may answer, to routine policy or to the three doors; no command of the pack for forgetting; no remote, retrieval or embeddings for the notebook; no text of any notebook in a test or a fixture; no record in weforge-commons; no past spec, plan, build or evidence rewritten.

## Verification

Task 1.1: `cargo test --test notebook --test skills --test links`. Task 1.2: `cargo test --test liaison --test pack --test links`. Task 1.3: `cargo test --test skills --test links`. Task 1.4: `cargo test --test pack --test links`. Task 1.5: `cargo test --test pack --test links`, then `nix flake check` detached with its log under `/var/mnt/scratch/liaison-notebook/`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`, and each new test seen failing before its change. Preflight: `nix flake check`. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR=/var/mnt/scratch/liaison-notebook/target`.
