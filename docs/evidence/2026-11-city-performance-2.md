# Evidence: city-performance, the benchmark (Tasks 4.1 to 4.6)

status: approved

## Summary

The build workflow (`superpowers-build-from-convoy`, rig `weforge-method`)
drained the implementation convoy and built the benchmark: Tasks
4.1 to 4.6 of the city-performance plan. They add `weforge-benchmark counts`,
the process ledger, the benchmark's own session, `weforge-benchmark reading`
with its result files, the watch on the tick's line, and the order with its
trigger.

**Continuation entrypoint: `build-from-convoy`.** The run started from an
existing implementation convoy, given as the build's input convoy.

**Upstream stages skipped.** Their approved artifacts already existed, so the
run did not produce them again:

- requirements (`requirements.md`, status approved);
- plan (`implementation-plan.md`, status approved);
- plan review: no plan-review artifact was given (`plan_review_path` is empty),
  and the plan was approved as supplied;
- decomposition (`tasks.md`);
- creating the implementation convoy.

The run began at validating the convoy, then drained it (formula
`superpowers-implementation`, item formula `superpowers-development-item`,
target `superpowers.implementer`, drain policy `separate`), reviewed it
(`superpowers-review`), repaired (`superpowers-fix-loop`) and finalized.

## Outcome

Pass. Every condition for a passing terminal outcome holds:

| Condition | State |
| --- | --- |
| Prerequisite artifacts exist | yes: requirements, plan, decomposition |
| Implementation drain | `gc.build.implementation_drain_outcome=pass` |
| Implementation evidence | one summary per item, 4.1 to 4.6 (statuses approved or complete) |
| Review verdict | approved: `gc.build.code_review_status=approved`, both lanes approve |
| Repair status | `gc.build.repair_status=not_needed` |

Review history: attempt 1 of both lanes returned `iterate` with five required
findings (R1, R2, R3 from request-code-review; GAP-1, GAP-2 from gap
analysis). One repair commit, `95947294` ("Make the benchmark read its own
store, its own supervisor and its own CPU"), resolved all five, each with a
test that fails without it. Attempt 2 of both lanes approved, with no new
required finding, and the process lane made no further change.

Requirements: REQ-1 to REQ-6 are covered at `95947294` (the counts, the ledger,
the session, the reading, the watch, the trigger).

Verification I ran in this lane, in the item worktree: `git rev-parse HEAD` is
`95947294f0b74266fd274f267f683c76244a80de`, the tree is clean, and
`nix flake check` exits with "all checks passed!". The `cargo test`,
`cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` results in
this report are the review lanes' own runs at the same commit (`cargo test`
1412 passed, 0 failed, 119 ignored, none in the benchmark suites; clippy and
fmt clean). I did not run them again.

Scope of the change: `dbb3fe6b..95947294`, 78 files, 8288 insertions and 13
deletions.

## Artifacts

All under `/var/mnt/worktrees/weforge-method/weforge-build.city-performance.4/`:

- requirements path: `requirements.md`
- plan path: `implementation-plan.md`
- plan-review path: none (not given)
- decomposition path: `tasks.md`
- implementation convoy: the one the run drained (its ID is not recorded here)
- implementation summaries: `implementation-summary-4.1.md` to
  `implementation-summary-4.6.md`
- per-item reviews: `spec-compliance-review-4.N.md`,
  `code-quality-review-4.N.md`, `task-review-summary-4.N.md`
- code review context: `code-review-context.md`
- review report: `implementation-review-report.md` (approved, attempt 2)
- gap analysis: `gap-analysis-report.md` (approved, attempt 2)
- fix summary: `review-fix-summary.md` (attempt 2, no-op pass)
- the change: commit `95947294f0b74266fd274f267f683c76244a80de` on a detached
  `HEAD` in the item worktree, on top of
  `8f34a2a3`, with base `dbb3fe6b`

## Remaining Risks

- **Publish.** The workflow asks for `push=true` and `open_pr=true`, so a push
  and a patch are authorised. This lane does neither; the publish step does.
  The commit is on a detached `HEAD`, with no branch, in the item worktree. The
  publish step must carry that commit by its hash.
- **Delivery is two-step.** The plan says the change adds a program, so its
  delivery is a deploy of the programs before the pin moves. The Mayor then
  makes the benchmark's session bead (Task 4.3) and starts the watch (Task 4.6)
  after part 2 is delivered. None of that is done here.
- **Minors left for the reshape before merge** (none required):
  - M1 to M3, M5, M6, M-1 and M-2 from the per-task and attempt-1 reviews.
  - N1: `docs/delivery.md`'s bump-step commands do not show
    `GC_HOME=<scratch>/gchome`.
  - N2: a `GC_HOME` is matched as an exact string. It fails safe with exit 1.
  - N3: the tick has no required count.
  - N4: the reading's exclusion follows ancestry only, so a reparented
    daemonising child would count as the city's. No current probe does this.
  - M-3: the quiet run's tick enters `Figures::collapse`.
- **Stale upstream hashes in the review reports.** The `trace.upstream` hashes
  that `implementation-review-report.md` records for `gap-analysis-report.md`
  (`d63186cb...`) and `review-fix-summary.md` (`71f8982f...`) do not match those
  files now (`652983da...` and `77843333...`). Both files were edited after the
  review recorded them. This report records the current hashes. The substance
  agrees: both are attempt 2, approved, and name the same commit.
- **Unverified by me.** The benchmark was not run against a live city here. The
  reviews' R1 and R2 probes on Babbie are the only live evidence.

Next action: the publish step pushes `95947294` and opens the patch, then the
reshape before merge takes the deferred minors.
