# route-rule

## Summary

The continuation is ready for its publish stage. All six implementation tasks
have evidence, both review lanes approve attempt 1, and repair status is
`not_needed`. Fresh `nix flake check` exited 0 on the reviewed head
`ac4909e812acbbd264529c3e5460b583727e6bec`; Nix reused the existing results,
reporting zero new flake checks and “all checks passed!”.

This run entered through `superpowers-build-from-convoy`, the Superpowers
implementation of `build-from-convoy`, with the implementation convoy.
Requirements creation and approval, implementation planning and approval, and
decomposition/convoy creation were skipped because the approved requirements,
approved plan and created decomposition already existed. Implementation,
review, repair disposition and finalization ran in this continuation. A separate
plan-review path was not supplied; it is optional and no plan-review approval
is claimed. The finalize prompt is inherited from `build-from-review-base`;
that name does not identify this run's entrypoint.

A passing route proof now survives pin moves. The newest passing proof compares
the pair's effort and provider harness command/version; changes make a smoke
test due. Route show, set and the capacity card share this rule, and the pin's
route audit remains information for the Mayor.

## Outcome

Finalization outcome: **pass**. Report status: `approved`. Review verdict:
`approved`. Implementation drain outcome: `pass`. Repair status: `not_needed`;
zero repair attempts, with no required findings outstanding.

The approved review and gap reports establish requirements and task coverage. Both cover the exact six-commit range
`1bd3e55919f264ae3e58b50b67bb955a13e6c63d..ac4909e812acbbd264529c3e5460b583727e6bec`.
The implementation evidence records all six implementation tasks closed/pass and the
implementation drain closed/pass. The build metadata independently records that
drain as passing. The aggregate implementation summary's `draft` status records
its pre-review production stage; the later approved reports establish approval.

### Verification and drift

Fresh verification in this finalize lane checked the four aggregate artifacts
against their schemas, recomputed all 22 upstream hashes, and verified all six
item-summary hashes and six task-review files. Planning statuses are approved,
approved and created respectively. The final worktree is clean and detached at
exactly the reviewed head; its six ordered commits and 21 changed files match
the review input record. `git diff --check` across the full range exited 0.
No artifact or implementation drift was found. Full details are in
`finalize-verification.json`, and the fresh project
check output is in `finalize-nix-flake-check.log`.

The earlier implementation and review lanes recorded focused Cargo tests,
Clippy, formatting and Nix checks. Those are prior evidence. One gap-review
Nix invocation timed out without a result; it does not contradict the successful
implementation, implementation-review and fresh finalize runs. This lane changed
no source and made no new repair or implementation commit.

### Publish authorization and next action

The workflow explicitly supplies `push=true` and `open_pr=true`, recorded as
`gc.var.push` and `gc.var.open_pr` on the build root. Both are authorized.
The approved requirements and plan select publication through the forge and
subsequent delivery by `docs/delivery.md`. Finalization has performed no push,
proposal, merge or deployment, and makes no claim that those have happened.

Next action: the continuation's publish step consumes this report and the
passing terminal metadata, resolves the part/slug and private handoff, and
launches the pack's publish helper under the existing authorization. That helper
validates forge policy and context, prepares the delivery tree, runs
`nix flake check` on that tree, proposes and merges only after its gates pass.
A refusal remains a publication blocker. Preserve this worktree for that step.
Delivery of the changed programs to Babbie precedes the city's pin move, by the
repository delivery procedure. Publication and delivery remain pending.

## Artifacts

The following files are retained in the build artifact directory:

| Artifact | Path | Disposition |
| --- | --- | --- |
| Requirements | `requirements.md` | approved |
| Implementation plan | `implementation-plan.md` | approved |
| Plan review | not supplied | optional; no inferred approval |
| Decomposition | `tasks.md` | created; implementation convoy |
| Implementation evidence | `implementation-summary.md` | six tasks, six commits; drain pass |
| Input validation | `review-input-validation.json` | subject and per-item evidence |
| Review context | `code-review-context.md` | exact review range |
| Implementation review | `implementation-review-report.md` | approved, attempt 1 |
| Gap analysis | `gap-analysis-report.md` | approved, attempt 1 |
| Repair disposition | `review-fix-summary.md` | no-op approval; zero repairs |
| Final verification | `finalize-verification.json` | schemas, hashes, Git, test result |
| Fresh check log | `finalize-nix-flake-check.log` | `nix flake check`, exit 0 |
| Final report | `final-report.md` | this report |

The aggregate implementation summary links each item's implementation and task
review artifacts.

## Remaining Risks

No blocking review finding remains. The accepted policy cost is that wiring at
a new pin stays unchecked for a model until a real build uses it; the build may
park and require another model, as ADR 0027 records. Historical proofs and an
unreadable current harness intentionally compare effort alone. Equal proof
timestamps retain the existing first-seen selection. There is no dedicated test
of the ten-second harness timeout, and route commands now make one version call
per provider.

Review's optional observations remain: an unrecordable harness command reports
an imprecise unreadable-version diagnostic; the audit description says “model's
version” where the comparison uses the harness version; ADR 0031 has an ambiguous
“which”; and ADRs 0027/0031 have cosmetic wrapping issues. The reviewers explicitly
accepted these without requiring repair. The card's short smoke-test-due label,
with the reason shown by route show, follows the approved plan.

There is no unresolved input ambiguity. Publication context, remote policy,
proposal, merge and deployment are still for the downstream publish and delivery
stages to establish.
