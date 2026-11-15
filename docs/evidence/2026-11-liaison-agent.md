# liaison-agent wake: final report

Change: `liaison-agent`, part 1, the wake.

## Summary

The build ran from the Superpowers implementation of `build-from-convoy`,
using the change's implementation convoy. Requirements authoring,
implementation-plan authoring and decomposition were skipped because the
approved artifacts and the convoy already existed. The build ran
implementation, integration review, review processing and repair disposition
before finalization. The optional plan-review and source-context inputs were
not supplied.

Part 1 of liaison-agent, the wake, has the wake's sweep open an owed turn. A
running standing session (`mayor` or `liaison`) that is idle past a
two-minute grace and holds unread mail from others past the grace gets one
`gc session nudge`. The mail IDs it covers are kept in the sweep's state under
the session's alias, and the rule of a standing session is written once in
`src/standing.rs`. Requirements R1 and R2 are covered. The implementation and
review are approved.

## Outcome

The implementation drain and its one implementation item are both closed with a
pass. The root records code-review status `approved`, repair status
`not_needed` and no implementation failure override.

| Task | Commit |
| --- | --- |
| 1.1: the owed turn in the wake's sweep | e5151b23fc5d6c81aafd819517922aba2d61a867 |

Both integration reviews approve R1 and R2 with no Critical, Important or
required finding. Review processing confirms both approvals and makes no code
change. No repair attempt or repair commit was needed.

### Approved snapshot and drift checks

The review base is `076f8ba3e0e148304c6468b6bff5b0b49f719f4b`; the final head
is `e5151b23fc5d6c81aafd819517922aba2d61a867`, a single commit directly on the
base. Fresh checks confirmed that HEAD is that commit, that the implementation
worktree is clean, and that the diff holds exactly eight files:

- `README.md`
- `docs/roadmap.md`
- `orders/wake-sweep.toml`
- `src/lib.rs`
- `src/standing.rs` (new)
- `src/wake.rs`
- `tests/standing.rs` (new)
- `tests/wake.rs`

All declared upstream SHA-256 references in the review artifacts matched their
current files. The main checkout's HEAD was still the base `076f8ba`, so the
approved commit was not yet in it.

Artifact validation with the pinned Gas City validator:

- `implementation-review-report.md` and `gap-analysis-report.md` pass
  `gc.build.review.v1`.
- `review-fix-summary.md` declared `gc.build.review.v1` but lacked the
  required headings `Findings` and `Verification`. Finalization renamed its
  headings `Findings processed` to `Findings` and `Changes` to `Verification`.
  No verdict, evidence or text changed. The original was preserved and the
  corrected file passes. The repair leaves implementation
  `repair_status=not_needed` intact.
- `task-1.1/implementation-summary.md` fails
  `gc.build.implementation-summary.v1` on its status: it declares `complete`,
  and the schema allows `approved`, `blocked`, `draft` or `superseded`. It was
  left as it is, because it is the task lane's own evidence; the build's own
  gate does not validate it. Its body also still opens as a draft context
  note, and its "Task Result" section carries the outcome. Its content is
  consistent with the reviews.

### Verification

Fresh commands ran on 2026-11-15 in the final implementation worktree, with
the Cargo target directory in the build's scratch space:

| Command | Result |
| --- | --- |
| `cargo test --test standing --test wake --test order --test links` | Exit 0; standing 3, wake 79, order 6 and links 1 passed; zero failures. |
| `cargo clippy --all-targets -- -D warnings` | Clean. |
| `cargo fmt --check` | Clean. |
| `nix flake check` | Exit 0; `all checks passed!`. |
| `git diff --check 076f8ba..HEAD` | Exit 0. No em-dash in the diff. |
| Git head, status, parent and changed-file checks | Exact approved snapshot, clean tree and eight-file scope confirmed. |

The independent reviews and the task summary separately record the red phase
(10 of 11 new wake tests failing on the base, as the reviews reproduced it),
the task's spec-compliance and code-quality approvals, and the compute pool's
transient faults. Those are inherited evidence; finalization did not repeat the
red phase. Finalization changed only the final report and the review-fix
summary's headings; it made no source commit and no forge operation.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |

## Artifacts

The build's artifact directory held:

- Requirements: `requirements.md`.
- Implementation plan: `implementation-plan.md`.
- Plan review: not supplied; optional for this entrypoint.
- Decomposition: `tasks.md`.
- Task implementation evidence: `task-1.1/implementation-summary.md`, with the
  task's reviews and fix summaries beside it.
- Review context: `code-review-context.md`.
- Implementation review: `implementation-review-report.md`.
- Gap analysis: `gap-analysis-report.md`.
- Review processing: `review-fix-summary.md`.
- Final report: `final-report.md`.

Finalization kept a snapshot of the build's beads, the log of `nix flake check`
and the preserved original of the review-fix summary in the build's scratch
space. The pinned validator comes from the Gas City pack cache.

### Publish authorization and next action

Launch metadata specified `push=true` and `open_pr=true`. The next action is
for the publish stage to take the approved commit `e5151b2` from the
implementation worktree, author this evidence and run the pack's forge and
delivery procedure ([docs/delivery.md](../delivery.md)) with fresh verification
of the assembled tree. No further operator choice is needed for the recorded
flags. The build did not claim publication, patch opening, merge or delivery.

## Remaining Risks

- The tests run against a test double of Gas City's `gc`; a live city has not
  exercised the owed turn. Whether a turn opens within ten minutes in a real
  Mayor or liaison session is not shown by this build.
- Four Minor review findings are advice for later parts and stay open:
  `gc session nudge` is not read for its outcome, so a nudge Gas City queues
  for a session on a permission prompt is recorded as covered and not sent
  again; an earlier sweep case's failure ends the run before the owed turn; a
  session matched by template is addressed by its standing name and not its
  alias; and "quiet: nothing stopped" prints after a "nudged:" line. The task
  review's three further Minor findings are in
  `task-1.1/code-quality-fix-summary.md`. A failed nudge can leave an empty
  `owed` entry in saved state, which covers nothing.
- `task-1.1/implementation-summary.md` declares a status the schema does not
  allow (see above). Nothing downstream was found to depend on it.
- Publication must check the integrated tree before making its own merge or
  delivery claims; the later parts of liaison-agent are outside this bounded
  implementation.
