# Final report: the audit (model-policy, part 5)

## Summary

Status: **approved**. This run started at the `build-from-convoy` continuation
entrypoint (formula `superpowers-build-from-convoy`) with the implementation
convoy already in place. The requirements, the implementation plan and the
decomposition already existed as approved artifacts, so the run skipped the
upstream stages that produce them: requirements, planning and decomposition. No
plan-review artifact was supplied.

The change is `policy audit`, `policy moves`, the hourly audit order, the
doctor check, the help and the README passage, as three stacked tasks (5.1 to
5.3). It is committed at `2da02e807aa3f5b2044593d6290a9056b58645be` in the
third task's worktree, on top of `6468c01a` (`main` at the start): four
commits, 20 files, +4408 -46. It is not yet on `main`. The publish step carries
it there.

## Outcome

- Entrypoint: `build-from-convoy` (the implementation convoy given).
- Skipped upstream stages: requirements, plan and decomposition, whose approved
  artifacts existed.
- Implementation: the `separate` drain closed all three item roots with
  `gc.outcome=pass` (task 5.1, task 5.2, task 5.3).
- Review: **approved** at attempt 2. Attempt 1 returned `iterate` with CR-001,
  CR-002 and GAP-001, repaired by commit `2da02e80`. The implementation review
  and the gap analysis each approved the repair with no required findings.
- Repair status: `not_needed` (the review loop's repair had already been
  approved, and the repair-review step recorded no further code change).
- Fresh verification at `2da02e80`, run by this lane:
  - `cargo test`: exit 0; 94 test binaries, 1793 passed, 0 failed.
  - `cargo clippy --lib --bins --test policy_audit --test policy_record --test policy_fragment --test capacity_assign --test doctor --test order -- -D warnings`: exit 0.
  - `cargo fmt --check`: exit 0.
  - `git diff --check 6468c01a..HEAD`: exit 0.
  - `nix flake check`: exit 0, "all checks passed!".
  - `git status --short`: empty (clean tree).
- Publish authorization: `push=true` and `open_pr=true`. The publish step owns
  the forge operations. This lane performed none.
- Next action: the publish step launches the pack's `publish` helper to open
  and merge the patch through the forge, then the build closes.

| ID | Status |
| --- | --- |
| REQ-1 | covered |
| REQ-2 | covered |
| REQ-3 | covered |
| CR-001 | covered |
| CR-002 | covered |
| GAP-001 | covered |

REQ-1 is `policy audit`, REQ-2 is `policy moves`, and REQ-3 is the order, the
check, the help and the README, in the requirements' user-story order.

## Artifacts

All in the build's artifact directory.

- Requirements: `requirements.md`
- Plan: `implementation-plan.md`
- Plan review: not provided
- Decomposition: `tasks.md`
- Implementation evidence: `implementation-summary.md` (index) and one
  implementation summary for each of the three tasks
- Review: `implementation-review-report.md` (approve),
  `gap-analysis-report.md` (approve), `review-fix-summary.md` (done),
  `code-review-context.md`
- Code: commit `2da02e80` in the third task's worktree

## Remaining Risks

- The change is committed in a worktree and not yet merged. Nothing is on
  `main` until the publish step succeeds, and a failed publish leaves it
  unmerged.
- Known boundary, accepted by both reviewers: a session that starts between the
  reload taking effect and the `applied` snapshot's timestamp is held to the
  preceding snapshot. The window is the span of one process's return.
- No live-city audit and no real mail delivery were run. The audit, its mail
  and the doctor check were exercised against stand-in `gc` doubles and the
  real apply and admission paths in tests.
- The first review saw the unrelated, timing-sensitive close-hand test
  (`a_close_from_inside_detaches_first`) fail in one Nix run. It did not recur
  in the review's, nor in this lane's, `nix flake check`. It is outside this
  change.
- `cargo clippy --all-targets` reports an unused `SweepTest::the_check` warning
  in `tests/wake.rs`, which the base also has. It is outside this change.
