# Final report: city-performance's plan revised (gc-main-lane, Part 1)

## Summary

Task 1.1 of gc-main-lane's plan is built, reviewed and approved. It revises
`docs/superpowers/plans/2026-11-21-city-performance.md` to say what the
operator decided on 2026-11-21: the city moves to a Gas City built from
upstream main with the proxied-native lane on. Part 3 shrinks to five tasks
(old 3.1, 3.4, 3.6 and 3.8, and a new Task 3.5 for the completion sweep's
stamps), derived only after gc-main-lane's stage 2 is judged, on the main
series. Part 8 is dropped to one paragraph. The order, the delivery table and
Decision 29 follow.

The change is text only: one file, two commits on top of `2d67d8b9`. It is
not pushed and no patch is open; the publish stage does that.

## Outcome

- Status: approved. No blocker.
- Entrypoint: the run started from `superpowers-build-from-convoy`, the
  continuation that begins with an implementation convoy that already exists
  (one member, Task 1.1).
- Skipped upstream stages: requirements, implementation plan and
  decomposition were not run in this workflow. Their approved artifacts
  already existed (`requirements.md`, `implementation-plan.md`, `tasks.md`,
  all `status: approved` or `created`), and the convoy was already created
  from `tasks.md`. No plan review artifact was supplied.
- Implementation: the convoy's one item drained through
  `superpowers-development-item` and closed `gc.outcome=pass`. Commit
  `9bd6fb1d`, "Shrink city-performance's part 3, drop its part 8 and revise
  its order".
- Review: attempt 1 returned `iterate` (implementation review) with one
  required finding, R1: "What goes to the operator" still listed the move to
  upstream main, which the operator had decided. The fix lane repaired it in
  commit `0ee9a182`, "Stop listing city-performance's decided and moot
  matters for the operator", and resolved the minor findings M1 and G2.
  Attempt 2 returned `approve` from both the implementation review and the
  gap-analysis review. `gc.build.code_review_status=approved` at
  2026-11-22T09:52:18Z.
- Repair: `gc.build.repair_status=not_needed`. The repair-review step closed
  `pass`, with no code mutation.
- Drift: none found. The change's worktree is clean at `0ee9a182`, and the
  diff against `2d67d8b9` is one file (+157 −359).
- Publish authorization: granted by the workflow's variables, `push=true` and
  `open_pr=true`. Publish opens a Radicle patch for the two commits. Nothing
  here merges it; merging is the ship practice's and the Mayor's.
- Next action: the publish stage pushes `9bd6fb1d` and `0ee9a182` and opens
  the patch, with `nix flake check` at its preflight. The part is done when
  the merge is on `main`; delivery is the pin's move alone, since the change
  is text only.

## Artifacts

| Artifact | Where |
| --- | --- |
| Requirements | the build's `requirements.md` |
| Plan | the build's `implementation-plan.md` |
| Plan review | none supplied |
| Decomposition | the build's `tasks.md` |
| Implementation convoy | the build's one-member convoy |
| Implementation summary | the build's `implementation-summary.md` |
| Implementation review | the build's `implementation-review-report.md` |
| Gap-analysis review | the build's `gap-analysis-report.md` |
| Review-fix summary | the build's `review-fix-summary.md` |
| Check log after the repair | the build's `flake-check-review-fix.log` |
| Spec | `docs/superpowers/specs/2026-11-22-gc-main-lane-design.md` |
| Approved plan | `docs/superpowers/plans/2026-11-22-gc-main-lane.md` (Part 1) |

## Coverage

Requirement 1 is covered: the plan says plainly what the operator decided on
2026-11-21 and what gc-main-lane does with it, and nothing decided is put
back to the operator.

## Verification

Run in this lane, in the worktree at `0ee9a182`:

- `git status --short`: clean. `git rev-parse HEAD`:
  `0ee9a182d449652ac39c41ec9a75486d8fc7c662`.
- `bash check-task-1-1.sh`: ends with three `ok` lines, none `FAIL`.
- `grep -n 'Task 3\.[2-9]\|Task 8\.\|part 8\|Part 8'` on the plan: 19 hits,
  the count both reviews read line by line and found correct.
- `docs/evidence/2026-11-city-performance-proxied-native.md` and
  `docs/superpowers/plans/2026-11-22-gc-main-lane.md` exist, and the latter
  names Task 5.5.
- Hashes of `requirements.md`, `implementation-plan.md` and `tasks.md` match
  those recorded in the reviews.

Accepted from the logs, not re-run here: `nix flake check` on the committed
tree `0ee9a182`, `flake-check-review-fix.log`, ending "all checks passed!"
and `exit=0` (15 minutes, on the remote builder).

## Remaining Risks

- `nix flake check` was not re-run in this lane. The log is of the committed
  tree and the change is text only; publish's preflight runs it again.
- The commits sit on a detached HEAD in the change's worktree, not on a
  branch. Publish must open the patch from them.
- M2, a reflow of lines 57, 1155, 2283 and 2291, was deferred as optional. It
  does not change what any line says.
- N1, optional: Decision 29's heading is still in the present tense ("The
  native store goes to the operator before any site is built") over a body
  that records the decision. A later reviser may prefer a heading that says
  the matter was decided.
- Part 3's requirements are numbered 1 to 5 for the tasks and 6 for the
  ledger, where the brief reads "numbered 1 to 5" and also "the ledger's
  requirement last". A reader who takes "1 to 5" to include the ledger should
  fold requirement 6 into the five.
- The tasks of Part 3 are derived later, after gc-main-lane's stage 2 is
  judged. Nothing in this change builds them.
