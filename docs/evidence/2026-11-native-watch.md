# Final report: the telling (native-watch), part 1

## Summary

The `superpowers-build-from-convoy` run started from an existing
implementation convoy, so its entrypoint was `build-from-convoy`. The
requirements, plan and decomposition were already approved, so the run skipped
requirements, plan, plan review and decomposition and took them as given. It
drained the convoy's five tasks (1.1 to 1.5, in plan order), reviewed the range
`f8c53a6..95656ef`, found no required finding, and needed no repair
(`gc.build.repair_status=not_needed`).

This lane re-ran the checks at the review head `95656ef` instead of trusting
the reports. Everything passed (see Outcome).

## Outcome

status: approved. The terminal outcome is `gc.outcome=pass`.

- Review verdict: approved by both lanes (request-code-review and
  gap-analysis-review). No Critical or Important finding. Five Minor notes
  are optional and none blocks publish.
- Repair: `not_needed`. The fix lane made no change and no commit.
- Implementation drains: all five convoy members closed `gc.outcome=pass`.
- Publish authorization: the workflow variables set `push=true` and
  `open_pr=true`. The delivery target is the Radicle forge, through publish
  and ship; this lane did not push, open a patch or merge anything.

Fresh verification in the task worktree, at HEAD
`95656efcf9d0c892f344349cf159f5c828a08608` with a clean status and the cargo
target directory in the change's scratch directory:

| Command | Result |
| --- | --- |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --all-targets -- -D warnings` | finished with no warning |
| `cargo test` | exit 0; 73 targets, none with a failure; 1163 passed, 119 ignored in total (`tests/wake.rs` 109 of 109) |
| `grep -rn 'wake-crashed\|session.crashed' src orders docs/delivery.md docs/roadmap.md README.md` | no match |

The ignored tests are the ones that need bd, dolt and curl on PATH, as on
`main`.

| ID | Status |
| --- | --- |
| US-1 | covered |
| US-2 | covered |
| US-3 | covered |
| US-4 | covered |
| US-5 | covered |

- US-1: the supervisor's API and the order's outcome, as modules
  (`src/supervisor_api.rs`, `src/outcome.rs`), commit `9b2bcba`.
- US-2: one key for a condition, and the repeat, commit `e5d7fed`.
- US-3: each case's budget and failure, commit `6539ee0`.
- US-4: the orders at a start that is not yet ready, commit `528ca18`.
- US-5: the crash wake retired and its form refused, commit `95656ef`.

## Artifacts

All under the build's artifact directory.

- Entrypoint: `build-from-convoy`; skipped as already approved:
  requirements, plan, decomposition. Plan review: none recorded.
- Requirements: `requirements.md`
- Plan: `implementation-plan.md` (the approved plan is also at
  `docs/superpowers/plans/2026-11-20-native-watch.md` in the repository)
- Decomposition: `tasks.md`
- Implementation convoy: the convoy of five tasks the build started from.
- Implementation evidence: one implementation summary for each of the five
  tasks, with the per-task spec-compliance, code-quality and task-review
  reports beside them.
- Review: `implementation-review-report.md` (approved),
  `gap-analysis-report.md` (approved), `code-review-context.md`
- Fix attempts: `review-fix-summary.md` (attempt 1, no-op pass)
- Commits on `main` `f8c53a6` (the diff base): `9b2bcba`, `e5d7fed`,
  `6539ee0`, `528ca18`, `95656ef`; 25 files, 2664 insertions, 1457 deletions.
- Drift check: HEAD of the task worktree equals the reviewed head
  `95656ef`; the status is clean.

## Remaining Risks

- `nix flake check` was not run in this lane or in the review lanes. It is
  the publish preflight and must pass before the merge. Task 1.5's summary
  records a run before its review pass.
- A 404 from the supervisor means both "city still starting" and "city
  unknown", so a wrongly resolved city name would end every order skipped,
  and only the watchdog's missing ping would show it. Decision 10 accepts
  this, and the live city's directory name matches its registered name.
- Documentation lag, none required: `orders/wake-sweep.toml:10` says the
  sweep "mails once when a meter reads behind", which no longer holds since
  Task 1.2, and no later task names that comment; `docs/roadmap.md:89-90`
  ("One incident sends one mail") holds only for `wake-closed` and Task 4.3
  rewrites it. Whoever carries the patch should correct the order comment.
- Parts 2 and 3 must add the liaison's read of open mail to the sweep's
  shared read, which covers the Mayor only.
- A run whose only action was a nudge prints `quiet: nothing stopped`
  (output text only).
- The change alters installed programs. Its delivery is the programs' on
  Babbie before the pin moves (Task 6.1), and the deploy restarts Babbie.
  The live city was not touched.

Next action: publish runs `nix flake check`, pushes and opens the patch on
the Radicle forge, and ship carries it through reshape, review and merge.
