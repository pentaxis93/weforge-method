# Final report: the main line, tasks 3.5 and 3.6

## Summary

The continuation `superpowers-build-from-convoy` started from the existing
implementation convoy for `gc-main-lane` (plan key `part-3`). It drained items 3.5
(`spawn-storm-detect` on main) and 3.6 (the weekly rebase's procedure) through
`superpowers-development-item`, reviewed them with `superpowers-review`, repaired
three findings with `superpowers-fix-loop`, and got an approving re-review. The final
state is approved with no open required finding.

Entrypoint: `build-from-convoy` (Superpowers variant). Skipped upstream stages,
because their approved artifacts already existed: requirements, implementation
plan, decomposition. There was no plan review (no plan-review path was provided).
Items 3.1 to 3.4 of the same convoy were delivered before this continuation's
reviewed range and are outside it; their summaries are in the build's artifact root.

## Outcome

Status: approved. `gc.outcome=pass`.

| ID | Status |
| --- | --- |
| requirement-5 | covered |
| requirement-6 | covered |
| task-3.5 | covered |
| task-3.6 | covered |
| CR-001 | covered |
| GAP-001 | covered |
| GAP-002 | covered |

- Implementation convoy drain: outcome pass, two rows, both succeeded.
- Review verdict: approve (implementation review attempt 2 and gap analysis attempt 2);
  `gc.build.code_review_status=approved`. Repair status: `not_needed` (recorded by
  the repair-review stage; the repair itself ran inside the review loop's fix lane).
- Reviewed pack range: `d8f68ec62778ce6d2073a33cf3bede03ff39be29..81b75cca094d1feefae1f9435382b316ed7606bd`
  (four commits: `e1baf15b`, `55dfc472`, `81b75cca` on `d8f68ec6`), in the task
  worktree. I confirmed at finalize: HEAD is
  `81b75cca094d1feefae1f9435382b316ed7606bd` and `git status --short` is empty.
- Evidence, retained and read at finalize:
  - `review-fix-flake-check.log`: opens with revision `81b75cca`; ends `all checks passed!`, `exit 0`.
  - `review-fix-nix-build-main.log`: the main build's check phase ran the seventeen
    `TestSpawnStormDetect` tests, all passing; package built, exit 0.
  - Reviewer's own runs: `cargo test --test pack --test links` exit 0 (56 pack, 1 links);
    exported patch matches the series commit byte for byte; `nix path-info .#gc-unwrapped-main` resolves.
  - Task 3.5: failing test first (`cannot create temp file for here-document`), passing after the fix.
    Task 3.6: pack test for the weekly procedure added and passing.
- Repair: CR-001 (spawn-storm tests were not in the main build's check phase) fixed by
  `81b75cca` (check phase plus seventeen must-pass lines); GAP-001 (full-check evidence)
  and GAP-002 (3.6 summary) fixed by rerunning `nix flake check` at the final tree and
  regenerating the summary.
- Note on hashes: the fix summary gained an "Attempt 2: no-op pass" section after
  the reviewers hashed it, so its hash differs from the one they cite; the attempt-1
  text is unchanged.

## Artifacts

All under the build's artifact root:

- Requirements: `requirements.md`
- Plan: `implementation-plan.md`; plan review: none provided
- Decomposition: `tasks.md`
- Implementation summaries: `task-3.5-implementation-summary.md`, `task-3.6-implementation-summary.md`
- Review context: `code-review-context.md`
- Review reports: `implementation-review-report.md`, `gap-analysis-report.md`, `review-report.md`
- Fix summary: `review-fix-summary.md`
- Logs: `review-fix-flake-check.log`, `review-fix-nix-build-main.log`
- This report: `final-report.md`

## Remaining Risks

- The full Go suite (`gascity-series.sh --line main test`) was not rerun after the
  one-line test-wrapper change; the focused family passed locally, in the sandbox and in the build.
- The 3.5 patch has not run against the live city; only the scratch city.
- The upstream filing `docs/upstream/gascity-spawn-storm.md` is a draft awaiting its cold
  review and is not ready to post.
- The id-list regression test is Linux only (inotify, bash temporary-file names).
- One here-string (`BEAD_OUTPUT`) remains in the order script, by the patch's scope.
- The reviewed commits sit on a detached HEAD in a task worktree, not on a named branch;
  the publish step must open the patch from `81b75cca`.
- The 3.5 summary and the review context still name series commit `7036929`, now `51ded6b`;
  the committed patch is the authority and is current.

Publish authorization: `push=true`, `open_pr=true` from the workflow variables; no
merge is authorized. `nix/gascity-line.txt` stays at `release`, so delivery changes no machine's `gc`.

Next action: the publish step pushes and opens the patch for `81b75cca` through the
forge (Radicle, per `docs/delivery.md`); then ship carries it through review and merge.
The upstream draft's cold review and a live-city exercise of the 3.5 patch remain with the Mayor.
