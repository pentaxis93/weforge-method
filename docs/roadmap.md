# Establish WeForge Method

This is the single authoritative record for this coordinated body of work.
Its canonical owner is `weforge-method` (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`),
`main:docs/roadmap.md`. It owns changes in `weforge-method` and
`pentaxis93-babbie-ops`; subordinate plans and external review evidence do not
independently track project status. A consumer's vendored copy is a snapshot of
this record at its source pin. Consult the owner's current main for current
status; if unavailable, report snapshot uncertainty. Delivery receipts may advance
this record without changing the delivered skill source or requiring another pin.

## Objective and constraints

Establish WeForge's methodology adaptation layer, migrate Babbie's Superpowers
adapters, provide scoped continuation and project-specific shipping, and install
a pinned revision into both harnesses without restarting the controller.
Upstream remains independently installed and unchanged. No second methodology,
shared dispatcher, selection UI, benchmark framework or release matrix.

| ID | Outcome | Dependencies | Stage | Blocker | Supporting plan |
|---|---|---|---|---|---|
| WM-1 | Canonical integration and pinned Babbie consumer | none | implementing | none | [Migration](plans/WM-1.md) |
| WM-2 | Scoped workflow and durable continuation | WM-1 | implemented | none | [Workflow](plans/WM-2.md) |
| WM-3 | Project delivery and recorded release state | WM-2 | implemented | none | [Shipping](plans/WM-3.md) |

Selected integration unit: WM-3, using the WM-2 workflow. Babbie consumer validation
for WM-1 is in progress independently. Next action: integrate the accepted
workflow contribution, review the Babbie consumer, then perform the authorized
delivery. Delivery procedure is
[docs/delivery.md](delivery.md).

Implementation, integration and delivery are separate facts. No unit is yet
verified integrated or shipped. Existing user authorization covers implementation,
convergence and installing accepted definitions with `host skills`.

## Participating changes and evidence

- Babbie source/target: `pentaxis93-babbie-ops`, main at
  `8ab5f303a1d0500f8adaf68de2f217141de00b29`; owned worktree branch `weforge-method`.
- New repository: `weforge-method`, owned branch `establish-method`.
- Babbie baseline: `tests/run -q`: 110 tests and health-render fixtures passed.
- Import provenance: [source record](../methodologies/superpowers/PROVENANCE.md).

- Methodology checks: 8 definitions and 33 local links passed; all 8 skills passed
  `quick_validate.py`. Independent source review requested as Astra/high accepted the complete
  parentless import/workflow/shipping range and checked every intermediate tree.
- [Focused workflow evidence](../methodologies/superpowers/references/verification.md)
  records the baseline and revised decision trials requested as Sol/high with their limits.
- Canonical private Radicle repository initialized with reviewed import root
  `cddec31a80100f3215618aaecf8673fd06221f08` on main. Remaining workflow contribution
  and Babbie consumer still require patch integration; installation is not yet
  verified. Root publication alone does not complete WM-1's consumer outcome.
