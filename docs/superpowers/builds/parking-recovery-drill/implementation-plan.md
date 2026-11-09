---
schema: gc.build.plan.v1
workflow:
  id: parking-recovery-drill-1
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
      hash: sha256:3adc8c09c7335ac24ba3daff9c1dcc7c31cac9c49f1c139a3a9b62460a7aa543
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

# weforge-method implementation plan: rust-shop's deferred review findings (parking-recovery, the drill's part)

## Summary

Three tasks in one chain: the forge reads Radicle's output strictly; the bridge keeps a child's output when it is cut short; the package, its check and its documents. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-09-parking-recovery.md` (weforge-method), Part 7, "The drill's part".

## Current System

`src/forge.rs`'s patch state walks Radicle's `timeline` from its end and skips an entry that is not a string; `src/bin/forge.rs`'s `PythonStyle` formatter writes every ASCII character raw, DEL included. `src/bridge.rs` runs a scope's sync through `process::run`, which collects the child's output and returns it at exit, and the bridge prints it then; `src/process.rs` also has `run_bounded` and `run_attached`; the bridge runs no `bd reclaim`. `flake.nix`'s package `weforge-method` runs `cargo test -- --include-ignored` as its check phase, `checks.programs` is the same package, and no `meta.mainProgram` is set. The tests run from `tests/` with the harness in `tests/support/mod.rs`. The part runs through `superpowers-build-from-convoy`: per task, Superpowers' TDD lane (a failing test first) and its spec-compliance and code-quality reviews. A lane that meets a failure outside the code parks its step and tells the Mayor, as the pack's parking rule says; nothing in this part changes for it.

## Proposed Implementation

1. Task D.1 (R1, R2): `src/forge.rs`, `src/bin/forge.rs`, `tests/forge.rs`; commit `Fail the forge's patch read on a timeline entry that is not a string, and escape DEL as Python did`.
2. Task D.2 (R3): `src/process.rs`, `src/bridge.rs`, `tests/bridge.rs`; commit `Stream the bridge's child output, so that a run cut short keeps it`.
3. Task D.3 (R4, R5): `flake.nix`, `README.md`, `skills/README.md`, `docs/delivery.md`, the skills' `SKILL.md` wrapping, a flake test; commit `Build the package without its tests, run them in the check, and tidy the documents the rust-shop review noted`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |

## Non-Goals

No change to the forge's verbs or contract beyond the failure on a malformed entry; no change to the bridge's publication; no new crate; no delivery to Babbie in this part.

## Verification

Task D.1: `cargo test --test forge`. Task D.2: `cargo test --test bridge --test bridge_dolt --test order`. Task D.3: `cargo test --test pack --test links --test skills`, then `nix flake check` detached with its log under `/var/mnt/scratch/parking-recovery/`. Each with clippy and fmt. Preflight: `nix flake check`. `CARGO_TARGET_DIR=/var/mnt/scratch/parking-recovery/target`.
