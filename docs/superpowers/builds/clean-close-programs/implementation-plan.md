---
schema: gc.build.plan.v1
workflow:
  id: clean-close-1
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
      hash: sha256:2764fed356d6502b3b6c31f22d0fbad28769a7b705c4d1922ea63b1f006d9494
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

# weforge-method implementation plan: the programs (clean-close, part 1)

## Summary

Eight tasks in one chain: `delete-ref` and `branches`, and the forge's help; the build commit; the litter and `hand`; `weforge-close hand`; `close build`; `close sweep` and `left-behind`; `weforge-pin`, its order, command and `pin-level`; the two records. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-12-clean-close.md` (weforge-method), Part 1, with the plan's Global Constraints and Decisions.

## Current System

`weforge-forge` (`src/bin/forge.rs` over `src/forge.rs`) prints one JSON line and exits 0, 1 (`error`) or 3 (`refused`); its verbs are `default-branch`, `state`, `propose`, `merge`, `delete` and `push-ref`, the Radicle adapter reading the node's namespace in storage under `RAD_HOME` for a lease (`storage_ref`, `stored`); its help says `gascity-pilot`. No program prints a version. `src/hand.rs` makes a change's worktree at `<worktrees>/weforge-method.<slug>` through the rig's `worktrees` link, refuses any directory there that git does not list, and starts the hand session with the slug as alias; `src/stop.rs` stops a build whole; `src/merged.rs` is publish's merged check. Publish's `open-pr` closes the part and removes the delivery worktree and branch after a confirmed merge; nothing removes item worktrees, working directories, hands or forge branches. The city's pin is moved by hand. The pack's checks are `doctor/formulas-win`; its orders are under `orders/`; its commands under `commands/<name>/{run.sh,help.md}`; ADRs 0001 to 0025 are the series. Tests run programs against `src/bin/test_double.rs`.

## Proposed Implementation

1. Task 1.1 (R1, R2): `src/forge.rs` (or the Radicle adapter behind the seam), `src/bin/forge.rs`, `tests/forge.rs`; commit `Add delete-ref and branches to the forge contract's Radicle adapter, and describe the forge as it is`.
2. Task 1.2 (R2): `src/version.rs`, `src/lib.rs`, every `src/bin/*.rs` but the double, `flake.nix`, `tests/version.rs`, `tests/pack.rs`; commit `Make every program print the commit it was built from`.
3. Task 1.3 (R3): `src/litter.rs`, `src/lib.rs`, `src/hand.rs`, `commands/hand/help.md`, `tests/hand_command.rs`, `tests/hand.rs`; commit `Take a directory holding only a session's files as absent in hand, and print the worktree's real path`.
4. Task 1.4 (R4): `src/close.rs`, `src/bin/close.rs`, `src/merged.rs`, `src/lib.rs`, `Cargo.toml`, `commands/close/{run.sh,help.md}`, `README.md` and `docs/delivery.md` (the program lists), `tests/close_hand.rs`; commit `Add weforge-close hand, which removes what a hand's merged work left, run as gc weforge-method close`.
5. Task 1.5 (R5): `src/close.rs` or `src/close/build.rs`, `tests/close_build.rs`, `tests/fixtures/close/`; commit `Add weforge-close build, which removes what a merged build left and closes its convoy and part`.
6. Task 1.6 (R6): `src/close.rs` or `src/close/sweep.rs`, `doctor/left-behind/{doctor.toml,run.sh,help.md}`, `commands/close/help.md`, `tests/close_sweep.rs`, `tests/doctor.rs`; commit `Add weforge-close sweep for what merged work already left, and the left-behind check that runs its dry run`.
7. Task 1.7 (R7): `src/pin.rs`, `src/bin/pin.rs`, `src/lib.rs`, `Cargo.toml`, `orders/pin.toml`, `commands/pin/{run.sh,help.md}`, `doctor/pin-level/{doctor.toml,run.sh,help.md}`, `README.md` and `docs/delivery.md` (the program lists), `tests/pin.rs`, `tests/order.rs`, `tests/doctor.rs`; commit `Add weforge-pin and its order, which bring the city's pin level with the pack whenever its programs are installed, and the pin-level check`.
8. Task 1.8 (R8): two new records in `docs/adr/`, `docs/adr/0011-discarded-work-is-deleted-not-archived.md`, `docs/adr/0019-the-weforge-pack-is-the-method-in-the-city.md`; commit `Record that the step that confirms a merge removes what the work left, and that the pin follows the pack by an order`.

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

No new crate dependency; no change to publish's prompts, the pointers, the skills, the fragment or the documents beyond the help the briefs name; no GitHub adapter; no change to `weforge-stop`; no delivery to Babbie in this part; no Radicle answer read today changes.

## Verification

Task 1.1: `cargo test --test forge`. Task 1.2: `cargo test --test version --test pack`, then `nix build .#weforge-method` and its `weforge-forge --version`. Task 1.3: `cargo test --test hand_command --test hand`. Task 1.4: `cargo test --test close_hand --test merged --test hand_command`. Task 1.5: `cargo test --test close_build --test close_hand`. Task 1.6: `cargo test --test close_sweep --test doctor`. Task 1.7: `cargo test --test pin --test order --test doctor`. Task 1.8: `cargo test --test links --test pack`, then `nix flake check` detached with its log under `/var/mnt/scratch/clean-close/`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`, and each new test seen failing before its change. Preflight: `nix flake check`. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR=/var/mnt/scratch/clean-close/target`.
