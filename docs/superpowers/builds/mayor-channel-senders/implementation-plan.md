---
schema: gc.build.plan.v1
workflow:
  id: mayor-channel-senders-1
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
      hash: sha256:65e9494a1fde3624e1c0316aba9706b55d4f1c98ac4357356aaf79b91690caa3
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

# weforge-method implementation plan: the senders and the record (mayor-channel, part 1c)

## Summary

Three tasks in order: the bridge's outcome and its persistent error; the prompts and the Mayor's fragment; the pack's documents and ADR 0021. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-07-mayor-channel.md` (weforge-method), Part 1c.

## Current System

`src/bridge.rs` publishes each scope, records an accepted push in `weforge/bridge.json` (`ref`, `commit`, `dolt`) for pushed scopes alone, mails `human` once per refusal with a dedup key, prints any other error to standard error, returns the first failing status, and writes no order outcome; `tests/bridge.rs` runs it against the test double's bridge mode, whose `gc` accepts only `mail send human … --dedup …`, and `a_forge_error_fails_the_scope_without_mail` pins the silence. `assets/workflows/publish/merge.md` and both `publish.md` pointers mail `human`, pinned by `tests/publish.rs`; the Mayor's fragment briefs by mail to `human` and waits for the operator's word twice, pinned by `tests/fragment.rs`. gc 1.5.1 creates `GC_ORDER_OUTCOME_FILE` empty and decodes core's declaration (`skipped` or `partial`, a reason, scopes) only from a run that exits 0 (the plan's spike). ADR 0020 is Proposed, so it is revised in place. The pack's documents count five programs.

## Proposed Implementation

1. Task 1c.1 (R1, R2): `src/bridge.rs`, the double's bridge mode, `tests/bridge.rs`, `tests/order.rs`; commit `Record the bridge's outcome and tell the Mayor of an error that persists`.
2. Task 1c.2 (R3, R4): the three prompts, the fragment, `tests/publish.rs`, `tests/fragment.rs`; commit `Send the pack's escalations to the Mayor, and give it the channel's instructions`.
3. Task 1c.3 (R5): ADR 0021, ADR 0020, `README.md`, `docs/delivery.md`, `docs/roadmap.md`; commit `Record the Mayor's channel and describe it in the pack's documents`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |

## Non-Goals

No change to the channel or the watchdog; the hand's prompt keeps its text; no change to the formulas' steps, the forge, move-parts or the merged check.

## Verification

Task 1c.1: `cargo test --test bridge --test order --test bridge_dolt`. Task 1c.2: `cargo test --test fragment --test publish --test hand --test links`. Task 1c.3: `cargo test --test links --test skills --test pack` and the brief's grep. Each with clippy and fmt. Preflight: `nix flake check`.
