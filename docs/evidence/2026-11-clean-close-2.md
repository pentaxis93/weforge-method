# clean-close: evidence

## Summary

The change `clean-close` was built by the `superpowers-build-from-convoy`
workflow. It started at the `build-from-convoy` entrypoint with the
implementation convoy already in existence. The stages upstream of the convoy
were skipped, because their approved artifacts already existed: requirements,
implementation plan and decomposition. No plan-review path was recorded on the
build's root (`plan_review_path` is empty).

The convoy's five items (tasks 5.1 to 5.5, each in its own worktree) all drained
with outcome `pass`, and the convoy closed on 2026-11-16T15:23:56Z. Code review
ran twice. Attempt 1 returned `iterate` with CR-001, CR-002 and GAP-001, and the
fix lane repaired them in commit `6e04b9d`. Attempt 2 approved: the
implementation review and the gap-analysis review both returned approve with no
required finding, and the iteration 2 fix lane made no change and no commit. The
root's `gc.build.code_review_status` is `approved` (2026-11-16T16:11:07Z) and its
`gc.build.repair_status` is `not_needed`.

## Outcome

- Status: **approved**; the build's root may close `gc.outcome=pass`.
- Entrypoint: `build-from-convoy` (formula `superpowers-build-from-convoy`).
- Skipped upstream stages, approved artifacts present: requirements, plan,
  decomposition, implementation convoy creation.
- Review verdict: `approved` at attempt 2. Gap analysis: R1 to R6 covered.
- Subject: the seven-commit stack `a49410c..6e04b9d` (the six commits of tasks
  5.1 to 5.5 up to `8e0599c`, plus the repair `6e04b9d`), 21 files, 693
  insertions and 174 deletions. Tip `6e04b9d` is the detached HEAD of the last
  task's worktree, clean except for the untracked task summary
  `implementation-summary-5.5.md`. The stack is on no branch yet, and `main` in
  the main checkout is at `7fb38cf`, not at the stack's base.
- Verification run fresh by the finisher, at `6e04b9d` in that worktree, with
  `CARGO_TARGET_DIR=/var/mnt/scratch/clean-close/target`:
  - `cargo test --test publish --test skills --test hand --test fragment --test links --test pack --test do_work`:
    every binary `ok`, none failed (do_work 5, fragment 34, hand 8, links 1,
    pack 12, publish 31, skills 14).
  - `cargo clippy --all-targets -- -D warnings`: finished with no warning.
  - `cargo fmt --check`: exit 0.
  - `nix flake check`: `all checks passed!`.
  These match the counts both reviewers recorded at the same tip.
- Inputs have not drifted: the requirements' hash (`fdbbaa8a...`) is the one the
  decomposition, the code-review context and both attempt 2 review reports
  recorded. The implementation review's trace records an earlier hash of
  `review-fix-summary.md` (`31a051d7...`), the attempt 1 summary; the iteration
  2 fix lane rewrote that file as a no-op summary, so the hash the final report
  recorded is the current one.
- Publish authorization: the root's variables set `push=true` and `open_pr=true`.
  The build stage pushed nothing and opened nothing; the publish step acts on
  that authorization. Merging is not authorized by this run.
- Next action: the publish step proposes the stack's last head, `6e04b9d`, as a
  Radicle patch (per `docs/delivery.md`); `ship` then carries it through
  reshape, review, merge and delivery.

## Coverage

Every requirement is covered by the implemented stack and approved by the review.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |
| R6 | covered |

## Artifacts

- Requirements: `requirements.md`, in the build's directory
  `docs/superpowers/builds/clean-close-callers/`,
  at commit `34ecf013f2b1` in this repository's history
- Plan: `implementation-plan.md`, in that directory
- Plan review: none recorded on the root (see Summary)
- Decomposition: `tasks.md`, in that directory
- Implementation convoy: five task worktrees, tasks 5.1 to 5.5
- Implementation evidence: the per-task summaries
  `implementation-summary-5.1.md` to `implementation-summary-5.5.md`, each in
  the build's directory within its task's worktree under
  `/var/mnt/worktrees/weforge-method/`; the root records them in
  `gc.build.implementation_summary_paths`
- Code-review context: `code-review-context.md`, in that directory
- Gap analysis (attempt 2): `gap-analysis-report.md`, in that directory
- Review report (attempt 2): `implementation-review-report.md`, in that directory
- Review-fix summary (iteration 2, no-op): `review-fix-summary.md`, in that
  directory
- The final report: `final-report.md`, in that directory

The build artifacts produced after the plan (context, gap analysis, review
report, fix summary and the final report) are untracked in the main checkout;
they are not part of the stack. The task summaries are untracked in their
worktrees.

## Remaining Risks

- The stack is on a detached HEAD in the last task's worktree with no branch; the
  publish step must name one.
- The reviewers left these as they are, none of them required: N1 and N5 (some
  lines in the fragment, preflight, both pointers' `publish.md` and the radicle
  skill run past the files' usual wrap), N2 (the parenthetical in
  `skills/radicle/SKILL.md` lines 105 to 109 could be two sentences), and
  CR-004's second and third points (`merge.md` reads `weforge.publish.part`
  because the next sentence takes the slug from the part's label; the `push`
  title "Propose the assembled change" is matched by
  `doctor/formulas-win/run.sh:43` and `docs/delivery.md:125`, so a retitle has
  to change all three together). A later reshape can take them.
- Verification is the pack's tests and `nix flake check`. They check the text
  of the skills, the fragment and the publish steps, and `close hand`'s shared
  target resolution. They do not run a real publish and close end to end, so
  the closure's behavior on a live merge is untested here.
