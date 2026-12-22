# Evidence: the credit meter, its card row and its wakes (gemini-api-credits, Part 2)

## Summary

This is the finalize stage of `superpowers-build-from-convoy`. The run started
from an existing implementation convoy through the `build-from-convoy`
continuation entrypoint. It drained the convoy's five tasks (2.1 to 2.5) through
Superpowers' development formulas, reviewed the stack in agent mode over five
attempts, and ended with both review lanes approving at attempt 5 and no repair
needed.

Upstream stages were skipped because their approved artifacts already existed:
requirements, implementation plan and decomposition (`status: approved` in the
artifact root). No plan-review artifact was supplied; the plan was approved
upstream of this run.

The change: a credit reading in the capacity record and the table's
`credit-ledger` reader (Task 2.1); the reader that asks the gate's socket for
`status` within its bound (2.2); the card's credit row, kept apart from window
rows and out of harness, route and room selection (2.3); the wake's three credit
conditions (`exhausted-402`, spike, drift), silent while unconfigured (2.4); and
the harness note `skills/harnesses/gemini-api.md`, listed in the harnesses skill
(2.5). ADR 0050 records the credit pool's contract and cites the accepted
weforge-commons ADR 0043.

## Outcome

Status: **approved**.

| ID | Status |
| --- | --- |
| 1 | covered |
| 2 | covered |
| 3 | covered |
| 4 | covered |
| 5 | covered |

- Review verdict: **approved**, the implementation review and the gap-analysis
  review both at attempt 5, no required findings. The attempt-5 fix lane made no
  change.
- Repair status: `not_needed`; the repair-review step closed `pass` without
  mutating code.
- Implementation drain: `pass`; summaries for Tasks 2.1 to 2.5 are present, each
  with its per-task spec-compliance and code-quality reviews.
- Implementation stack: HEAD `72f89a7250f8fbcc4ffcfbbfa59ead54da504239`, clean
  (confirmed at this stage), base `8c38f373`. 15 files changed, 2795 insertions,
  41 deletions.
- Verification run by this stage, fresh at `72f89a72`: `cargo fmt --check` clean;
  `cargo clippy --locked --all-targets -- -D warnings` finished with no
  warnings; `cargo test --locked --lib --test capacity_meter --test
  capacity_card --test capacity_table --test wake --test links --test skills`
  exit 0, 646 passed (205, 58, 44, 46, 1, 26, 266) and 0 failed; `git diff
  --check 8c38f373..HEAD` clean.
- Verification run by the reviewers and read here, not rerun: `flock
  /var/mnt/scratch/heavy-run.lock nix flake check` exit 0 at `72f89a72`
  (gap-analysis review, attempt 5, and the attempt-4 repair summary).

## Artifacts

All were kept in the build's artifact root:

- Requirements: `requirements.md`
- Plan: `implementation-plan.md` (plan-review: none supplied)
- Decomposition: `tasks.md`
- Implementation evidence: `implementation-summary-2.1.md` through
  `implementation-summary-2.5.md` and the per-task review files `task-2.N-*`
- Review context: `code-review-context.md`
- Review: `implementation-review-report.md`, `gap-analysis-report.md` (attempts 1
  to 4 kept as `*.attempt-N.md`), `review-fix-summary.md` (attempts 1 to 4 kept
  likewise)
- The build's final report: `final-report.md`

This evidence was written for the publish step, which may push and open the
change for review. The build changed nothing outside the artifact root and
merged nothing. The plan's definition of done is that the patch is merged, which
this run does not assert.

Next: the publish step proceeds with the stack (`71f89b47` through `72f89a72`)
through the forge as one patch, then the change goes through ship (reshape,
review, merge, delivery). It reaches Babbie by Part 3 and Task 4.2 of the plan,
outside this change.

## Remaining Risks

- **The harness note is checked against the design, not the live CLI.** Every
  fact in `skills/harnesses/gemini-api.md` comes from the 2026-12-18 design;
  `weforge-gemini` is not installed on Babbie yet. The note says so at its head,
  and comparing it with `weforge-gemini --help` once the gate is deployed is a
  rollout check that both reviewers recorded as non-blocking.
- **Stale hash in earlier reviews.** The attempt-5 review reports' traces name
  attempt-4 files by hash; those attempt files are kept in the artifact root
  and the findings are unaffected.
- **`nix flake check` not rerun by this stage.** It ran at the same commit in the
  review and passed; nothing has changed in the tree since. It can flake on the
  radicle-node test on a loaded builder, so a failed rerun should be read before
  it is taken as a regression.
