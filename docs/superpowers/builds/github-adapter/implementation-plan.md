---
schema: gc.build.plan.v1
workflow:
  id: github-adapter-1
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
      hash: sha256:d215a5f605eef287f636fff608bf829bf7365e18ba96dcc0f6b0180fde8f9565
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

# weforge-method implementation plan: the GitHub adapter (github-adapter, part 4)

## Summary

Eight tasks in one chain: the forge read from the project's file, the adapters behind one seam; the GitHub adapter's repository, credential, `default-branch` and `push-ref`; `state`, with `base`, `ci` and the wait; `propose`; `merge` and `delete`; `review` and `reviews` on both adapters; the callers; the documents, the record and the test that there is one path. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-12-github-adapter.md` (weforge-method), Part 4, with the plan's Global Constraints and Decisions.

## Current System

`weforge-forge` (`src/bin/forge.rs` over `src/forge.rs`) prints one JSON line and exits 0, 3 (`refused`) or 1 (`error`); its six verbs are `default-branch`, `state`, `propose`, `merge`, `delete` and `push-ref`, and its one adapter, Radicle, drives `rad` and `git`, restoring `HOME` and `PATH` for its children since the merged check's gate replaces the one and strips the other. The forge is chosen by `--forge`, defaulting to `WEFORGE_FORGE` or `radicle`. Callers pass `--repo`: publish's three steps (`assets/workflows/publish/`), the merged check (`src/merged.rs`), the bridge (`src/bridge.rs`, which reads a plain push's `target-moved` refusal as a pruned hub and replaces under a lease), the hand command (`src/hand.rs`) and the stacked worktree's prompt. `tests/forge.rs` runs the program against the test double in answers mode, keyed on each program's exact arguments. The `ship` and `radicle` skills drive `rad` and `git push` themselves; the Mayor's fragment says every forge operation goes through `weforge-forge` but gives no form for merging a hand's branch; the hand's prompt says nothing of the forge. `toml` 0.8 is a test dependency. ADRs 0001 to 0024 are this repository's records, ADR 0020 that the bridge mirrors a scope's hub to its forge.

## Proposed Implementation

1. Task 4.1 (R1): `src/forge/{mod,radicle,project}.rs`, `src/bin/forge.rs`, `Cargo.toml`, `tests/forge.rs`, `tests/forge_project.rs`; commit `Read a project's forge from its .weforge/config.toml, behind one seam for the adapters`.
2. Task 4.2 (R2): `src/forge/github.rs`, `src/forge/{mod,radicle}.rs`, `tests/forge_github.rs`, `tests/fixtures/github/`; commit `Add the GitHub adapter's repository, its credential, default-branch and push-ref`.
3. Task 4.3 (R3): `src/forge/{mod,github,radicle}.rs`, `src/bin/forge.rs`, `src/clock.rs`, `tests/forge.rs`, `tests/forge_github.rs`, fixtures; commit `Read a GitHub pull request's state, with its checks in ci and a wait for them`.
4. Task 4.4 (R3): `src/forge/{mod,github,radicle}.rs`, `src/bin/forge.rs`, `tests/forge.rs`, `tests/forge_github.rs`, fixtures; commit `Propose GitHub pull requests from the change's branch, and recover one already opened`.
5. Task 4.5 (R4): `src/forge/{mod,github,radicle}.rs`, `src/bin/forge.rs`, tests, fixtures; commit `Merge GitHub pull requests by the repository's own method, never over unfinished or failed checks`.
6. Task 4.6 (R5): `src/forge/{mod,github,radicle}.rs`, `src/bin/forge.rs`, tests, `tests/fixtures/{github,radicle}/`; commit `Record and read reviews through the forge contract, each naming itself as the factory's own`.
7. Task 4.7 (R6): `assets/workflows/publish/{propose,merge}.md`, `skills/{ship,forge,radicle}/SKILL.md`, `skills/README.md`, the fragment, `agents/hand/prompt.template.md`, `tests/{publish,skills,fragment,hand}.rs`; commit `Bring publish, ship, the Mayor and the hands through the forge contract, and add the forge skill`.
8. Task 4.8 (R7): `tests/one_path.rs`, a new ADR and ADR 0020's amendment, `README.md`, `docs/delivery.md`, `docs/roadmap.md`, `AGENTS.md`; commit `Record that every forge operation goes through the forge contract to the forge a project names, and test that there is one path`.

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

No new crate dependency (`toml` moves from the test dependencies); no change to the bridge, the merged check, the hand command or the stacked worktree beyond what the briefs name; no HTTP client in the crate; no delivery to Babbie in this part; no Radicle answer read today changes.

## Verification

Task 4.1: `cargo test --test forge --test forge_project --test bridge --test merged --test hand_command`. Task 4.2: `cargo test --test forge --test forge_project --test forge_github --test bridge`. Task 4.3: `cargo test --test forge --test forge_github --test forge_project --test merged --test bridge`. Task 4.4: `cargo test --test forge --test forge_github --test forge_project`. Task 4.5: `cargo test --test forge --test forge_github --test merged`. Task 4.6: `cargo test --test forge --test forge_github`. Task 4.7: `cargo test --test publish --test skills --test fragment --test hand --test links`. Task 4.8: `cargo test --test one_path --test links --test pack --test skills`, then `nix flake check` detached with its log under `/var/mnt/scratch/github-adapter/`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`. Preflight: `nix flake check`. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR=/var/mnt/scratch/github-adapter/target`.
