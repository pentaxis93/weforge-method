REPAIR REQUIRED — four acceptance-blocking findings.

## Findings

1. Maintained delegation guidance contradicts fixed-effort routing.

- **Issue and evidence:** The integration guide introduces optional fixed effort, then says the coordinator chooses effort independently for every tier ([methodologies/superpowers/README.md](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/methodologies/superpowers/README.md:181)). It also says skills never name models at line 195, although the skill-owned configuration does. The authoritative reference requires fixed effort unchanged ([routing.md](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/methodologies/superpowers/skills/weforge-superpowers/references/routing.md:49)), and `long_running` fixes `high` ([routing.toml](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/methodologies/superpowers/skills/orchestrate/routing.toml:39)).
- **Improvement:** Say that coordinators use a tier’s fixed effort when present and choose effort independently only otherwise. Clarify that individual practice prose does not embed model tables; `routing.toml` intentionally does.
- **Must preserve:** Fixed `long_running` effort, review ceiling, configuration inside the skill, exact native-versus-command choice, and no substitution.
- **Verification:** Re-read the guide against `routing.md` and `routing.toml`, rerun the package check, and confirm a `long_running` walkthrough cannot choose another effort.
- **Blocks acceptance:** **Yes.** Current operator-facing guidance can violate a binding routing outcome.

2. Task 3’s no-runtime environment was not demonstrated.

- **Issue and evidence:** Task 3 requires trials with both no `weforge-run` on `PATH` and no `.local/share/weforge-method` ([WM-19.md](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/docs/plans/WM-19.md:330)). The evidence explicitly says `.local/share/weforge-method` remained present and defers its absence to Task 6 ([WM-19-source-qualification.md](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/docs/evidence/WM-19-source-qualification.md:69)). Nevertheless, the authoritative record declares Tasks 0–3 done and qualified ([roadmap.md](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/docs/roadmap.md:15)).
- **Improvement:** Keep Task 3 incomplete until representative fresh Codex and Claude trials run with that installation tree unavailable—not merely absent from `PATH`. Reuse the existing matrix where applicable; rerun only the harness/delegation paths needed to expose a hidden absolute-path dependency.
- **Must preserve:** Isolated profiles, source candidate loading, both caller harnesses, native and CLI delegation coverage, and the distinction between source qualification and installed cutover.
- **Verification:** Record filesystem absence/inaccessibility in each rerun, then demonstrate orchestration, delegation, checks, and target readback without the retired installation.
- **Blocks acceptance:** **Yes.** A stated Task 3 acceptance condition remains unmet.

3. The qualification record contains unsupported and inaccurate claims.

- **Issue and evidence:**
  - It says all worker output is under `/var/tmp/wm19-qual/` ([source qualification](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/docs/evidence/WM-19-source-qualification.md:20)), but the Claude delegate capture is under [/var/tmp/fix2-worker.ZJdvfI/launch.txt](/var/tmp/fix2-worker.ZJdvfI/launch.txt:1), and Codex reviewer captures are under [/tmp/fix1-review.16wS/launch.txt](/tmp/fix1-review.16wS/launch.txt:1).
  - The repaired endpoint case is reported as about 55 minutes at line 38, while its metadata records 07:45:26–08:11:48, about 26 minutes ([meta.txt](/var/tmp/wm19-qual/cases/codex-endpoint2/meta.txt:3)).
  - It states that Task 6 installed trials exercise the final text ([source qualification](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/docs/evidence/WM-19-source-qualification.md:24)), although Task 6 remains future work ([roadmap.md](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/docs/roadmap.md:189)).
  - It states that converge review covers the repaired whole at lines 59–61 before such acceptance existed; this review has found blockers.
- **Improvement:** Correct the duration and artifact locations; use future/required wording for Task 6 and independent review; claim coverage only after recording its exact base, head, reviewer, and verdict.
- **Must preserve:** The raw observations, requested-versus-served telemetry distinction, case limitations, and non-durable-evidence warning.
- **Verification:** Audit every table row against `meta.txt`, summarized `events.jsonl`, project Git state, target refs, and launch files.
- **Blocks acceptance:** **Yes.** Honest verification and accurate evidence are binding requirements.

4. The plan’s documented Task 2 acceptance check does not match the implemented historical-material policy.

- **Issue and evidence:** The plan says `git grep weforge-run -- ':!docs' ':!*/evidence/*'` must be empty ([WM-19.md](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/docs/plans/WM-19.md:306)). It is not: explicitly historical occurrences remain in the [checks guide](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/methodologies/superpowers/checks/README.md:68) and [verification record](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/methodologies/superpowers/references/verification.md:3). The implemented package check correctly distinguishes current sections from historical evidence. The roadmap also still labels the already-revised delivery document “delivery procedure to revise” ([roadmap.md](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/docs/roadmap.md:59)).
- **Improvement:** Revise the plan acceptance criterion to describe the actual scoped retirement guard: no retired procedure in maintained current material, while clearly marked history remains allowed. Update the roadmap link label.
- **Must preserve:** Historical evidence, explicit historical boundaries, and the stronger path-absence checks for the executable, runtime, adapters, bridge, and Run skill.
- **Verification:** Every documented acceptance command should pass at the reviewed head; the package check should continue rejecting retired procedure in current sections while permitting marked history.
- **Blocks acceptance:** **Yes.** The requested design/plan accuracy test currently fails as written.

## Verified without findings

- `python3 methodologies/superpowers/checks/check.py` passes. Its scope is proportionate.
- The five representative-path findings are repaired: current status was updated, historical recipes were delimited, launch validation was strengthened, current receipt terminology was removed, and the retired design received a historical banner.
- The worktree-choice repair is present.
- Final skill/reference prose preserves stop conditions, earlier endpoints, routing semantics, review ceiling, native-versus-command launch, no substitution, durable state without generated blocks, and independent acceptance.
- Task 0’s Method and Gazette archive tags resolve; the saved checkpoint patch is readable; the superseded branches/worktrees are absent.
- Local links introduced by the uncovered commits resolve.
- No unnecessary replacement runtime machinery was retained. The command-output directories and Codex plugin-skill resolver remain justified by inspectability and the documented active Codex defect.

## Overall verdict

**REPAIR REQUIRED** for exact range:

- Base: `13753c6be928549e789fea608bf4dda239a3706d`
- Head: `bfed5040221fa43db4097fc0f5c6f9243b504e37`

Inspection was read-only. I reused the prior plan and `f355b6a..4e0e42e` assessments, reviewed the specified uncovered commits and final interactions, inspected all eight raw qualification cases and captured launches, and ran the Method package check. I did not launch new agents, run Gazette or Babbie suites, verify installed Task 6 behavior, publish, integrate, commit, or push.