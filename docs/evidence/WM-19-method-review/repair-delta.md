Verdict: **REPAIR REQUIRED**
Range reviewed: base `bfed504` → head `7a1ad86`.

1. Fixed-effort guidance — resolved; non-blocking.
   - README now requires a tier’s fixed effort and correctly identifies `long_running` as fixed at `high`; it also confines model assignments to `routing.toml`.
   - This matches [routing.md](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/methodologies/superpowers/skills/weforge-superpowers/references/routing.md) and `routing.toml`.

2. Installation-absence trial — resolved; non-blocking.
   - The plan, roadmap, and qualification evidence consistently move the runtime-installation-absence behavioral trial to Task 6 step 4, after retirement. Task 6 step 6 separately confirms host-wide absence.
   - The limitation is candidly retained: the source trials had no command on `PATH`, but the installation tree still existed.

3. Qualification timeline claim — unresolved; blocking.
   - [WM-19-source-qualification.md](/var/home/core/src/.orca-worktrees/weforge-method/run-questions/docs/evidence/WM-19-source-qualification.md) says commits `231b0a2` and `1829451` “came after all trials.”
   - `codex-endpoint2/meta.txt` records the rerun ending at `08:11:48Z`, while those commits are timestamped `07:56:05Z` and `08:02:19Z`. They occurred while that trial was in progress.
   - Improvement: state that the authoring commits occurred during the endpoint rerun, and retain the correct qualification boundary: the rerun used `25bf21b`, so it did not exercise those later wording changes.
   - This blocks acceptance because the repair’s stated objective includes honest evidence.

4. Historical-material acceptance — resolved; non-blocking.
   - The plan now correctly describes the scoped retirement guard instead of requiring an impossible repository-wide empty grep, and the roadmap link label is corrected.
   - `python3 methodologies/superpowers/checks/check.py` passes. `git diff --check bfed504..7a1ad86` is clean.

Inspection was read-only; no files were changed.