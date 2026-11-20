# Final report: the wait's record and the close at an owner's merge (owner-merge, Tasks 2.1 to 2.5)

## Summary

The `superpowers-build-from-convoy` run for this change finished with every
prerequisite artifact present, implementation evidence for all five tasks, an
approved review and no repair needed. Tasks 2.1 to 2.5 landed as five stacked
commits in `weforge-method` (`7bad115`, `c7c1442`, `04dd132`, `ac65a4b`,
`dc47632`), 23 files, 3249 insertions and 168 deletions against `531f71b`.

- **Entrypoint:** `build-from-convoy`. The run started from the existing
  implementation convoy.
- **Upstream stages skipped because approved artifacts already existed:**
  requirements, implementation plan, plan review (none recorded) and
  decomposition. Their artifacts are `requirements.md`,
  `implementation-plan.md` and `tasks.md` in the build's artifact root. The run
  did not re-run implementation drafting; it drained the convoy's tasks.

## Outcome

- **Review verdict:** approved. The implementation review
  (`gc.build.review.v1`, `status: approved`) and the gap-analysis review both
  approved on the first attempt, with no Critical or Important finding.
- **Repair:** `gc.build.repair_status=not_needed`. The review-fix lane was a
  no-op: no code edited, no commit made.
- **Implementation drains:** Tasks 2.2 to 2.5 passed the implementation drain
  (`gc.outcome=pass`); Task 2.1's item root is from the earlier run of the same
  convoy.
- **Requirements coverage:** REQ-1 to REQ-5 covered (table below).
- **Drift check:** the reviewed head `dc47632` is the head of the build's
  worktree, clean and detached, and the diff reviewed (`git diff 531f71b
  dc47632`) is the diff delivered. No branch carried the stack yet.
- **Verification in this lane** (rerun at `dc47632`, with a scratch
  `CARGO_TARGET_DIR`):
  - `cargo fmt --check`: clean.
  - `cargo test --test wait --test merged --test close_build --test close_hand --test close_sweep --test version --lib`:
    every suite passed (lib 65, close_build 35, close_hand 35, close_sweep 21,
    merged 14, version 2, wait 6), 0 failed.
  - `cargo clippy --all-targets -- -D warnings`: finished with no warnings.
  - `nix flake check`: not rerun in that lane. The implementation review
    recorded `all checks passed!` at `dc47632`. The publish step's preflight
    and push run it again.
- **Publish authorization:** the workflow variables set `push=true` and
  `open_pr=true`, so the publish step may push the stack and open a pull
  request. Merging is not authorized, and the factory's merge setting leaves
  the merge to the owner.
- **Next action:** the publish step pushes the stack and opens the proposal
  for review; the owner merges it. The close at a merge is the feature this run
  built, so it will be the first to exercise it. Task 7.2's drill follows (see
  the risks below).

| ID | Status |
| --- | --- |
| REQ-1 | covered |
| REQ-2 | covered |
| REQ-3 | covered |
| REQ-4 | covered |
| REQ-5 | covered |

## Artifacts

All in the build's artifact root, outside the delivered source tree and not
committed.

- Requirements: `requirements.md`
- Plan: `implementation-plan.md`
- Plan review: none recorded
- Decomposition: `tasks.md`
- Implementation evidence: `implementation-summary-2.1.md` to
  `implementation-summary-2.5.md`, `task-2.N.diff`, `task-review-2.N*.md`,
  `spec-compliance-2.N*.md`, `code-quality-2.N*.md`, `spec-fix-2.N*.md`
- Review: `code-review-context.md`, `implementation-review-report.md`,
  `gap-analysis-report.md`
- Review fix: `review-fix-summary.md`
- Final report: `final-report.md`

## Remaining Risks

None of these blocks the change. Each is recorded for a later task or for the
owner's judgment.

1. **A part can close with a round's newest head neither merged nor kept by a
   ref** (`src/close/build.rs:1018`; implementation review Minor 1, gap
   analysis A3). It needs an owner who merges their own revision after a round
   when the default branch holds the tested commit and not the newest head. No
   work is lost, because the head stays in its hand's worktree and `close hand`
   refuses to remove an unproven tip. Follow-up: close only where the newest
   head is held, proven or kept by the ref.
2. **The sweep's step 1 can still close a waiting part**
   (`src/close/sweep.rs:416`). Steps 2 and 3 skip a part that carries
   `weforge.wait.proposal`; step 1 does not. This release's flows never reach
   it, since a build that ended at `proposed` records no `merged_commit`.
   Follow-up: apply the `waits` check in `close_confirmed`'s part step.
3. **`weforge-wait record --repo` with a relative path** (`src/wait.rs:357`)
   stores the joined path unnormalised. The value is absolute and works.
   Follow-up: `canonicalize`.
4. **Two round-head tests model `weforge.wait.heads` with the tested commit
   last** (`tests/close_build.rs:1726`, `:1762`; gap analysis A1). Follow-up: a
   test with `heads = "<tested> <round>"`.
5. **Help wording** (`commands/close/help.md`, step 2; gap analysis A2) says the
   Mayor deletes the ref "once the work in it is settled", where the spec says
   "once a decision to give the commits up is recorded on the part". Follow-up:
   align the wording.
6. **Drill watch (Task 7.2).** The guard applies to the factory's own merge. If
   a member's pool session is listed open after it drained, that member's
   worktree is left with `an open session names it` where today it is removed,
   and the sweep takes it later. No test here can show it without the live
   city.
7. **Unverified in this lane:** `nix flake check` (see above), and the live
   city behaviour that the constraints ruled out of the tests.
