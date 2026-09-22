Assessment: do not accept WM-15 yet. The implementation is substantively sound, but two required acceptance demonstrations are absent.

1. BLOCKER — required caller trials were not performed.

- Evidence: [docs/roadmap.md](/var/home/core/src/.orca-worktrees/weforge-method/intelligence-optimization/docs/roadmap.md:79) explicitly leaves Task 4’s caller trials and reassignment demonstration next; acceptance condition 3 requires fresh Codex and Claude trials at [docs/roadmap.md](/var/home/core/src/.orca-worktrees/weforge-method/intelligence-optimization/docs/roadmap.md:219).
- Improvement: run and retain the planned fresh-caller trials, including the ambiguous boundary, prepared/high and open/lower-effort missions, all three launch paths, and disposable tier reassignment.
- Verification: inspect retained briefs, rationales, menu/config digests, launch/served observations, and substantive results.
- Blocks acceptance: yes, condition 3 is unmet.

2. BLOCKER — legacy evidence behavior has no regression fixture.

- Evidence: legacy reconstruction is correctly isolated in [runtime/stages.py](/var/home/core/src/.orca-worktrees/weforge-method/intelligence-optimization/runtime/stages.py:91) and calls `resolve_historical_route` only at [runtime/stages.py](/var/home/core/src/.orca-worktrees/weforge-method/intelligence-optimization/runtime/stages.py:116). But current stage tests construct only schema-3/new-route records at [test_stages.py](/var/home/core/src/.orca-worktrees/weforge-method/intelligence-optimization/runtime/checks/test_stages.py:19); legacy test coverage only proves old menu/request launch refusal at [test_dispatch.py](/var/home/core/src/.orca-worktrees/weforge-method/intelligence-optimization/runtime/checks/test_dispatch.py:287).
- Improvement: add a real retained schema-2 category run/invocation fixture. Prove validation works with no current-menu or capability-table lookup; prove tampered digest, route, permission, and execution are rejected; prove a legacy route cannot launch.
- Verification: focused tests must exercise both successful historical parsing and every tamper/refusal path.
- Blocks acceptance: yes, condition 2 expressly requires these migration checks.

3. MEDIUM — routing guidance omits a real stage/worker operational distinction.

- Evidence: a Codex `workspace-write` profile with `network_access: false` is allowed for workers through [lifecycle.py](/var/home/core/src/.orca-worktrees/weforge-method/intelligence-optimization/harnesses/codex/lifecycle.py:295), but supplied stages reject it because their bridge cannot return at [lifecycle.py](/var/home/core/src/.orca-worktrees/weforge-method/intelligence-optimization/harnesses/codex/lifecycle.py:172). The routing reference broadly says stages and workers share profiles/resolution at [routing.md](/var/home/core/src/.orca-worktrees/weforge-method/intelligence-optimization/methodologies/superpowers/skills/weforge-superpowers/references/routing.md:232), without surfacing this profile-level limitation.
- Improvement: document that this valid worker profile is unsuitable for Codex supplied stages, and add a cross-path test using that profile.
- Verification: ordinary and managed workers succeed with the exact profile while stage preflight clearly refuses it.
- Blocks acceptance: no; the code preserves permissions and the distinction is justified by the stage bridge, but operators need the warning.

What is sound:

- New standalone, managed-worker, and stage routes all use `resolve_route`; the sole new harness→backend mapping is [runtime/dispatch.py](/var/home/core/src/.orca-worktrees/weforge-method/intelligence-optimization/runtime/dispatch.py:398).
- Historical parsing uses snapshotted bytes and does not read current config or adapter capability tables. The source equality checks reject tampered route/execution data.
- Restrictions are exact-match only and inherited in both stage and managed-worker paths; no permission relaxation found. The empty-profile rule now agrees in source and docs.
- Capability failures are actionable; the cited Codex cache supported the listed table at inspection, while Claude’s table appropriately remains limited to its retained probe. `None` served telemetry is treated as unknown, never confirmation.
- Commit `93ad577` genuinely improves selection guidance: foundational/open, effort scale, and composite-brief rules are now explicit rather than example-driven.

Verification run:

- `python3 -m unittest discover -s runtime/checks -p 'test_*.py'` — 324 passed.
- `python3 methodologies/superpowers/checks/check.py` — passed.
- `git diff --check 94b9cb4..HEAD` — clean.

Acceptance status: 1 met; 2 unmet pending legacy regressions; 3 unmet pending fresh caller trials; 4 checks met, but overall unmet until blockers are repaired and this review is renewed. No Babbie change was in scope or tested.

Retained complexity is justified: the separate historical resolver enforces the launch boundary, immutable snapshot recomputation protects evidence, and small static capability tables plus served-effort fields prevent silent effort loss. I found no machinery that should simply be removed.

Limits: assessed `94b9cb4..93ad577`, relevant runtime/adapters/docs/tests, and the current controller record; I made no changes and did not run live harness trials, inspect an installed delivery target, or run Babbie tests.