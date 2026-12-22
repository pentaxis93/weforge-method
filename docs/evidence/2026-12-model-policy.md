# Final report: model-policy part 7, the words that assume it

## Summary

Part 7 is implemented, reviewed and approved at `ae35ea50`. It is not yet
pushed. The publish step is next.

The run started at the `build-from-convoy` entrypoint
(`superpowers-build-from-convoy`) on the change's implementation convoy.
Requirements, plan, plan review and decomposition were skipped, because their
approved artifacts already existed.

| ID | Status |
| --- | --- |
| 1 | covered |
| 2 | covered |
| 3 | covered |

1. The Mayor's fragment carries the model policy (task 7.1, `559d257d`).
2. ADR 0052, Proposed, records the decision and amends ADRs 0007, 0026 and
   0027 (task 7.2, `d1975f40`).
3. The roadmap says the policy as a current capability (task 7.3, `01a48033`).
   The template half does not apply: factory-definition's part 4 has not
   merged, and `rad/main` has neither `factory/` nor `tests/template.rs`.

Commit `ae35ea50` repairs the two required findings of the first review: it
renumbers the record from 0050 to 0052, and keeps a running hand to one kind
of work.

## Outcome

- Review verdict: `approved`. Both lanes of the second attempt approve, with no
  required finding.
- Repair status: `not_needed` at the repair-review stage. The repair above was
  made inside the review loop.
- Implementation drain: the implement step and all three convoy members closed
  with `gc.outcome=pass`.
- Publish authorization: `push=true`, `open_pr=true`.
- Next action: publish `ae35ea50`, and not `01a48033`, which the review subject
  named before the repair. The pull request here is a Radicle patch.

Checks run at this stage, on `ae35ea50` in a clean worktree:

- `nix flake check -L` under the heavy-run lock: exit 0, "all checks passed!"
  (the log is kept in the change's scratch directory). Nix does not rebuild a
  derivation whose inputs are unchanged.
- `cargo test --no-fail-fast --test fragment --test links --test pack`: 47, 1
  and 62 passed, none failed.
- `git diff --check 5ed9f3c3..HEAD`: clean.
- `git merge-tree --write-tree rad/main HEAD`, with `rad/main` at `ea8efa49`:
  no conflict.

## Artifacts

The build's artifacts sit in its artifact root; they are named here by file and
are not committed with this record.

| Artifact | Where |
| --- | --- |
| Requirements | `requirements.md` |
| Plan | `implementation-plan.md` |
| Plan review | none recorded for this run |
| Decomposition | `tasks.md` |
| Implementation evidence | `implementation-summary-convoy.md`, `implementation-summary.md`, and the per-task implementation summaries |
| Implementation review | `implementation-review-report.md` |
| Gap analysis | `gap-analysis-report.md` |
| Review fixes | `review-fix-summary.md`, `review-fix-summary.attempt-1.md` |
| Code | the change's reviewed worktree, head `ae35ea50` |

## Remaining Risks

- ADR number: `ef6ddbe4` (the lost-wakeup alarm, not on `rad/main`) also adds a
  record numbered 0052, and `f3a06ffe` adds one numbered 0053. If another 0052
  merges first, this record is renumbered again: its file name and title, the
  links in ADRs 0007, 0026 and 0027, and the three links in `docs/roadmap.md`.
  The next free number is then read from `rad/main`, with 0053 perhaps taken.
- Commit `d1975f40`'s subject still says ADR 0050. History was not rewritten.
- Two minor review notes were left as they are: the fragment does not name
  `--upkeep` or `--move upkeep=`, which `route assign`'s help covers, and the
  test `the_five_sentences_name_the_liaison` keeps its name.
- The plan says that where factory-definition's part 4 has not merged, the
  Mayor has amended its task to take the template's table. This run did not
  check that amendment.
