---
schema: gc.build.plan.v1
workflow:
  id: parking-recovery-integration-1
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
      hash: sha256:aa521cf01fe783d863e0183e01531d1fe114027d95c945d37ec1f8cdb9bd6524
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

# weforge-method implementation plan: the integration pack's park (parking-recovery, part 4)

## Summary

Four tasks in one chain: the record's appended form and the item lane's three copies; the task review's four; the convoy review's three; the README and the delivery pointer. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-09-parking-recovery.md` (weforge-method), Part 4, whose table gives the ten paths and pristine digests at gascity-packs `0b0d962`.

## Current System

`methodologies/superpowers/` holds `pack.toml`, `upstream.toml` (four formula copies, five prompt copies and one fragment copy, each one substitution), `README.md`, `formulas/`, `assets/`, `template-fragments/` and `doctor/`; the prompt copies are the task review's `{target}.spec-compliance-review.md` and `{target}.code-quality-review.md`, which say the review context path is read from workflow root metadata, and Superpowers' `superpowers-development/implement.md` and the base's `build-from-review-base/finalize.md` and `repair-review.md`, which name the workflow root as the bead their record goes on and are not among the ten. The fragment copy is gascity's worker role, `template-fragments/gc-role-worker.template.md`, which adds one exception letting a worker update another bead its claimed bead's description or result contract tells it to, never to close it; it carries no header, and it is not among the ten. `tests/superpowers_pack.rs` allows only those entries and requires every file under `assets/` and `template-fragments/` to be a recorded copy (`the_packs_prompts_are_recorded_copies`, `the_packs_fragments_are_recorded_copies`). `tests/upstream.rs` reads each record's copies, strips a formula copy's `#` header (a prompt or fragment copy has none), undoes its substitution and compares the SHA-256 by spawning `sha256sum`. Upstream's prompts live at `superpowers/assets/workflows/<formula>/<step>.md` in the pack cache, the expansions' with a literal `{target}.` in the file name; a file at the same relative path in this pack wins in every rig, as the plan's spike showed. Four of the ten end in an empty line.

## Proposed Implementation

1. Task 4.1 (R1, R2, R3): the record's field and its tests; the paragraph; three copies; commit `Record copies that append one paragraph, and park the Superpowers item lane on a failure outside the code`.
2. Task 4.2 (R4): two copies, and the paragraph appended to the two that exist; commit `Park the Superpowers task review's lanes on a failure outside the code`.
3. Task 4.3 (R5): three copies; commit `Park the Superpowers convoy review's lanes on a failure outside the code`.
4. Task 4.4 (R6): the README and delivery; commit `Describe the Superpowers integration's park and the two pieces that are upstream's to have`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |
| R6 | covered |

## Non-Goals

No formula changes; no change to the neutral pack; no other prompt copied; nothing filed upstream.

## Verification

Tasks 4.1 to 4.3: `cargo test --test upstream --test superpowers_pack` and `gc lint methodologies/superpowers`. Task 4.4: `cargo test --test links`, then `nix flake check` detached with its log under `/var/mnt/scratch/parking-recovery/`. Each with clippy and fmt where code changed. Preflight: `nix flake check`. `CARGO_TARGET_DIR=/var/mnt/scratch/parking-recovery/target`.
