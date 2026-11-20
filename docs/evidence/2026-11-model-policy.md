# Final report: the table and the resolver (model-policy, Part 1)

## Summary

`superpowers-build-from-convoy` built Part 1 of the
model-policy plan in the rig `weforge-method` from an existing implementation
convoy. Three tasks ran in order and stack on `7d5cd01`:

- Task 1.1 (`ee5a1cd`): the capacity table's new shape and its
  refusals.
- Task 1.2 (`43f1ca6`): the resolver, `policy show` and
  `policy resolve`.
- Task 1.3 (`811522a`): the program's place in the pack.

The first code review (attempt 1) returned `iterate` with two required
findings, CR-001 and GAP-001. The repair commit `821cf44` resolved both, and
review attempt 2 and the gap analysis attempt 2 approved the stack at
`821cf44`. This lane re-ran the verification at that HEAD and found nothing to
block publish.

Entrypoint: the run started from `build-from-convoy` (an existing implementation
convoy). The upstream stages that did not run, because their
approved artifacts already existed, were requirements, plan and decomposition:
`requirements.md`, `implementation-plan.md` and `tasks.md` were supplied.
No plan-review artifact was supplied (`plan_review_path` is empty); the plan
itself, `docs/superpowers/plans/2026-11-19-model-policy.md`, is approved and
leaves no open question for Part 1.

## Outcome

`status: approved`. The review verdict is `approved`, `gc.build.repair_status`
is `not_needed` (the repair lane found both reviews approving and made no
change), and all three item roots and the drain closed `gc.outcome=pass`.

| ID | Status |
| --- | --- |
| REQ-1 | covered |
| REQ-2 | covered |
| REQ-3 | covered |
| PLAN-VERIFY | covered |
| TASK-1.1 | covered |
| TASK-1.2 | covered |
| TASK-1.3 | covered |
| IMPL-EVIDENCE | covered |
| REVIEW-VERDICT | covered |
| CR-001 | covered |
| GAP-001 | covered |
| REPAIR-STATUS | covered |

Requirements, as the reviews and this lane found them:

- REQ-1 (the table's new shape, defaults, and refusals with the line): covered
  by Task 1.1 and the `capacity_table` suite (40 tests), including the
  CR-001 repair that refuses the hand's agent listed by its bare role name.
- REQ-2 (one program, `weforge-policy`, run as `gc weforge-method policy`, with
  `show` and `resolve`): covered by Tasks 1.2 and 1.3 and the `policy` suite
  (15 tests), including the GAP-001 repair, under which `policy show` refuses a
  role that matches two agents of one scope (exit 1, empty standard output).
- REQ-3 (card, meter and models check work in a table of the new shape; the
  route tool says it does not yet read kinds): covered by the `capacity_card`,
  `capacity_meter`, `capacity_models` and `capacity_route` suites.
- PLAN-VERIFY: the plan's verification for each task is satisfied (below).

Verification run by this lane, fresh, in the Task 1.3 worktree
at HEAD `821cf441152baa00648b3cbe3f44b6a65d2dccf5`, whose working tree was clean
before and after (`CARGO_TARGET_DIR=/var/mnt/scratch/model-policy/target`):

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets -- -D warnings`: finished with no warnings.
- `cargo test` (the whole workspace, not only the suites the reviews named):
  1164 tests passed, 0 failed, exit 0.
- `nix flake check`: "all checks passed!" (`programs`, `python-bound`, `pins`
  and the dev shell). It reported "running 0 flake checks", so the check
  outputs for this exact source were already built and cached from the gap
  analysis's passing run; nothing was rebuilt here. Publish's preflight runs it
  again.

## Artifacts

All paths are under `/var/mnt/worktrees/weforge-method/weforge-build.model-policy.1/`
unless absolute.

- Requirements: `requirements.md`
- Plan: `implementation-plan.md`; the approved plan it cites is
  `docs/superpowers/plans/2026-11-19-model-policy.md` in the repository
- Plan review: none supplied
- Decomposition: `tasks.md`
- Implementation convoy: the existing convoy the run started from
- Implementation evidence: `implementation-summary-index.md`, which lists
  `implementation-summary.md`, the Task 1.2 summary in its task directory and the Task 1.3
  summary `implementation-summary-<task>.md`; task reviews are in the three
  task directories
- Code-review context: `code-review-context.md`
- Review report (approved, attempt 2): `implementation-review-report.md`
- Gap analysis (approved, attempt 2): `gap-analysis-report.md`
- Review-fix summary: `review-fix-summary.md`
- Code: the stack `7d5cd01..821cf44` (`ee5a1cd`, `43f1ca6`, `811522a`,
  `821cf44`) in the Task 1.3 worktree,
  not pushed; no patch is open yet.

## Remaining Risks

- Nothing required is open. The stack is not pushed and no patch is open, so
  publish carries it to the forge; until then the only copy is the local
  worktree.
- Minor notes the reviews left open, none blocking Part 1: M-1/N2 (a `[policy]`
  missing `speed` or `second` is refused by serde's parse error, not in the
  `capacity.toml:<line>:` form), M-3 (the duplicate-role check at load compares
  raw strings; the agent-level duplicate is caught by `policy show`), M-4/N1 (a
  default tier no provider holds is refused by `resolve`, not at load), M-5
  (exit status 1 means both a refused resolution and an ambiguous role; the help
  documents both), N4, N6 and the task reviews' Minor notes. N6's lesson stands:
  a lane that reverts files to watch a test fail should do it in its own
  worktree.
- The program is new (`weforge-policy`), so its delivery is the programs'
  delivery on Babbie before the pin moves (Task 6.1 of the plan). The change is
  inert in a city whose table has today's shape.
- The `nix flake check` pass above is from cache; publish's preflight is the
  fresh run.

## Publish Authorization

`push=true` and `open_pr=true` are set on the workflow root, and this report
records a passing outcome, so publish may push the stack and open the patch.
The plan says publish merges through the forge (Radicle), `nix flake check` at
publish's preflight; the `weforge-method.radicle` and `weforge-method.ship`
practices govern the patch and its merge. This lane pushed nothing and opened
nothing.

## Next Action

Run publish for the model-policy build: push `7d5cd01..821cf44` from the
Task 1.3 worktree, open the patch on the Radicle
repository `rad:z2LuffJQq988nTwt4xePkdaD8kpYE` (default branch `main`), and
carry it through ship's reshape, review, merge and delivery. After the merge,
Part 2 of the plan (the next tasks of model-policy) follows, with the programs'
delivery on Babbie before the pin moves.
