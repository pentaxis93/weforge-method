# Clean-close, part 1 (the programs): continuation final report

## Summary

The build entered at `superpowers-build-from-convoy`, the Superpowers
implementation of `build-from-convoy`, on the change's implementation convoy.
Requirements authoring, implementation-plan authoring and decomposition were
skipped because their approved artifacts and the convoy already existed. No
separate plan-review artifact was supplied; it is optional for this entrypoint.

The change `clean-close`, part 1, supplies the clean-close programs: `delete-ref`
and `branches` on the Radicle adapter, `--version` printing the build commit,
`hand` treating a directory of litter as absent, `weforge-close hand`,
`weforge-close build`, `weforge-close sweep` with the left-behind check,
`weforge-pin` with its order and pin-level check, and ADRs 0030 and 0031 with
the Amended lines on ADRs 0011 and 0019. Requirements R1 to R8 are covered.

## Outcome

The finalization passed and the build's status is approved. The code-review
status is `approved` and the repair status is `not_needed`. All eight drain items
are closed with a passing outcome, and the implementation convoy is closed. Each
task's `implementation-summary.md` is present and nonempty in its worktree.

The review ran three attempts. Attempt 2 required one finding, GAP-002 (a
checkout past the forge's head under `close build --discard`), and the repair
commit `f732070f542d0db1f33054ca35c5d1a1c08e6bac` resolved it. Attempt 3
re-reviewed that commit in both lanes (implementation review and gap analysis)
and approved with no required findings. Review processing in attempt 3 was a
no-op.

The change is the 12-commit range `2c8db756eebd00816a90ead1e09e4828797f052e..f732070f542d0db1f33054ca35c5d1a1c08e6bac`
on a detached head in the final task's worktree (59 files, 11247 insertions, 68
deletions). The eight task commits form a chain; Task 1.8 carries three commits
and the GAP-002 repair adds two more (`77edd86`, `f732070`). The worktree HEAD is
`f732070`, the only untracked path is `task-1.8/` (the task's own artifact
directory), and no tracked file is modified.

### Fresh verification

Run in the final task's worktree at `f732070` on 2026-11-15:

- `git diff --check 2c8db756..HEAD`: exit 0.
- `nix flake check`: exit 0, `all checks passed!`. It reported `running 0 flake checks...`, so it reused derivations already built and valid in the store for this tree rather than running the suite anew.

Inherited from the attempt-3 reviewers, at the same commit and not rerun by this
lane: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
`cargo test --no-fail-fast` (59 suites ok, 0 failed) all passed, and a
fail-before check showed the GAP-002 test fails with the repair's `src/` change
reversed and passes with it restored.

One hash note: `implementation-review-report.md` and `gap-analysis-report.md`
cite `review-fix-summary.md` at `sha256:44a96cee…`, its attempt-2 version. The
attempt-3 closure summary replaced it and is the hash in the report's trace. The
reference is historical and no unresolved drift remains.

### Coverage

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

## Artifacts

The build kept these files in its shared artifact directory for `clean-close`:

- Requirements: `requirements.md`.
- Implementation plan: `implementation-plan.md`.
- Plan review: not supplied; optional for this continuation.
- Decomposition: `tasks.md`.
- Implementation evidence: `implementation-summary.md`, with each task's own `task-1.N/implementation-summary.md` in that task's worktree.
- Review context: `code-review-context.md`.
- Implementation review: `implementation-review-report.md`.
- Gap analysis: `gap-analysis-report.md`.
- Review closure: `review-fix-summary.md`.
- Final report: `final-report.md`.

### Publish authorization and next action

Launch metadata sets `push=true` and `open_pr=true`. The publish stage consumes
this passing finalization and runs the pack's publication workflow on the
reviewed range ending at `f732070`, then satisfies its own forge, review, merge
and delivery gates. Publish readiness permits that stage to run; no proposal or
delivery outcome is claimed.

This finalization changes only the report. It changes no implementation source,
makes no commit or forge operation, opens no patch, and removes no branch or
worktree.

## Remaining Risks

No required review finding remains. Non-required observations carry to later
parts of clean-close: no test for the no-proposal case of `close build` (it takes
the same branch as `--discard`, which is tested); the dry run gives a diverged
checkout the `behind` reason; a `git` read failure in the sweep's dry run prints
a `left:` line; one help line is wide; `close hand` writes late;
`weforge-pin --check` reads a store failure as "behind"; and a `version` line
loses a trailing comment. The full Nix check was served from the store rather
than rerun, and tests that need `bd`, Dolt or curl on `PATH` are ignored. Later
parts of clean-close, publication, merge and delivery remain downstream.
