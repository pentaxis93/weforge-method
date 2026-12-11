# city-name: the city move program

## Summary

The continuation entered through `superpowers-build-from-convoy`, with the
`build-from-convoy` entrypoint and implementation convoy for `city-name`. The
approved requirements, approved implementation plan and existing task
decomposition allowed the requirements, planning, plan-review and decomposition
stages to be skipped. No separate plan-review artifact was supplied; its path
is optional and unset. Source context was also optional and unset.

This continuation validated the six-task Part 2 convoy, drained Tasks 2.4–2.6,
and reviewed the complete Part 2 implementation, including inherited Tasks
2.1–2.3. It adds `weforge-city-move`: read-only move preview, journaled directory
and record changes, harness and notebook migration, lifecycle control,
rollback and recovery, and a delivery guide. It does not execute the later
live city move. The final implementation occupies 25 changed files compared
with baseline `b7d4c44083c8eec44c7db932e8d13e6d2e80f894`.

## Outcome

Finalization outcome: **pass**. Required artifacts and implementation evidence
are present, both review lanes approve, repair status is acceptable, and the
fresh full check succeeded. The implementation and
gap-analysis reports independently approve the repaired tree at
`f1a2d9153d572533a80c79f759efac193679556e`, with no required findings remaining.
The workflow root records implementation drain outcome `pass`, code-review
status `approved`, and repair status `not_needed`. That last status describes
the outer repair-review stage, which correctly needed no further repair after
the inner review loop finished.

### Implementation and repair evidence

The implementation summary records implementation drain closed/pass and all three
manifest item roots closed/pass. Task 2.4 ended at `99c77e37`; Task 2.5 at
`40aed740`; Task 2.6 at `dd082df9`. Tasks 2.1–2.3 were already closed/pass at
convoy validation. Their inherited completion is distinguished from the three
tasks executed by this continuation. No required drain failure is recorded.
Earlier Task 2.6 test-writing and red-verification failures remain disclosed
in its item evidence; they do not establish a red-to-green result.

The review loop required two committed repairs and a third review attempt:

- Attempt 1 fixed rollback drift handling, selector discovery, hook inventory
  and preview ordering in `faecaa5ed20af88e832542b6af4312c2ccb35b02`.
- Attempt 2 fixed return after removal of unchanged hooks or rewritten-hook
  directories, retained refusal for actual hook drift, and corrected the
  guide in `f1a2d9153d572533a80c79f759efac193679556e`.
- Attempt 3 approved both the implementation and requirement coverage. The
  processing summary records a no-op pass and preserves the advisory findings.

The original review head `dd082df946145212a0a4e0df0d3b1a879c4634cb` is historical;
publication must use approved HEAD `f1a2d9153d572533a80c79f759efac193679556e`.
The reviewed linked worktree is clean and has detached HEAD; it is retained
for publication. Fresh ancestry
checks confirm the baseline, original implementation head and both repairs
are ancestors of HEAD. All 38 checked upstream hashes match, all three current
review artifacts match their retained attempt-3 copies, and all 62 local
evidence links exist. See `finalize-artifact-verification.json`
and `finalize-evidence-links.json`.

### Verification

Fresh `nix flake check -L` ran to completion in the clean reviewed worktree
at `f1a2d9153d572533a80c79f759efac193679556e`: **exit 0, all checks passed**.
The programs build reports **2,278 tests passed in 100 suites, 0 failed**,
including all 99 city-move tests (apply 16, plan 29, run 36, state 18).
The full check also completed the pins and Python-bound checks. This was a
fresh programs build, not only reuse of a cached test result. See the
`finalize-flake-check.log` and
`finalize-verification-result.json`. Final HEAD and clean
status were checked again after the successful command.

Earlier review evidence reports 161 passing focused tests and a completed
attempt-2 flake check with 2,278 program tests in 100 suites. Both attempt-3
reviewers independently ran the focused suites successfully, but their own
full flake checks were interrupted or timed out. Those limits remain part of
the evidence; they are not reported as full-check successes.

### Publish authorization and next action

Workflow launch variables explicitly authorize `push=true` and `open_pr=true`.
The downstream `publish` stage owns publication after the final-report gate
accepts this artifact and successful terminal outcome metadata is present.
It must publish the approved repaired HEAD through the project's forge
procedure, record the canonical patch or PR URL and state, and preserve the
worktree for follow-up. No merge is authorized by this finalize claim. No
patch, PR, push, merge, deployment or handoff mail was performed here, and no
handoff recipient is named by this contract. No ambiguity requires a human
answer in this autonomous run.

Publication and merge remain outstanding. The requirements' broader completion
condition, merge to `main`, is not achieved by this finalization. Delivery
continues under the repository's `docs/delivery.md` after integration; no live
city rename is authorized by this run.

## Artifacts

The following build artifacts are retained as internal evidence:

| Artifact | Path and disposition |
| --- | --- |
| Requirements | `requirements.md`, approved |
| Implementation plan | `implementation-plan.md`, approved |
| Plan review | Not supplied; optional root path unset |
| Decomposition | `tasks.md`, created; six-task implementation convoy |
| Implementation evidence | `implementation-summary.md`, approved |
| Task 2.4 evidence | Retained implementation evidence for Task 2.4 |
| Task 2.5 evidence | Retained implementation evidence for Task 2.5 |
| Task 2.6 evidence | Retained implementation evidence for Task 2.6 |
| Review context | `code-review-context.md` |
| Implementation review | `implementation-review-report.md`, approved attempt 3 |
| Gap analysis | `gap-analysis-report.md`, approved attempt 3 |
| Repair history | `review-fix-summary.md`, approved; immutable attempts 1–3 retained |
| Fresh verification | `finalize-flake-check.log` |
| Final report | `final-report.md`, this artifact |

## Remaining Risks

All required findings are resolved. Advisory follow-ups remain: runtime
Python 3.11+ is not bound by the package (CR-003/GAP-002); live metadata and
hook snapshots precede stopping the city (CR-005); stop-timeout and interruption
coverage inside apply, metadata and hooks remains incomplete (GAP-003).
Optional hook-cache exclusion and readback formatting (N-1/N-2) are deferred.
The accepted hook-directory semantics, unchanged-hook journal states and
manual JSON recovery usability observations (O-1/O-2/O-3) are retained.

Evidence uses fixtures. No live-city migration, live harness or notebook
migration, transient-unit, reboot or host-generation trial was performed.
Retain the item evidence's metadata-failure coverage and linked-worktree
snapshot limits, conservative hook handling, address-boundary tradeoffs and
Clippy observations. These are disclosed limits and accepted advisories, not
newly resolved findings. Actual migration belongs to the later supervised
execution plan.

## Coverage

| ID | Status |
| --- | --- |
| 1 | covered |
| 2 | covered |
| 3 | covered |
| 4 | covered |
| 5 | covered |
| 6 | covered |
| 7 | covered |
| CR-001 | covered |
| CR-002 | covered |
| CR-004 | covered |
| GAP-001 | covered |
| CR-003 | deferred |
| CR-005 | deferred |
| GAP-002 | deferred |
| GAP-003 | deferred |
| N-1 | deferred |
| N-2 | deferred |
| O-1 | deferred |
| O-2 | deferred |
| O-3 | deferred |
