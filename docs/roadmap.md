# WeForge Method work record

This is the single authoritative record for this coordinated body of work.
Its owner is `weforge-method` (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`),
`main:docs/roadmap.md`. It owns the participating methodology and Babbie changes.
A consumer's vendored record is a snapshot at its source pin; consult the owner's
current main for current state. Receipt-only updates do not require repinning or
reinstalling unchanged skill definitions. Unit plans and review notes are subordinate.

## Current objective: the unified WeForge Method design

Develop WeForge Method to carry an accepted objective through development and
verified shipping with fresh bounded coordinating invocations, durable working
memory and a small WeForge-owned runner. Codex and Claude Code are equal
first-class targets to the extent feasible; both require full lifecycle
qualification, with capability differences documented explicitly.

The [unified system design](designs/weforge-method.md) incorporates methodology
integration, development practices, durable orchestration, harness support and
consumer delivery, including the capabilities established through WM-1 to WM-4.
It defines the intended whole; the earlier unit plans record implementation work
that supplied the current starting point. This is one evolving system design,
not a separate runtime design layered over a frozen earlier architecture.

The consolidated spec is awaiting user review after that relationship was made
explicit. This record owns current and earlier work; the design and unit plans
are supporting documents with distinct responsibilities.

- Checkpoint: brainstorming sections agreed; unified spec revised for review,
  including the relationship to WM-1 through WM-4.
- Decomposition and selected unit: pending spec review and scope; no new unit IDs
  or detailed implementation plans have been assigned.
- Implementation, integration and delivery of the upgrade: not started.
- Authority: develop and record the design; this brainstorming session does not
  authorize launching unattended implementation or deployment.
- Next action: user reviews the unified spec, then scope reconciles it against
  existing implementation and valid evidence, credits satisfied capabilities and
  selects one useful remaining unit before plan-work.
- Baseline reconciliation, 2026-09-15: the working branch `workflow` and local
  `main` both pointed to `1fd617567bce9817dc541a2010bd7d3204097dd0`, with a clean
  worktree before these design documents. Earlier installation and harness
  observations below are historical evidence, not fresh upgrade qualification.

## Establishment objective and constraints

Establish WeForge's methodology adaptation layer, migrate Babbie's Superpowers
adapters, provide scoped continuation and project-specific shipping, and install
a pinned revision into both harnesses without restarting the controller.
Upstream remains independently installed and unchanged. The establishment scope
excluded a second methodology, shared dispatcher, selection UI, benchmark framework
and release matrix. These historical exclusions do not prohibit the runtime now
proposed by the current objective; its scope is defined in the linked design.

| ID | Outcome | Dependencies | Stage | Blocker | Plan |
|---|---|---|---|---|---|
| WM-1 | Canonical integration and pinned Babbie consumer | none | integrated; profiles installed | none for source/placement | [Migration](plans/WM-1.md) |
| WM-2 | Scoped workflow and durable continuation | WM-1 | integrated; profiles installed | Codex upstream catalog qualification | [Workflow](plans/WM-2.md) |
| WM-3 | Project delivery and recorded release state | WM-2 | integrated; delivery partly verified | Codex upstream catalog qualification | [Shipping](plans/WM-3.md) |
| WM-4 | Codex harness adapter and transient noninteractive plugin-skill workaround | WM-3 | integrated; profiles installed | none | [Harness compatibility](plans/WM-4.md) |

All WM-1 through WM-3 source changes are implemented, independently reviewed and
integrated. Their eight definitions are installed and discoverable in both harnesses. Full
workflow delivery is not marked shipped: fresh Codex CLI sessions omit upstream
Superpowers from the actual catalog despite its installed/enabled registration.
The direct-upstream workflow check succeeds in Claude Code and remains blocked
in Codex CLI. This is a harness prerequisite, not a reason to change or fork
upstream or install a competing local methodology.

WM-4 corrects the broad blocker recorded below: native subagents and exact
interactive invocation work; noninteractive plugin injection is affected. Its
Codex harness adapter keeps that temporary defect out of methodology policy.
Next action: on each Codex upgrade rerun the direct noninteractive injection
probe. Retire the explicit-load fallback only when that probe follows the plugin
skill without an explicit filesystem read; preserve the workaround evidence.

## Integrated revisions and review

- Method source/pin: `7f692802ff8c99fae3a12af8d37a470a5e0cd33c` on main.
  Radicle patch and revision `c9e7efe8dba4088ad9210144821d3529289e717f` records
  independent acceptance and confirmed merge. The import root
  `cddec31a80100f3215618aaecf8673fd06221f08` was independently reviewed before
  initialization of the private canonical repository.
- Babbie consumer: `13958fe23f42cc5a39570d75119d838e73d79417` on main, from
  `8ab5f303a1d0500f8adaf68de2f217141de00b29` in
  `rad:z3JziWtUUNHnQpkWwN7dzXu8aeofd`. Patch and revision
  `402344b6840882395fd645c4c30c96566ca194c4` records independent acceptance and
  confirmed merge. Its gitlink pins the method source above.
- Method review was dispatched as Astra/high; consumer review as Sol/high.
  These identify requested model/effort, not independently resolved telemetry.
  Review covered whole contributions, intermediate method trees, and repaired
  consumer conflict-index/mode-handling behavior and its interactions.
- Import [provenance](../methodologies/superpowers/PROVENANCE.md) preserves original
  repository, revision and authorship. [Workflow evidence](../methodologies/superpowers/references/verification.md)
  preserves baseline/revised decision observations and sampling limits.

## Source and installation evidence, 2026-09-15

- Method check: 8 definitions/33 integration-local links; all 8 skills passed
  `quick_validate.py`. Whole-repository/intermediate links were independently
  checked. Fresh checks passed on the actual integrated method target.
- Babbie `tests/run -q`: 116 tests and all health-render fixtures passed on the
  settled contribution, clean consumer clone and actual integrated target.
  The clean clone initialized the canonical Radicle submodule using the recipe's
  command-scoped Radicle and file transport permissions.
- From the integrated Babbie checkout, `host skills --json` ran through its
  documented host access. First result: all 8 skills, `changed: true`; repeat:
  all 8, `changed: false`. Both installed harness trees matched all 11 source
  files, including references and modes, at the exact pin.
- Hash comparison preserved all 929 unrelated skill/plugin files, including
  independently installed upstream files. The comparison still passed after
  the native Codex registration refresh described below.
- Controller `MainPID` stayed `420357` and `ActiveEnterTimestampMonotonic` stayed
  `53800966461`. No image rebuild, activation or controller restart occurred.

## WM-4 integration and delivery, 2026-09-15

- Method commit `8b425b630f9f36996263c82b3e3f66f2ab49127d` was accepted by
  an independent Sol/high review and integrated through patch and revision
  `8117069b35cb4db440caecb97f13b1c504af4382`. Integrated checks validated eight
  methodology definitions, 32 methodology links, one Codex harness definition,
  three harness links, resolver rejection cases and live installed-plugin
  resolution.
- Babbie commit `51777a864b8d41f82025d4806d9639f4c435ea3e` pins that accepted
  method revision. An independent Sol/high review accepted its complete range;
  patch and revision `6bac8395089cfeaa47c622666abfde65309c90a5` records the
  verified merge. Fresh integration `tests/run -q` passed 118 tests and every
  health-render fixture.
- Native Sol/high qualification completely read installed `weforge-superpowers`
  followed by upstream `superpowers:brainstorming`. Direct Codex 0.154.0 exec
  session `01a0a480-ee45-7291-b762-e3f8435d5b01` received no native
  brainstorming skill block. Explicit-load session
  `01a0a481-2b97-71f0-aa77-1effe814a7ae` resolved the installed path, read all
  250 lines and followed the approval hard gate without copying or modifying the
  plugin skill.
- Live `host skills` from integrated Babbie main placed all nine skills into both
  profiles with `changed: true`; repeat placement reported `changed: false`.
  Both installed owned trees matched the pinned source bytes and modes. Controller
  `MainPID` remained `420357` and `ActiveEnterTimestampMonotonic` remained
  `53800966461`; no rebuild, activation or restart occurred.

## Fresh harness observations and delivery limit

Claude Code session `69ced5c2-7031-48e5-872a-9a17b47e5873` reported runtime model
`claude-opus-5[1m]`. Its startup catalog contained all 8 WeForge skills and
`superpowers:brainstorming`. Its trace records successful native Skill calls
for `weforge-superpowers` first, then `superpowers:brainstorming`, followed by a
read of the project-selected record. It described the broad-design handoff to
scope; it did not execute that handoff. The read-only trial made no source changes.

Fresh Codex CLI 0.154.0 sessions requested as `gpt-5.6-sol`/high discovered all
8 then-installed WeForge skills and loaded the policy before their response.
Earlier qualification broadly described both `exec` and interactive discovery
as affected. WM-4 narrows that conclusion: native subagents and exact interactive
invocation work; noninteractive plugin injection is affected. The earlier
interactive session `01a0a458-ad35-70c3-96e6-92ec5a8fa1d5` established only
that its startup catalog omitted the upstream skill, not that exact invocation
could not load it.

`codex plugin list` reported `superpowers@openai-curated-remote` installed and
enabled at 6.3.0. A native `codex plugin add` refresh returned that same version
and cache path; a fresh post-refresh session still omitted the upstream skill.
Trials covered a normal session, an ephemeral session and Babbie's already-trusted
checkout. No upstream source was edited. WeForge discovery and policy loading
are verified; Codex direct upstream composition is not. A fallback response based
only on local policy is not counted as passing that check.

Host-specific qualification is maintained in Babbie's `recipes/orca/README.md`.
The delivery procedure remains [delivery.md](delivery.md). Existing user authority
covers convergence and profile delivery; it carries forward to the missing
verification step. No benchmark or broad production guarantee is claimed.
