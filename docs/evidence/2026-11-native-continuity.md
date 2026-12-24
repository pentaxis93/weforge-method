# Final report: the hands (native-continuity), Part 1

## Summary

The `superpowers-build-from-convoy` workflow built Part 1 of
native-continuity, "the hands", in the weforge-method rig repository. The change
is eight commits stacked on main's head `6a0d81d`, with tip `b6e6727`
(27 files, +2235/−120; diff sha256
`de0b7143ade4629d4cf00d959eb4edb88704db5ebead389a9030c4a4c35fc13a`, recomputed
by the finalize stage and equal to the review's). It adds the charge record's
fragment, the `weforge-launch` program, the pack's `hand` provider and agent,
the hand's prompt, the close's release of a closed hand's beads, the Mayor's
section on hands with the routing invariant's test, the handover skill's reach
to a hand, and the documents, ADR 0033 and the ledger of departures.

**Entrypoint.** The run started at the `build-from-convoy` entrypoint: the
implementation convoy already existed. Skipped because their approved artifacts
already existed: requirements, plan, decomposition, and creation of the
implementation convoy. No plan-review artifact was provided; the plan was
approved earlier as the design plan
`docs/superpowers/plans/2026-11-17-native-continuity.md` (Part 1),
at commit `34ecf013f2b1` in this repository's history. Stages run
here: convoy drain through `superpowers-implementation` and
`superpowers-development-item`, code review (`superpowers-review`), review
repair (not needed), and the finalize stage.

## Outcome

Status: **approved**; the workflow root takes `gc.outcome=pass`.

- Review verdict: `approved`, from both lanes on the first attempt
  (`request-code-review` approve; `gap-analysis-review` approve). No Critical,
  Important or required finding.
- Repair: `gc.build.repair_status=not_needed`. The fix lane ran as a no-op; no
  code changed after the reviews, so the tip stays `b6e6727`.
- Implementation: the implementation convoy closed with all eight members
  passed, one commit each, and eight implementation summaries
  (`gc.implementation.summary_count=8`). Every task's spec-compliance and
  code-quality reviews closed with the verdict `done`.
- Verification run again by the finalize stage in a clean worktree detached at
  `b6e6727`:
  - `git diff 6a0d81d b6e6727 | sha256sum` equals the review's hash.
  - `cargo test --all-targets`: 974 passed, 0 failed, 117 ignored. This equals
    the review's count. The ignored tests need bd, Dolt and curl on `PATH` and
    run under `nix flake check`.
  - `cargo clippy --all-targets -- -D warnings`: clean.
  - `nix flake check` was not run again by the finalize stage. Its pass (`all
    checks passed!`, exit 0) rests on the implementation's record
    (`implementation-summary-1.8.md`) and the reviewers' acceptance of it.
- Publish authorization: `push=true` and `open_pr=true` in the root's variables.
  The finalize stage itself pushes nothing.
- Next action: the publish step. No branch held the stack when the report was
  written, so publish makes a branch from `b6e6727` before it pushes or opens a
  patch. This repository delivers by Radicle patch (`docs/delivery.md`; the
  `radicle` and `ship` skills), so the publish step takes the `open_pr` request
  as a request to open a patch there, and then `ship` carries it through
  reshape, review, merge and delivery.

## Artifacts

All were produced in the build's worktree:

| Artifact | File or record |
| --- | --- |
| Requirements | `requirements.md` |
| Plan | `implementation-plan.md` (design plan: `docs/superpowers/plans/2026-11-17-native-continuity.md`, Part 1) |
| Plan review | not provided |
| Decomposition | `tasks.md` (Tasks 1.1 to 1.8) |
| Implementation convoy | the convoy of eight members |
| Implementation summaries | `implementation-summary-1.1.md` to `implementation-summary-1.8.md` |
| Per-task reviews | `task-review/` |
| Code-review context | `code-review-context.md` |
| Code review | `implementation-review-report.md` (approve) |
| Gap analysis | `gap-analysis-report.md` (approve) |
| Review-fix summary | `review-fix-summary.md` (no-op) |
| Final report | `final-report.md` |

| ID | Status |
| --- | --- |
| REQ-1 | covered |
| REQ-2 | covered |
| REQ-3 | covered |
| REQ-4 | covered |
| REQ-5 | covered |
| REQ-6 | covered |
| REQ-7 | covered |
| REQ-8 | covered |

Both review lanes list each of REQ-1 to REQ-8 as covered, with the files and
tests that hold it.

## Remaining Risks

- **Minor findings, not acted on** (optional polish, none required by a
  requirement):
  1. `release_beads` in `src/close/hand.rs` applies `?` to each scope, so a
     failure in the rig's scope means the city's scope is not tried until a
     re-run. The close is idempotent.
  2. The Mayor's first charging step and the hand's recording of a spoken
     charge give no command to add the record as a comment, nor one for the
     nudge.
  3. A few lines pass the 80-column wrap (the Mayor fragment's lines 225 and
     260, and one README passage).
  4. The rendered charge record sits at column 0 inside numbered step 2 of the
     hand's prompt. The session reads the prompt as text and `gc prime --strict`
     renders it cleanly.
  5. Two rules in the hand's prompt could carry their full reason.
- **Unrun in the finalize stage:** `nix flake check`, which rests on the
  recorded pass at Task 1.8's tree. The tip is that tree (`b6e6727` is Task
  1.8's commit), so the record applies to it.
- **Pre-existing:** `cargo fmt --check` differs only in `tests/order.rs:54`,
  which predates the change.
- **Not published when the report was written:** the stack lived in the rig's
  object store as detached worktrees, with no branch and no patch.
- **ADR 0033 is `Proposed`.** The operator's acceptance of it is not part of
  this workflow.
