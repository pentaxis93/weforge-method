# Evidence: model-policy, Part 4

## Summary

The change `model-policy` was built from the `build-from-convoy` entrypoint, as
`superpowers-build-from-convoy`, with the part's implementation convoy already
in existence. The upstream stages that produce requirements, a plan and a
decomposition were skipped, because their approved artifacts already existed
(listed under Artifacts). The convoy's three tasks, 4.1 to 4.3, drained through
`superpowers-development-item`, each closing pass. The code review ran twice:
attempt 1 returned `iterate` with two gap findings (GAP-001, GAP-002), the fix
lane repaired both in `6c657c8c`, and attempt 2 approved with no required
findings. The repair-review stage recorded repair status `not_needed`.

## Outcome

- Status: approved. Review verdict `approved`; repair status `not_needed`.

| Requirement | Status |
| --- | --- |
| 1 | covered |
| 2 | covered |
| 3 | covered |

- Implementation: head `6c657c8c`, range `8268a58d..6c657c8c`, in the part's
  implementation worktree (detached head, clean). Commits: `31f54743` (4.1),
  `4c25627a` (4.2), `ea35a69e` (4.3), `6c657c8c` (repair of GAP-001 and
  GAP-002).
- Requirements 1, 2 and 3 are covered (the route tool reads kinds; `route
  assign`; the card's Routes line).
- Verification run fresh by the finalize lane at `6c657c8c`:
  - `cargo test` over `capacity_assign`, `capacity_route`, `capacity_card`,
    `policy_fragment`, `capacity_pipeline`, `policy_admit`: every target ok,
    209 tests passed (27, 60, 26, 21, 46, 29), none failed.
  - `cargo fmt --check`: exit 0.
  - `cargo clippy --lib --bins` with the six test targets, `-D warnings`:
    finished with no warnings or errors.
  - `git diff --check 8268a58d HEAD`: exit 0.
  - `nix flake check`: ended `all checks passed!` (it ran 0 flake checks, so it
    proves evaluation, not the pack's checks; see Remaining Risks).
  - `git status --short`: clean.
- Publish authorization: the run's variables are `push=true`, `open_pr=true`.
  At the time of the report the implementation was on a detached head in the
  worktree, not yet pushed or opened as a patch. The delivery target is the
  Radicle forge (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`), through the
  weforge-method radicle skill. The change touches `weforge-capacity`, whose
  delivery is the program's on Babbie (Task 6.1 of the plan).
- Next action: the publish stage opens the patch from `6c657c8c`, then `ship`
  carries it through reshape, review, merge and delivery.

## Artifacts

The build's own files, named here and not linked, because the delivered tree
does not carry them:

- Requirements: `requirements.md`
- Plan: `implementation-plan.md`
- Plan review: none recorded.
- Decomposition: `tasks.md`
- Implementation convoy: the part's convoy, whose three member tasks all closed
- Implementation summary: `implementation-summary.md` (index of
  `implementation-summary-4.1.md`, `-4.2.md`, `-4.3.md`)
- Code-review context: `code-review-context.md`
- Implementation review report: `implementation-review-report.md`
- Gap-analysis report: `gap-analysis-report.md`
- Review fix summary: `review-fix-summary.md`

## Remaining Risks

- Tests use gc doubles. Live deployment behavior is not established; the
  change is delivered on Babbie by the program (Task 6.1).
- `cargo clippy --all-targets` fails on an unused `the_check` in
  `tests/wake.rs`, identically on the unchanged base; this convoy did not
  touch it.
- The card's empty-assignment, absent-tier-model and downward-move paths have
  no dedicated tests. The reviewers demonstrated no failure.
- `nix flake check` ran 0 flake checks in this invocation, so it did not
  rebuild the pack's checks. The repair summary records the earlier full gate,
  and the reviewers realized the program, pins, python-bound and pack outputs
  with `nix build`.
- `implementation-summary.md` is an index without YAML front matter, so it
  would not validate as `gc.build.implementation-summary.v1`. The per-item
  summaries carry the front matter. The finalize gate validates only the final
  report.
