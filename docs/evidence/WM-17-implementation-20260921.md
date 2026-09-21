# WM-17 implementation qualification — 2026-09-21

This evidence qualifies the source candidate for the next integration stage. It
does not establish integration, Babbie delivery, operator migration, installed
qualification, comparative model quality, cost, or universal classification
reliability.

## Candidate and boundary

The implementation range is `309b60d`, `02d4cb5`, `cc339f7`, `62503d2`, and
`68b996d` on `routing-adjustment`, based on the planned `a8af385` boundary.
The accepted review target is
`68b996da5eff2881db6191be2510ac610e6823af`.

The candidate makes config/menu schema 4 and fresh worker/nested-stage/route
schema 3 current. It retains protocol 2 and uses validation-only historical
reconstruction for category snapshots and matching old-tier schema-2/config-3 or
current schema-3/config-4 snapshot pairs. It does not modify the installed
operator file, Babbie, permission ownership, or historical WM-15 material.

## Deterministic verification

All checks below ran in this managed stage. The focused routing suites also ran
with the ambient worker identity set, proving their fixtures isolate that context
rather than weakening the runtime guard.

| Check | Result |
|---|---|
| `python3 -m unittest discover -s runtime/checks -p 'test_dispatch.py'` | 41 tests OK in 13.393s after diagnostic repairs. |
| `python3 -m unittest discover -s runtime/checks -p 'test_stages.py'` | 28 tests OK in 13.106s after old-run lifecycle coverage. |
| `python3 -m unittest discover -s runtime/checks -p 'test_*.py'` | 360 tests OK in 55.305s at `68b996d`. |
| `python3 methodologies/superpowers/checks/check.py` | Passed: 10 skills, 114 links, seven policy payload files, Codex resolver and 16 runtime files. |
| `git diff --check` | Passed. |

The added routing cases establish that only exact integer worker request schemas
1 and 2 receive historical migration guidance; missing, boolean, string, and
unknown versions fail without adapter preparation. The old-tier lifecycle case
builds a stored protocol-2 run from retained bytes, validates without a live menu,
exercises inspect/discover/stop with no config, then resumes only with a newly
selected schema-3/config-4 route while retaining restrictions and exact original
request bytes.

## Neutral caller trials

A `git archive` snapshot of `62503d2` was unpacked at
`/tmp/wm17-qualification-rerun.1e7Oyi`; it carried the governing policy SHA-256
`6f7951459e87eff3b4a1ba7eb836275a85e09f29f6c6dabba9a29c339a0c99c2` and routing
reference SHA-256
`120503b214a1dfc55859365f3b6a8afbce84cc7b0c839d2666aa505390f25bb4`. Those two
inputs are unchanged at the accepted head. The disposable schema-4 configuration
had SHA-256 `f4e9f873f4afeda503c550b6f4318e14027b10d1f6ccbc02d0ef2c350f9da192` and
explicitly mapped the four semantic tiers to Luna, Terra, Sol and Astra. It was
never installed.

Both fresh, read-only callers received the same neutral seven-mission prompt with
no expected labels. They read only the candidate policy, routing reference, and
temporary config; they did not dispatch, install, or alter configuration.

| Mission distinction | Codex (`gpt-5.6-sol`, requested high) | Claude (`claude-opus-5`, requested high) |
|---|---|---|
| Detailed-plan implementation with interacting history | `general` / `high` | `general` / `high` |
| Supplied spelling correction | `mechanical` / `low` | `mechanical` / `low` |
| Localized contract review | `focused` / `low` | `focused` / `low` |
| Policy/runtime/migration coherence review | `general` / `high` | `general` / `high` |
| Substantive skill-prose authoring | `advanced` / `medium` | `advanced` / `medium` |
| Prose review against reader needs and policy | `general` / `high` | `general` / `medium` |
| Unclear cleanup preserving runtime constraints | `general` / `high` | `general` / `high` |

The initial Codex result treated the prose review as `focused`; the routing
reference was clarified, then the fresh rerun agreed on every tier. The one
remaining M6 effort difference is retained as an observed depth difference, not
a tier failure. Codex exposed session `01a0c319-57c7-7441-b7f4-59b4cc66460a` on
the rerun; Claude's CLI did not expose a session identifier. The prompt and raw
responses remain in the disposable snapshot under the paths above; their SHA-256
values are respectively `8dbfc9bc49528808f34fd4ccfcf7469b2b0b1027497ca21fa0da8b8056d674a4`,
`0341255005d06696a7a40c3e1040f9627ceae31457ce4381fa29fd48122ca5c0`, and
`bdf3634b74cb74290aeac6a881d95637846ac2b1e68d4e5d99fb3db33bb4585a` for the
prompt, Codex response, and Claude response.

## Managed route and independent review

The final review was dispatched under the temporary config through the current
candidate runtime. Its route artifact records config schema 4, route schema 3,
`general`/`high`, Codex `gpt-5.6-sol`, and unchanged read-only/never permission
values. The request, config, route, launch, observation, result and terminal
worker logs are retained at `/tmp/wm17-final-review-artifacts-8OCxNY` and the
managed worker is `99397150-7c33-4b92-964e-cc92eb6bd9c2`. The harness exposed
neither served model nor served effort.

That review initially blocked `62503d2` on three findings: active old-axis
guidance and a stale routing anchor, overly broad historical request diagnostics,
and missing old-tier protocol-2 lifecycle coverage. Commit `68b996d` repaired
all three. A second managed confirmation review used the same disposable config:
worker `1da46da8-08a5-4307-a6e9-5c954c7d3b62`, session
`01a0c329-dbf6-7a92-9a52-9cc5ab6b7de9`, artifacts at
`/tmp/wm17-confirm-review-artifacts-t8z0VW`. It accepted `68b996d` with no
blocking or non-blocking implementation findings. Both reviewers were read-only
and could not create temporary test fixtures; their non-executed suite claims are
therefore limited. The stage's independent full suite result above supplies that
execution evidence.

Before guidance was broadened, representative-path assessment worker
`0e284750-62cd-4f53-a612-2152c33f9b4d` accepted the fresh/history boundary but
found that `StageTests` inherited managed-worker identity. Commit `02d4cb5`
isolated the fixture environment and the managed-context stage suite subsequently
passed. Its historical schema-3 route evidence remains unchanged at installed
config digest `2cb43154ee024e37ed3f10bcc1c5f59b093f10a166ff56267d3cc7c5466eadf6`.

## Remaining limits and next action

The installed operator menu remains schema 3 and was not changed. Babbie's pin,
consumer tests, source integration, schema-4 operator replacement, installed
byte/mode readback, and fresh installed Codex/Claude qualification have not run.
They are later integration and delivery work. The next caller-selected action is
`converge WM-17`; this implementation stage returns `continue`.
