# Change evidence: hand-release

## Summary

The continuation started at `superpowers-build-from-convoy` (the
`build-from-convoy` entrypoint), with the existing implementation convoy for hand-release.
Requirements definition and approval, implementation planning and approval,
and decomposition/bead creation were skipped because approved requirements,
an approved implementation plan and a created task decomposition already
existed. Plan review was not supplied as a separate artifact. Convoy
validation, implementation drain, aggregate review, repair disposition and
this finalization ran in this continuation.

The three ordered tasks implement the guarded, single-write hand release;
closing sessions that return under the alias during the watch and checking
released beads; and the help, README, Mayor fragment and departures ledger.
The implementation is ready for the authorized publish stage.

## Outcome

Finalization outcome: `pass`; report status: `approved`. The root records
implementation drain `pass`, code review `approved` and repair status
`not_needed`. The input-validation manifest records all three task item roots
closed/pass and no aggregate drain failure. Implementation evidence and all
required continuation inputs exist. Both independent reviews approve the
implementation; no required finding or repair attempt remains. The repair
stage preserved that approval without changing code.

The reviewed implementation worktree is an externally managed detached
worktree. It remains clean at
`bf3847ba4750dd6c88db57cfa723a8a8ebea95a5`. The implementation range begins at
`8a3512a72e3aeafe37af89a6e908ec72aefb9a80`; its three commits are the exact
ordered task commits recorded below. This lane changes only working artifacts.

| Task | Commit | Evidence and review |
| --- | --- | --- |
| 1.1: release in one write | `967b44fc62003a5ee00d6ab7cd38fc41f58c67d3` | `implementation-summary.md`, `task-review-summary.md` |
| 1.2: watch and check | `2ebacc474fdf0d85864b6256a868bd2f108bc246` | `implementation-summary.md`, `task-review-summary.md` |
| 1.3: documentation | `bf3847ba4750dd6c88db57cfa723a8a8ebea95a5` | `implementation-summary.md`, `task-review-summary.md` |

Fresh finalization verification confirmed all 19 recorded upstream hashes in
the aggregate implementation, implementation-review, gap-review and review-fix
artifacts, all six task evidence/review paths, the approved/created input
statuses, the clean HEAD and the three-commit parent chain. No artifact or
implementation drift was found. The aggregate implementation summary and both
review reports pass their declared schemas. The supporting review-fix summary
has the formatting limitation described under Remaining Risks.

`nix flake check` freshly exited 0 at the reviewed HEAD and printed
`all checks passed!`, with `running 0 flake checks`. To verify availability of
the declared check outputs explicitly, this lane then ran
`nix build --no-link .#checks.x86_64-linux.programs
.#checks.x86_64-linux.python-bound .#checks.x86_64-linux.pins`, which exited 0
without build output. These three outputs are the checks declared by this
revision; their realization may reuse Nix store results. This is no claim that
the test processes were rerun in this lane. The implementation review separately
records 1011 passing tests, fmt and clippy, while the gap review records 110
passing focused tests, fmt, clippy and isolated live-store probes of guarded
writes and stale-guard exit 13. Those test counts belong to those reviewers.

Publication is explicitly authorized by root `gc.build.push=true` and
`gc.build.open_pr=true`, also preserved in the recorded formula variables and
approved rollout. Publication, merge and delivery have not occurred in this
finalization lane. No PR or Radicle patch was opened or updated here, so no
proposal URL exists from this lane.

Next action: the routed publish stage reads this report and the passing root
outcome, resolves the repository part and slug from the decomposition and
labels, and invokes the pack's `publish` helper under its existing contract.
It must run its required preflight, propose and merge through the forge, and
record publication results. After merge, delivery follows `docs/delivery.md`:
Babbie's installed programs must be updated before the city's compatible pin
moves. Finalization approval does not attest that publication or delivery has
completed. Keep the implementation worktree and artifacts for those stages.

## Artifacts

The following files are build artifacts retained for the publishing and
delivery stages. They are named here without links because they are outside
the delivered tree.

| Artifact | File or disposition |
| --- | --- |
| Requirements, approved | `requirements.md` |
| Implementation plan, approved | `implementation-plan.md` |
| Plan review | Not supplied; optional root path is empty |
| Decomposition, created | `tasks.md` |
| Implementation convoy | The three ordered hand-release tasks |
| Aggregate implementation evidence | `implementation-summary.md` |
| Implementation drain/input manifest | `review-input-validation.json` |
| Review context | `code-review-context.md` |
| Implementation review, approved | `implementation-review-report.md` |
| Gap review, approved | `gap-analysis-report.md` |
| Repair disposition, no changes | `review-fix-summary.md` |
| Finalization verification | `finalize-verification.json` |
| Fresh flake check log | `finalize-nix-flake-check.log` |
| Explicit check outputs log | `finalize-check-builds.log` |
| Final report | `final-report.md` |

Coverage follows both numbering schemes used by the approved review reports:
`requirement-1` through `requirement-3` are the three user stories; `REQ-1`
through `REQ-5` are the five completion outcomes, in their original order.

| ID | Status | Evidence |
| --- | --- | --- |
| requirement-1 | covered | Task 1.1; both aggregate approvals |
| requirement-2 | covered | Task 1.2; both aggregate approvals |
| requirement-3 | covered | Task 1.3; both aggregate approvals |
| REQ-1 | covered | Guarded release of alias-held beads; implementation review |
| REQ-2 | covered | Status, assignment and metadata removal in one write; live-store probes |
| REQ-3 | covered | Returned-session watch and repeated release; gap review |
| REQ-4 | covered | Final guarded readback/clear and acceptance tests; gap review |
| REQ-5 | covered | Help, README, Mayor fragment and departures ledger; task 1.3 |

## Remaining Risks

Both reviewers accept the following as nonblocking; this lane has not repaired
them. The watch and readback are bounded, and an external writer can act after
they finish. The first read or clear failure stops checking later released
beads and makes the close fail. Duplicate release records can produce duplicate
reads. Output can call an initially unclosed session returned, or describe a
since-closed bead as held by another. Process-double tests leave several watch
and read failure branches uncovered; the independent live-store probes verify
the guarded writes' semantics. Reusing the alias during the watch can close
that session.

Historical full-spec and full-plan references in the approved artifacts may
be absent. The approved artifact plan and explicit task payload define the
bounded work; the optional separate plan-review and context paths were not
provided. Earlier evidence retains its original stage labels (`draft` or
`complete`); the recorded task outcomes and subsequent independent approvals
establish readiness.

A fresh schema check of `review-fix-summary.md` reports a missing required
`Verdict` body heading (its findings heading also differs from the review
schema). This supporting no-op summary is not the root's gated review artifact;
`gc.build.review_report_path` names the schema-valid approved implementation
review. Its content, approval and hashes remain usable supporting evidence.
This formatting finding is retained as output; it does not change the two
validated review verdicts or require a code repair. Upstream artifacts were
left intact.

Forge acceptance, merge checks, fresh publish preflight and system delivery
remain with the later stages. No publish success, installed build update or
city pin move is claimed by this report.
