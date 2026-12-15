# liaison-discipline, Part 1

## Summary

The run started from the existing implementation convoy via the
`build-from-convoy` entrypoint (`superpowers-build-from-convoy`). It reused the
approved requirements and implementation plan and the completed task
decomposition. Requirements, planning, decomposition and convoy creation
were bypassed. The continuation also bypassed the plan-review stage. The
launch supplied an approved plan and left `plan_review_path` empty.

The implementation convoy drained all nine tasks, 1.1 through 1.9, with a
passing outcome. The change adds the liaison's store and item commands, hooks and
load accounting, backup and due-time handling, and the liaison and Mayor
guidance. The implementation and review covered ADR 0044 and the related
documentation updates.

## Outcome

Pass. The prerequisites, implementation evidence, review approval, and repair status meet the finalize gate.

The implementation drain passed. The nine task summaries trace to an ordered
commit chain from `b6a5386633bd10b6bded2822a747e5d3ad3f6f29` through the initial
review head `ff8abda346e1f31d84648385abc22a4678ee021d`. The two independent
review lanes approved the clean detached worktree at
`4495307ff13bf9e616d6086498cf47c120cec24e`.

In attempt 1, the implementation review required R1. Recording an arrival
reset the displayed wait age. The repair preserves `weforge.item.since` on
notes, arrivals and edits that leave the item in the same state. Both
regressions failed before the repair and passed afterward. The item suite
recorded 55 passing tests. Attempt 2 approved the repaired commit and
required no further code changes. The workflow recorded
`gc.build.repair_status=not_needed` after that approval.

The finalizer checked 20 distinct traced path/hash pairs, compared the
canonical review artifacts to their attempt 2 copies, verified the nine task
tips in order, and ran `git diff --check` over the full change. Requirements,
plan and decomposition matched the input hashes throughout the review.
A fresh `nix flake check -L` under the shared build lock exited 0 on the approved commit. Nix reused the existing check results, including the same programs derivation whose original run recorded 2,359 passing tests and zero failures.

Both publication flags were authorized at launch (`push=true` and
`open_pr=true`). The publish lane can proceed with its Radicle preflight, prepare and test the delivery tree against the forge base, and open the proposal under the configured merge gate. The approved commit is the publication source.

## Artifacts

| Evidence | Path |
| --- | --- |
| Approved requirements | `requirements.md` |
| Approved implementation plan | `implementation-plan.md` |
| Plan review | No path supplied |
| Decomposition | `tasks.md` |
| Implementation drain and item evidence | `implementation-summary.md`, `implementation-summary-1.1.md` through `implementation-summary-1.9.md` |
| Review scope | `code-review-context.md` |
| Final implementation review | `implementation-review-report.md` |
| Final gap analysis | `gap-analysis-report.md` |
| Review and repair history | `implementation-review-report.attempt-1.md`, `gap-analysis-report.attempt-1.md`, `review-fix-summary.attempt-1.md`, `review-fix-summary.md` |
| Regression and suite evidence | `review-fix-attempt-1-red.log`, `review-fix-attempt-1-item-tests.log`, `review-fix-attempt-1-flake-check.log`, `finalize-flake-check.log` |
| Reviewed worktree | Clean detached worktree at the approved commit |

## Remaining Risks

- The local and tracked `main` were at `b06bc8c0926b82c94c57abe407e0cfb30a655102`
  during the drift check. Both histories changed `tests/skills.rs`. A Git
  merge simulation succeeded. Publish still needs to check the actual forge
  base, rebase the delivery worktree when required, and test that tree.
- Strict Clippy and Rustfmt findings on the original base are outside the
  changed files, under the Mayor's recorded lint ruling. The approved Nix
  check covers the repository's required suite. The review also recorded a
  compute-pool Python dependency for two tests when running plain
  `cargo test`.
- The reviewers carried forward the distinction between the liaison's
  single-item service rule and the command's one-in-hand-per-party guard.
  They also recorded raw-second wait ages and the status line's treatment of
  ended waits as non-blocking.
- Part 3 still needs the live rollout checks. Store-dependent commands
  require the store initialized during that rollout. The plan covers the
  first backed-up store and the liaison restart.
