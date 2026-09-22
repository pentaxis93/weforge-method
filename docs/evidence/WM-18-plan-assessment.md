# WM-18 planning approach assessment

**Accepted for implementation, 2026-09-21.** Independent confirmation found the
revised plan sufficient, with no remaining blocker or materially simpler
sufficient alternative. This is approach acceptance; implementation and delivery
remain unverified.

## Scope and provenance

Source baseline was `f9e5802`, with the uncommitted
[WM-18 plan](../plans/WM-18.md), [probe summary](WM-18-planning-probe.json), and
managed roadmap updates. Both assessments inspected critical current source:
stage resolution and retained validation (`runtime/stages.py` before WM-19),
configuration and historical reconstruction (`runtime/dispatch.py` before WM-19), and
Claude qualification and launch (`harnesses/claude/lifecycle.py` before WM-19).
The accepted design and roadmap selection supplied the binding outcomes.

Both workers used configured managed dispatch under invocation
`302bd799-9886-4a6b-90d5-6857072a1d42`, requesting Codex `gpt-5.6-sol`.
Review used `general` to respect the review ceiling. The initial assessment used
`high` effort for cross-contract judgment; bounded confirmation used `medium`.
Served model and effort were absent. Both processes and their supervised groups
exited with code 0, no remaining members and no reported harness errors.

| Assessment | Session | Verdict |
|---|---|---|
| Initial | `01a0c3a6-c3cd-7523-94d2-d06777bfbd4a` | Not accepted: three blocking technical findings |
| Confirmation | `01a0c3ad-5371-76b1-bd57-8efe541c5abf` | Accepted for implementation; no blockers |

Artifacts remain in `/var/tmp/wm18-plan/assessment/` and
`/var/tmp/wm18-plan/assessment-confirmation/`; their result envelopes are
`assessment-result.json` and `confirmation-result.json` in the parent directory.
Initial result SHA-256: `db47de1e848c26f12aaaf9c9b49309847663254d1456fecbc43ebe8d31d10ce8`.
Confirmation result SHA-256: `2b505ceec31ef5be0e772f41c80c4797dfa61fde469936fb869f6af204583727`.

## Findings and disposition

1. **Duplicate selector.** The draft required both practice and a caller assignment
   field, adding mismatch states without required behavior. Adopted: practice
   alone selects the singleton; resolved evidence records what was selected.
2. **Worker/stage history pairing.** Broadening shared route-3 reconstruction to
   config 5 could admit impossible historical stage combinations. Adopted: worker
   route 3 accepts configs 4/5; historical stage route 3 accepts only config 4;
   new stage route 4 accepts only config 5. Stage-specific validation precedes
   shared reconstruction. Config 1 retains its missing-profile limitation.
3. **Overbroad model family.** The bounded probe supports one exact model/effort
   pair. Adopted: schema 5 freezes `claude` / `claude-opus-5[1m]` / `high`;
   historical parsing never consults mutable adapter capability tables.

The revision also removes duplicated managed-worker test matrices: both names
receive selector coverage, with one representative supervised worker path and
reuse of existing ownership coverage. The assessor retained the schema transition,
explicit practice, raw snapshots, exact reconstruction, adapter qualification,
unchanged permissions and no-fallback behavior as justified complexity.

Confirmation checked these repairs against source and found no implementer-clarity
blocker. A final documentation check also corrected a transcribed config digest
from the immutable invocation snapshot; it changes no routing decision.

## Evidence and limits

The planner passed the Method package check, 149 focused dispatch/stage/adapter
tests and all 361 existing runtime tests. The initial assessor independently
reran the focused 149 tests and Method check; confirmation reused unchanged-suite
evidence. Link/anchor, probe-digest and whitespace checks passed. The operator
file matches the invocation snapshot and has not been changed by this stage.

Neither assessment edited source or assessed implementation, sustained provider
capacity, installed caller behavior, Babbie acceptance, integration or delivery.
The probe is one successful turn with harness-reported context and no served-effort
telemetry. Those limits remain explicit in the plan and later acceptance tasks.
