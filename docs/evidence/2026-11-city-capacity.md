# City-capacity fragment: evidence

## Summary

This build of city-capacity's part 5 started at `superpowers-build-from-convoy`,
the Superpowers implementation of `build-from-convoy`, from the part's
implementation convoy. Requirements authoring, implementation-plan authoring
and decomposition were skipped because the approved artifacts and the convoy
already existed. The build ran implementation, integration review, review
processing and repair disposition before finalization. Optional plan-review
and source-context inputs were not supplied.

Part 5 gives the Mayor the capacity rule and briefing card, Standing proofs,
and creation of a change's epic and phase beads at its handover brief. The
hand starts its charged phase bead when work starts. Requirements R1–R5 are
covered. The implementation and review are approved.

## Outcome

The aggregate drain closed with a pass, its three manifest entries succeeded,
and all three implementation items closed with a pass. The build records
implementation drain outcome `pass`, code-review status `approved` and repair
status `not_needed`; no implementation failure override is present.

| Task | Commit |
| --- | --- |
| 5.1: Capacity and briefing card | b75187b75d1280be363214b1217febee0f399006 |
| 5.2: Standing proofs and phase opening | cec284e11f9f41888adfd63637d6e0b2db281394 |
| 5.3: Hand's phase start duty | 3c2eae1cd922892cf2e989e944e02fcbbc2e0039 |

Both attempt-1 integration reviews approve R1–R5 with no required findings.
Review processing confirms both approvals. No implementation repair attempt
or repair commit was needed; no attempt was blocked or exhausted. The optional
Q1 test-hardening suggestion remains optional and does not block approval.

### Approved snapshot and drift checks

The review base is `0ffb7dd0ead632315579b2802a41ccbdf6c4c373`; the final head is
`3c2eae1cd922892cf2e989e944e02fcbbc2e0039`. Fresh checks confirm the exact head,
a direct three-commit parent chain, a clean tracked worktree and exactly four
changed files:

- `template-fragments/weforge-method-mayor.template.md`
- `agents/hand/prompt.template.md`
- `tests/fragment.rs`
- `tests/hand.rs`

All 14 prerequisite and task-evidence files are present and nonempty. Ten
artifacts declare build schemas; all ten pass the pinned Gas City validator.
The review context and three task-review summaries are supporting evidence
without a build-schema declaration. All declared upstream SHA-256 references
match their current files. Approved planning inputs in the shared checkout
and the final implementation worktree are byte-identical.

Finalization found that the review-fix summary declared `gc.build.review.v1`
but lacked its required headings. It added `Verdict` and renamed the existing
review-disposition and changes/verification headings to `Findings` and
`Verification`. No verdict, evidence or implementation changed, and the
original was preserved with both hashes recorded. The corrected summary now
passes validation, and implementation `repair_status=not_needed` stands.

### Verification

Fresh commands ran on 2026-11-14 in the final implementation worktree:

| Command | Result |
| --- | --- |
| `cargo test --test fragment --test hand --test links` | Exit 0; 28 fragment, five hand and one link test passed; zero failures. |
| `nix flake check` | Exit 0; all checks passed, with cached derivations (`running 0 flake checks...`). |
| `git diff --check 0ffb7dd0ead632315579b2802a41ccbdf6c4c373..HEAD` | Exit 0. |
| Git head, status, parent chain and changed-file checks | Exact approved snapshot, clean tracked tree and four-file scope confirmed. |
| Pinned artifact validator and trace checks | Ten schema checks passed; all declared upstream hashes matched. |

The independent reviews and task summaries separately record RED-to-GREEN
cycles, task approvals, lint and formatting success, and a prior full Nix
run. Those are inherited evidence; finalization did not repeat RED, lint or
formatting runs. Publication runs its own verification of the assembled
delivery tree.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |

## Artifacts

The build's committed inputs are at commit `34ecf013f2b1` in this repository's
history, under `docs/superpowers/builds/city-capacity-fragment/`: the
requirements, the implementation plan and the decomposition. Its review context,
implementation review, gap analysis, review processing, aggregate implementation
summary and final report were written beside them in the build's own artifact
directory, outside this proposal; the per-task implementation and task-review
summaries were written in each task's worktree. The pinned validator comes from
Gas City pack commit `0b0d96250f661a1e4f22bd9c89227dcbe58e4adc`.

## Remaining risks

The acceptance tests assert the pack's instructions; live city behavior,
external provider gauges, route proving and deployment were not exercised.
The Nix check reused cached derivations. Optional Q1 regression-test
hardening remains unapplied, with both reviews explicitly accepting it. The
later weforge-commons change belongs to part 6 and remains outside this
bounded implementation.
