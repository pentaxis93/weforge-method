# Evidence: city-performance, load once (Part 1)

## Summary

The `superpowers-build-from-convoy` workflow built Part 1 of city-performance,
"load once", from the existing implementation convoy. Seven of seven items passed
their task-level spec-compliance and code-quality reviews. The implementation
review (attempt 3) and the gap-analysis review (attempt 3) both approved the
repaired tree. The build's repair status is `not_needed`, because the final review
was approved without a further repair lane.

The build started on the convoy. Stages skipped because their approved artifacts
already existed: requirements, plan, plan review (none recorded) and
decomposition. All four were passed in as variables. The run began at the convoy's
validation and drain.

The change is the pack's patch series against Gas City and its build: a routine
that applies the series to the tag, runs Gas City's suite against a recorded
baseline and exports the patch files; the config-load memo (a copier, a validation
set, resets on every write, a 10 s bound, switches and a load count); the list of
long-lived entry points that never begin the memo; the record of `gc bd show`'s
processes; and the ledger entry with the tests in the build's subset.

## Outcome

Pass. Every prerequisite artifact exists, implementation evidence is present for
all seven items, the review verdict is approved, and the repair status is
`not_needed`.

- Requirements, plan and decomposition: present (`requirements.md`,
  `implementation-plan.md`, `tasks.md` in the build's workspace).
- Plan review: none (not produced; the plan arrived approved).
- Implementation drain: policy `separate`, 7 of 7 items passed.
- Review verdict: approved (implementation review and gap-analysis review, attempt 3).
- Publish authorization: push and open-proposal, from the workflow variables.
- Tip: commit `a33051a6`, a chain of commits on diff base `5a2b37f1`. This is a
  Radicle repository, so the change goes out as a patch through the forge. The
  change touches `nix/`, so delivery is a deploy of the patched `gc` (Babbie
  restarts) before the pin moves, as the plan says.

Implementation evidence, verified in the finalizing lane:

| Check | Result |
| --- | --- |
| Tip worktree | HEAD `a33051a6`, on `71b37ba8`, on `26f0f25a`; `git status` clean |
| `git diff --stat 5a2b37f1..HEAD` | 11 files, 4449 insertions, 23 deletions |
| `nix flake check` on `a33051a6` (`flake-check-review-fix-2.log`, read) | ends `all checks passed!` |
| Drain evidence | `implementation-summary.md` indexes seven per-item summaries, all passed |
| Review reports | both `status: approved`, no required findings |
| Workflow root metadata | code review status approved, repair status `not_needed`, report paths recorded |
| Open lanes under the build | none apart from the publish and finalize steps; the duplicate review lanes the reviewer noted are closed |

The reviewers' own evidence, which the finalizing lane relied on and did not
re-run: the load count on the live city (`gc mail check` 1 real load, 18 with
`GC_NO_LOAD_MEMO=1`; `gc events --since 2m` 1, memo off 2; `gc bd show` 1), the
negative controls that make the repaired test fail when the old reset is put back,
and byte-identity of the exported patch with `nix/gascity-load-once.patch`.

## Artifacts

The build's workspace holds:

- `requirements.md`, `implementation-plan.md`, `tasks.md`
- `implementation-summary.md` (index) and one `implementation-summary-<item>.md`
  per item (seven)
- `code-review-context.md`
- `implementation-review-report.md`, `gap-analysis-report.md`, `review-fix-summary.md`
- `flake-check-review-fix-2.log`
- `final-report.md`

Changed files in the repository (11): ADR 0034,
`docs/superpowers/builds/city-performance-plan/bead-read.md`,
`docs/upstream/departures.md`, `flake.nix`, `nix/gascity-7497.patch`,
`nix/gascity-load-once.patch`, `nix/gascity-series.sh`, `nix/gascity-series.txt`,
`nix/gascity-test-baseline.txt`, `nix/gascity.nix`, `tests/pack.rs`.

Requirements coverage:

| ID | Status |
| --- | --- |
| US-1 | covered |
| US-2 | covered |
| US-3 | covered |
| US-4 | covered |
| US-5 | covered |
| US-6 | covered |
| US-7 | covered |
| A4 | deferred |
| A5 | deferred |

A4 and A5 are advisory, not required:

- A4: `TestSupervisorLoadsAsUpstream`'s control failed once in attempt 1 and did
  not recur in 50 runs in each of two attempt-3 reviews. Recorded for the operator
  with a follow-up: a stress run at `-count=200`, and a failure message that names
  the cause.
- A5: `gcBeadsBdShimCurrent` repeats the writer's no-op test; the two differ only
  where the shim is rewritten without a reset, which loses nothing because the shim
  is not a config source the memo serves. Leave it unless the writer later reports
  whether it wrote.

## Remaining Risks

- **A4 (advisory).** One earlier failure of `TestSupervisorLoadsAsUpstream`'s
  control has not recurred in 50 runs in each of two reviews. Follow-up for the
  operator: a stress run at `-count=200`, and a failure message that names the cause.
- **A5 (advisory).** `gcBeadsBdShimCurrent` repeats the writer's no-op test. The
  only effect is a shim rewrite without a memo reset, which loses nothing.
- **Open task-level minors.** Task 1.1 has five Minor findings, and Task 1.7 has M2
  (`LoadMemo` selects no `cmd/gc` test, left as the plan's own text). None blocks.
- **Whole-suite run after the last repair.** The attempt-3 gap review's whole-suite
  run did not finish (two detached runs were killed on a session restart). In its
  place it ran `cmd/gc` and `internal/packman` with the verify switch for 560 s:
  9794 tests passed and 13 failed, and every failing test is in
  `nix/gascity-test-baseline.txt`. The repair lane reports a full run with no
  failure outside the baseline. Nothing contradicts it, but the finalizing lane did
  not repeat it.
- **`go vet` of `./cmd/gc`** was not run, because the host lacks the cgo headers.
  The build uses cgo off.
- **Stale hash in the reviews' traces.** Both attempt-3 review reports cite an
  earlier hash of `review-fix-summary.md` (`9b6ef472…`). The file's current hash is
  `c62ebfdb…`. The review verdicts do not depend on the difference.
- **Delivery order.** Nothing was pushed when the report was written. The patched
  `gc` must be deployed (Babbie restarts) before the pin moves.
