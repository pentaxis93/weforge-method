# Final report: the hook (city-performance, part 2)

## Summary

The continuation started at the `build-from-convoy` entrypoint
(`superpowers-build-from-convoy`), from the existing implementation convoy.
The approved requirements, plan and decomposition already existed, so the run
skipped the requirements, plan, plan-review and decomposition stages, and began
at the convoy's drain. The convoy drained six items, Tasks 2.1 to 2.6, and
every one closed `pass`. The head is commit `c2b94628`, whose diff from the
merge-base `94821b3c` changes seven files. The Go changes to Gas City are
carried in `nix/gascity-hook.patch`.

Both review lanes approved at attempt 1 with no Critical or Important finding.
The repair stage found nothing to repair and recorded
`gc.build.repair_status=not_needed`.

## Outcome

Status: approved. Outcome: pass.

- Implementation drain: six of six items closed `pass`, each with a task
  review verdict of done.
- Review verdict: approved (`implementation-review-report.md`; gap analysis
  `gap-analysis-report.md` also approved). Requirements 1 to 6 are covered.
- Repair status: `not_needed`. `review-fix-summary.md` records a no-op pass
  that changed no code.
- Publish authorization: the run's variables set `push=true` and
  `open_pr=true`. This stage pushed nothing and opened nothing. The publish
  stage acts on that intent, and the project's delivery goes through the
  Radicle forge as `docs/delivery.md` describes.
- Next action: the publish stage opens the patch for `c2b94628`, then ship
  carries it through reshape, review, merge and delivery. Part 2 changes
  `nix/`, so its delivery is a deploy of the patched `gc` before the pin
  moves.

Verification run by this lane, fresh, against a `git archive` snapshot of
`c2b94628`:

- `git show c2b94628:nix/gascity-hook.patch | sha256sum` gives
  `f092668cc9c2070579f2ffddbbd0d82cbe8e872b9a807377f25c3f482ddc0cde`, the
  digest the implementation review records.
- `git diff --stat 94821b3c c2b94628` lists the seven files the review
  context names (7 files, 2865 insertions, 33 deletions).
- `nix build .#gc-unwrapped --no-link --print-out-paths` returned
  `/nix/store/60v4f36ppgalig7mlmsx4m86gzp8ka1q-gascity-1.5.1+7497.load-once.hook`,
  the same store path the gap analysis recorded. The derivation's check phase
  runs the hook patch's test subset, so the path existing means it passed. The
  build was a cache hit, so this lane did not rerun those tests itself.
- `nix flake check` on the snapshot exited 0 with "all checks passed!". Its
  log reads "running 0 flake checks", so in this lane it evaluated the flake's
  outputs and did not build them. The builds are evidenced by the two reviews'
  own runs, which this lane read and did not repeat: `nix flake check` at
  `c2b94628`, "all checks passed!", exit 0, 11 min 26 s, in the gap analysis.

## Artifacts

- Requirements: `requirements.md`
- Plan: `implementation-plan.md` (the approved plan of record is
  `docs/superpowers/plans/2026-11-21-city-performance.md`, Part 2)
- Plan review: not available. No plan-review artifact exists for this run.
- Decomposition: `tasks.md`
- Implementation convoy: six members, Tasks 2.1 to 2.6, in that order.
- Implementation evidence: `implementation-summary.md` (index), and per task
  an implementation summary, a spec-compliance report, a spec-fix summary, a
  code-quality report, a task-review context and a task-review summary, all in
  the build's working directory.
- Review reports: `implementation-review-report.md`, `gap-analysis-report.md`,
  `review-fix-summary.md`, with `code-review-context.md`.
- Commits (in order): `489dbc1a` (2.1), `d96b75e4` (2.2), `9e29e480` (2.3),
  `e05eea8a` (2.4), `7616ad60` (2.5), `c2b94628` (2.6).
- Changed files: `docs/superpowers/plans/2026-11-21-city-performance.md`,
  `docs/upstream/departures.md`, `nix/gascity-hook.patch` (new),
  `nix/gascity-series.sh`, `nix/gascity-series.txt`, `nix/gascity.nix`,
  `tests/pack.rs`.

## Remaining Risks

None blocks publishing. All are advisory and come from the reviews.

- M1 (implementation review): the descendant walk could end a store's starter
  (`nohup` or `sh`) in the microseconds before it execs `dolt`, only when a
  timeout falls in that window while the store's server is down. The plan
  names the denylist's limit. If a server is found untracked after a timeout,
  look here first.
- M2: a PID could be signalled after it is freed, when a descendant in the
  child's own group is killed twice. The fix is to skip descendants whose
  process group equals the child's. It needs PID reuse within microseconds.
- M3: `timeout_s` rounds a sub-second timeout (`--timeout 400ms` records `0`).
  Every rendered hook uses whole seconds.
- The whole-suite routine (`nix/gascity-series.sh test`) never ran clean in
  one run on the final Go tree. Tasks 2.1, 2.3 and 2.5 reported 55 to 66
  failures outside the baseline, in packages the patch does not touch. They
  passed on rerun or failed the same way at the base commit. One run on a quiet
  host would settle it.
- The `cmd/gc` `-run` selection in `nix/gascity.nix` is not `-v`, so a renamed
  test would drop out of the selection without failing.
- This lane did not itself rerun the Go tests or a building `nix flake check`
  (see Outcome). The claim that they pass rests on the two reviews' recorded
  runs at the same commit and on the cached `gc-unwrapped` output.
