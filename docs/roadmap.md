# Establish WeForge Method

This is the single authoritative record for this coordinated body of work.
It owns changes in `weforge-method` and `pentaxis93-babbie-ops`; subordinate
plans and external review evidence do not independently track project status.

## Objective and constraints

Establish WeForge's methodology adaptation layer, migrate Babbie's Superpowers
adapters, provide scoped continuation and project-specific shipping, and install
a pinned revision into both harnesses without restarting the controller.
Upstream remains independently installed and unchanged. No second methodology,
shared dispatcher, selection UI, benchmark framework or release matrix.

| ID | Outcome | Dependencies | Stage | Blocker | Supporting plan |
|---|---|---|---|---|---|
| WM-1 | Canonical integration and pinned Babbie consumer | none | implementing | none | [Migration](plans/WM-1.md) |
| WM-2 | Scoped workflow and durable continuation | WM-1 | implementing | none | [Workflow](plans/WM-2.md) |
| WM-3 | Project delivery and recorded release state | WM-2 | needs decomposition | none | detail when selected |

Selected integration unit: WM-2, using the WM-1 import. Babbie consumer validation
for WM-1 is in progress independently. Next action: implement workflow skills,
verify continuation and review the coordinated contribution before publication.

Implementation, integration and delivery are separate facts. No unit is yet
verified integrated or shipped. Existing user authorization covers implementation,
convergence and installing accepted definitions with `host skills`.

## Participating changes and evidence

- Babbie source/target: `pentaxis93-babbie-ops`, main at
  `8ab5f303a1d0500f8adaf68de2f217141de00b29`; owned worktree branch `weforge-method`.
- New repository: `weforge-method`, owned branch `establish-method`.
- Babbie baseline: `tests/run -q`: 110 tests and health-render fixtures passed.
- Import provenance: [source record](../methodologies/superpowers/PROVENANCE.md).
