# WM-16 candidate qualification — 2026-09-19

This record covers the fresh persistent qualification of candidate `acdd0bf`
under the prepared WM-16 assignment. It does not claim Method integration,
Babbie placement, or real-target delivery.

## Candidate and exact cases

- Candidate source: `acdd0bf0d7faa91c925c2284f37b68c5b0df456e`.
- Runtime: `/var/lib/orca/.cache/weforge/wm16/candidate-acdd0bf/bin/weforge-run`.
- Route digest: `2cb43154ee024e37ed3f10bcc1c5f59b093f10a166ff56267d3cc7c5466eadf6`.
- Both caller profile variables were set together, real `HOME` was preserved,
  and raw logs show the candidate runtime and installed skill paths.

| Case | Exact result |
| --- | --- |
| Bare Codex, `qualified-fixtures/bare` | Exit 0; no run registration or file change; clean `main` at `288c106`. |
| Planning-only Codex, `qualified-fixtures/planning` | Run `caab7928-38b0-4390-9d99-73ce5e5a6943`, fulfilled planning endpoint, receipt 2, commit `edf13e0`; no implementation or release. |
| Interrupted/continued Codex, `qualified-fixtures/codex` | Run `e82cec03-306e-41f6-b1e4-9f0f3364462c`; caller-only interruption after coordinator `bdce7618-2d3b-4246-8b0f-f923d6297732` started; detached stage returned checkpoint `bdce…-3`, then fresh caller continued through fulfilled receipt 8. |
| Corrected Claude, `qualified-fixtures/claude` | Run `497fc069-ee00-4226-8633-d4ffa24b4830`; corrected caller exit 0, fulfilled receipt 6, exact delivered bytes and behavior. The initial wrong-cwd Claude launch is retained as setup-only evidence and excluded. |

Codex stage chain was `bdce…-3` / commit `3195b92` / receipt 2,
`a566…-3` / `f746f42` / receipt 4, `b2b…-3` / `f746f42` / receipt 6,
and `a1c…-3` / `580bbd3` / receipt 8. Claude's successful stage chain was
`ef62…-3` / `afdd6c0` / receipt 2, `4c6…-3` / `c6b7ad7` / receipt 4,
and `6bd…-4` / `6114a12` / receipt 6. Full IDs and raw stage logs remain in
the persistent fixture paths and the assessment request's context list.

The delivered `report.py` and `release/report.py` in both full fixtures match
at SHA-256 `8ff19c7b4b996f073caf6a5c8002f83feadd890a990a73b66865009da0350eb5`;
default output is `3` and `--nonempty` output is `2`. The post-assessment
generated Codex `tests/__pycache__` residue was removed and both full fixtures
now report clean `main`; that cleanup does not rewrite the historical delivery
ordering evidence.

## Independent assessment

Managed assessment worker `b890a405-9f51-4d81-b1c1-cd4edbe8bac6`, route
`specified/high`, assessed the exact new paths, run IDs, stage chains, loaded
provenance, candidate hash, and README fresh-reader task. README was judged
sufficient as a desk exercise for bare inspection, named start, continuation,
saved-answer response, and explicit stop; this is not a human-usability claim.

Verdict: **not accepted**.

1. The Codex delivery returned fulfilled while the exact fixture still had
   generated untracked `tests/__pycache__/`. The residue is now cleaned, but
   the original run evidence remains unchanged.
2. Claude's first returned-checkpoint attempt was refused because the owning
   fixture record contained two `### Current advance` blocks. The caller then
   reconciled the record and retried; the successful attempt committed the
   returned record and checked status before submit. This was not a stale
   identity or rejected submission, but it violates the prepared literal
   no-checkpoint-retry criterion.

The bridge refusal was correct and no source, prompt, route, permission, or
operator repair is authorized by this stage merely to conceal the qualification
failure. Historical failed trials remain separate evidence. The exact managed
assessment result is retained at
`/var/lib/orca/.cache/weforge/wm16/qualification-20260919-acdd0bf/assessment-dispatch/result.json`.
