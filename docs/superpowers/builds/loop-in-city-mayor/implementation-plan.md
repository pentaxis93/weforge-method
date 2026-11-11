---
schema: gc.build.plan.v1
workflow:
  id: loop-in-city-mayor-1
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
      hash: sha256:1e822aca548cfdef4ace960545e97217e810420db605121fe35d877357a5f927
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

# weforge-method implementation plan: derive, publish's evidence, the fragment and the record (loop-in-city, part 5)

## Summary

Five tasks in one chain: `weforge-derive` reads a plan's part and writes the three files; `gc weforge-method derive` makes the part, runs upstream's script and prints the sling; publish writes the evidence, checked for store IDs; the fragment re-poured and the radicle skill's two sentences; ADR 0025, ADR 0022's amendment, the README, the roadmap and delivery. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-11-loop-in-city.md` (weforge-method), Part 5, with the plan's Global Constraints and Decisions.

## Current System

The pack's programs are Rust bins in `src/bin/` over modules in `src/`, run by `commands/<name>/run.sh` shims as `gc weforge-method <name>`, tested against `src/bin/test_double.rs`. Upstream's `create_beads_from_tasks.py`, in the gascity pack's `assets/scripts/`, reads a `## Bead Creation Payload` YAML block in `tasks.md`, makes the tasks, their `blocks` chain and the convoy in a rig's scope with `gc bd --rig` and `gc convoy --rig`, and writes a `## Created Beads` table and `status: created` back into the file; rerun with `--force`, it makes only the keys the table lacks and rewrites no bead. `gc formula show build-from-convoy --json` lists the formula `search_paths`, among them the gascity pack's `formulas/`. The pack's `formulas/publish.toml` runs `preflight`, `push` (`propose.md`, which assembles the items' commits and makes or updates the proposal) and `open-pr` (`merge.md`, gated by `merged.sh` running `weforge-merged-check`). The fragment, `template-fragments/weforge-method-mayor.template.md`, still carries the bead and convoy command forms, the seven-variable sling, `docs/superpowers/builds/<slug>/` and the artifact contracts, and after part 1 the wake's answers, the charge's record and the route audit; `tests/fragment.rs` pins its phrases. `skills/radicle/SKILL.md` describes pushing and merging. ADRs 0001 to 0024 are Proposed.

## Proposed Implementation

1. Task 5.1 (R1): `src/derive.rs`, `src/lib.rs`, `tests/derive.rs`, `tests/fixtures/derive/`; commit `Add derive's reading of a plan's part and its rendering of upstream's three files`.
2. Task 5.2 (R2): `src/bin/derive.rs`, `commands/derive/`, `src/derive.rs`, `Cargo.toml`, `tests/derive.rs`; commit `Add gc weforge-method derive, which makes a part's beads and build inputs from the approved plan through upstream's script`.
3. Task 5.3 (R3): `formulas/publish.toml`, `assets/workflows/publish/write-evidence.md`, `assets/scripts/checks/evidence.sh`, `src/evidence.rs`, `src/bin/evidence_check.rs`, `assets/workflows/publish/propose.md`, `tests/evidence.rs`, `tests/publish.rs`; commit `Have publish commit the build's final report as the change's evidence by slug, behind a check that fails while a store ID remains`.
4. Task 5.4 (R4): the fragment, `tests/fragment.rs`, `skills/radicle/SKILL.md`; commit `Re-pour the Mayor's fragment to what upstream has no notion of, with the handoff, the phase beads and record first, and add the radicle skill's two sentences`.
5. Task 5.5 (R5): ADR 0025, ADR 0022, `README.md`, `docs/roadmap.md`, `docs/delivery.md`; commit `Record that the Mayor reads three layers and that a part's inputs are derived from the plan, and describe derive and the evidence`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |

## Non-Goals

No change to upstream's script, skill or formulas; no change to the city's prompt; no new crate dependency; no delivery to Babbie in this part.

## Verification

Task 5.1: `cargo test --test derive`. Task 5.2: the same. Task 5.3: `cargo test --test evidence --test publish --test merged`. Task 5.4: `cargo test --test fragment --test skills --test links`. Task 5.5: `cargo test --test links --test pack --test skills`, then `nix flake check` detached with its log under `/var/mnt/scratch/loop-in-city/`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`. Preflight: `nix flake check`. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR=/var/mnt/scratch/loop-in-city/target`.
