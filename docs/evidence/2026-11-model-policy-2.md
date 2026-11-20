# Final report: model-policy part 2, a session's start

## Summary

The build ran from an existing implementation convoy. That is the
`build-from-convoy` entrypoint. It did not run the requirements, plan,
plan-review or decomposition stages: their approved artifacts already existed,
so they were skipped. The convoy drained through Superpowers' development
formulas and its implementation drain passed.

The change `model-policy` is Tasks 2.1 to 2.4 of the model-policy plan,
`16d4fcad..639ab251` on the task worktree: 5 commits, 30 files changed. The
final code review (attempt 2) approved it. The gap analysis (attempt 2)
approved it. The repair stage found nothing to repair (repair status
`not_needed`).

## Outcome

Status: approved. The build recorded a pass on its workflow root.

- Entrypoint: `build-from-convoy`, started from the implementation convoy.
- Skipped upstream stages: requirements, plan, plan review (none recorded),
  decomposition.
- Build artifacts: `requirements.md`, `implementation-plan.md` and `tasks.md`.
  Plan review: not available.
- Implementation evidence: summaries for four tasks of the convoy, each with a
  task-review directory beside it. The first three are approved; the last is
  complete.
- Review verdict: approved at attempt 2. Attempt 1 returned `iterate` with one
  required finding, R1 (a hand recorded on a provider other than Claude's). The
  fix commit `639ab251` resolved it and added a test. Gap findings GAP-1 and
  GAP-2 were also resolved there.
- Verification, from the review at `639ab251` on a clean tree: `cargo test` 74
  suites, 1249 passed, 0 failed, 117 ignored; `cargo clippy --all-targets -- -D
  warnings` clean; `cargo fmt --check` clean; `nix flake check -L` exit 0. The
  finalizing stage re-checked that the task worktree is clean at
  `639ab25167a89e7bb1ed65a8b68c53926313bb30`. It did not re-run the suites.
- Publish authorization: the workflow set push and open-pull-request on. The
  finalizing stage pushed nothing and opened no patch. The publish step does
  both.
- Next action: the publish step pushes the change and opens the patch from
  `639ab251`. The task worktree is on a detached HEAD, so the publish step must
  name the branch.

### Coverage

| ID | Status |
| --- | --- |
| req-1 | covered |
| req-2 | covered |
| req-3 | covered |
| req-4 | covered |
| n1 | deferred: optional rewrap of three help-text lines to 80 columns; it changes no meaning and the review leaves it to reshape |
| M2 | deferred: Decision 11's applied line in `policy.jsonl` has no owner among Tasks 3.1 to 5.1; the Mayor gives it to Task 3.1 or 5.1 before part 5 is slung. It changes the plan, not part 2's code |

## Remaining Risks

- n1: lines 64 and 76 of `commands/hand/help.md` and line 52 of
  `commands/pin/help.md` run to 98 to 101 columns. This is a rewrap only,
  optional, for reshape.
- M2 / m4: Decision 11's `applied` line in `policy.jsonl` has no owner among
  Tasks 3.1 to 5.1. The Mayor gives it to one of them before part 5 is slung. It
  does not block part 2.
- The change is on a detached HEAD in the task worktree. If the publish step
  does not name a branch, the commits can be lost.
- The finalizing stage ran no tests of its own. The pass rests on the
  reviewers' runs at `639ab251` and on the clean-tree check above.
