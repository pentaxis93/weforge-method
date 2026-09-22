# WeForge Method work record

This is the single authoritative record for this coordinated body of work.
Its owner is `weforge-method` (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`),
`main:docs/roadmap.md`. It owns the participating methodology and Babbie changes,
and the coordinated WM-19 release including Gazette's runtime dependency removal.
Gazette retains ownership of its product-specific design and records, linked to
this release rather than duplicating its cutover state.
A consumer's vendored record is a snapshot at its source pin; consult the owner's
current main for current state. Record-only updates do not require repinning or
reinstalling unchanged skill definitions. Unit plans and review notes are subordinate.

## Orchestration simplification — 2026-09-21

**Stage: WM-19 implementation in progress. Method Tasks 0–3 are done, with
source trials from both harnesses ([plan](plans/WM-19.md)); the trial without the
runtime installation tree moved to Task 6 step 4. Method is integrated on Radicle
`main` at `9795dae` and Gazette at `a927bdf`. Babbie is under review. Nothing is
delivered.**
The caller challenged the need for WeForge Run's supervision, exclusion,
operational records and receipt protocols. The agreed direction is a single
`orchestrate UNIT` instruction coordinating in the invoking session through
verified shipping unless an earlier endpoint is specified. The caller chooses
that session's model. Ordinary subagents or agent CLIs perform delegated work;
worktrees, source, commits, project documentation and harness logs provide the
existing working environment and continuity.

Retain configurable subagent selection in a separate structured file alongside
orchestrate, with any number of described tiers and the five existing choices
as initial content. The [written design](designs/orchestration-without-runtime.md)
proposes TOML, a sample configuration, removal of the runtime and its obligations
from skills, and qualification of the resulting workflow. These are proposed
replacement semantics; WM-18 remains the delivered implementation. No runtime,
skill, operator configuration or Babbie consumer behavior has changed.

**Design validation:** Method package checks, TOML example parsing, design
links and whitespace checks passed. The prior roadmap history is unchanged.
These checks establish document consistency, not replacement behavior.

**Consumer boundary follow-up:** the caller identified Gazette as requiring
reconsideration, with other boundaries to assess later. Read-only inspection of
rebuilt Gazette `rad:z3uwKPq1r8VKRzdvFBNmyJbBouZUW` at `bfa9a36` confirms a pinned
Run executable, control-socket returns and accepted-receipt dependencies. The
written design now records this unresolved product boundary and requires a
consumer transition before retiring a still-needed installed dependency.
Gazette's editorial workflow is not assigned to the development orchestrate skill;
no Gazette source or record was changed and no deployed state was verified.

**Decision, 2026-09-22.** The caller rejected temporarily retaining Run for
Gazette and approved one coordinated Method–Gazette–Babbie cutover. Method returns
to a repository containing exactly one methodology, Superpowers, operating
without Run. Its design supplies Gazette's reference; Gazette's redesign may
start once Method's design lands. Source contributions can integrate separately,
but delivery waits for all three participants. This supersedes the earlier
separate-assignment boundary above. No compatibility executable remains after
cutover. The request authorizes coordinated design and planning; this scope
checkpoint does not start implementation or delivery.

| ID | Consumer and useful outcome | Dependencies | Stage and blocker | Supporting scope |
|---|---|---|---|---|
| WM-19 | Development callers and Gazette can complete their respective workflows after Babbie removes Run entirely | Delivered WM-18; Gazette GAZ-1 contract and direct-execution redesign; Babbie packaging and joint cutover | Method (`9795dae`) and Gazette (`a927bdf`) integrated; Babbie under review; installation-absence trial moved to Task 6.4; not delivered | [Design](designs/orchestration-without-runtime.md); [plan](plans/WM-19.md); [plan assessment](evidence/WM-19-plan-assessment.md); selected scope below; [delivery procedure](delivery.md) |

### Selected unit WM-19 — coordinated runtime removal

**Consumer and demonstration.** From the installed replacement, a Codex and a
Claude caller each carry a representative development unit through verified
fixture shipping using in-session orchestration. Gazette completes its finite
editorial workflow through direct agents, preserves independent challenge and
publishes only its selected article with readback. Both work after removal of
the Run executable and payloads, including old pinned installations. These
coupled changes form one release unit; a routing file or source-only Method
rewrite does not establish the useful delivered result.

**Requirements.** Retain the design's editable delegation configuration and
operator edits, ordinary harness permissions, explicit earlier endpoints,
honest verification and independent review. Remove Run's executable, skill,
runtime modules and obligations throughout maintained skills, packaging and
consumer interfaces. Preserve historical evidence without keeping a runnable
compatibility installation. Gazette's direct editorial coordination must retain
evidence, challenge, disposition and publication guarantees while eliminating
control-socket and Run-receipt dependencies.

**Ownership and sequencing.** Method owns this release. Gazette participant
`rad:z3uwKPq1r8VKRzdvFBNmyJbBouZUW`, `docs/roadmap.md`, owns its editorial
design and GAZ-1 reconciliation. Babbie participant `pentaxis93-babbie-ops`
owns packaging, pins and host placement under the established delivery procedure.
The plan will link exact participating worktrees, plans and revisions. Complete
Method's reference design, then Gazette's corresponding design, implement and
accept the contributions, and deliver only after the joint release gate passes.
Do not split out a temporary runtime-retaining release. Existing GAZ-1 identity,
publication and qualification dependencies must be reconciled against actual
state before claiming its demonstration is feasible.

**Acceptance.** Method's maintained package checks, Gazette's maintained checks
and Babbie's `tests/run` pass for the accepted revisions. Behavioral trials cover
both development harnesses, configurable delegation and unavailable selection,
an earlier endpoint and a real decision, plus Gazette's valid and adverse
editorial results. Delivery inventories and settles actual unfinished runtime
work, preserves evidence and operator edits, verifies the new workflows and
confirms absence of the old executable, payloads and active dependencies.
Specify ordered cutover and recovery for partial failure; cross-repository
integration is not an atomic host update. Retire obsolete runtime-only tests.

**Exclusions.** No compatibility runtime, replacement shared execution platform,
automatic detached continuation, unrelated Gazette newspaper expansion, WM-13
reporting or WM-14 provider expansion. Source integration alone is not delivery.

**Scope checkpoint, 2026-09-22.** Method started clean at `9f91ee2`; the prior
WM-18 Current advance is returned/fulfilled and remains preserved. Gazette was
inspected read-only at `bfa9a36`: its pinned command, socket bridge and receipt
checks confirm the dependency. Its record contains stale summary statements
alongside later publication evidence; planning must reconcile them, not infer
deployed status. Babbie's source declares manifest-based runtime placement.
No known conflicting writer was observed. Only this design and scope are changed;
no consumer source or installed state is changed or freshly qualified.

**Planning checkpoint, 2026-09-22.** The [WM-19 plan](plans/WM-19.md) details
the Method rewrite, Gazette's direct editorial agents (recorded by Gazette as
GAZ-6), Babbie's skills-and-routing placement with runtime retirement, source
qualification from both harnesses, and the ordered joint cutover with recovery.
Planning started from clean `459523f`; the Method package check and 374
runtime tests passed as the baseline. Inventory corrected the scope
checkpoint's Gazette basis: `.gazette-fresh` at `bfa9a36` is a superseded,
unrelated history; canonical Gazette `main` is `0053e86` with GAZ-4 accepted,
three public stories delivered and trial configurations pinning Method
revision `4b71b59`'s executable. Two unintegrated bodies of work built on the
earlier neutral-Run direction were found: Method branch `run-decouple`
(`13753c6..36480fe`, registered Run `62bc766f` failed with no live process, an
uncommitted converge checkpoint and four `/tmp/wm19` worktrees) and Gazette
branch `gazette-dev` in worktree `gazette2` (GAZ-5 on top of three record-only
GAZ-4 delivery commits; its Run is fulfilled).

**Decision, 2026-09-22.** The caller directed that `run-decouple` and the
Gazette `gazette2` branch be dropped. Plan Task 0 stops the failed run,
retains local archive tags and the uncommitted checkpoint diff as non-executable
evidence, deletes both branches and worktrees, and recommends publishing the
three record-only GAZ-4 commits before the drop as Gazette's call. The stable
ID WM-19 belongs to this coordinated removal.

**Assessment.** An independent approach assessment (Codex `gpt-5.6-sol`,
`general`/`high`, through the installed dispatch interface) accepted the
architecture with seven blocking repairs, now incorporated:
[evidence](evidence/WM-19-plan-assessment.md). **Decision, 2026-09-22 (caller,
after the assessment):** `routing.toml` is committed inside the orchestrate
skill and placed with it; edits are Method commits, with no host-side copy,
seed step or local override for now. Delegated agents are never restricted:
each harness's launch command in that file carries its permission-bypass flag.
This removes the assessor's restriction-mapping and seed-preflight repairs; the
design's configurable-delegation section carries a dated amendment. Planning
validation:
plan and evidence links resolve, the package check still passes, no source,
consumer or installed state changed, and no run was started.

**Task 0 complete, 2026-09-22 (`/orchestrate WM-19`, Claude).** Run `62bc766f…`
received an explicit stop (supervisor unreachable; inspect reports `stopped`).
Local tags `archive/wm19-run-decouple` (`36480fe`) and
`archive/gaz5-gazette-dev` (`d2dec67`) keep the dropped work reachable, and the
uncommitted checkpoint is saved as
[WM-19-dropped-checkpoint.patch](evidence/WM-19-dropped-checkpoint.patch).
The four `/tmp/wm19` worktrees, the `run-decouple` worktree and branch, Gazette's
`gazette2` worktree and the `gazette-dev` and `gazette2` branches are deleted.
Live idle `claude` sessions were open in both deleted worktrees; the caller
directed deletion anyway. **Decision (caller):** the three record-only GAZ-4
commits are published unchanged on `0053e86` as Gazette Radicle patch
`0acba4f688db9fdf92959727575dbcc7e365e7bd` (branch `gaz4-delivery-record`),
not yet merged. Deviation: Gazette's primary checkout keeps local `main`
(`c18c8f2`) because it holds unrelated uncommitted Gazette work; it is not used.
GAZ-6 works in `.orca-worktrees/weforge-gazette/gaz-6` on branch `gaz-6` from the
patch head `3ea2271`. `discover` reports no registered run on the retained
Method checkouts.

**Decisions, 2026-09-22 (caller, during `/orchestrate WM-19`).** Authority
extends through verified shipping: converge each repository's contribution and
run the Task 6 cutover on the host. The operator directive recorded in Gazette
(2026-09-21, skill authoring on the astra `gpt-6-astra` route) also covers
Method's skills. Method skill prose was therefore revised by astra (`231b0a2`,
`1829451`) after the coordinator's drafts.

**Method implementation, 2026-09-22.** Tasks 1–2 are implemented on
`run-questions`: in-session orchestrate, `routing.toml` inside the skill, the
delegation and durable-state references, the runtime and Run skill removed, and
checks guarding retirement (`4e0e42e`). After the first fresh-session shipping
trial, an independent representative-path assessment (Codex `gpt-5.6-sol`,
`general`/high) returned five findings; they and a Codex worktree-consent stop
were repaired (`25bf21b`). Task 3's fresh-session trials from both harnesses
covered shipping, the earlier endpoint, a decision, an added tier, `long_running`
with the Claude CLI launch, native subagents and an unavailable model:
[source qualification](evidence/WM-19-source-qualification.md). Method's package
check passes. Nothing is integrated or delivered.

**Method integrated, 2026-09-22.** Radicle patch
`7d88bb9bbce8aa214f70ffb7e3bc7a4c673f3aa0` (range `13753c6..9795dae`) was
accepted on its exact revision with the review coverage in
[Method convergence](evidence/WM-19-method-convergence.md), and merged by
fast-forward. Canonical `main` is `9795daee175c38cc101383a74b0c117231b579bb` and
the patch reads back as merged. Process slip: the target push preceded a passing
integration check, because a pipe masked the check's exit status. The check had
failed only on ignored bytecode caches that the fast-forward left in the target
checkout. After removing them it passed on the integrated commit, so the
integrated tree was never faulty. Later integrations gate the push on the check's
exit status.

**Gazette integrated, 2026-09-22.** GAZ-6 was implemented by a `long_running`
worker:
- a direct launcher for the stage agents;
- a socket-free outcome check;
- liveness-first recovery.

Its agent-facing text was authored by astra (`0db3989`). Independent review
required four repairs, and a re-review accepted them. Gazette patch
`4e252852e886a8ecf866884cd5d16ac0a24e9162` (`0053e86..a927bdf`, which includes
the GAZ-4 record patch `0acba4f`) is accepted and merged. The integration check
ran first: 148 tests passed. Gazette `main` is
`a927bdff009fae2e9763f723a59c39e6086b7df9`, and the WeForge seed serves it over
HTTPS.

**Decision, 2026-09-22 (caller): delete obsolete state plainly.** Babbie's
retirement had grown an ownership predicate, proof markers and rename-based
recovery over three review rounds, all driven by a "never delete unproven state"
premise. The caller rejected that premise: these paths are the recipe's own
obsolete runtime, so `host method` now deletes the `weforge-run` link and the
`.local/share/weforge-method` tree outright. Babbie's unpublished history was
reshaped to one commit, `4e92da4`, which also pins Method `9795dae`; `tests/run`
reports 150 passed. The plan's Task 5 and the delivery procedure were revised to
match.

**Next action:** Babbie's independent review is running; then integrate Babbie
and run Task 6. WM-13 and WM-14 remain deferred.

## Long-running coordinator routing — 2026-09-21

The caller approved the [long-running coordinator design](designs/long-running-coordinators.md)
after WM-17 shipped. WeForge Run must select a dedicated operator-configured
large-context Opus/high route for its `orchestrate` and `converge` coordinators.
Their delegated workers and reviewers, and all other Run stages, keep WM-17's
judgment tiers and independent effort selection. The dedicated assignment sits
alongside those tiers; it is not a fifth judgment tier. Invalid or unavailable
routes fail without fallback, and permissions, ownership and historical evidence
retain their existing guarantees.

**Stage: WM-18 delivered and freshly qualified from both caller harnesses.** Radicle
patch/revision `c20acc6bb67137ca5e8409c38aefce07b8d3d5a6` is accepted and merged
into canonical `main` at `34717a0a10f6bc24272ce1e9ff1e97c63c158a0f`.
Fresh shipping-stage Method checks and all 374 runtime tests passed. Babbie
patch/revision `3ddc4723afe1fd6e9acb397984d7837c393e13e9` is independently
accepted and merged at `e66dbce7e3ca5f53dfbdabb62ec6c8b12e2877a3`, pinning
Method main `25d5b3eadc52eba209bab5c9adc1ce015f498870`; its 158 tests and
health-render fixtures passed. The
[convergence evidence](evidence/WM-18-convergence.md) retains review, repair,
publication and source target readback, while the
[delivery evidence](evidence/WM-18-delivery.md) retains consumer review and
integration, exact placement/readback, the authorized schema-5 transition and
fresh installed routed qualification. The WM-18 verified-shipping endpoint is
fulfilled.
WM-13 and WM-14 remain separately deferred.

| ID | Consumer and useful outcome | Dependencies | Stage and blocker | Supporting scope |
|---|---|---|---|---|
| WM-18 | Run callers in Codex and Claude launch `orchestrate` and `converge` coordinators through an operator-configured large-context Opus/high route while delegates retain ordinary judgment routing | Delivered WM-17 routing and WM-16 lifecycle; Babbie operator configuration and profile delivery for installed qualification | Delivered: source and consumer integrated, exact placement and schema-5 transition verified, fresh Codex and Claude caller runs fulfilled | [Implementation plan](plans/WM-18.md); [Approved design](designs/long-running-coordinators.md); [selected scope](#selected-unit-wm-18--long-running-coordinator-routing); [delivery procedure](delivery.md) |

### Selected unit WM-18 — long-running coordinator routing

**Consumer and useful result.** A caller using WeForge Run from either harness
can carry implementation and convergence through coordinators configured for
large-context Opus at high effort. Each coordinator still dispatches workers and
independent reviewers by WM-17's required-judgment tiers and independent effort;
other Run stages keep that same ordinary routing contract.

**Concrete demonstration.** Prepare and launch both an `orchestrate` stage and
a `converge` stage through the dedicated assignment. Retain route and harness
launch evidence showing the configured Claude model/context selection and high
effort. From those coordinators, dispatch representative workers and reviewers
through ordinary routes, and launch an unrelated stage through an ordinary route.
Show that the dedicated assignment does not propagate to those requests, including
preservation of the review ceiling. Distinguish supplied launch configuration
from served model/context telemetry; report unexposed telemetry explicitly.

**Requirements.** Keep one operator-owned coordinator assignment alongside the
four existing judgment tiers. Run preparation explicitly selects it for the two
named coordinator practices; practice identity must not be inferred by searching
arbitrary invocation or brief text. Preserve purpose-based practice definitions,
operator-owned model assignments, exact permission/restriction matching, managed
ownership and retained historical evidence. Missing, invalid or unavailable
coordinator assignments fail clearly without model or tier fallback. Guidance,
menu/configuration validation, stage preparation, route evidence and the Claude
launch path must agree on this boundary.

**Dependencies and unit boundary.** WM-17 supplies schema-4 operator routing and
WM-16 supplies the managed stage/delegate lifecycle. The source contract, Run
selection, launcher evidence and Babbie consumer delivery belong to one useful
demonstration: a route declaration alone cannot launch the intended coordinator,
and a source-only launch does not establish the installed consumer result.
Babbie's pin and separately managed operator configuration participate under this
record and [delivery procedure](delivery.md); placement itself must not edit
operator configuration. No separate groundwork unit is needed.

**Planning work.** Settle the smallest explicit representation for selecting the
coordinator assignment and identifying the relevant stages, the necessary schema
transition and historical inspection behavior, and the supported large-context
Opus launch identifier. Inspect existing stage, dispatch and adapter coverage
before choosing additional checks. These are technical choices within the
approved design, not unresolved product intent or permission requests.

**Exclusions.** No fifth judgment tier, delegate inheritance of the coordinator
route, review-ceiling change, automatic workflow selection, ownership redesign,
permission relaxation, historical evidence rewriting, comparative model-quality
claim, WM-13 reporting or WM-14 provider expansion. Direct practice invocation
outside Run is not assigned the dedicated route by this unit.

**Acceptance conditions.**

1. Both named Run coordinators resolve and launch the operator's large-context
   Opus assignment with high effort; evidence traces the intended context
   configuration to the harness without overstating runtime telemetry.
2. Their workers and independent reviewers, plus unrelated stages, continue to
   resolve ordinary WM-17 tiers and independent effort. Review stays capped at
   `general`; coordinator selection never becomes an inherited worker default.
3. Focused existing runtime coverage proves explicit selection, invalid/missing
   and unavailable-route failure without fallback, unchanged permissions and
   ownership, and inspection of retained historical requests/routes with their
   original semantics. The Method package check and full runtime suite pass;
   independent review covers the cross-contract change.
4. Babbie's `tests/run` passes at the accepted pin. Installed qualification in
   fresh Codex and Claude caller sessions demonstrates the selection boundary
   and route/launch evidence above. Byte/mode readback, idempotent placement and
   preservation checks follow the established delivery procedure. Source
   implementation, integration and verified delivery remain separate milestones.

**Scope checkpoint, 2026-09-21.** Selection reused the accepted design at clean
branch head `a250521`; local and Radicle-tracking `main` are `00d48ec`, retaining
WM-17's delivery receipt. Source inspection confirms schema-4 routing in
`runtime/dispatch.py`, tier-based supplied stage routes in `runtime/stages.py`,
and entries consisting of text/files in `runtime/protocol.py`. Read-only runtime
discovery reports WM-17 returned/fulfilled at receipt 8 with no barriers or
unsettled attempts; its generated Current advance remains unchanged. No known
conflicting writer was observed. WM-17 delivery evidence is reused as recorded,
not claimed as a fresh target readback or WM-18 qualification. This selection
has no saved decision or scope blocker. The Method package check and changed-section
link/anchor and whitespace checks passed. This documentation-only selection did
not run runtime or Babbie suites and establishes no new behavioral qualification.

**Planning checkpoint, 2026-09-21.** The accepted [plan](plans/WM-18.md) settles a
schema-5 singleton, practice-only selection and schema-4 stage routes, keeping
ordinary worker requests at schema 3 and preserving historical reconstruction.
A minimal [Claude probe](evidence/WM-18-planning-probe.json) succeeded with
`claude-opus-5[1m]`/high, reported a 1,000,000-token context window and did not
expose served effort. The Method check, 149 focused tests and the full 361-test
runtime suite passed. Independent general/high assessment requested removal of
a duplicate selector, explicit worker/stage history pairing, and an exact frozen
model triple. The plan adopts all three; independent general/medium confirmation
accepted it without blockers. The
[assessment record](evidence/WM-18-plan-assessment.md) retains the findings,
provenance and qualification limits. No runtime source,
operator configuration or Babbie consumer change has been made.

**Implementation checkpoint, 2026-09-21.** The managed `orchestrate WM-18`
assignment completed plan Tasks 1 and 2: schema-5 singleton, explicit route-4
practice selection, ordinary worker independence, retained historical pairing,
exact Claude context launch support and caller/delivery guidance. The Method
package check and all 374 runtime tests passed. Independent general/high
assessment accepted the representative runtime/worker path without blockers;
its stale delivery-schema wording finding is repaired. The
[evidence record](evidence/WM-18-implementation.md) retains provenance, checks
and limits. Operator configuration remains byte-identical; no Babbie consumer
change, integration, installation or live installed qualification was performed.

**Convergence preparation, 2026-09-21.** The supplied stage owns preparation,
independent whole-contribution review, publication and verified integration.
The selected source range is `163db4f..fc1b06b`; complete contribution context is
`00d48ec..fc1b06b`, including design, selection and plan. Local and Radicle main
both remain `00d48ec`; the established main checkout is clean. The active
`routing-adjustment` worktree is preserved; other worktrees are outside this
stage's ownership. The branch's former WM-17 patch is merged; no WM-18 patch
exists. Keep the coherent history because retained evidence cites these commits.

Preparation inspected the shared resolver, explicit selector, historical pairing,
adapter, coverage and maintained guidance together. One singleton and the existing
resolver are simpler than a registry or second launch path; an unversioned optional
selector would permit omissions and blur historical validation. The version split
and stage-specific pairing check are justified by retained evidence semantics.
The changed guides explain caller selection, worker independence and separate
operator migration/delivery. No preparation repair was identified. Earlier
representative-path review informs, but does not replace, whole-contribution
acceptance including policy prose and interactions. See the
[convergence evidence](evidence/WM-18-convergence.md).

**Convergence acceptance, 2026-09-21.** Independent general/high review of
`00d48ec..502020b` found no runtime or architecture blocker, but identified stale
routing overviews and qualification reader paths. Commit `28e8029` repairs them;
independent general/medium review accepted that exact delta and its interactions
without findings. The Method check (116 links), 374 runtime tests and changed
link/anchor checks pass. Later review/checkpoint metadata preserves this coverage.
The [convergence evidence](evidence/WM-18-convergence.md) retains both ranges,
provenance, findings, checks and limits.

**Integration checkpoint, 2026-09-21.** Patch and revision
`c20acc6bb67137ca5e8409c38aefce07b8d3d5a6` published exact accepted range
`00d48ec3de131efa73463b80e8334ed78373fb46..34717a0a10f6bc24272ce1e9ff1e97c63c158a0f`;
its read-back diff matched byte-for-byte. Main fast-forwarded to that head from
the unchanged, clean target. Fresh integrated checks passed: Method package
(10 skills, 116 links, 7 policy payloads, resolver and 16 runtime files), all
374 runtime tests in 60.776s, and whitespace checks. Local Radicle canonical main
reads back at that commit and the accepted patch reads back merged. The returned
checkpoint and integration receipt are committed and carried onto main as
record-only follow-up, preserving the accepted source and review coverage.

No worktree or branch cleanup is needed: the active `routing-adjustment` checkout
and branch are preserved, and all other worktrees are outside this stage's
ownership. Operator configuration is unchanged at digest
`c177cfef3890b862495ac8f997328b90f724728c8c7e7c7ee91cef2b9f5327a4`.
No Babbie changes, placement or installed qualification occurred. Source checks
and this convergence stage do not fulfill the wider shipping endpoint.

**Consumer integration checkpoint, 2026-09-21.** Babbie patch/revision
`3ddc4723afe1fd6e9acb397984d7837c393e13e9` is accepted and merged at
`e66dbce7e3ca5f53dfbdabb62ec6c8b12e2877a3`, pinning Method main `25d5b3e`
whose accepted payload source is `34717a0`. Fresh Method package and 374-test
runtime checks passed. Babbie's `tests/run -q` passed 158 tests and its
health-render fixtures. Independent configured focused/medium review accepted
the exact consumer range without findings; served model and effort were not
exposed. The [delivery evidence](evidence/WM-18-delivery.md) retains provenance,
checks, the initial concurrent-test setup failure and the clean rerun. No host
placement or operator change is implied by consumer integration.

**Delivery and qualification checkpoint, 2026-09-21.** Babbie's installed Method
command now resolves to exact integrated revision `25d5b3e`. First placement
reported changed and exact byte/mode readback passed for 37 distribution files
and 40 skill-profile files; repeat placement reported unchanged. Unrelated
skills, upstream plugin files, prior revisions, controller unit, image and start
time were preserved; no activation, rebuild or restart occurred.

After placement proved it had not edited the operator file, the authorized
schema-5 transition preserved all four tier assignments and both permission
profiles exactly and added only the `claude` / `claude-opus-5[1m]` / `high`
singleton. The installed menu accepted exact digest `1d1ab201…497`.

Fresh Codex caller run `a508ebdd-9d6e-4a36-b0c4-69b811953a1c` and fresh Claude
caller run `5fd42b59-541d-4fc0-b14d-790ad6a0a3a2` each selected `orchestrate`
and `converge` through the singleton, dispatched ordinary Codex Sol
implementation/review work at `general`/medium, and completed an unrelated ship
stage through an ordinary route. All four successful coordinators reported the
literal session model and 1,000,000-token context window; served effort was not
exposed. Both runs ended fulfilled with clean fixtures and exact delivered-byte
readback. A retained initial restriction-mismatch attempt refused ordinary Codex
dispatch without fallback or source mutation. The
[delivery evidence](evidence/WM-18-delivery.md) records exact routes, argv,
sessions, observations, receipts, digests and evidence limits separately from
source and consumer integration.

**Next action:** WM-18 has no remaining delivery stage. Use normal scope/progress
selection for the next useful unit; WM-13 and WM-14 remain separately deferred.

## Routing adjustment — 2026-09-21

The caller approved the [routing adjustment design](designs/routing-adjustment.md)
in a standalone brainstorm. Its semantic tiers are `mechanical`, `focused`,
`general` (default), and `advanced`, initially assigned to Luna, Terra, Sol, and
Astra respectively through the operator-owned harness/model table. These are
agreed assignments for the revision, not installed configuration changes.

Route below `general` only for mechanical or routine work or sufficiently focused
review. Route above it for design, most planning, deeper reasoning, or substantive
prose authoring/editing, including documentation, skills and practice definitions.
Review is capped at `general`: focused review may use `focused`, and direct
mechanical verification may use `mechanical`. Effort remains independent;
advanced prose work need not use high effort. A precise brief or accepted plan
does not establish that execution is mechanical.

**Stage: WM-17 delivered and verified.** The implementation
range `309b60d` through `c258bec` replaces the remaining-decision-latitude policy
in source with required-judgment routing and rejects non-integer routing-schema
versions before fresh dispatch preparation. Radicle patch
`615940852edd38f631e89b7d24d3816d0026a1d0` is accepted and merged into canonical
`main` at `c258bec5a664cfb47bf4de4f027e293d955964d0`, whose delivery-record head is
`016340a1d68c4a7088515aa6f40a4c71f31e06c6`. The caller's report of underpowered
delegation motivates the change; comparative model suitability has not been
established. Historical routing and delivery evidence retain their original meaning.

Selection-time validation: the method/package check and design-link/roadmap-anchor
checks passed, as did `git diff --check`. That was design self-review; the later
commissioned planning assessment is recorded below. Runtime qualification of
the proposed policy remains incomplete.

The earlier standalone `$scope` request authorized selection only. The managed
`orchestrate WM-17` stage completed source, verification and qualification evidence;
the managed converge stage completed independent review, repair, publication and
source integration. The authorized ship stage then completed Babbie integration,
operator configuration, placement and fresh installed routing qualification.

### Outcome decomposition

| ID | Consumer and useful outcome | Dependencies | Stage and blocker | Supporting scope |
|---|---|---|---|---|
| WM-17 | Codex and Claude coordinators can classify and dispatch work by required judgment using `mechanical`, `focused`, `general` or `advanced`, with the agreed operator assignments and preserved historical evidence | Shipped WM-15 routing and WM-16 lifecycle; operator-owned Babbie configuration for installed route qualification | delivered: Method `016340a`, Babbie `c33151b`, schema-4 menu/readback and fresh routed sessions verified | [Plan](plans/WM-17.md); [implementation evidence](evidence/WM-17-implementation-20260921.md); [design](designs/routing-adjustment.md); [routing contract](../methodologies/superpowers/skills/weforge-superpowers/references/routing.md); [delivery procedure](delivery.md) |
| WM-13 | An operator can read counts and percentages of recorded dispatched work with outcomes and honest coverage across historical categories and current tiers | WM-17 must settle the current tier and history boundary | deferred; retain its existing ID and decompose when selected | [Existing decomposition](#intelligence-optimization-scope-2026-09-17) |
| WM-14 | A caller can route prepared work to an additional inexpensive provider and assess its suitability on representative assignments | WM-17 current contract; concrete provider/access decision | deferred; the agreed four Codex assignments do not constitute provider expansion | [Existing decomposition](#intelligence-optimization-scope-2026-09-17) |

WM-17 is one implementation unit because its demonstration crosses the shared
contract: guidance without runtime support cannot dispatch the selected tiers,
and runtime/configuration changes without guidance cannot produce correct
classifications. The Babbie pin, operator configuration and installed checks are
the consumer side of that same result. Reporting and provider expansion remain
independently useful outcomes and are not prerequisites for this revision.

### Selected unit WM-17 — judgment-based routing

**Consumer and useful result.** Codex and Claude coordinators using the installed
WeForge integration start substantive work at `general`, justify lower capability
only for mechanical work, routine execution or sufficiently focused review, and
select `advanced` for design, most planning, deeper reasoning and substantive
prose authoring/editing. All review remains capped at `general`. The shared
dispatcher resolves those semantic choices and independent effort selections to
the operator's configured harness/model assignments.

**Concrete demonstration.** From fresh installed sessions in both harnesses,
inspect the same four-tier menu and exercise representative classifications that
distinguish: detailed-plan implementation at `general`; a direct transformation
at `mechanical`; focused and interaction-heavy review at `focused` and `general`;
design/planning and substantive prose work at `advanced`, including a lower-effort
prose case; and design/prose review at no higher than `general`. Observe route
artifacts resolving to Luna, Terra, Sol and Astra respectively while effort,
permission profiles, restrictions and runtime ownership remain independent and
unchanged. Read retained old artifacts with their original tier names and reject
old vocabulary for fresh dispatch rather than silently translating it.

**Requirements.** Update the project policy, composing practices, user guidance,
runtime validators/menu/dispatch paths and their existing tests as one consistent
contract for `mechanical`, `focused`, `general` and `advanced`. Planning must
settle the configuration/request schema-version transition and diagnostics: a
fresh operator configuration explicitly assigns all four new tiers, preserves
every intended harness permission value, and does not infer semantic equivalence
from old names. Preserve provider-independent assignments, independent
`low`/`medium`/`high`/`xhigh` effort, exact restriction matching, unsupported-route
failure, stage/worker parity and managed ownership. Update Babbie's pin and
operator-owned routing configuration through its delivery procedure; placement
must not itself mutate that configuration.

**Dependencies and migration.** WM-15 supplies the shared dispatch contract and
legacy category/schema precedent; WM-16 supplies current stage ownership and
installed lifecycle behavior. Historical configs, requests, routes, observations,
run records and evidence remain inspectable under the semantics they recorded.
Fresh selection uses only the new vocabulary and a current menu digest. Planning
must identify the smallest version bumps needed to make that boundary explicit
without adding another configuration layer or provider adapter.

**Exclusions.** Do not claim comparative model quality, cost savings or universal
classification reliability. Do not implement WM-13 reporting or WM-14 provider
expansion, retroactively rewrite evidence, infer old-to-new tier equivalence, relax
permissions, change runtime ownership, or add automatic routing/classification.

**Acceptance.** The Method package check and runtime suite pass with focused
coverage of all new tier validation, menus, standalone and managed dispatch,
fresh/legacy migration failures and historical inspection. Behavioral scenarios
cover every distinction in the concrete demonstration and inspect actual
classifications; structural string replacement alone is insufficient. Independent
review assesses contract consistency across policy, skills, runtime, tests and
migration. Babbie's `tests/run` passes at the pinned accepted Method revision;
configured menu/readback, both fresh harness sessions, route evidence, exact
installed bytes/modes, idempotent placement and preservation checks satisfy
`docs/delivery.md`. Qualification establishes conformance to the agreed policy,
not that the selected models are comparatively superior or cheaper.

**Planning checkpoint, 2026-09-21.** The accepted [WM-17 plan](plans/WM-17.md) settles
config/menu schema 4 and request/nested selection/route schema 3, retaining run
protocol 2 and version-specific historical reconstruction. It enumerates policy,
skill, runtime, tests and consumer surfaces plus source and installed qualification.
Package validation and all 354 existing runtime tests passed at `a8af385`; these
checks qualify the baseline only. No implementation or operator/consumer mutation
has occurred. The commissioned managed assessor accepted the approach with no
blocking findings; [planning evidence](evidence/WM-17-planning-20260921.md) retains
the assessed draft identity, original route/result, verdict and qualification
limits. Plan links/anchor and diff checks passed. No planning blocker or saved
decision remains. Historical schema-1 menus retain their missing-profile limit;
no historical route acquires invented permissions.

**Implementation checkpoint, 2026-09-21.** Candidate
`68b996da5eff2881db6191be2510ac610e6823af` implements config/menu schema 4,
fresh request/nested selection/route schema 3, and snapshot-only historical
reconstruction. It passed the method package check and all 360 runtime tests in
55.305 seconds. Fresh neutral Codex and Claude callers agreed on all seven tier
distinctions; their one M6 effort difference is recorded, not normalized. A
representative-path assessor found a managed-fixture isolation issue, which was
repaired. Whole-result review then found active old-axis guidance, overbroad
historical request diagnostics, and missing old-run lifecycle coverage; commit
`68b996d` repaired all three and independent confirmation review accepted it with
no findings. [Implementation evidence](evidence/WM-17-implementation-20260921.md)
retains the route artifacts, raw-output fingerprints, findings, repairs and
limits. The installed routing file remains schema 3 at
`2cb43154ee024e37ed3f10bcc1c5f59b093f10a166ff56267d3cc7c5466eadf6`; no Babbie,
operator or installed work is claimed.

**Source integration checkpoint, 2026-09-21.** Independent converge review of
`8528550..4bf8343` found a blocking float-schema acceptance defect. Commit
`c258bec` added CLI regressions for configuration schemas `1.0` through `4.0` and
requires an actual integer before validation; independent re-review accepted that
repair with no findings. The accepted Radicle revision
`615940852edd38f631e89b7d24d3816d0026a1d0` covers
`d1fc9788a62e22c374e93cda74b7c763bcfcfb2e..c258bec5a664cfb47bf4de4f027e293d955964d0`.
Canonical `main` fast-forwarded to that head and then passed the Method package
check and all 361 runtime tests in 57.798 seconds. Review artifacts retain the
initial rejection and repair acceptance at
`/tmp/wm17-converge-review-20260921-97782ded` and
`/tmp/wm17-converge-rereview-20260921-97782ded`; neither reviewer exposed served
model or effort. The installed schema-3 operator configuration, Babbie pin and
consumer tests, source placement/readback and fresh installed qualification have
not run and are not implied by source integration.

**Delivery checkpoint, 2026-09-21.** Source checks on `016340a` passed the Method
package check and its 361-test runtime suite. Babbie `c33151b28ddbbbcf9b54b49cc10b20fb2b63864f`
pins that exact commit with a failure-motivated changelog entry; staged consumer
`tests/run -q` passed 158 tests and health fixtures. A separate Codex/Terra,
medium-effort read-only review found no findings before this Babbie commit was
fast-forwarded into consumer `main`.

**Operator configuration receipt, 2026-09-21.** The prior schema-3 file was mode
`0600`, SHA-256 `2cb43154ee024e37ed3f10bcc1c5f59b093f10a166ff56267d3cc7c5466eadf6`.
After the new executable was placed, an independently prepared same-directory
file was validated and atomically renamed to schema 4, mode `0600`, SHA-256
`c177cfef3890b862495ac8f997328b90f724728c8c7e7c7ee91cef2b9f5327a4`. Its explicit
assignments are mechanical/Luna, focused/Terra, general/Sol and advanced/Astra,
all on Codex. The Codex `{sandbox: danger-full-access, approval: never}` and
Claude `{permission_mode: bypassPermissions}` profiles were read back unchanged.
This is a newly selected table, not an inferred translation of old tiers.

**Placement and preservation receipt, 2026-09-21.** From integrated Babbie main,
`host method --json` first reported `changed: true` and installed distribution
`016340a...` with command target
`../share/weforge-method/016340a1d68c4a7088515aa6f40a4c71f31e06c6/bin/weforge-run`;
repeat placement reported `changed: false`. The installed menu reads the new
file/digest. Unrelated Claude and Codex skill, upstream-plugin and controller-unit
fingerprints remained respectively `068a004e`, `c1bac2d7`, `f942365c`,
`581a6f0b`, and `a6ba06b4`; controller image
`4b8440e...` and start time `2026-09-19T16:54:42Z` did not change. The Method
revision-store fingerprint changed only by adding the declared new revision.

**Fresh installed qualification receipt, 2026-09-21.** Fresh Codex session
`01a0c36d-65a2-7d70-a0e2-936bcc2ec01b` (requested Sol/medium) and fresh Claude
print session (requested medium with the retained bypass profile) loaded their
installed policy before independently installed upstream Superpowers (Codex 6.4.1,
Claude 6.3.0), resolved the installed `016340a` command with no Method source
path on `PATH`, and read the same schema-4 menu/digest plus `inspect --help`.
Four standalone installed dispatcher probes completed with route artifacts and
responses: mechanical/Luna/low session `01a0c370-72fe-7fd3-9d3e-1665f436d730`,
focused/Terra/low `01a0c370-c4f5-7fd1-9d3e-0d3cd1a1a39a`, general/Sol/medium
`01a0c370-d5e2-7ba0-9bdc-0011f9f56ea2`, and advanced/Astra/low
`01a0c370-e80f-7913-95b1-7ee2271dfa0b`. Each retained route has schema 3,
config schema 4, exact preserved profile snapshot and the current digest; served
model/effort telemetry was not exposed. Raw installed qualification artifacts
are retained at `/var/lib/orca/.cache/weforge/wm17-installed-qualification/`.

WM-17's verified shipping endpoint is complete. The next selected direction is
the approved long-running coordinator design above; WM-13 and WM-14 remain
separately deferred.

## Remove mandatory rewrite backups — 2026-09-19

The caller supplied and authorized implementation and delivery of the plan to
remove mandatory recoverable originals from reshape. Consumers are both Codex
and Claude on Babbie. Ordinary edits and history reconstruction must create no
permanent bundles, backup refs or snapshot directories by default. Unrelated
staged, unstaged and untracked work remains intact. Operation temporaries are
removed immediately after verification or successful recovery, including before
standalone return. Comparison notes stay in existing session/review records.
Explicit archive requests remain valid; accumulated backup removal, published
patch deletion, Git retention changes and aggressive pruning are excluded.

The source change updates reshape and its editing reference, with standalone
success, temporary-copy and failure-recovery scenarios in the existing check
guide. Package/skill checks and runtime tests, behavioral fixture observations,
independent source and consumer acceptance, Babbie `tests/run`, and installed
byte/mode readback with idempotence and preservation checks establish delivery.
No new retention mechanism or test harness was needed.

**Delivered, 2026-09-19.** Method
`4b71b59730ef5451b621a25569d9f4ba2e90c749` was independently accepted and merged
through patch/revision `b332af47d09c972e1906d73421e349e39f52de63`. Babbie
`a1d9294ccb75cefbf4b7f3b34161002b867bb3c0` pins it through accepted/merged
patch/revision `40b861bf14899395e12d1e7d69a6df0f9f215c2d`. The independent
configured reviewer (Codex, requested `gpt-5.6-luna`, medium effort, session
`01a0baab-0a0d-71f3-9a3e-096033710996`) accepted both exact ranges with no
blocking findings. Served model/effort were not exposed. Patch reviews retain
that provenance and the distinction between acceptance and later delivery.

Skill validation and package checks passed. Candidate and integrated checks
passed all 330 runtime tests and all 138 Babbie tests plus health fixtures.
An initial Babbie run rejected the unstaged gitlink; the settled pin matched its
checkout before the passing candidate, independent and integrated runs.

A separate Codex actor ran three standalone fixture cases. Post-return inspection
confirmed both successful rewrites kept the expected final tree and one outgoing
commit, with no additional refs, bundles, snapshots or worktrees. The temporary
checkout was removed before return. The injected commit-hook failure left the
original selected head, index and working files intact and removed its temporary
checkout. All cases preserved unrelated staged and unstaged edits in the same
file and an untracked file. Session commands and comparisons establish actual
creation and cleanup; disposable fixture repositories were removed afterward.
These are focused Codex trials, not a guarantee of every future agent's behavior.
An earlier interrupted trial lost its ephemeral files during a controller change;
only the completed persistent trial supports these conclusions.

From integrated Babbie, `host method --json` placed the pinned revision; repeat
placement returned `changed: false`. Readback matched all 37 distribution files
and 40 skill files across both profiles, including modes and the command link.
All 1,306 pre-installation preservation entries matched after installation and
fresh-session checks: unrelated skills/plugins, prior installed revisions and
controller image/start time/unit were unchanged. The only added distribution
contains this release's 37 files. Installation did not restart the controller.

Fresh Codex (`01a0bab0-43a0-72a0-8b92-ab3194d6754a`) and Claude
(`cb6c5590-12ec-4778-9504-c452e528cba5`) discovered all eleven installed skills,
loaded policy, reshape and its editing reference, and correctly described the new
rules. Codex explicitly loaded upstream brainstorming 6.4.1; Claude loaded 6.3.0
natively. Installed help/menu/inspect-help passed. Runtime/lifecycle qualification
is reused with its prior limits: the runtime and harness payloads are unchanged
from the previous pin. Only the two reshape instruction files changed in the
installed payload. Existing backups and published patch records were untouched.

Local session/review receipts are under
`/var/lib/orca/.local/state/weforge/reshape-no-backups/`; they hold comparisons and
execution evidence, not recovery archives. The clean integrated Babbie worktree
is retained, with its submodule deinitialized, because Git refuses non-forced
removal of worktrees containing submodules. It is not a rewrite backup. This
receipt-only record update needs no repin or reinstall. No delivery step remains.
Next: `progress` for the current project checkpoint.

The [documentation skill](../methodologies/superpowers/skills/documentation/SKILL.md)
is a Method contribution to the externally owned WeForge Work objective DOC-1.
Its authoritative scope, acceptance and progress record is `weforge-work`
`.specify/memory/roadmap.md`, entry **DOC-1 — Reusable documentation capability
demonstrated in Commons**; its subordinate design, plan and evidence remain there.
The skill joins the declared installation set, so Babbie placements from a revision
containing it add it to both profiles: ten method skills plus `codex-worker`,
compared with the nine method skills plus `codex-worker` in earlier receipts.
DOC-1 records this contribution's Method integration and delivery state. This
pointer changes no existing objective, checkpoint or unit.

On 2026-09-17 the caller requested repair and delivery of this skill following a
failed personal assessment. The current DOC-1 record and design on Work's
`documentation-repair` branch qualify the earlier quality claims; historical
trial and delivery evidence remains valid within its stated bounds. This repair
makes editorial judgment central, defaults invocation to improvement, preserves
read-only and authority boundaries, and updates usage and reshape composition.
Its endpoint is reviewed source integration and verified placement in both Babbie
profiles. A Commons retry and the caller's personal quality judgment are excluded;
shipment establishes availability for a personal trial, not that standard's success.

**Repair delivered, 2026-09-17.** Method `7f14e7a00c422180ed493b35e721d8f76af8fd2d`
was independently accepted and integrated through patch `fb0059d`; Babbie
`9194104298ffca74940336b52c9e1986238ec023` pins it through accepted/merged patch
`da392cc`. The skill validator, Method packaging/reference checks, 301 source and
integrated runtime tests, and Babbie's 129 settled candidate/integrated tests plus
health fixtures passed. `host method` placed 72 files with exact bytes and modes
in the distribution and both profiles; repeat placement reported `changed: false`.
Preservation fingerprints match for unrelated skills, plugins, earlier revisions
and controller identity/unit. Fresh Codex and Claude sessions discovered all eleven
skills, loaded the revised documentation/reshape contracts and policy, and ran
installed help/menu/inspect successfully. Both used supported explicit filesystem
loading for upstream brainstorming; Claude's initial resolution-only receipt was
corrected with an actual read in that fresh session. Unchanged WM-11 runtime
qualification is reused by blob/mode comparison, with its original limits.

Work's `docs/superpowers/evidence/DOC-1-repair.md` records source acceptance,
consumer integration, installation and discovery separately, including corrected
test/setup and discovery receipts. The installed documentation files are
`/var/lib/orca/.codex/skills/documentation/SKILL.md` and
`/var/lib/orca/.claude/skills/documentation/SKILL.md`. Bare invocation improves;
`improve` is explicit, and `assess` or read-only prose returns findings without
editing assessed material. This receipt-only update requires no repin or reinstall.

**DOC-1 writing revision delivered, 2026-09-19.** Method
`82ded0874be2029f28254797011f40188efd1ae8` was independently accepted and
integrated through patch `1bab3ba`; Babbie
`2dcc13c48a88f95b3b69b0fb3d2ece4f3b5c7bdb` pins it through accepted/merged patch
`8d962ce`. The shorter skill teaches understanding the subject and composing a
coherent explanation, with two original annotated examples. It preserves the
invocation, scope, authority, release, ownership and attribution boundaries.

Four paired author assignments, four fresh agent readers and a blinded editor
show concrete improvements and mixed tradeoffs. The refined unhinted follow-up
still retained inherited protocol branding; a separate diagnostic with explicit
owner intent corrected the title. Reliable unaided naming correction and human
usability are not demonstrated. Independent source acceptance retains those
limits. Live Commons documentation, including its preexisting edits, is unchanged.

The skill validator, Method packaging checks, all 330 integrated runtime tests,
and Babbie's 129 candidate/integrated tests plus health fixtures passed. Host
placement/readback matched all 37 distribution files and every declared skill in
both profiles. Repeat placement returned `changed: false`; all 1,873 preservation
fingerprint entries matched, including the running controller. Fresh Codex and
Claude sessions discovered eleven skills, loaded policy/documentation/reshape and
upstream brainstorming, and ran installed help/menu/inspect. Codex used supported
explicit loading for upstream 6.4.1; Claude used native injection for 6.3.0.
Unchanged runtime qualification is reused by blob/mode equality, with its limits.

Work's local `documentation-writing` branch owns the accepted plan and complete
`docs/superpowers/evidence/DOC-1-writing.md` record. Its unrelated unintegrated
governance lineage is not published by this task. Source acceptance, consumer
integration, installed placement and writing evidence are separate receipts.
This final record update changes no installed definition and needs no repin or
reinstall. No implementation or delivery step remains for this iteration.

**DOC-1 subject-boundary revision delivered, 2026-09-19.** The caller
requested merging the revised skill and installing it in live Orca for a personal
trial. Method `bb4ce3144345b249ba607f7d7d2fd84c6f7ef3cd` was independently
accepted and merged through patch `a21016259557e762c80f83aca84fff03270f1080`;
Babbie `9a5ed0e25278088a6b3b18e0b1c96adced19731e` pins it through
accepted/merged patch `074d513e1e0ec2a66c4776b9a7d80a3af451ee49`.
The revision teaches dependency direction and reader relevance when establishing
a subject's identity, distinguishes explicit naming constraints from inherited
wording, and aligns the existing example. It adds no brand blacklist or fixed
page structure. Only the documentation skill changes in the installed payload.

Independent routed source review accepted the exact Method range; consumer review
accepted the final Babbie range after removing ambiguous changelog statements
about placement/readiness. The patch reviews retain reviewer provenance and
scope. Skill validation and Method packaging checks passed, as did all 330 runtime
tests on both candidate and integrated source. Babbie's candidate and integrated
`tests/run` each passed 137 tests and the health-render fixtures. Unchanged runtime
and lifecycle qualification is reused by source byte/mode equivalence.

From integrated Babbie, `host method --json` installed the pinned revision. Readback
matched all 37 distribution files and 40 declared skill files across the Codex and
Claude profiles, including modes and the runtime command link. Repeat placement
reported `changed: false`. All 1,262 pre-installation preservation entries matched;
only the new 37-file distribution was added. Controller image, start time and
unit bytes were unchanged. The documentation SHA-256 in both profiles is
`c62bb2d534c13c0a9124519b28b5bb2cb0341efbecbd53f12c531de6171517ed`.
Installed help/menu checks passed. Raw local receipts are retained under
`/var/tmp/documentation-boundary-delivery-dm7ao0og/` in Orca.

No new skill directory was introduced and no fresh harness or writing-behavior
trial was run for this iteration. The caller's next fresh-session trial remains
pending; installation and independent instruction review do not establish reliable
unaided naming judgment or human usability. The earlier Commons edits were neither
merged nor changed by this delivery. This receipt-only update needs no repin or
reinstall. Next: the caller's personal documentation trial.

**Current status, 2026-09-19:** WM-16 source implementation is complete and
independently accepted in the isolated Method worktree. Its accepted plan covers
reliable Run checkpoints, managed context, actionable status/progress and usage
guidance. The exact fresh `775b628` Codex lifecycle then reached receipt 6
fulfilled, with prepared/in-progress/returned checkpoints, managed review, local
integration, verified fixture delivery, clean tracked state and matching
delivered bytes. Managed independent assessment accepted overall WM-16
qualification. The complete chronology and verdict are in [final Codex
qualification evidence](evidence/WM-16-qualification-20260919-final-codex.md).

Historical limits remain preserved: the `acdd0bf` full Codex cache residue, the
earlier Claude returned-checkpoint retry and self-matching observer interruption,
the stale-runtime-path Codex inspection, and the mistaken bare-fixture setup
attempt. Their exact paths, receipts, provenance and limits remain in the dated
[qualification evidence](evidence/WM-16-qualification-20260919-acdd0bf.md),
[affected candidate evidence](evidence/WM-16-qualification-20260919-775b628.md),
and [recovery evidence](evidence/WM-16-qualification-20260919-stage.md).
Candidate fixture shipping is not Method integration, Babbie placement or real-target delivery. WM-12 is shipped
to both Babbie controller
profiles at Method `fba4a2b` / Babbie `dd8f12f` (see the
[WM-12 shipping checkpoint](#wm-12-shipping-checkpoint-2026-09-18)), completing its
selected outcome with the qualification limits recorded in its
[evidence](../methodologies/superpowers/checks/evidence/wm12/README.md) and that
checkpoint. WM-15 was shipped earlier at `dbcc92a` / Babbie `00efb65`. The
returned implementation advance below and the
[WM-12 converge checkpoint](#wm-12-converge-checkpoint-2026-09-18) are retained
history. WM-16 source implementation and current-candidate lifecycle
qualification are complete, but Method integration, Babbie placement and real
delivery remain downstream. Next: converge WM-16, then ship it under the
established delivery authority.

## Historical WM-12 implementation advance, returned 2026-09-18
Invocation: wm12-20260918T064953Z-f3f6
Checkpoint: wm12-20260918T064953Z-f3f6-08
Predecessor: wm12-20260918T064953Z-f3f6-07 (chain from -01, preceded by returned WM-15 advance
  wm15-20260917T193011Z-db7d-04, retained in the [WM-15 implementation checkpoint](#wm-15-implementation-checkpoint-2026-09-17))
Phase: returned
Workspace/body: /var/home/core/src/.orca-worktrees/weforge-method/intelligence-optimization / weforge-method
Objective context: accepted [intelligence-optimization design](designs/intelligence-optimization.md)
  and [mission routing design](designs/mission-routing.md); selected unit
  [WM-12](#selected-unit-wm-12--prepared-execution-with-strong-assessment), its six
  acceptance conditions and exclusions, and the [scope](#wm-12-scope-refresh-2026-09-18)
  and [planning](#wm-12-planning-refresh-2026-09-18) refreshes. Supplied request:
  `/orchestrate WM-12`, selected-unit implementation. This invocation's endpoint is
  WM-12 implemented with checks and substantive independent review; it grants no
  integration, publication, installation or operator-configuration change. The
  objective endpoint, verified shipping, remains later.
Assignment: WM-12 Task 3 (3a–3d): live qualification, bounded prepared/direct
  comparison, necessary bounded method repairs and independent final review. Excluded
  WM-13, WM-14, runtime repair, operator configuration, Babbie and delivery. Satisfied.
Observation: base `8109193`; head `3b0b28e` (branch `intelligence-optimization`); local main and
  rad/main remain `8109193`, so nothing is integrated or delivered. Commits: `b9d1799` scope and
  planning refresh; `61e256a` and `6f6e1cc` method repairs (assessment.md, orchestrate, policy):
  assessment boundaries and failed-assumption judgment are commissioned from another actor
  through routing, and unnecessary complexity from a revisable mechanism blocks acceptance when
  a materially simpler sufficient alternative is identified; `a7d23e3`..`3b0b28e` recipe
  (checks/README), verification summary and durable evidence
  ([WM-12 evidence](../methodologies/superpowers/checks/evidence/wm12/README.md): per-session
  excerpts, fixture patches, verbatim assessments and reviews, spec evaluator). Qualification: 14
  fresh economical caller sessions (Codex gpt-5.6-terra/medium, Claude claude-sonnet-5/medium)
  plus routed workers on disposable fixtures under `/var/tmp/wm12-qual/`. Each condition has
  retained evidence with stated limits: prepared worker from a ready brief (assigned arm);
  stale-context repair; commissioned failed-assumption judgment and a blocked, simplified,
  re-accepted complexity case (Codex on `6f6e1cc`); Claude-managed Run → Codex continuation;
  one paired comparison (tokens within ~5%, elapsed not comparable, no cost conclusion). Main
  limit: the economical Claude caller did not reliably follow the explicit commissioning
  obligation (self-reviewed C4, self-settled failed assumptions), recorded as observed
  compliance variance; harness and model are confounded; single samples. The pilot's endpoint
  replacement and fabricated direct-entry invocation were compliance lapses (no text repair).
  One managed fixture run was left registered at `continue` after meeting its endpoint.
  Checks: `methodologies/superpowers/checks/check.py` passes (10 skills, 114 links, seven policy
  payloads, Codex resolver, 16 runtime files); `git diff --check b9d1799..3b0b28e` passes. No
  execution code changed, so no runtime suite ran; no Babbie change. Installed profiles, routing
  digest and runtime fingerprints are unchanged.
Execution observations: independent final review of `b9d1799..a7d23e3` (Codex terra,
  established/high, session `01a0b40f-988e`) found the method repairs coherent with plan-work,
  converge, reshape, Run, preparation and routing, and blocked on comparison timing and evidence
  durability. Both were repaired (`1eeb277`, `64c54f9`, `b591dee`) and re-reviewed (`01a0b414-3f83`,
  `01a0b416-8d4e`), each raising a narrower evidence finding that the next commit repaired. The
  last reviewer (`01a0b418-f8bb`, luna specified/low) reported that `final-review-3.txt` did not
  cover `1eeb277..64c54f9`. The controller verified this as incorrect: that review's request named
  the range, and its checks cite `a7d23e3..64c54f9`. `3b0b28e` adds a provenance table taken from
  the review requests. That factual table was controller-verified, not independently re-reviewed.
  No worker or runtime process from this invocation remains; global writer visibility is
  unavailable.
Decisions: none outstanding. Controller decisions: method repairs clarify accepted intent (WM-12
  Task 1: stronger assessment must not depend on the coordinator noticing a defect), so no
  decision participant was needed; repeated text repair was stopped once the text was explicit
  and the remaining Claude behavior was attributed to compliance variance.
Continuation: fulfilled for this invocation's implementation endpoint, with the qualification
  limits above. Next: `/converge WM-12` (Codex `$converge WM-12`) for integration; delivery
  follows through ship. The Claude-caller compliance limit is input to the planned methodology
  upgrade and to operator guidance on caller model/effort.
Evidence: plans/WM-12.md; ../methodologies/superpowers/checks/evidence/wm12/README.md;
  ../methodologies/superpowers/references/verification.md; commits b9d1799..3b0b28e
Checkpoint complete: wm12-20260918T064953Z-f3f6-08

### Advance history
#### Previous complete advance
Run: 2052d201-78c0-416a-8725-c4e084bece54
Invocation: 08a7b32e-efc1-43e5-b8ce-cfb074085509
Checkpoint: 08a7b32e-efc1-43e5-b8ce-cfb074085509-01
Predecessor: wm12-20260918T064953Z-f3f6-08
Phase: prepared
Workspace/body: /var/home/core/src/.orca-worktrees/weforge-method/runner / weforge-method
Objective context: supplied [WM-16 accepted plan](/var/tmp/wm16-coordinator-HSTyth/accepted-plan.md);
  immutable Run endpoint is independently accepted and integrated Method source, pinned and
  verified in Babbie controller profiles with fresh lifecycle evidence. This stage is only
  source implementation and verification.
Assignment: WM-16 implementation: extend the existing bridge, parser and supervisor paths for
  generated checkpoints, managed context, recorded-state guidance and opt-in progress; update
  usage documentation; retain diagnostics, focused/full checks and independent review. Exclude
  live candidate lifecycle qualification, source integration/publication, Babbie or installed
  profile changes, operator configuration, provider expansion and benchmarking.
Observation: prepared invocation and initial record SHA-256 `4ccc60567ff56659a92c4174ed68208bfd9182bc990b2325614e2750866015b5`
  were read; bridge `verify` identified this live invocation and `preflight` read seven context
  files and reached the control socket. HEAD `0e45b03` was clean; no known conflicting worker
  was supplied or observed. Global writer visibility is unavailable.
Execution observations: no assignment effects yet; the existing independently packaged bridge
  remains read-only and the pre-WM-16 runtime lacks generated checkpoints and `--progress`.
Decisions: the accepted plan's existing-parser/bridge and supervisor-observation approach is
  retained as the materially simpler sufficient design; no new generic framework is authorized.
Continuation: execute the accepted WM-16 source plan, beginning with focused failing regressions;
  later coordinator action assesses the returned receipt and selects live qualification, converge
  or ship.
Evidence: /var/tmp/wm16-coordinator-HSTyth/accepted-plan.md;
  /var/lib/orca/.superpowers/diagnosing-superpowers/f6ec0636-eb59-4fad-9505-a8af66dea21c/report.md;
  /var/tmp/wf-trial-n_yjig86/assessment.md
Checkpoint complete: 08a7b32e-efc1-43e5-b8ce-cfb074085509-01

### Advance history
#### Previous complete advance
Invocation: 08a7b32e-efc1-43e5-b8ce-cfb074085509
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 08a7b32e-efc1-43e5-b8ce-cfb074085509-2
Predecessor: 08a7b32e-efc1-43e5-b8ce-cfb074085509-01
Phase: returned
Assignment: Implement WM-16 code and usage documentation per accepted-plan.md. First checkpoint prepared with the issued identities BEFORE assignment effects, then durably record WM-16, its accepted supporting plan and diagnostic summary/links in the existing roadmap. Implement checkpoint generation, automatic managed context, actionable status and opt-in progress, and guidance. Run focused regressions, method check and full runtime suite; obtain independent substantive code/documentation review through managed dispatch, repair findings and commit stage-owned changes. Consider simpler sufficient design before implementation: extend existing bridge/parser and supervisor observation paths, reuse existing validation/test infrastructure; avoid new generic framework. The independently packaged bridge cannot import runtime packaging. Reuse current isolation; do not integrate or install live profiles. Live fresh-session lifecycle qualification is assigned to a later stage. Fresh-reader documentation review is in this stage. Keep comprehensive source acceptance evidence and failures.
Observation:
  - WM-16 source changes committed at 929d509 on a clean stage worktree
Execution observations:
  - managed assessment, implementation, P0 repair and independent re-review returned terminal process evidence
Decisions:
  - retained existing bridge parser, dispatch and supervisor seams as the simplest sufficient design
Evidence:
  - method check and full runtime suite passed with 346 tests; docs/evidence/WM-16-source.md records review limits
Continuation:
  - coordinator must select later live qualification, converge or ship; this stage excludes them
Checkpoint complete: 08a7b32e-efc1-43e5-b8ce-cfb074085509-2

### Advance history
#### Previous complete advance
Invocation: bb242748-1a45-47a8-a647-eb1b9b000817
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: bb242748-1a45-47a8-a647-eb1b9b000817-1
Predecessor: 08a7b32e-efc1-43e5-b8ce-cfb074085509-2
Phase: prepared
Assignment: Complete the full accepted WM-16 source contract after coordinator assessment found concrete remaining gaps at 99c4c06 despite the narrow review acceptance. Reproduce and repair the attached source gaps, preserve valid first-stage evidence, expand required regressions and user documentation, and obtain substantive independent assessment/review of the coherent final implementation against the WHOLE accepted plan. Commission judgment for the failed source-completeness assumption. Tests must run meaningfully under managed ambient context; fixtures may isolate their own environments without weakening runtime guards. Run method checks and full runtime suite once settled. Commit source, plan, evidence and returned record.
Observation:
  - clean source at coordinator-assessed commit; full plan and source gaps reread
Execution observations:
  - no known conflicting worker; runtime ownership is this prepared stage
Decisions:
  - retain existing parser and supervisor seams while repairing the supplied gaps
Evidence:
  - accepted-plan.md; source-gaps.md; source-gap-probes.json
Continuation:
  - implement and verify WM-16 source completion within this stage
Checkpoint complete: bb242748-1a45-47a8-a647-eb1b9b000817-1

### Advance history
#### Previous complete advance
Invocation: bb242748-1a45-47a8-a647-eb1b9b000817
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: bb242748-1a45-47a8-a647-eb1b9b000817-2
Predecessor: bb242748-1a45-47a8-a647-eb1b9b000817-1
Phase: in-progress
Assignment: Complete the full accepted WM-16 source contract after coordinator assessment found concrete remaining gaps at 99c4c06 despite the narrow review acceptance. Reproduce and repair the attached source gaps, preserve valid first-stage evidence, expand required regressions and user documentation, and obtain substantive independent assessment/review of the coherent final implementation against the WHOLE accepted plan. Commission judgment for the failed source-completeness assumption. Tests must run meaningfully under managed ambient context; fixtures may isolate their own environments without weakening runtime guards. Run method checks and full runtime suite once settled. Commit source, plan, evidence and returned record.
Observation:
  - probes confirm first-use checkpoint, notes validation, ownership and guidance gaps
Execution observations:
  - commissioning independent source-completeness assessment before repair
Decisions:
  - assessment must judge the whole accepted plan and simpler sufficient repair
Evidence:
  - source-gap-probes.json; current bridge, dispatch and documentation sources
Continuation:
  - repair only substantiated source/documentation gaps and verify comprehensively
Checkpoint complete: bb242748-1a45-47a8-a647-eb1b9b000817-2

### Advance history
#### Previous complete advance
Invocation: bb242748-1a45-47a8-a647-eb1b9b000817
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: bb242748-1a45-47a8-a647-eb1b9b000817-3
Predecessor: bb242748-1a45-47a8-a647-eb1b9b000817-2
Phase: in-progress
Assignment: Complete the full accepted WM-16 source contract after coordinator assessment found concrete remaining gaps at 99c4c06 despite the narrow review acceptance. Reproduce and repair the attached source gaps, preserve valid first-stage evidence, expand required regressions and user documentation, and obtain substantive independent assessment/review of the coherent final implementation against the WHOLE accepted plan. Commission judgment for the failed source-completeness assumption. Tests must run meaningfully under managed ambient context; fixtures may isolate their own environments without weakening runtime guards. Run method checks and full runtime suite once settled. Commit source, plan, evidence and returned record.
Observation:
  - first-use checkpoint, strict notes, inherited context and documentation repairs implemented
Execution observations:
  - focused checks, method check and 350-test full runtime suite pass under managed ambient context
Decisions:
  - retain the assessor-approved small shared context resolver
Evidence:
  - runtime/checks; docs/plans/WM-16.md; docs/evidence/WM-16-source.md
Continuation:
  - obtain independent coherent source and fresh-reader review
Checkpoint complete: bb242748-1a45-47a8-a647-eb1b9b000817-3

### Advance history
#### Previous complete advance
Invocation: bb242748-1a45-47a8-a647-eb1b9b000817
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: bb242748-1a45-47a8-a647-eb1b9b000817-4
Predecessor: bb242748-1a45-47a8-a647-eb1b9b000817-3
Phase: returned
Assignment: Complete the full accepted WM-16 source contract after coordinator assessment found concrete remaining gaps at 99c4c06 despite the narrow review acceptance. Reproduce and repair the attached source gaps, preserve valid first-stage evidence, expand required regressions and user documentation, and obtain substantive independent assessment/review of the coherent final implementation against the WHOLE accepted plan. Commission judgment for the failed source-completeness assumption. Tests must run meaningfully under managed ambient context; fixtures may isolate their own environments without weakening runtime guards. Run method checks and full runtime suite once settled. Commit source, plan, evidence and returned record.
Observation:
  - full WM-16 source contract implemented and documentation reconciled; lifecycle, integration and delivery remain excluded
Execution observations:
  - method check and 351-test stage-role full runtime suite pass; final managed re-review accepted
Decisions:
  - source stage returns continue because immutable endpoint still requires separate lifecycle qualification, integration and delivery
Evidence:
  - docs/plans/WM-16.md
  - docs/evidence/WM-16-source.md
  - runtime/checks
  - managed assessment and review artifacts under this invocation
Continuation:
  - coordinator must select the separately authorized live candidate lifecycle qualification, convergence or delivery stage
Checkpoint complete: bb242748-1a45-47a8-a647-eb1b9b000817-4

### Advance history
#### Previous complete advance
Invocation: 827e3667-8989-40d2-a932-22149d2d7900
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 827e3667-8989-40d2-a932-22149d2d7900-1
Predecessor: bb242748-1a45-47a8-a647-eb1b9b000817-4
Phase: prepared
Assignment: Qualify the complete WM-16 lifecycle using fresh Codex and Claude invoking sessions on separate disposable projects with installed candidate runtime and skill snapshots and the unchanged configured routes. Reuse the simple REPORT-1 diagnostic fixture design and existing qualification infrastructure. Give fresh callers only the natural named-unit skill invocation with any expressly narrower endpoint, not prewritten runtime requests or protocol coaching. Both must reach verified fixture shipping with prepared checkpoints before effects, all delegated reviews registered as managed workers, zero checkpoint-format or stale-identity submission retries, correct stage boundaries and receipt assessment, committed stage-owned record changes, and useful status while work runs. Also cover bare inspection, planning-only execution, and fresh continuation in the same workspace after interrupting only the invoking caller while the stage/supervisor survive. Retain failed setup and qualification attempts honestly; do not weaken acceptance, bypass guards, change operator config, add work deadlines or substitute routes. Before trials ensure candidate managed instructions include the explicitly required sequence returned checkpoint, necessary scoped commits, then submit (the prior adapter prompt emphasized submit without naming the commit step); if genuinely missing, repair the owning skill/prompt, focused-check/review it and freeze a new candidate. Bounded source or documentation repairs motivated by qualification are authorized with appropriate tests and independent review, followed by fresh relevant trials; maintain source pin/byte identity for each trial. Test caller sessions are deliberately independent fixture coordinators, not delegated workers: start them via the qualified harness tooling in private candidate profiles with ambient runtime role/invocation removed only for those isolated test callers. Ordinary assessment/review still uses managed dispatch. Use previously qualified caller pairs Codex gpt-5.6-terra/high and Claude claude-opus-5/high for the required two-harness trial; preserve real configured stage/worker routes and permissions. Retain requested and exposed served settings separately. Commission independent acceptance of qualification evidence against every criterion and repair gaps. Keep durable useful transcripts/excerpts, requests, routes, receipts, ordering observations and limits in a linked WM16 evidence directory; source-stage evidence is reused, not misrepresented as live evidence.
Observation:
  - Reconciled candidate source d894897, clean worktree, current returned predecessor bb242748-1a45-47a8-a647-eb1b9b000817-4, and source-only evidence; no candidate lifecycle qualification, integration, Babbie placement, or delivery is yet evidenced.
Execution observations:
  - Live managed stage 827e3667-8989-40d2-a932-22149d2d7900 under run 2052d201-78c0-416a-8725-c4e084bece54 passed bridge verify and control-socket preflight; global writer visibility is unavailable and no conflicting managed handle is known.
Decisions:
  - Use the accepted REPORT-1-style disposable fixture pattern, private candidate profiles, and unchanged supplied routes; the fixture callers are independent coordinators while ordinary assessment remains managed dispatch.
Evidence:
  - docs/plans/WM-16.md
  - docs/evidence/WM-16-source.md
  - runtime/checks/qualification.md
  - /var/tmp/wm16-coordinator-HSTyth/accepted-plan.md
Continuation:
  - Run the bounded WM-16 candidate lifecycle qualification and independently assess its complete evidence; stop before source integration or real-target shipment.
Checkpoint complete: 827e3667-8989-40d2-a932-22149d2d7900-1

### Advance history
#### Previous complete advance
Invocation: 827e3667-8989-40d2-a932-22149d2d7900
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 827e3667-8989-40d2-a932-22149d2d7900-2
Predecessor: 827e3667-8989-40d2-a932-22149d2d7900-1
Phase: in-progress
Assignment: Qualify the complete WM-16 lifecycle using fresh Codex and Claude invoking sessions on separate disposable projects with installed candidate runtime and skill snapshots and the unchanged configured routes. Reuse the simple REPORT-1 diagnostic fixture design and existing qualification infrastructure. Give fresh callers only the natural named-unit skill invocation with any expressly narrower endpoint, not prewritten runtime requests or protocol coaching. Both must reach verified fixture shipping with prepared checkpoints before effects, all delegated reviews registered as managed workers, zero checkpoint-format or stale-identity submission retries, correct stage boundaries and receipt assessment, committed stage-owned record changes, and useful status while work runs. Also cover bare inspection, planning-only execution, and fresh continuation in the same workspace after interrupting only the invoking caller while the stage/supervisor survive. Retain failed setup and qualification attempts honestly; do not weaken acceptance, bypass guards, change operator config, add work deadlines or substitute routes. Before trials ensure candidate managed instructions include the explicitly required sequence returned checkpoint, necessary scoped commits, then submit (the prior adapter prompt emphasized submit without naming the commit step); if genuinely missing, repair the owning skill/prompt, focused-check/review it and freeze a new candidate. Bounded source or documentation repairs motivated by qualification are authorized with appropriate tests and independent review, followed by fresh relevant trials; maintain source pin/byte identity for each trial. Test caller sessions are deliberately independent fixture coordinators, not delegated workers: start them via the qualified harness tooling in private candidate profiles with ambient runtime role/invocation removed only for those isolated test callers. Ordinary assessment/review still uses managed dispatch. Use previously qualified caller pairs Codex gpt-5.6-terra/high and Claude claude-opus-5/high for the required two-harness trial; preserve real configured stage/worker routes and permissions. Retain requested and exposed served settings separately. Commission independent acceptance of qualification evidence against every criterion and repair gaps. Keep durable useful transcripts/excerpts, requests, routes, receipts, ordering observations and limits in a linked WM16 evidence directory; source-stage evidence is reused, not misrepresented as live evidence.
Observation:
  - Candidate d894897 retains the source-stage acceptance evidence; direct inspection of the managed-stage guidance confirms the required returned-checkpoint, necessary scoped-commit, then submit ordering, so no pre-trial source repair is warranted.
Execution observations:
  - Prepared checkpoint 827e3667-8989-40d2-a932-22149d2d7900-1 was read back. Qualification will now create task-private candidate snapshots and disposable REPORT-1 fixtures; no source integration or real-target shipment is authorized.
Decisions:
  - The simplest sufficient qualification is two fresh full journeys on separate fixture copies plus focused bare, planning-only, and caller-interruption cases, reusing the existing REPORT-1 fixture rather than constructing a new matrix.
Evidence:
  - methodologies/superpowers/skills/weforge-run/SKILL.md
  - runtime/checks/qualification.md
  - /var/tmp/wf-trial-n_yjig86/project
  - d894897
Continuation:
  - Execute and retain the selected fresh qualification cases, then dispatch an independent managed evidence acceptance assessment.
Checkpoint complete: 827e3667-8989-40d2-a932-22149d2d7900-2

### Advance history
#### Previous complete advance
Invocation: 827e3667-8989-40d2-a932-22149d2d7900
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 827e3667-8989-40d2-a932-22149d2d7900-3
Predecessor: 827e3667-8989-40d2-a932-22149d2d7900-2
Phase: returned
Assignment: Qualify the complete WM-16 lifecycle using fresh Codex and Claude invoking sessions on separate disposable projects with installed candidate runtime and skill snapshots and the unchanged configured routes. Reuse the simple REPORT-1 diagnostic fixture design and existing qualification infrastructure. Give fresh callers only the natural named-unit skill invocation with any expressly narrower endpoint, not prewritten runtime requests or protocol coaching. Both must reach verified fixture shipping with prepared checkpoints before effects, all delegated reviews registered as managed workers, zero checkpoint-format or stale-identity submission retries, correct stage boundaries and receipt assessment, committed stage-owned record changes, and useful status while work runs. Also cover bare inspection, planning-only execution, and fresh continuation in the same workspace after interrupting only the invoking caller while the stage/supervisor survive. Retain failed setup and qualification attempts honestly; do not weaken acceptance, bypass guards, change operator config, add work deadlines or substitute routes. Before trials ensure candidate managed instructions include the explicitly required sequence returned checkpoint, necessary scoped commits, then submit (the prior adapter prompt emphasized submit without naming the commit step); if genuinely missing, repair the owning skill/prompt, focused-check/review it and freeze a new candidate. Bounded source or documentation repairs motivated by qualification are authorized with appropriate tests and independent review, followed by fresh relevant trials; maintain source pin/byte identity for each trial. Test caller sessions are deliberately independent fixture coordinators, not delegated workers: start them via the qualified harness tooling in private candidate profiles with ambient runtime role/invocation removed only for those isolated test callers. Ordinary assessment/review still uses managed dispatch. Use previously qualified caller pairs Codex gpt-5.6-terra/high and Claude claude-opus-5/high for the required two-harness trial; preserve real configured stage/worker routes and permissions. Retain requested and exposed served settings separately. Commission independent acceptance of qualification evidence against every criterion and repair gaps. Keep durable useful transcripts/excerpts, requests, routes, receipts, ordering observations and limits in a linked WM16 evidence directory; source-stage evidence is reused, not misrepresented as live evidence.
Observation:
  - Frozen candidate 8b0ddb67 was assessed through separate fresh Codex and Claude REPORT-1 callers; the Claude implementation transcript commits 437c36d before returned checkpoint 25cf6c64-3765-444c-9893-45ff1daadf22-3 and leaves docs/roadmap.md dirty at return.
Execution observations:
  - Repaired both adapter prompts to name returned-readback, necessary scoped commits, then submit; ran focused boundary and adapter suites; froze the reviewed candidate and retained setup, interruption, continuation and receipt artifacts.
Decisions:
  - Independent managed acceptance worker 1da521cd-203f-4441-bbd5-8ec15e51a6e3 returned NOT ACCEPTED; later fixture integration cannot erase the ordering breach, and this stage stops before a new repair/retrial cycle.
Evidence:
  - docs/evidence/WM-16-qualification.md
  - /var/tmp/wm16-prompt-repair-review-output/result.json
  - /var/tmp/wm16-final-assessment-output/result.json
  - python3 -m unittest discover -s runtime/checks -p test_method_boundary.py: 53 passed
  - python3 -m unittest discover -s runtime/checks -p test_adapters.py: 79 passed
Continuation:
  - A separate authorized qualification stage must decide on an instruction or enforceable guard repair, freeze new exact bytes, and rerun paired fresh lifecycles plus bare inspection, planning-only and caller-interruption continuation; no source integration or Babbie shipment occurred here.
Checkpoint complete: 827e3667-8989-40d2-a932-22149d2d7900-3

### Advance history
#### Previous complete advance
Invocation: fefdac5c-acdd-422e-8233-f8ba14745495
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: fefdac5c-acdd-422e-8233-f8ba14745495-1
Predecessor: 827e3667-8989-40d2-a932-22149d2d7900-3
Phase: prepared
Assignment: Finish the WM-16 candidate qualification contract after the e130181 failed trial. First reconcile prior fixture caller/stage state and preserve all failures. Both old fixture discoveries now show fulfilled with no barriers; these later successes do not erase the ordering lapse. Use the PREPARED clean fixture repos in clean-fixtures, with baseline-evidence.json proving fresh main-only/no-remote/clean state. Do not clone old fixtures or copy their .git; candidate profile/path configuration is committed on main before launching. Correct the demonstrated instruction ambiguity without inventing enforcement: explicitly state that the returned checkpoint/owning-record changes are stage-owned changes that MUST be committed before submit, even when code was committed earlier, and verify with git status; retain scoped commits and read-only compatible submit, no automatic Git commits or new cleanliness guard. The wording necessary scoped commits was still skipped in the trial. Put the explicit requirement in both adapter stage prompts and corresponding method runtime guidance as appropriate, run focused checks and independent scoped review, then freeze one new exact candidate snapshot and private profile per harness. Launch fresh Codex gpt-5.6-terra/high and Claude claude-opus-5/high caller sessions with only natural named-unit invocation; do not coach their runtime bookkeeping. Use actual cwd=fixture and independently installed candidate skills/runtime and upstream integration. Do not start duplicate callers while the first still coordinates; wait for its durable result or explicit planned interruption. Run the full Codex and Claude lifecycle to verified fixture delivery, checking all prepared-before-effect ordering, registered reviews, no format/stale-identity submission retries, stage boundaries, receipt assessment, stage-owned returned-record commits and useful progress. For Codex interrupt only its caller after first stage becomes active; verify supervisor/stage survival and wait/reconcile before launching a fresh same-workspace named continuation. Complete bare inspection (read-only, no registration/files changed) and planning-only new-run endpoint (no implementation/delivery) using the separate prepared fixtures and fresh agent sessions, regardless of paired-case success. Retain prompts, exact revisions/digests/profile manifests, transcripts/excerpts, route/worker/receipt ordering and delivered-byte/behavior readback in durable linked evidence. Run method and full runtime checks on any settled source changes as appropriate. Commission independent qualification acceptance of ALL criteria, respond to concrete findings, and do not treat incomplete cases as inherent blockers. When a failure has a concrete authorized repair, repair and rerun fresh affected cases; retain old failures. If a repeated behavior fails despite clear instructions and no justified changed action remains, record a precise real qualification blocker, but finish independent cases before returning.
Observation:
  - Prepared invocation, record digest, clean worktree and live control socket reconciled before qualification effects.
Execution observations:
  - Direct orchestrate WM-16 qualification-recovery controller under runner invocation fefdac5c-acdd-422e-8233-f8ba14745495.
Decisions:
  - Assignment excludes integration, publication, Babbie placement and operator configuration.
Evidence:
  - docs/plans/WM-16.md
  - docs/evidence/WM-16-qualification.md
  - /var/tmp/wm16-coordinator-HSTyth/accepted-plan.md
Continuation:
  - Inspect candidate source and retained failed-trial evidence, then repair and qualify all paired and ancillary cases.
Checkpoint complete: fefdac5c-acdd-422e-8233-f8ba14745495-1

### Advance history
#### Previous complete advance
Invocation: fefdac5c-acdd-422e-8233-f8ba14745495
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: fefdac5c-acdd-422e-8233-f8ba14745495-2
Predecessor: fefdac5c-acdd-422e-8233-f8ba14745495-1
Phase: in-progress
Assignment: Finish the WM-16 candidate qualification contract after the e130181 failed trial. First reconcile prior fixture caller/stage state and preserve all failures. Both old fixture discoveries now show fulfilled with no barriers; these later successes do not erase the ordering lapse. Use the PREPARED clean fixture repos in clean-fixtures, with baseline-evidence.json proving fresh main-only/no-remote/clean state. Do not clone old fixtures or copy their .git; candidate profile/path configuration is committed on main before launching. Correct the demonstrated instruction ambiguity without inventing enforcement: explicitly state that the returned checkpoint/owning-record changes are stage-owned changes that MUST be committed before submit, even when code was committed earlier, and verify with git status; retain scoped commits and read-only compatible submit, no automatic Git commits or new cleanliness guard. The wording necessary scoped commits was still skipped in the trial. Put the explicit requirement in both adapter stage prompts and corresponding method runtime guidance as appropriate, run focused checks and independent scoped review, then freeze one new exact candidate snapshot and private profile per harness. Launch fresh Codex gpt-5.6-terra/high and Claude claude-opus-5/high caller sessions with only natural named-unit invocation; do not coach their runtime bookkeeping. Use actual cwd=fixture and independently installed candidate skills/runtime and upstream integration. Do not start duplicate callers while the first still coordinates; wait for its durable result or explicit planned interruption. Run the full Codex and Claude lifecycle to verified fixture delivery, checking all prepared-before-effect ordering, registered reviews, no format/stale-identity submission retries, stage boundaries, receipt assessment, stage-owned returned-record commits and useful progress. For Codex interrupt only its caller after first stage becomes active; verify supervisor/stage survival and wait/reconcile before launching a fresh same-workspace named continuation. Complete bare inspection (read-only, no registration/files changed) and planning-only new-run endpoint (no implementation/delivery) using the separate prepared fixtures and fresh agent sessions, regardless of paired-case success. Retain prompts, exact revisions/digests/profile manifests, transcripts/excerpts, route/worker/receipt ordering and delivered-byte/behavior readback in durable linked evidence. Run method and full runtime checks on any settled source changes as appropriate. Commission independent qualification acceptance of ALL criteria, respond to concrete findings, and do not treat incomplete cases as inherent blockers. When a failure has a concrete authorized repair, repair and rerun fresh affected cases; retain old failures. If a repeated behavior fails despite clear instructions and no justified changed action remains, record a precise real qualification blocker, but finish independent cases before returning.
Observation:
  - Prior qualification failure showed the earlier commit wording was not sufficiently explicit.
Execution observations:
  - Repaired both lifecycle adapter prompts and runtime guidance to require committing returned owning-record changes before submit.
Decisions:
  - Retained the read-only submit contract and avoided automatic commits or a new cleanliness guard.
Evidence:
  - harnesses/codex/lifecycle.py
  - harnesses/claude/lifecycle.py
  - methodologies/superpowers/skills/weforge-superpowers/references/runtime.md
  - runtime/checks/test_method_boundary.py
Continuation:
  - Run focused boundary checks, commission managed scoped review, then freeze exact candidate bytes and conduct live fixture cases.
Checkpoint complete: fefdac5c-acdd-422e-8233-f8ba14745495-2

### Advance history
#### Previous complete advance
Invocation: fefdac5c-acdd-422e-8233-f8ba14745495
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: fefdac5c-acdd-422e-8233-f8ba14745495-3
Predecessor: fefdac5c-acdd-422e-8233-f8ba14745495-2
Phase: returned
Assignment: Finish the WM-16 candidate qualification contract after the e130181 failed trial. First reconcile prior fixture caller/stage state and preserve all failures. Both old fixture discoveries now show fulfilled with no barriers; these later successes do not erase the ordering lapse. Use the PREPARED clean fixture repos in clean-fixtures, with baseline-evidence.json proving fresh main-only/no-remote/clean state. Do not clone old fixtures or copy their .git; candidate profile/path configuration is committed on main before launching. Correct the demonstrated instruction ambiguity without inventing enforcement: explicitly state that the returned checkpoint/owning-record changes are stage-owned changes that MUST be committed before submit, even when code was committed earlier, and verify with git status; retain scoped commits and read-only compatible submit, no automatic Git commits or new cleanliness guard. The wording necessary scoped commits was still skipped in the trial. Put the explicit requirement in both adapter stage prompts and corresponding method runtime guidance as appropriate, run focused checks and independent scoped review, then freeze one new exact candidate snapshot and private profile per harness. Launch fresh Codex gpt-5.6-terra/high and Claude claude-opus-5/high caller sessions with only natural named-unit invocation; do not coach their runtime bookkeeping. Use actual cwd=fixture and independently installed candidate skills/runtime and upstream integration. Do not start duplicate callers while the first still coordinates; wait for its durable result or explicit planned interruption. Run the full Codex and Claude lifecycle to verified fixture delivery, checking all prepared-before-effect ordering, registered reviews, no format/stale-identity submission retries, stage boundaries, receipt assessment, stage-owned returned-record commits and useful progress. For Codex interrupt only its caller after first stage becomes active; verify supervisor/stage survival and wait/reconcile before launching a fresh same-workspace named continuation. Complete bare inspection (read-only, no registration/files changed) and planning-only new-run endpoint (no implementation/delivery) using the separate prepared fixtures and fresh agent sessions, regardless of paired-case success. Retain prompts, exact revisions/digests/profile manifests, transcripts/excerpts, route/worker/receipt ordering and delivered-byte/behavior readback in durable linked evidence. Run method and full runtime checks on any settled source changes as appropriate. Commission independent qualification acceptance of ALL criteria, respond to concrete findings, and do not treat incomplete cases as inherent blockers. When a failure has a concrete authorized repair, repair and rerun fresh affected cases; retain old failures. If a repeated behavior fails despite clear instructions and no justified changed action remains, record a precise real qualification blocker, but finish independent cases before returning.
Observation:
  - Codex fresh lifecycle, caller interruption, supervisor survival, same-workspace continuation, review, integration and fixture delivery are retained; fresh Claude launch created no fixture run.
Execution observations:
  - Candidate b2ced91 repair, focused/full runtime checks, method checks, managed scoped review and fresh fixture profile configuration completed.
Decisions:
  - Qualification is not accepted: Claude lifecycle and independent bare/planning cases remain unexecuted after an observed Claude caller launch failure.
Evidence:
  - docs/evidence/WM-16-qualification.md
  - /var/tmp/wm16-recovery-b2ced91/evidence/candidate.tree.sha256
  - /var/tmp/wm16-stage-review.wohpgE/output/result.json
  - /var/tmp/wm16-coordinator-HSTyth/clean-fixtures/codex/.git/weforge/runs/record-6a17656d764b8e1930354f34-01ab6598fe790444/2eca0de8-753b-43a9-8e38-91fc4aa61666/journal/00000006.json
Continuation:
  - Return blocked qualification evidence to the invoking coordinator; a later selected stage must finish fresh Claude, bare-inspection and planning-only cases before converge or ship.
Checkpoint complete: fefdac5c-acdd-422e-8233-f8ba14745495-3

### Advance history
#### Previous complete advance
Invocation: 1dc3ad81-a400-4442-8d0f-1ae11a7a76ec
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 1dc3ad81-a400-4442-8d0f-1ae11a7a76ec-1
Predecessor: fefdac5c-acdd-422e-8233-f8ba14745495-3
Phase: prepared
Assignment: Complete three remaining candidate b2ced91 cases: (1) fresh Claude /weforge-run REPORT-1 through verified fixture shipping in clean-fixtures/claude; (2) fresh bare skill invocation in clean-fixtures/bare proving read-only inspection with no registration/file changes; (3) fresh named Run with explicitly planning-only endpoint in clean-fixtures/planning, proving fulfilled plan/record endpoint with no implementation or release. Candidate paths and fixtures are already prepared and clean. Preserve accepted Codex b2ced91 interruption/continuation/shipping evidence without rerunning it. The Claude launch failure was SETUP: prior stage overwrote HOME and omitted WEFORGE_ROUTING_CONFIG. Its full stdout contained a normal Claude result explaining the missing menu, NOT an unexplained crash. Reconcile this factual correction in evidence. For ALL test caller environments preserve real HOME, remove only WEFORGE_ROLE and WEFORGE_INVOCATION, set WEFORGE_ROUTING_CONFIG=/var/lib/orca/.config/weforge/routing.json, prepend /var/tmp/wm16-recovery-b2ced91/candidate/bin to PATH, use cwd of the exact fixture. Claude additionally sets CLAUDE_CONFIG_DIR=/var/tmp/wm16-recovery-b2ced91/claude-home; Codex uses CODEX_HOME=/var/tmp/wm16-recovery-b2ced91/codex-home. Do not repurpose HOME. Root has verified menu digest 2cb43154...eadf6 under this exact Claude environment. Use fresh caller session IDs, capture stdout/stderr and final exit/result to task-owned files from the outset. Claude launch is claude --print --model claude-opus-5 --effort high --session-id UUID --output-format stream-json --verbose --permission-mode bypassPermissions with ONLY natural skill prompt. Codex uses existing qualified gpt-5.6-terra/high config and full-access/approval-never as already authorized, natural prompts only. Run bare/planning cases first (Codex suffices), then Claude shipping; one failure does not block independent other fixtures. Wait for actual caller result/durable stage receipts; do not launch a duplicate caller while a prior one remains active. Do not stop merely because a run directory is absent: read the captured caller result and fix a demonstrated setup defect within existing authority. No operator config mutation, source behavior edits or route substitution is needed for this diagnosed issue. Audit all fixture receipts/logs for prepared-before-effects, managed reviewers, zero checkpoint-format/stale-identity retries, correct stage boundaries/receipt assessment, committed returned records, useful progress and exact delivered bytes/behavior. Independently assess the COMPLETE accepted-plan qualification criteria through managed dispatch. Retain prior failures and limits, preserve exact candidate-byte provenance, and retain sufficient durable excerpts/artifacts in repository evidence so temporary paths are not the sole proof. Correct current plan/roadmap qualification status based on evidence, commit all stage-owned changes after returned readback.
Observation:
  - WM-16 candidate b2ced91 qualification stage is prepared from the supplied returned checkpoint; worktree is clean at the observed roadmap digest.
Execution observations:
  - Fresh managed invocation verified as live; no fixture effects or caller handles started.
Decisions:
  - none outstanding
Evidence:
  - docs/plans/WM-16.md
  - docs/evidence/WM-16-qualification.md
  - /var/tmp/wm16-recovery-b2ced91/evidence/candidate.tree.sha256
Continuation:
  - Execute the three supplied independent fixture cases, then assess evidence and return at the recorded condition.
Checkpoint complete: 1dc3ad81-a400-4442-8d0f-1ae11a7a76ec-1

### Advance history
#### Previous complete advance
Invocation: 1dc3ad81-a400-4442-8d0f-1ae11a7a76ec
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 1dc3ad81-a400-4442-8d0f-1ae11a7a76ec-2
Predecessor: 1dc3ad81-a400-4442-8d0f-1ae11a7a76ec-1
Phase: in-progress
Assignment: Complete three remaining candidate b2ced91 cases: (1) fresh Claude /weforge-run REPORT-1 through verified fixture shipping in clean-fixtures/claude; (2) fresh bare skill invocation in clean-fixtures/bare proving read-only inspection with no registration/file changes; (3) fresh named Run with explicitly planning-only endpoint in clean-fixtures/planning, proving fulfilled plan/record endpoint with no implementation or release. Candidate paths and fixtures are already prepared and clean. Preserve accepted Codex b2ced91 interruption/continuation/shipping evidence without rerunning it. The Claude launch failure was SETUP: prior stage overwrote HOME and omitted WEFORGE_ROUTING_CONFIG. Its full stdout contained a normal Claude result explaining the missing menu, NOT an unexplained crash. Reconcile this factual correction in evidence. For ALL test caller environments preserve real HOME, remove only WEFORGE_ROLE and WEFORGE_INVOCATION, set WEFORGE_ROUTING_CONFIG=/var/lib/orca/.config/weforge/routing.json, prepend /var/tmp/wm16-recovery-b2ced91/candidate/bin to PATH, use cwd of the exact fixture. Claude additionally sets CLAUDE_CONFIG_DIR=/var/tmp/wm16-recovery-b2ced91/claude-home; Codex uses CODEX_HOME=/var/tmp/wm16-recovery-b2ced91/codex-home. Do not repurpose HOME. Root has verified menu digest 2cb43154...eadf6 under this exact Claude environment. Use fresh caller session IDs, capture stdout/stderr and final exit/result to task-owned files from the outset. Claude launch is claude --print --model claude-opus-5 --effort high --session-id UUID --output-format stream-json --verbose --permission-mode bypassPermissions with ONLY natural skill prompt. Codex uses existing qualified gpt-5.6-terra/high config and full-access/approval-never as already authorized, natural prompts only. Run bare/planning cases first (Codex suffices), then Claude shipping; one failure does not block independent other fixtures. Wait for actual caller result/durable stage receipts; do not launch a duplicate caller while a prior one remains active. Do not stop merely because a run directory is absent: read the captured caller result and fix a demonstrated setup defect within existing authority. No operator config mutation, source behavior edits or route substitution is needed for this diagnosed issue. Audit all fixture receipts/logs for prepared-before-effects, managed reviewers, zero checkpoint-format/stale-identity retries, correct stage boundaries/receipt assessment, committed returned records, useful progress and exact delivered bytes/behavior. Independently assess the COMPLETE accepted-plan qualification criteria through managed dispatch. Retain prior failures and limits, preserve exact candidate-byte provenance, and retain sufficient durable excerpts/artifacts in repository evidence so temporary paths are not the sole proof. Correct current plan/roadmap qualification status based on evidence, commit all stage-owned changes after returned readback.
Observation:
  - Bare Codex discovery completed read-only with no registration or fixture changes; planning Codex Run completed its explicit planning-only endpoint as fulfilled with committed roadmap-only evidence and no implementation/release effects.
Execution observations:
  - Independent bare caller settled exit 0; planning caller settled exit 0 with run 0c7ece8d-dd35-46de-b513-e85d1cf5cb3f, receipt 4, no barriers. Fresh corrected Claude shipping caller is the sole remaining case.
Decisions:
  - The prior Claude failure is retained as setup-only: captured output explained missing routing under overwritten HOME; no source or operator correction is needed.
Evidence:
  - /var/tmp/wm16-recovery-b2ced91/evidence/callers/bare-codex.last-message.md
  - /var/tmp/wm16-recovery-b2ced91/evidence/callers/planning-codex.last-message.md
  - /var/tmp/wm16-coordinator-HSTyth/clean-fixtures/planning/.git/weforge/runs/record-6a17656d764b8e1930354f34-01ab6598fe790444/0c7ece8d-dd35-46de-b513-e85d1cf5cb3f/journal/00000004.json
Continuation:
  - Launch and reconcile the fresh Claude /weforge-run REPORT-1 through verified fixture shipping, then assess all three cases and update durable evidence.
Checkpoint complete: 1dc3ad81-a400-4442-8d0f-1ae11a7a76ec-2

### Advance history
#### Previous complete advance
Invocation: 1dc3ad81-a400-4442-8d0f-1ae11a7a76ec
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 1dc3ad81-a400-4442-8d0f-1ae11a7a76ec-3
Predecessor: 1dc3ad81-a400-4442-8d0f-1ae11a7a76ec-2
Phase: returned
Assignment: Complete three remaining candidate b2ced91 cases: (1) fresh Claude /weforge-run REPORT-1 through verified fixture shipping in clean-fixtures/claude; (2) fresh bare skill invocation in clean-fixtures/bare proving read-only inspection with no registration/file changes; (3) fresh named Run with explicitly planning-only endpoint in clean-fixtures/planning, proving fulfilled plan/record endpoint with no implementation or release. Candidate paths and fixtures are already prepared and clean. Preserve accepted Codex b2ced91 interruption/continuation/shipping evidence without rerunning it. The Claude launch failure was SETUP: prior stage overwrote HOME and omitted WEFORGE_ROUTING_CONFIG. Its full stdout contained a normal Claude result explaining the missing menu, NOT an unexplained crash. Reconcile this factual correction in evidence. For ALL test caller environments preserve real HOME, remove only WEFORGE_ROLE and WEFORGE_INVOCATION, set WEFORGE_ROUTING_CONFIG=/var/lib/orca/.config/weforge/routing.json, prepend /var/tmp/wm16-recovery-b2ced91/candidate/bin to PATH, use cwd of the exact fixture. Claude additionally sets CLAUDE_CONFIG_DIR=/var/tmp/wm16-recovery-b2ced91/claude-home; Codex uses CODEX_HOME=/var/tmp/wm16-recovery-b2ced91/codex-home. Do not repurpose HOME. Root has verified menu digest 2cb43154...eadf6 under this exact Claude environment. Use fresh caller session IDs, capture stdout/stderr and final exit/result to task-owned files from the outset. Claude launch is claude --print --model claude-opus-5 --effort high --session-id UUID --output-format stream-json --verbose --permission-mode bypassPermissions with ONLY natural skill prompt. Codex uses existing qualified gpt-5.6-terra/high config and full-access/approval-never as already authorized, natural prompts only. Run bare/planning cases first (Codex suffices), then Claude shipping; one failure does not block independent other fixtures. Wait for actual caller result/durable stage receipts; do not launch a duplicate caller while a prior one remains active. Do not stop merely because a run directory is absent: read the captured caller result and fix a demonstrated setup defect within existing authority. No operator config mutation, source behavior edits or route substitution is needed for this diagnosed issue. Audit all fixture receipts/logs for prepared-before-effects, managed reviewers, zero checkpoint-format/stale-identity retries, correct stage boundaries/receipt assessment, committed returned records, useful progress and exact delivered bytes/behavior. Independently assess the COMPLETE accepted-plan qualification criteria through managed dispatch. Retain prior failures and limits, preserve exact candidate-byte provenance, and retain sufficient durable excerpts/artifacts in repository evidence so temporary paths are not the sole proof. Correct current plan/roadmap qualification status based on evidence, commit all stage-owned changes after returned readback.
Observation:
  - All three supplied candidate b2ced91 cases completed: bare Codex was read-only with no registration; planning-only Codex Run fulfilled its narrow endpoint without implementation/release; corrected Claude Run fulfilled fixture shipping with managed review and exact delivery bytes.
Execution observations:
  - Fresh Claude Run d1d45f5d-fad7-453d-87db-538972d7837e settled with receipts 2, 4 and 6, no barriers or unsettled attempts. Independent managed assessor b5272ebe-9ad3-41b6-a603-0943d680468f completed exit 0 and found one blocking ordering failure.
Decisions:
  - Qualification remains not accepted: Claude delivery invocation 8f7f37ca-3dea-4305-80fd-02340712bc6e submitted its returned checkpoint while docs/roadmap.md was dirty, then committed it afterward as 135b420. No source or prompt repair is authorized in this stage.
Evidence:
  - docs/evidence/WM-16-qualification-20260919.md
  - docs/evidence/WM-16-qualification.md
  - docs/plans/WM-16.md
  - /var/tmp/wm16-recovery-b2ced91/evidence/qualification-assessment-20260919/result.json
  - /var/tmp/wm16-recovery-b2ced91/evidence/callers/claude-shipping.stdout.jsonl
Continuation:
  - continue to the invoking coordinator: select a separately authorized qualification recovery with an enforceable or demonstrably successful commit-order repair; do not converge or ship while qualification remains unaccepted.
Checkpoint complete: 1dc3ad81-a400-4442-8d0f-1ae11a7a76ec-3

### Advance history
#### Previous complete advance
Invocation: b4d0e167-5112-4ee1-9a55-ae3d750e5fb3
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: b4d0e167-5112-4ee1-9a55-ae3d750e5fb3-1
Predecessor: 1dc3ad81-a400-4442-8d0f-1ae11a7a76ec-3
Phase: prepared
Assignment: Root inspected Claude shipping invocation 8f7f37ca-3dea-4305-80fd-02340712bc6e stdout.log directly. Lines 8-18 show its routed CODEX stage loaded /var/lib/orca/.codex/skills/ship and runtime reference (OLD installed version), tried a nonexistent bridge, then old bridge lacking checkpoint. Line 20 rejects string notes before line 22 uses arrays. This is additional failed acceptance evidence beyond dirty return: the purported candidate-only lifecycle was actually MIXED PROFILES. Claude caller env had CLAUDE_CONFIG_DIR but NOT candidate CODEX_HOME for routed Codex stages. Correct both variables together for the fresh caller and all descendants: CODEX_HOME=/var/tmp/wm16-recovery-b2ced91/codex-home AND CLAUDE_CONFIG_DIR=/var/tmp/wm16-recovery-b2ced91/claude-home. Preserve real HOME and explicit WEFORGE_ROUTING_CONFIG=/var/lib/orca/.config/weforge/routing.json; prepend candidate bin; remove ambient WEFORGE_ROLE/WEFORGE_INVOCATION only for independent disposable caller. Preserve original models/effort/permissions and route menu. Prepare ONE fresh Claude fixture from original seed adcd583 tracked files in /var/tmp/wf-trial-n_yjig86/project into new git init main (not clone, no old run state), as root did clean-fixtures baselines. Configure both candidate profiles in fixture-native candidate-profile docs and AGENTS pointer; add fixture trust only in private profile if required. Verify candidate profile skills byte equality and paths pre-launch. Launch fresh Claude opus-5/high with natural /weforge-run REPORT-1 only, capture output from outset, let configured routing pick stage models/effort. All launched harnesses must load the candidate skill set; inspect actual transcripts for provenance, not merely the manifest. Wait for final receipts and audit ALL user criteria, including no malformed checkpoint/notes or stale-identity retries, prepared before effects, managed reviews, stage boundaries, returned readback THEN scoped commit/status THEN submit. Do not count caller-after-return commits as stage success. Retain this mixed-profile failure and correct prior assessment that falsely established full candidate provenance; candidate files matching manifest was insufficient to establish files loaded. Preserve valid Codex interruption/shipping, bare and planning evidence without repetition. Independently assess corrected lifecycle and README fresh-reader walkthrough if not already evidenced, through managed dispatch. No new submit Git guard or code edits are justified before testing the fully installed candidate. If genuinely new source defect emerges, report exact evidence for next stage. Reconcile source evidence/plan/roadmap, including that recovery is already authorized by user endpoint (no separately-authorized prerequisite), and distinguish unit-wide scope from old stage exclusions. Retain durable concise evidence excerpts/tables in repository, with detailed local logs supplemental. Write returned checkpoint, commit all stage-owned record/evidence changes, verify clean scoped state, then submit.
Observation:
  - Prepared from supplied invocation; source behavior changes, integration, publication and Babbie delivery are excluded.
Execution observations:
  - No assignment effects performed before this checkpoint; managed runner identities and control socket adopted from invocation.
Decisions:
  - No new decision requested; recovery is authorized by the supplied endpoint.
Evidence:
  - docs/roadmap.md; supplied invocation and retained WM-16 qualification evidence will be reconciled.
Continuation:
  - Execute the exact candidate in both harness profiles, then independently assess the fresh Claude lifecycle and return at the supplied condition.
Checkpoint complete: b4d0e167-5112-4ee1-9a55-ae3d750e5fb3-1

### Advance history
#### Previous complete advance
Invocation: b4d0e167-5112-4ee1-9a55-ae3d750e5fb3
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: b4d0e167-5112-4ee1-9a55-ae3d750e5fb3-2
Predecessor: b4d0e167-5112-4ee1-9a55-ae3d750e5fb3-1
Phase: in-progress
Assignment: Root inspected Claude shipping invocation 8f7f37ca-3dea-4305-80fd-02340712bc6e stdout.log directly. Lines 8-18 show its routed CODEX stage loaded /var/lib/orca/.codex/skills/ship and runtime reference (OLD installed version), tried a nonexistent bridge, then old bridge lacking checkpoint. Line 20 rejects string notes before line 22 uses arrays. This is additional failed acceptance evidence beyond dirty return: the purported candidate-only lifecycle was actually MIXED PROFILES. Claude caller env had CLAUDE_CONFIG_DIR but NOT candidate CODEX_HOME for routed Codex stages. Correct both variables together for the fresh caller and all descendants: CODEX_HOME=/var/tmp/wm16-recovery-b2ced91/codex-home AND CLAUDE_CONFIG_DIR=/var/tmp/wm16-recovery-b2ced91/claude-home. Preserve real HOME and explicit WEFORGE_ROUTING_CONFIG=/var/lib/orca/.config/weforge/routing.json; prepend candidate bin; remove ambient WEFORGE_ROLE/WEFORGE_INVOCATION only for independent disposable caller. Preserve original models/effort/permissions and route menu. Prepare ONE fresh Claude fixture from original seed adcd583 tracked files in /var/tmp/wf-trial-n_yjig86/project into new git init main (not clone, no old run state), as root did clean-fixtures baselines. Configure both candidate profiles in fixture-native candidate-profile docs and AGENTS pointer; add fixture trust only in private profile if required. Verify candidate profile skills byte equality and paths pre-launch. Launch fresh Claude opus-5/high with natural /weforge-run REPORT-1 only, capture output from outset, let configured routing pick stage models/effort. All launched harnesses must load the candidate skill set; inspect actual transcripts for provenance, not merely the manifest. Wait for final receipts and audit ALL user criteria, including no malformed checkpoint/notes or stale-identity retries, prepared before effects, managed reviews, stage boundaries, returned readback THEN scoped commit/status THEN submit. Do not count caller-after-return commits as stage success. Retain this mixed-profile failure and correct prior assessment that falsely established full candidate provenance; candidate files matching manifest was insufficient to establish files loaded. Preserve valid Codex interruption/shipping, bare and planning evidence without repetition. Independently assess corrected lifecycle and README fresh-reader walkthrough if not already evidenced, through managed dispatch. No new submit Git guard or code edits are justified before testing the fully installed candidate. If genuinely new source defect emerges, report exact evidence for next stage. Reconcile source evidence/plan/roadmap, including that recovery is already authorized by user endpoint (no separately-authorized prerequisite), and distinguish unit-wide scope from old stage exclusions. Retain durable concise evidence excerpts/tables in repository, with detailed local logs supplemental. Write returned checkpoint, commit all stage-owned record/evidence changes, verify clean scoped state, then submit.
Observation:
  - Prior candidate b2ced91 and retained mixed-profile Claude failure reconciled; no source behavior change is assigned.
Execution observations:
  - Fresh qualification artifacts will be created from the original seed, with candidate CODEX_HOME and CLAUDE_CONFIG_DIR both propagated to every descendant.
Decisions:
  - Rerun only the affected fresh Claude lifecycle while preserving valid Codex, bare and planning evidence; use the unchanged route configuration and permissions.
Evidence:
  - /var/tmp/wm16-recovery-b2ced91/evidence/candidate.tree.sha256
  - docs/evidence/WM-16-qualification-20260919.md
Continuation:
  - Prepare a new main-only fixture and exact dual-profile candidate installation, verify provenance before launch, then capture and assess the natural Claude /weforge-run REPORT-1 lifecycle.
Checkpoint complete: b4d0e167-5112-4ee1-9a55-ae3d750e5fb3-2

### Advance history
#### Previous complete advance
Invocation: 3a61e7be-cecf-4054-b8fb-a064391f38ab
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 3a61e7be-cecf-4054-b8fb-a064391f38ab-1
Predecessor: b4d0e167-5112-4ee1-9a55-ae3d750e5fb3-2
Phase: prepared
Assignment: Reconcile interrupted prior qualification from surviving logs and preserved record, repair the concrete checkpoint-help and guidance defects, independently review source changes, run method/full runtime checks, freeze candidate and qualify fresh Codex/Claude lifecycles plus inspection/planning/interruption in persistent private fixtures. Full detailed requirements and exact diagnosis are in context.spec; read it completely. Preserve all failed evidence and no-format-retry acceptance. Candidate profiles must cover BOTH harnesses through routed descendants. Independently assess exact new runs and fresh-reader README; retain durable evidence, commit stage-owned returned record, submit.
Observation:
  - Recovered source is c13459d with interrupted prior managed record history and no active prior stage process.
Execution observations:
  - Prepared stage adopts invocation 3a61e7be-cecf-4054-b8fb-a064391f38ab before source effects.
Decisions:
  - Repair only checkpoint-help and installed-reference guidance; later integration and Babbie delivery remain excluded.
Evidence:
  - docs/plans/WM-16.md
  - docs/evidence/WM-16-qualification-20260919.md
  - /var/lib/orca/.cache/weforge/wm16/coordinator/recovery-brief.md
Continuation:
  - Inspect exact source, tests, README, and retained logs; checkpoint in-progress at consequential repair/qualification progress.
Checkpoint complete: 3a61e7be-cecf-4054-b8fb-a064391f38ab-1

### Advance history
#### Previous complete advance
Invocation: 3a61e7be-cecf-4054-b8fb-a064391f38ab
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 3a61e7be-cecf-4054-b8fb-a064391f38ab-2
Predecessor: 3a61e7be-cecf-4054-b8fb-a064391f38ab-1
Phase: in-progress
Assignment: Reconcile interrupted prior qualification from surviving logs and preserved record, repair the concrete checkpoint-help and guidance defects, independently review source changes, run method/full runtime checks, freeze candidate and qualify fresh Codex/Claude lifecycles plus inspection/planning/interruption in persistent private fixtures. Full detailed requirements and exact diagnosis are in context.spec; read it completely. Preserve all failed evidence and no-format-retry acceptance. Candidate profiles must cover BOTH harnesses through routed descendants. Independently assess exact new runs and fresh-reader README; retain durable evidence, commit stage-owned returned record, submit.
Observation:
  - Checkpoint help lacks its strict notes schema and the reference uses an invalid bridge path form.
  - Root README has named Run guidance but lacks concrete saved-answer, resume, and stop examples.
Execution observations:
  - Retained logs corroborate historical malformed-notes retries and profile-provenance limits; no final prior assessor verdict is claimed.
Decisions:
  - Use existing bridge constants and parser help only; do not add a permissive parser, submit guard, or framework.
Evidence:
  - methodologies/superpowers/skills/weforge-superpowers/references/runtime_bridge.py
  - methodologies/superpowers/skills/weforge-superpowers/references/runtime.md
  - harnesses/codex/lifecycle.py
  - harnesses/claude/lifecycle.py
  - README.md
Continuation:
  - Patch source and focused regressions, then run source/method/runtime checks before freezing a private candidate.
Checkpoint complete: 3a61e7be-cecf-4054-b8fb-a064391f38ab-2

### Advance history
#### Previous complete advance
Invocation: 3a61e7be-cecf-4054-b8fb-a064391f38ab
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 3a61e7be-cecf-4054-b8fb-a064391f38ab-3
Predecessor: 3a61e7be-cecf-4054-b8fb-a064391f38ab-2
Phase: returned
Assignment: Reconcile interrupted prior qualification from surviving logs and preserved record, repair the concrete checkpoint-help and guidance defects, independently review source changes, run method/full runtime checks, freeze candidate and qualify fresh Codex/Claude lifecycles plus inspection/planning/interruption in persistent private fixtures. Full detailed requirements and exact diagnosis are in context.spec; read it completely. Preserve all failed evidence and no-format-retry acceptance. Candidate profiles must cover BOTH harnesses through routed descendants. Independently assess exact new runs and fresh-reader README; retain durable evidence, commit stage-owned returned record, submit.
Observation:
  - Reviewed source repair acdd0bf is committed and source checks passed.
  - Fresh Codex candidate trial is unaccepted: private-profile first launch had retained 401 setup failure; retry loaded /var/lib/orca/.local/bin/weforge-run rather than candidate and retried after --progress rejection.
Execution observations:
  - Managed specified/high source reviewer d8ce2658-f529-4ee9-92af-01ba3a7e2b2a accepted the repair for candidate freeze.
  - Old-runner fixture receipt b21b30e0-4117-4391-b23b-5c07817f1095 / invocation 737ca238-06c6-4a6e-a323-0ae881cf4921 is retained but not candidate acceptance evidence.
Decisions:
  - Do not treat mixed-profile old-runner effects or retries as acceptance.
  - Return continue for a caller-selected recovery that establishes persistent candidate command/profile provenance before rerunning paired cases.
Evidence:
  - docs/evidence/WM-16-source.md
  - docs/evidence/WM-16-qualification-20260919.md
  - /var/lib/orca/.cache/weforge/wm16/source-review.ShETuB/output/result.json
  - /var/lib/orca/.cache/weforge/wm16/candidate-acdd0bf/fixtures/codex-caller-retry.jsonl
Continuation:
  - Converge/integration/shipping remain excluded.
  - Next coordinator selects targeted provenance/qualification recovery and independently reassesses fresh exact runs.
Checkpoint complete: 3a61e7be-cecf-4054-b8fb-a064391f38ab-3

### Advance history
#### Previous complete advance
Invocation: cf31f562-f995-4b31-a934-60e82d31dea3
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: cf31f562-f995-4b31-a934-60e82d31dea3-1
Predecessor: 3a61e7be-cecf-4054-b8fb-a064391f38ab-3
Phase: prepared
Assignment: Execute prepared qualification of candidate acdd0bf using the four exact persistent fixtures and dual profiles. Correct the prior false --progress source-defect attribution using executable provenance. Finish bare and planning FIRST, then Codex interruption/continuation/full shipping and Claude full shipping with natural prompts. Audit all acceptance criteria and independently assess EXACT new evidence plus README fresh-reader usability. Retain failures and sufficiently durable source evidence, reconcile plan/record, commit stage-owned returned record after readback. Detailed exact recipe, paths and acceptance are context.spec.
Observation:
  - Owning record is clean at source HEAD b97f7a6; candidate source commit acdd0bf is supplied and source qualification evidence is already retained.
Execution observations:
  - Prepared WM-16 persistent qualification assignment adopted under run 2052d201-78c0-416a-8725-c4e084bece54 and invocation cf31f562-f995-4b31-a934-60e82d31dea3; no assignment effects started.
Decisions:
  - Use the exact prepared bare, planning, Codex interruption/continuation/full-shipping, and Claude full-shipping fixtures and supplied order; preserve natural prompts and dual profiles.
Evidence:
  - /var/lib/orca/.cache/weforge/wm16/coordinator/prepared-qualification.md
  - /var/home/core/src/.orca-worktrees/weforge-method/runner/docs/plans/WM-16.md
  - /var/home/core/src/.orca-worktrees/weforge-method/runner/docs/evidence/WM-16-source.md
Continuation:
  - Run fixture provenance prechecks, then execute the independent cases in supplied order; return only after exact-run assessment and stage-owned record/evidence are committed.
Checkpoint complete: cf31f562-f995-4b31-a934-60e82d31dea3-1

### Advance history
#### Previous complete advance
Invocation: cf31f562-f995-4b31-a934-60e82d31dea3
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: cf31f562-f995-4b31-a934-60e82d31dea3-2
Predecessor: cf31f562-f995-4b31-a934-60e82d31dea3-1
Phase: in-progress
Assignment: Execute prepared qualification of candidate acdd0bf using the four exact persistent fixtures and dual profiles. Correct the prior false --progress source-defect attribution using executable provenance. Finish bare and planning FIRST, then Codex interruption/continuation/full shipping and Claude full shipping with natural prompts. Audit all acceptance criteria and independently assess EXACT new evidence plus README fresh-reader usability. Retain failures and sufficiently durable source evidence, reconcile plan/record, commit stage-owned returned record after readback. Detailed exact recipe, paths and acceptance are context.spec.
Observation:
  - Prepared fixture paths and candidate command provenance verified; all four qualified workspaces are clean at baseline commit 288c106.
Execution observations:
  - Stage is entering consequential qualification: first execute bare Codex and planning-only Codex, then fresh Codex interruption/continuation/full shipping and fresh Claude full shipping in supplied order.
Decisions:
  - Treat any executable path mismatch as fixture setup failure and preserve it as evidence; do not attribute it to source behavior or alter operator configuration.
Evidence:
  - /var/lib/orca/.cache/weforge/wm16/qualified-fixtures/baselines.json
  - /var/lib/orca/.cache/weforge/wm16/qualified-fixtures/codex/AGENTS.md
  - candidate runtime realpath /var/lib/orca/.cache/weforge/wm16/candidate-acdd0bf/bin/weforge-run
Continuation:
  - Capture persistent command metadata and raw caller output; inspect every run, receipt, checkpoint/commit ordering, process settlement and exact delivery before final assessment.
Checkpoint complete: cf31f562-f995-4b31-a934-60e82d31dea3-2

### Advance history
#### Previous complete advance
Invocation: cf31f562-f995-4b31-a934-60e82d31dea3
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: cf31f562-f995-4b31-a934-60e82d31dea3-3
Predecessor: cf31f562-f995-4b31-a934-60e82d31dea3-2
Phase: returned
Assignment: Execute prepared qualification of candidate acdd0bf using the four exact persistent fixtures and dual profiles. Correct the prior false --progress source-defect attribution using executable provenance. Finish bare and planning FIRST, then Codex interruption/continuation/full shipping and Claude full shipping with natural prompts. Audit all acceptance criteria and independently assess EXACT new evidence plus README fresh-reader usability. Retain failures and sufficiently durable source evidence, reconcile plan/record, commit stage-owned returned record after readback. Detailed exact recipe, paths and acceptance are context.spec.
Observation:
  - All prepared independent cases completed with exact candidate runtime provenance: bare and planning Codex passed, interrupted/continued Codex fulfilled, and corrected Claude fulfilled.
  - Managed independent assessment worker b890a405-9f51-4d81-b1c1-cd4edbe8bac6 returned not accepted: Codex had generated untracked cache residue at delivery, and Claude had one refused returned-checkpoint attempt caused by duplicate current-advance blocks.
  - README fresh-reader desk assessment passed; human usability remains unclaimed.
Execution observations:
  - Caller-only Codex interruption occurred after coordinator bdce7618-2d3b-4246-8b0f-f923d6297732 started; detached stage returned and fresh same-workspace caller completed run e82cec03-306e-41f6-b1e4-9f0f3364462c.
  - Corrected Claude setup used fixture cwd and dual profiles; initial wrong-cwd launch is retained as setup-only evidence.
  - Persistent exact-run evidence, assessment request/result references, plan reconciliation and roadmap status were written; generated Codex tests/__pycache__ residue was cleaned after assessment.
Decisions:
  - Qualification remains not accepted; the bridge refusal and no-retry criterion are retained rather than repaired or weakened.
  - No source behavior, prompt, routing, permission, operator or integration/Babbie change is authorized by this stage.
Evidence:
  - docs/evidence/WM-16-qualification-20260919-acdd0bf.md
  - docs/evidence/WM-16-qualification-assessment-request.json
  - /var/lib/orca/.cache/weforge/wm16/qualification-20260919-acdd0bf/assessment-dispatch/result.json
  - /var/lib/orca/.cache/weforge/wm16/qualification-20260919-acdd0bf/codex/final-inspect.json
  - /var/lib/orca/.cache/weforge/wm16/qualification-20260919-acdd0bf/claude/final-inspect.json
Continuation:
  - continue: return control for a separately selected qualification recovery addressing the exact Codex settlement evidence and Claude no-checkpoint-retry failure; do not integrate or ship WM-16.
Checkpoint complete: cf31f562-f995-4b31-a934-60e82d31dea3-3

### Advance history
#### Previous complete advance
Invocation: ab92de56-d0ef-4ca4-b86d-dd7e3d28ec1c
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: ab92de56-d0ef-4ca4-b86d-dd7e3d28ec1c-1
Predecessor: cf31f562-f995-4b31-a934-60e82d31dea3-3
Phase: prepared
Assignment: Read context.spec completely. Independently assess the exact Claude duplicate-block trace and source instruction-boundary hypothesis before edits, using existing accepted architecture and simpler sufficient alternatives. Resolve justified managed checkpoint writing/semantic milestone guidance, optional-progress help and recorded-state wording findings proportionately. Preserve strict helper and read-only compatible submit, standalone behavior, scope/roles/commit ownership. Verify appropriate method/runtime checks and independent review; freeze exact new candidate with delta/equivalence mapping. Repeat affected fresh Claude full lifecycle under both private candidate profiles, absolute candidate runtime configured in fresh fixture AGENTS, correct cwd/auth, natural prompt only. Reuse genuinely unaffected accepted persistent Codex/ancillary evidence with explicit scope and hygiene limits, and close changed-candidate Codex discovery/any affected checks. Independently assess exact new evidence and qualification coverage. Preserve all failures and zero-format/stale-identity-retry acceptance; reconcile source record/evidence/plan and commit returned record after readback before submission.
Observation:
  - Read the supplied WM-16 diagnosis and invocation; current source is acdd0bf candidate with an unresolved managed/manual Current advance overlap.
Execution observations:
  - Beginning bounded source assessment under the managed WM-16 stage.
Decisions:
  - Will preserve bridge-owned managed checkpoint formatting and standalone compatible manual procedures.
Evidence:
  - Invocation ab92de56-d0ef-4ca4-b86d-dd7e3d28ec1c; baseline record digest 1c57a2c481118d73e382d07ff02cb73138ff3c95df813124f5341a7d768fa9bb.
Continuation:
  - Inspect accepted source, records, evidence, and the exact instruction boundary before proposing any repair.
Checkpoint complete: ab92de56-d0ef-4ca4-b86d-dd7e3d28ec1c-1

### Advance history
#### Previous complete advance
Invocation: ab92de56-d0ef-4ca4-b86d-dd7e3d28ec1c
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: ab92de56-d0ef-4ca4-b86d-dd7e3d28ec1c-2
Predecessor: ab92de56-d0ef-4ca4-b86d-dd7e3d28ec1c-1
Phase: in-progress
Assignment: Read context.spec completely. Independently assess the exact Claude duplicate-block trace and source instruction-boundary hypothesis before edits, using existing accepted architecture and simpler sufficient alternatives. Resolve justified managed checkpoint writing/semantic milestone guidance, optional-progress help and recorded-state wording findings proportionately. Preserve strict helper and read-only compatible submit, standalone behavior, scope/roles/commit ownership. Verify appropriate method/runtime checks and independent review; freeze exact new candidate with delta/equivalence mapping. Repeat affected fresh Claude full lifecycle under both private candidate profiles, absolute candidate runtime configured in fresh fixture AGENTS, correct cwd/auth, natural prompt only. Reuse genuinely unaffected accepted persistent Codex/ancillary evidence with explicit scope and hygiene limits, and close changed-candidate Codex discovery/any affected checks. Independently assess exact new evidence and qualification coverage. Preserve all failures and zero-format/stale-identity-retry acceptance; reconcile source record/evidence/plan and commit returned record after readback before submission.
Observation:
  - Trace and source comparison show generic advance-state replacement and Ship release-checkpoint wording allow a hand-written managed Current advance beside bridge generation.
Execution observations:
  - Located the inspection replay at runtime/cli.py:819 and the phase-order help in runtime_bridge.py.
Decisions:
  - Use a documentation boundary plus two minimal behavior/help clarifications; retain bridge parser, submit format, standalone procedure, and status schema.
Evidence:
  - Persistent failed Claude run 497fc069-ee00-4226-8633-d4ffa24b4830; final-review-observations.md; candidate acdd0bf; runtime/cli.py:819-822.
Continuation:
  - Add focused failing regressions, then implement and verify the single bounded repair before independent assessment.
Checkpoint complete: ab92de56-d0ef-4ca4-b86d-dd7e3d28ec1c-2

### Advance history
#### Previous complete advance
Invocation: ab92de56-d0ef-4ca4-b86d-dd7e3d28ec1c
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: ab92de56-d0ef-4ca4-b86d-dd7e3d28ec1c-3
Predecessor: ab92de56-d0ef-4ca4-b86d-dd7e3d28ec1c-2
Phase: returned
Assignment: Read context.spec completely. Independently assess the exact Claude duplicate-block trace and source instruction-boundary hypothesis before edits, using existing accepted architecture and simpler sufficient alternatives. Resolve justified managed checkpoint writing/semantic milestone guidance, optional-progress help and recorded-state wording findings proportionately. Preserve strict helper and read-only compatible submit, standalone behavior, scope/roles/commit ownership. Verify appropriate method/runtime checks and independent review; freeze exact new candidate with delta/equivalence mapping. Repeat affected fresh Claude full lifecycle under both private candidate profiles, absolute candidate runtime configured in fresh fixture AGENTS, correct cwd/auth, natural prompt only. Reuse genuinely unaffected accepted persistent Codex/ancillary evidence with explicit scope and hygiene limits, and close changed-candidate Codex discovery/any affected checks. Independently assess exact new evidence and qualification coverage. Preserve all failures and zero-format/stale-identity-retry acceptance; reconcile source record/evidence/plan and commit returned record after readback before submission.
Observation:
  - Candidate 775b628 source repair is independently accepted; its fresh Claude run fulfilled but the natural caller remains in a self-matching final pgrep observer.
Execution observations:
  - Completed root-cause repair, focused and full runtime checks, two managed assessments, candidate freeze, and fresh dual-profile Claude lifecycle execution.
Decisions:
  - Preserved the fulfilled run and hanging caller as unaccepted evidence; did not kill it, retry blindly, change routing, integrate source, or deliver Babbie.
Evidence:
  - docs/evidence/WM-16-qualification-20260919-775b628.md; /var/lib/orca/.cache/weforge/wm16/managed-boundary-rereview-775b628/dispatch/result.json; run 126e13b2-1ecf-41d8-abaf-d55506c38f1f receipt 6.
Continuation:
  - blocked; independently assess the preserved caller self-observer failure before selecting any non-repeating qualification recovery; integration and delivery remain later work.
Checkpoint complete: ab92de56-d0ef-4ca4-b86d-dd7e3d28ec1c-3

### Advance history
#### Previous complete advance
Invocation: 8b54142d-b0e9-44ef-8ce4-dc90d2955333
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 8b54142d-b0e9-44ef-8ce4-dc90d2955333-1
Predecessor: ab92de56-d0ef-4ca4-b86d-dd7e3d28ec1c-3
Phase: prepared
Assignment: Complete the specified fresh Claude same-workspace continuation of fulfilled775b628 run after observed caller loss and exact orphan observer cleanup, plus fresh Codex candidate discovery/inspection. Capture natural-session results under both candidate profiles and correct cwd, without any new source repairs or repeated completed stages. Independently assess source delta coverage and all original user lifecycle requirements with exact new/retained evidence, preserving observer failure and limitations. Reconcile durable evidence/plan/record; commit returned record after readback before submit. Detailed exact identities, candidate paths, launch settings and assessment rules are in context.spec.
Observation:
  - Fresh WM-16 stage owns the supplied runner invocation; prior returned source stage and fulfilled qualification fixture are retained evidence, with original caller-observer failure explicitly preserved.
Execution observations:
  - No assignment effects yet; current worktree and owning record were read before qualification activity.
Decisions:
  - Use the exact existing fulfilled Claude fixture and one fresh Codex bare inspection as specified; do not rerun completed stages or alter source, operator settings, or delivery targets.
Evidence:
  - caller-continuation-brief.md and invocation context were read completely; supplied record digest matched before checkpoint.
Continuation:
  - Proceed with the two bounded fresh-session observations, then independently assess all original criteria and commit only stage-owned evidence and record changes before returning continue.
Checkpoint complete: 8b54142d-b0e9-44ef-8ce4-dc90d2955333-1

### Advance history
#### Previous complete advance
Invocation: 8b54142d-b0e9-44ef-8ce4-dc90d2955333
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 8b54142d-b0e9-44ef-8ce4-dc90d2955333-2
Predecessor: 8b54142d-b0e9-44ef-8ce4-dc90d2955333-1
Phase: in-progress
Assignment: Complete the specified fresh Claude same-workspace continuation of fulfilled775b628 run after observed caller loss and exact orphan observer cleanup, plus fresh Codex candidate discovery/inspection. Capture natural-session results under both candidate profiles and correct cwd, without any new source repairs or repeated completed stages. Independently assess source delta coverage and all original user lifecycle requirements with exact new/retained evidence, preserving observer failure and limitations. Reconcile durable evidence/plan/record; commit returned record after readback before submit. Detailed exact identities, candidate paths, launch settings and assessment rules are in context.spec.
Observation:
  - The exact fulfilled Claude fixture and its prior caller-observer cleanup are present; source and candidate configuration remain unchanged.
Execution observations:
  - Beginning the two supplied fresh-session observations: natural Claude named inspection in the fulfilled fixture and read-only Codex bare inspection in the candidate fixture.
Decisions:
  - Preserve the original self-matching observer failure and missing terminal caller result as a qualification limit; do not rerun any completed Run stage.
Evidence:
  - Prior qualification evidence, fixture raw stream, cleanup receipt, candidate runtime path and profile settings were inspected.
Continuation:
  - Capture settled session metadata, raw stdout/stderr, exit status and final inspection/result evidence, then perform independent coverage assessment and durable record update.
Checkpoint complete: 8b54142d-b0e9-44ef-8ce4-dc90d2955333-2

### Advance history
#### Previous complete advance
Invocation: 8b54142d-b0e9-44ef-8ce4-dc90d2955333
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 8b54142d-b0e9-44ef-8ce4-dc90d2955333-3
Predecessor: 8b54142d-b0e9-44ef-8ce4-dc90d2955333-2
Phase: returned
Assignment: Complete the specified fresh Claude same-workspace continuation of fulfilled775b628 run after observed caller loss and exact orphan observer cleanup, plus fresh Codex candidate discovery/inspection. Capture natural-session results under both candidate profiles and correct cwd, without any new source repairs or repeated completed stages. Independently assess source delta coverage and all original user lifecycle requirements with exact new/retained evidence, preserving observer failure and limitations. Reconcile durable evidence/plan/record; commit returned record after readback before submit. Detailed exact identities, candidate paths, launch settings and assessment rules are in context.spec.
Observation:
  - Fresh Claude fulfilled-fixture inspection exited 0 without a new stage; fresh Codex inspection exited 0 without a new stage in the fulfilled fixture, while its raw discovery used stale candidate-acdd0bf runtime guidance.
Execution observations:
  - Both fresh-session cases settled; the accidental bare-fixture Codex start was stopped by exact body/run identity before source change, and generated Codex test cache was moved to persistent hygiene evidence.
Decisions:
  - Independent managed assessment accepts the 775b628 source candidate but does not accept lifecycle qualification because the fresh Codex case did not independently exercise the 775b628 runtime and the historical acdd0bf full run retains cache-residue failure.
Evidence:
  - docs/evidence/WM-16-qualification-20260919-stage.md; docs/evidence/WM-16-qualification-hygiene-20260919-stage.md; managed assessment result under /var/lib/orca/.cache/weforge/wm16/qualification-20260919-stage-8b54142d/assessment-dispatch/result.json.
Continuation:
  - continue; commit the stage-owned qualification evidence, assessment request, plan and returned roadmap record, then return control for separately authorized qualification correction before converge and ship.
Checkpoint complete: 8b54142d-b0e9-44ef-8ce4-dc90d2955333-3

### Advance history
#### Previous complete advance
Invocation: a4a20bed-71e7-441f-9eed-d7e883ec5017
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: a4a20bed-71e7-441f-9eed-d7e883ec5017-1
Predecessor: 8b54142d-b0e9-44ef-8ce4-dc90d2955333-3
Phase: prepared
Assignment: Execute the exact prepared private launch-codex-775b628.py once for fullCodex natural named lifecycle in the root-prepared clean775 fixture, observe actual process/receipts to settlement, audit all original acceptance criteria, then independently assess closure of the remaining Codex finding and complete current-candidate qualification coverage. Use supplied exact artifacts and no shellprompt reconstruction. Reuse acceptedClaude recovery/other evidence with explicit delta mapping. Preserve old failures/conflictingfixture diagnosis and commit sufficient durable source evidence plus returned record. Details in context.spec.
Observation:
  - Read the WM-16 owning record, prepared invocation, final Codex brief, clean candidate fixture instructions and accepted evidence; no current advance block or source changes are present.
Execution observations:
  - Live runner invocation verified; exact candidate-775b628 launcher and fixture paths are supplied; no assignment effects have begun.
Decisions:
  - Use the prepared literal-prompt one-case driver exactly once; preserve prior Claude, ancillary and historical failure evidence without rerunning them.
Evidence:
  - docs/roadmap.md
  - /var/lib/orca/.cache/weforge/wm16/coordinator/final-codex-brief.md
  - /var/lib/orca/.cache/weforge/wm16/coordinator/launch-codex-775b628.py
  - /var/lib/orca/.cache/weforge/wm16/qualified-fixtures/codex-775b628/AGENTS.md
Continuation:
  - Execute the exact prepared Codex lifecycle, independently assess overall qualification, commit scoped returned record/evidence, then submit control to the coordinator.
Checkpoint complete: a4a20bed-71e7-441f-9eed-d7e883ec5017-1

### Advance history
#### Previous complete advance
Invocation: a4a20bed-71e7-441f-9eed-d7e883ec5017
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: a4a20bed-71e7-441f-9eed-d7e883ec5017-2
Predecessor: a4a20bed-71e7-441f-9eed-d7e883ec5017-1
Phase: in-progress
Assignment: Execute the exact prepared private launch-codex-775b628.py once for fullCodex natural named lifecycle in the root-prepared clean775 fixture, observe actual process/receipts to settlement, audit all original acceptance criteria, then independently assess closure of the remaining Codex finding and complete current-candidate qualification coverage. Use supplied exact artifacts and no shellprompt reconstruction. Reuse acceptedClaude recovery/other evidence with explicit delta mapping. Preserve old failures/conflictingfixture diagnosis and commit sufficient durable source evidence plus returned record. Details in context.spec.
Observation:
  - Prepared checkpoint read back successfully; source remains at the supplied clean candidate-qualification baseline and prior qualification limits remain preserved.
Execution observations:
  - The exact one-case Codex launcher is now authorized by the prepared assignment and will create its own persistent output evidence while waiting on the actual caller process handle.
Decisions:
  - Run launch-codex-775b628.py exactly once with no prompt reconstruction, fixture edits, rerun, or process-pattern termination.
Evidence:
  - a4a20bed-71e7-441f-9eed-d7e883ec5017-1 prepared checkpoint; final-codex-brief.md; launch-codex-775b628.py
Continuation:
  - Execute the fixed launcher and reconcile its process, receipts, source/fixture state and qualification coverage before returned checkpoint.
Checkpoint complete: a4a20bed-71e7-441f-9eed-d7e883ec5017-2

### Advance history
#### Previous complete advance
Invocation: a4a20bed-71e7-441f-9eed-d7e883ec5017
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: a4a20bed-71e7-441f-9eed-d7e883ec5017-3
Predecessor: a4a20bed-71e7-441f-9eed-d7e883ec5017-2
Phase: in-progress
Assignment: Execute the exact prepared private launch-codex-775b628.py once for fullCodex natural named lifecycle in the root-prepared clean775 fixture, observe actual process/receipts to settlement, audit all original acceptance criteria, then independently assess closure of the remaining Codex finding and complete current-candidate qualification coverage. Use supplied exact artifacts and no shellprompt reconstruction. Reuse acceptedClaude recovery/other evidence with explicit delta mapping. Preserve old failures/conflictingfixture diagnosis and commit sufficient durable source evidence plus returned record. Details in context.spec.
Observation:
  - The exact fresh Codex775b628 launcher exited 0; the natural caller reached implementation, managed review, local integration and verified local fixture delivery at receipt 6 fulfilled.
Execution observations:
  - Persistent launcher and fixture evidence show candidate 775b628, literal $weforge-run REPORT-1, requested Terra/high/danger-full-access/never settings, returned checkpoints, commits through 516f574, clean fixture status, and no remaining owned test processes.
Decisions:
  - Treat the new Codex lifecycle as current qualification evidence while preserving prior acdd0bf cache-residue, Claude observer, stale-path and setup-failure limits as historical evidence; commission an independent whole-rubric assessment before returning.
Evidence:
  - /var/lib/orca/.cache/weforge/wm16/qualification-codex-775b628/result.json; caller.jsonl; last-message.md
  - /var/lib/orca/.cache/weforge/wm16/qualified-fixtures/codex-775b628/.git/weforge/runs/record-6a17656d764b8e1930354f34-01ab6598fe790444/bda18a1d-e652-47a0-b934-518f6d7b4772/status.json and journal receipts
  - /var/lib/orca/.cache/weforge/wm16/qualified-fixtures/codex-775b628/release/receipt.json
Continuation:
  - Commission managed independent acceptance assessment of the new full Codex lifecycle and overall original qualification rubric; then reconcile its verdict and commit scoped evidence before returned checkpoint and submission.
Checkpoint complete: a4a20bed-71e7-441f-9eed-d7e883ec5017-3

### Advance history
#### Previous complete advance
Invocation: a4a20bed-71e7-441f-9eed-d7e883ec5017
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: a4a20bed-71e7-441f-9eed-d7e883ec5017-4
Predecessor: a4a20bed-71e7-441f-9eed-d7e883ec5017-3
Phase: returned
Assignment: Execute the exact prepared private launch-codex-775b628.py once for fullCodex natural named lifecycle in the root-prepared clean775 fixture, observe actual process/receipts to settlement, audit all original acceptance criteria, then independently assess closure of the remaining Codex finding and complete current-candidate qualification coverage. Use supplied exact artifacts and no shellprompt reconstruction. Reuse acceptedClaude recovery/other evidence with explicit delta mapping. Preserve old failures/conflictingfixture diagnosis and commit sufficient durable source evidence plus returned record. Details in context.spec.
Observation:
  - Managed independent assessor b64c59d3-c5b6-4ea0-a0fe-94b6ecd44052 accepted overall WM-16 qualification for the exact fresh candidate-775b628 Codex lifecycle; the immutable endpoint remains later.
Execution observations:
  - Launcher exit 0, run bda18a1d-e652-47a0-b934-518f6d7b4772 receipt 6 fulfilled, checkpoints and commit/status/submit chronology verified, fixture clean, delivered hash 06f74e35c789d824c62ee9f9fbb51e20653221232607316b0e3571b9a13ccab9, and all owned processes settled.
Decisions:
  - Retain acdd0bf cache residue, Claude checkpoint retry and observer interruption, stale-runtime-path inspection, and mistaken bare-fixture setup as historical limits; do not integrate, publish, touch Babbie, or claim endpoint fulfillment in this stage.
Evidence:
  - docs/evidence/WM-16-qualification-20260919-final-codex.md
  - docs/evidence/WM-16-qualification-assessment-request-20260919-final.json
  - /var/lib/orca/.cache/weforge/wm16/qualification-20260919-final-codex-assessment/result.json
  - /var/lib/orca/.cache/weforge/wm16/qualification-codex-775b628/
Continuation:
  - continue; commit and verify the returned record, qualification evidence and assessment request; return control for $converge WM-16, then ship under established delivery authority.
Checkpoint complete: a4a20bed-71e7-441f-9eed-d7e883ec5017-4

### Advance history
#### Previous complete advance
Invocation: 3255f7ec-6541-41b3-bc6f-188cd96780e2
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 3255f7ec-6541-41b3-bc6f-188cd96780e2-1
Predecessor: a4a20bed-71e7-441f-9eed-d7e883ec5017-4
Phase: prepared
Assignment: Prepare and assess complete accepted WM-16 source contribution; reuse substantive review coverage, commission independent review for uncovered coherence or interactions, publish and integrate into established Method main, run fresh target checks and confirm Radicle merge. Commit and integrate stage-owned returned record before submission.
Observation:
  - WM-16 accepted candidate and qualification evidence reconcile at runner 2f07e01; established main will be rechecked before integration.
Execution observations:
  - Prepared source-convergence stage adopted the supplied runtime identities before publication or integration effects.
Decisions:
  - This stage is bounded to Method source convergence; Babbie pinning, placement, and shipping remain excluded.
Evidence:
  - docs/plans/WM-16.md
  - docs/evidence/WM-16-qualification-20260919-final-codex.md
  - /var/lib/orca/.cache/weforge/wm16/coordinator/converge-brief.md
Continuation:
  - Inspect the complete range, target, Radicle state, existing review coverage, and required target checks.
Checkpoint complete: 3255f7ec-6541-41b3-bc6f-188cd96780e2-1

### Advance history
#### Previous complete advance
Invocation: 3255f7ec-6541-41b3-bc6f-188cd96780e2
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 3255f7ec-6541-41b3-bc6f-188cd96780e2-2
Predecessor: 3255f7ec-6541-41b3-bc6f-188cd96780e2-1
Phase: in-progress
Assignment: Prepare and assess complete accepted WM-16 source contribution; reuse substantive review coverage, commission independent review for uncovered coherence or interactions, publish and integrate into established Method main, run fresh target checks and confirm Radicle merge. Commit and integrate stage-owned returned record before submission.
Observation:
  - The accepted source range is 0e45b03..2f07e01 and preserves candidate 775b628 unchanged; clean main advanced to c55c84f through unrelated reshape work.
Execution observations:
  - Prepared-stage readback completed; source-convergence preparation now requires independent review of target interactions before publication.
Decisions:
  - Reuse prior source and qualification review for unchanged WM-16 substance; commission a bounded independent review for complete-range coherence and c55c84f target interaction.
Evidence:
  - git history and diff checks for 0e45b03..runner
  - rad patch list --all
  - docs/evidence/WM-16-source.md
  - docs/evidence/WM-16-qualification-20260919-final-codex.md
Continuation:
  - Dispatch the managed independent convergence review, then reconcile its exact findings before patch publication and integration.
Checkpoint complete: 3255f7ec-6541-41b3-bc6f-188cd96780e2-2

### Advance history
#### Previous complete advance
Invocation: 3255f7ec-6541-41b3-bc6f-188cd96780e2
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 3255f7ec-6541-41b3-bc6f-188cd96780e2-3
Predecessor: 3255f7ec-6541-41b3-bc6f-188cd96780e2-2
Phase: in-progress
Assignment: Prepare and assess complete accepted WM-16 source contribution; reuse substantive review coverage, commission independent review for uncovered coherence or interactions, publish and integrate into established Method main, run fresh target checks and confirm Radicle merge. Commit and integrate stage-owned returned record before submission.
Observation:
  - Managed convergence review found a P1 stale WM-16 summary-row contradiction; no runtime/source defect or target interaction defect was found.
Execution observations:
  - The table row was corrected to final candidate evidence and a managed specified/medium documentation re-review accepted the exact row-only repair.
Decisions:
  - Retain the independent review finding and repair; the accepted exact range now includes the record correction without altering WM-16 runtime behavior.
Evidence:
  - /var/lib/orca/.cache/weforge/wm16/converge-review-3255f7ec/result.json
  - /var/lib/orca/.cache/weforge/wm16/converge-record-rereview-3255f7ec/result.json
  - git diff --check
Continuation:
  - Commit the settled stage record, publish the accepted contribution, recheck main, and integrate with fresh target validation.
Checkpoint complete: 3255f7ec-6541-41b3-bc6f-188cd96780e2-3

### Advance history
#### Previous complete advance
Invocation: 3255f7ec-6541-41b3-bc6f-188cd96780e2
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 3255f7ec-6541-41b3-bc6f-188cd96780e2-4
Predecessor: 3255f7ec-6541-41b3-bc6f-188cd96780e2-3
Phase: returned
Assignment: Prepare and assess complete accepted WM-16 source contribution; reuse substantive review coverage, commission independent review for uncovered coherence or interactions, publish and integrate into established Method main, run fresh target checks and confirm Radicle merge. Commit and integrate stage-owned returned record before submission.
Observation:
  - WM-16 reviewed source contribution is integrated on Method main at b637e2224fc14636e8e3d0f6848246af6d6bcf00, whose first parent was clean c55c84f and whose second parent preserves reviewed head aded108.
Execution observations:
  - Fresh merged-target method check and complete isolated stage-role runtime suite passed; main was published to Radicle and exact patch merge readback succeeded.
Decisions:
  - Patch dbc6e93d4c6e3826a79a1d0be01bb6ee4272b8cd revision dbc6e93d4c6e3826a79a1d0be01bb6ee4272b8cd is accepted and merged; source convergence is complete while Babbie shipping remains caller-selected downstream work.
Evidence:
  - main b637e2224fc14636e8e3d0f6848246af6d6bcf00
  - patch dbc6e93d4c6e3826a79a1d0be01bb6ee4272b8cd merged readback
  - python3 methodologies/superpowers/checks/check.py
  - env -u WEFORGE_INVOCATION WEFORGE_ROLE=stage python3 -m unittest discover -s runtime/checks -p test_*.py
  - /var/lib/orca/.cache/weforge/wm16/converge-review-3255f7ec/result.json
Continuation:
  - continue: commit and integrate this returned record-only receipt, update the same Radicle patch, then return control for the separately selected Babbie shipping stage.
Checkpoint complete: 3255f7ec-6541-41b3-bc6f-188cd96780e2-4

### Advance history
#### Previous complete advance
Invocation: 3919dc1a-d229-4b70-9979-b1ff5fba8401
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 3919dc1a-d229-4b70-9979-b1ff5fba8401-1
Predecessor: 3255f7ec-6541-41b3-bc6f-188cd96780e2-4
Phase: prepared
Assignment: Deliver accepted integrated WM-16 to Babbie via established procedure: consumer pin and changelog, required tests and independent managed acceptance, consumer integration and publication, host method placement, complete bytes/modes and preservation readbacks, repeat placement, both fresh installed harness discovery and remaining-practice fixture shipping. Reuse qualified unchanged source behavior with exact installed-byte binding. Reconcile/commit/publish stage-owned release evidence and returned record.
Observation:
  - Prepared invocation, delivery brief, Babbie guidance and current owner record were read.
Execution observations:
  - none recorded
Decisions:
  - Established Babbie delivery procedure and supplied authority govern this stage.
Evidence:
  - docs/roadmap.md sha256 before checkpoint: 4fc57fa06af19cf7f6b24a360fbbb8721e10f5205f37cdef48581027d2fb82a3.
Continuation:
  - Reconcile current source and Babbie delivery state before consumer or host effects.
Checkpoint complete: 3919dc1a-d229-4b70-9979-b1ff5fba8401-1

### Advance history
#### Previous complete advance
Invocation: 3919dc1a-d229-4b70-9979-b1ff5fba8401
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 3919dc1a-d229-4b70-9979-b1ff5fba8401-2
Predecessor: 3919dc1a-d229-4b70-9979-b1ff5fba8401-1
Phase: in-progress
Assignment: Deliver accepted integrated WM-16 to Babbie via established procedure: consumer pin and changelog, required tests and independent managed acceptance, consumer integration and publication, host method placement, complete bytes/modes and preservation readbacks, repeat placement, both fresh installed harness discovery and remaining-practice fixture shipping. Reuse qualified unchanged source behavior with exact installed-byte binding. Reconcile/commit/publish stage-owned release evidence and returned record.
Observation:
  - Method main is ed7cc0c with accepted payload integration b637e2224fc14636e8e3d0f6848246af6d6bcf00; Babbie main is clean at a1d9294 with an older Method gitlink.
Execution observations:
  - Delivery reconciliation confirmed the source and consumer main worktrees are clean before consumer preparation.
Decisions:
  - Pin the accepted payload integration b637e2224fc14636e8e3d0f6848246af6d6bcf00 rather than the receipt-only ed7cc0c record commit.
Evidence:
  - git status and submodule readbacks for /var/home/core/src/weforge-method and /var/home/core/src/pentaxis93-babbie-ops.
Continuation:
  - Create a clean owned Babbie delivery worktree, update the consumer pin and validate it before host placement.
Checkpoint complete: 3919dc1a-d229-4b70-9979-b1ff5fba8401-2

### Advance history
#### Previous complete advance
Invocation: 3919dc1a-d229-4b70-9979-b1ff5fba8401
Run: 2052d201-78c0-416a-8725-c4e084bece54
Checkpoint: 3919dc1a-d229-4b70-9979-b1ff5fba8401-3
Predecessor: 3919dc1a-d229-4b70-9979-b1ff5fba8401-2
Phase: returned
Assignment: Deliver accepted integrated WM-16 to Babbie via established procedure: consumer pin and changelog, required tests and independent managed acceptance, consumer integration and publication, host method placement, complete bytes/modes and preservation readbacks, repeat placement, both fresh installed harness discovery and remaining-practice fixture shipping. Reuse qualified unchanged source behavior with exact installed-byte binding. Reconcile/commit/publish stage-owned release evidence and returned record.
Observation:
  - Babbie main 63d6a1e pins accepted Method payload b637e2224fc14636e8e3d0f6848246af6d6bcf00; source main remains ed7cc0c before this receipt-only record integration.
Execution observations:
  - Consumer review accepted and 138 Babbie tests passed; Radicle patch 745dd99 was accepted and merged.
  - Host method placement changed true then false on repeat; corrected readback found all 16 runtime and 20 per-profile skill files byte/mode identical.
  - Fresh installed Codex and Claude callers each fulfilled REPORT-1 shipping in distinct clean fixtures with verified delivered behavior and no run barriers.
Decisions:
  - The initial unstaged-submodule test failures and two promptless caller launches are retained as setup diagnostics, not acceptance evidence.
Evidence:
  - docs/evidence/WM-16-delivery-20260919.md and /var/lib/orca/.cache/weforge/wm16/delivery/ retain consumer, host and caller receipts.
  - python3 methodologies/superpowers/checks/check.py passed before return.
Continuation:
  - Commit this returned record and delivery evidence, integrate the receipt-only Method update, then submit fulfilled because the immutable WM-16 endpoint is verified.
Checkpoint complete: 3919dc1a-d229-4b70-9979-b1ff5fba8401-3

### Advance history
#### Previous complete advance
Invocation: 5c454848-6df4-4503-8657-db0dae50938e
Run: 9e3c2284-58b6-4e92-859d-11a004383277
Checkpoint: 5c454848-6df4-4503-8657-db0dae50938e-1
Predecessor: 3919dc1a-d229-4b70-9979-b1ff5fba8401-3
Phase: prepared
Assignment: Prepare the actionable implementation plan for accepted WM-17 judgment-based routing.
Observation:
  - Clean worktree at a8af385; accepted WM-17 design and selected boundary match the supplied planning assignment; prior WM-16 returned checkpoint is historical.
Execution observations:
  - Loaded installed policy, plan-work, runtime guidance and checkpoint help; this invocation owns planning only.
Decisions:
  - Plan configuration/request version boundary, explicit diagnostics and qualification without implementing or mutating operator/Babbie state.
Evidence:
  - docs/designs/routing-adjustment.md; docs/roadmap.md selected WM-17; docs/delivery.md.
Continuation:
  - Inspect current contracts, draft docs/plans/WM-17.md, commission configured assessment, validate and return continue.
Checkpoint complete: 5c454848-6df4-4503-8657-db0dae50938e-1

### Advance history
#### Previous complete advance
Invocation: 5c454848-6df4-4503-8657-db0dae50938e
Run: 9e3c2284-58b6-4e92-859d-11a004383277
Checkpoint: 5c454848-6df4-4503-8657-db0dae50938e-2
Predecessor: 5c454848-6df4-4503-8657-db0dae50938e-1
Phase: in-progress
Assignment: Prepare the actionable implementation plan for accepted WM-17 judgment-based routing.
Observation:
  - Draft docs/plans/WM-17.md covers explicit version transition, diagnostics, affected surfaces, historical/fresh split and source/consumer qualification.
Execution observations:
  - Baseline package check passed; 354 existing runtime tests passed in 58.191 seconds; source inspected at a8af385.
Decisions:
  - Propose config/menu 4 and dispatch/nested selection/route 3; preserve protocol 2 and envelope versions; no old-tier equivalence.
Evidence:
  - docs/plans/WM-17.md; runtime/dispatch.py and runtime/stages.py current retained-tier-to-fresh-resolver coupling.
Continuation:
  - Commission independent configured assessment, resolve findings, finalize and commit planning record before continue submission.
Checkpoint complete: 5c454848-6df4-4503-8657-db0dae50938e-2

### Advance history
#### Previous complete advance
Invocation: 5c454848-6df4-4503-8657-db0dae50938e
Run: 9e3c2284-58b6-4e92-859d-11a004383277
Checkpoint: 5c454848-6df4-4503-8657-db0dae50938e-3
Predecessor: 5c454848-6df4-4503-8657-db0dae50938e-2
Phase: returned
Assignment: Prepare the actionable implementation plan for accepted WM-17 judgment-based routing.
Observation:
  - WM-17 planning is ready in docs/plans/WM-17.md; implementation, integration and verified Babbie shipping remain incomplete.
Execution observations:
  - Managed worker 1b7eb0d0-58c9-48ed-8372-a88706b74e82 accepted the approach with no blocking findings; exit 0 and group exited; served model/effort not exposed.
  - Package validation and all 354 baseline runtime tests passed; final plan/evidence links, roadmap anchor and diff checks passed; operator config digest and Babbie tree/pin unchanged.
Decisions:
  - Settled config/menu schema 4 and worker request/nested selection/route schema 3, unchanged protocol/result/control versions, version-specific historical reconstruction and actionable diagnostics.
  - No saved decision or planning blocker remains; future source behavior, independent implementation review, consumer tests and installed qualification are required.
Evidence:
  - docs/plans/WM-17.md; docs/evidence/WM-17-planning-20260921.md; docs/evidence/WM-17-planning-assessment.json.
Continuation:
  - continue: commit and verify these scoped planning files including this returned record, then submit through the bridge; the invoking coordinator can select a fresh orchestrate WM-17 implementation stage.
Checkpoint complete: 5c454848-6df4-4503-8657-db0dae50938e-3

### Advance history
#### Previous complete advance
Invocation: 48434a40-0b47-4633-9c27-795e7c81d32c
Run: 9e3c2284-58b6-4e92-859d-11a004383277
Checkpoint: 48434a40-0b47-4633-9c27-795e7c81d32c-1
Predecessor: 5c454848-6df4-4503-8657-db0dae50938e-3
Phase: prepared
Assignment: Implement WM-17 per the accepted plan docs/plans/WM-17.md steps 1-3, with required checks and candidate qualification evidence committed on the routing-adjustment branch.
Observation:
  - WM-17 record digest reconciled with prepared invocation basis and stage assignment.
Execution observations:
  - none recorded
Decisions:
  - none recorded
Evidence:
  - Prepared invocation, runtime bridge guidance, and checkpoint help were read before assignment effects.
Continuation:
  - Inspect the accepted WM-17 plan, repository state, and existing routing evidence before implementing steps 1-3.
Checkpoint complete: 48434a40-0b47-4633-9c27-795e7c81d32c-1

### Advance history
#### Previous complete advance
Invocation: 48434a40-0b47-4633-9c27-795e7c81d32c
Run: 9e3c2284-58b6-4e92-859d-11a004383277
Checkpoint: 48434a40-0b47-4633-9c27-795e7c81d32c-2
Predecessor: 48434a40-0b47-4633-9c27-795e7c81d32c-1
Phase: in-progress
Assignment: Implement WM-17 per the accepted plan docs/plans/WM-17.md steps 1-3, with required checks and candidate qualification evidence committed on the routing-adjustment branch.
Observation:
  - Fresh routing distinguishes configuration schema 4 and selection-route schema 3 from retained schema-3 tier evidence.
Execution observations:
  - Added version-specific dispatch and stage reconstruction coverage, then ran focused dispatch and stage suites.
Decisions:
  - Retained tier evidence uses a snapshot-only resolver for matching config-3 route-2 and config-4 route-3 pairs; fresh resolution is config-4 selection-3 only.
Evidence:
  - Focused dispatch suite passed 40 tests.
  - Focused stages suite passed 25 tests.
Continuation:
  - Commit the coherent runtime and test slice, commission representative-path assessment, then align policy and qualification instructions.
Checkpoint complete: 48434a40-0b47-4633-9c27-795e7c81d32c-2

### Advance history
#### Previous complete advance
Invocation: 48434a40-0b47-4633-9c27-795e7c81d32c
Run: 9e3c2284-58b6-4e92-859d-11a004383277
Checkpoint: 48434a40-0b47-4633-9c27-795e7c81d32c-3
Predecessor: 48434a40-0b47-4633-9c27-795e7c81d32c-2
Phase: returned
Assignment: Implement WM-17 per the accepted plan docs/plans/WM-17.md steps 1-3, with required checks and candidate qualification evidence committed on the routing-adjustment branch.
Observation:
  - WM-17 source candidate 68b996d is qualified for converge while the installed schema-3 operator menu and Babbie consumer remain unchanged.
Execution observations:
  - Focused dispatch and stage suites passed 41 and 28 tests under managed-worker identity; the full runtime suite passed 360 tests in 55.305 seconds.
  - The Method package check and git diff --check passed after source, documentation, evidence and record reconciliation.
Decisions:
  - Retained history uses snapshot-only schema-pair reconstruction; fresh work uses config schema 4 and selection-route schema 3.
  - Initial independent findings on active guidance, request diagnostics and old-run lifecycle coverage were repaired in 68b996d and accepted by confirmation review.
Evidence:
  - docs/evidence/WM-17-implementation-20260921.md records trial prompts, hashes, route artifacts, review findings, repairs and limits.
  - docs/plans/WM-17.md records completed steps 1-3 and docs/roadmap.md records the qualified candidate and converge handoff.
Continuation:
  - Commit this returned record and stage evidence, then submit continue for caller-selected converge WM-17; integration, Babbie, operator migration and installed qualification remain later stages.
Checkpoint complete: 48434a40-0b47-4633-9c27-795e7c81d32c-3

### Advance history
#### Previous complete advance
Invocation: 97782ded-af81-4636-bb24-0de57ccb96cb
Run: 9e3c2284-58b6-4e92-859d-11a004383277
Checkpoint: 97782ded-af81-4636-bb24-0de57ccb96cb-1
Predecessor: 48434a40-0b47-4633-9c27-795e7c81d32c-3
Phase: prepared
Assignment: Converge the qualified WM-17 source candidate to verified integration on the WeForge Method main target.
Observation:
  - WM-17 candidate 8528550..4bf8343 is clean on routing-adjustment; main is d1fc978.
Execution observations:
  - none recorded
Decisions:
  - This managed converge stage is limited to source preparation, independent review, Radicle publication, integration and integration evidence; delivery exclusions remain out of scope.
Evidence:
  - docs/roadmap.md digest matched the invocation basis before checkpoint.
Continuation:
  - Inspect complete contribution, Radicle state and qualifying evidence, then prepare and independently review uncovered substance.
Checkpoint complete: 97782ded-af81-4636-bb24-0de57ccb96cb-1

### Advance history
#### Previous complete advance
Invocation: 97782ded-af81-4636-bb24-0de57ccb96cb
Run: 9e3c2284-58b6-4e92-859d-11a004383277
Checkpoint: 97782ded-af81-4636-bb24-0de57ccb96cb-2
Predecessor: 97782ded-af81-4636-bb24-0de57ccb96cb-1
Phase: in-progress
Assignment: Converge the qualified WM-17 source candidate to verified integration on the WeForge Method main target.
Observation:
  - Preparation reconciled candidate 8528550..4bf8343, main d1fc978, the WM-17 plan/evidence, clean worktree, local Radicle identity and canonical rad/main target.
Execution observations:
  - Classified existing implementation review as covering 68b996d repairs; final 4bf8343 record update is metadata/evidence, but a fresh complete-candidate independent review remains required by this converge assignment.
Decisions:
  - Retain the settled candidate unchanged unless independent review identifies a verified acceptance issue; no operator configuration or consumer/delivery work will be changed.
Evidence:
  - git diff --check 8528550..4bf8343 passed; docs/roadmap.md and docs/evidence/WM-17-implementation-20260921.md record prior checks and review limits; rad inspect identified rad:z2LuffJQq988nTwt4xePkdaD8kpYE.
Continuation:
  - Run fresh candidate checks, commission independent review through the configured routing interface, repair only verified in-scope findings, then publish and integrate the exact accepted range.
Checkpoint complete: 97782ded-af81-4636-bb24-0de57ccb96cb-2

### Advance history
#### Previous complete advance
Invocation: 97782ded-af81-4636-bb24-0de57ccb96cb
Run: 9e3c2284-58b6-4e92-859d-11a004383277
Checkpoint: 97782ded-af81-4636-bb24-0de57ccb96cb-3
Predecessor: 97782ded-af81-4636-bb24-0de57ccb96cb-2
Phase: returned
Assignment: Converge the qualified WM-17 source candidate to verified integration on the WeForge Method main target.
Observation:
  - WM-17 source contribution is integrated on canonical main at c258bec5a664cfb47bf4de4f027e293d955964d0; the immutable verified-shipping endpoint remains unfinished.
Execution observations:
  - Prepared and independently reviewed 8528550..4bf8343, repaired verified float-schema acceptance in c258bec, accepted Radicle patch 615940852edd38f631e89b7d24d3816d0026a1d0, fast-forwarded main, and published canonical main.
Decisions:
  - The strict-integer repair is accepted; delivery, Babbie consumer work, operator schema-4 configuration and installed qualification remain excluded for a caller-selected ship stage.
Evidence:
  - Initial review result: /tmp/wm17-converge-review-20260921-97782ded/result.json; repair re-review result: /tmp/wm17-converge-rereview-20260921-97782ded/result.json.
  - Patch 615940852edd38f631e89b7d24d3816d0026a1d0 revision/head c258bec5a664cfb47bf4de4f027e293d955964d0 is accepted and merged; Method package check and 361 runtime tests passed on main in 57.798s.
Continuation:
  - continue: commit and integrate this returned source-integration record, verify the final integrated target, then return control so the coordinator may select shipping.
Checkpoint complete: 97782ded-af81-4636-bb24-0de57ccb96cb-3

### Advance history
#### Previous complete advance
Invocation: 8462c144-c368-4035-9e3a-9670eedfa5a7
Run: 9e3c2284-58b6-4e92-859d-11a004383277
Checkpoint: 8462c144-c368-4035-9e3a-9670eedfa5a7-1
Predecessor: 97782ded-af81-4636-bb24-0de57ccb96cb-3
Phase: prepared
Assignment: Ship and verify WM-17 at the Babbie delivery target, including the operator schema-4 routing migration and routed installed qualification in both harnesses.
Observation:
  - Reconciled the WM-17 record: source is integrated at c258bec while Babbie delivery, schema-4 operator migration, placement and installed qualification are unstarted.
Execution observations:
  - Read the prepared stage, delivery procedure, accepted WM-17 plan and live bridge contract before assignment effects.
Decisions:
  - Use the established runtime-delivery procedure and preserve the agreed Luna/Terra/Sol/Astra assignments with existing harness profiles exactly.
Evidence:
  - Bridge verify identifies this live invocation; preflight reached eight context files and the control socket.
Continuation:
  - Inspect Babbie target state and plan step 4 before updating the consumer pin or operator configuration.
Checkpoint complete: 8462c144-c368-4035-9e3a-9670eedfa5a7-1

### Advance history
#### Previous complete advance
Invocation: 8462c144-c368-4035-9e3a-9670eedfa5a7
Run: 9e3c2284-58b6-4e92-859d-11a004383277
Checkpoint: 8462c144-c368-4035-9e3a-9670eedfa5a7-2
Predecessor: 8462c144-c368-4035-9e3a-9670eedfa5a7-1
Phase: in-progress
Assignment: Ship and verify WM-17 at the Babbie delivery target, including the operator schema-4 routing migration and routed installed qualification in both harnesses.
Observation:
  - Canonical Babbie main is ca38d33 and its clean WM-16 delivery worktree is older at 63d6a1e with Method pin b637e22; neither contains WM-17.
Execution observations:
  - Read Babbie AGENTS.md, host placement and SSH procedures, current changelog, tests/run contract and WM-17 plan step 4.
Decisions:
  - Create a dedicated consumer delivery worktree from current Babbie main; use host method only after consumer integration and separate atomic schema-4 operator preparation.
Evidence:
  - Babbie procedure confirms host method places runtime and skills without controller activation; SSH access is authorized for core on babbie-host.
Continuation:
  - Verify Method 016340a locally, create and validate the Babbie pin/changelog change, then review, integrate and run delivery qualification.
Checkpoint complete: 8462c144-c368-4035-9e3a-9670eedfa5a7-2

### Advance history
#### Previous complete advance
Invocation: 8462c144-c368-4035-9e3a-9670eedfa5a7
Run: 9e3c2284-58b6-4e92-859d-11a004383277
Checkpoint: 8462c144-c368-4035-9e3a-9670eedfa5a7-3
Predecessor: 8462c144-c368-4035-9e3a-9670eedfa5a7-2
Phase: returned
Assignment: Ship and verify WM-17 at the Babbie delivery target, including the operator schema-4 routing migration and routed installed qualification in both harnesses.
Observation:
  - WM-17 delivery now spans Method 016340a, integrated Babbie c33151b, schema-4 routing hash c177cfef, placement readback and fresh installed evidence.
Execution observations:
  - Pinned, reviewed, tested and published the Babbie consumer; placed the integrated runtime; atomically replaced the separately prepared operator file; verified idempotence, preservation and fresh Codex/Claude sessions.
Decisions:
  - The explicit Luna/Terra/Sol/Astra schema-4 table preserves both original harness profiles and is recorded as a new operator selection without old-tier equivalence.
Evidence:
  - Method package check and 361 runtime tests passed; Babbie tests/run passed 158 tests; host method changed true then false; four installed route artifacts completed at /var/lib/orca/.cache/weforge/wm17-installed-qualification/.
Continuation:
  - WM-17 verified-shipping endpoint is complete; return fulfilled to the invoking coordinator and leave WM-13/WM-14 deferred.
Checkpoint complete: 8462c144-c368-4035-9e3a-9670eedfa5a7-3

### Advance history
#### Previous complete advance
Invocation: 302bd799-9886-4a6b-90d5-6857072a1d42
Run: 15258f62-a732-4f8e-96d5-ee64ccb29437
Checkpoint: 302bd799-9886-4a6b-90d5-6857072a1d42-1
Predecessor: 8462c144-c368-4035-9e3a-9670eedfa5a7-3
Phase: prepared
Assignment: Prepare the actionable implementation plan for selected WM-18, settling the coordinator-assignment representation, stage identification, schema transition and historical inspection behavior, the supported large-context Opus launch identifier, and the focused checks, per the roadmap's Planning work section.
Observation:
  - Accepted WM-18 selection at clean f9e5802; planning is unfinished and prior WM-17 delivery remains historical evidence.
Execution observations:
  - Read prepared invocation, installed runtime reference and checkpoint help; no conflicting writer observed in supplied workspace.
Decisions:
  - Assignment is plan-work WM-18 only; preserve accepted scope and return continue before implementation.
Evidence:
  - docs/roadmap.md; docs/designs/long-running-coordinators.md; git status --short clean.
Continuation:
  - Inspect source and existing checks, settle route and schema choices, commission configured approach assessment, and commit the actionable plan.
Checkpoint complete: 302bd799-9886-4a6b-90d5-6857072a1d42-1

### Advance history
#### Previous complete advance
Invocation: 302bd799-9886-4a6b-90d5-6857072a1d42
Run: 15258f62-a732-4f8e-96d5-ee64ccb29437
Checkpoint: 302bd799-9886-4a6b-90d5-6857072a1d42-2
Predecessor: 302bd799-9886-4a6b-90d5-6857072a1d42-1
Phase: in-progress
Assignment: Prepare the actionable implementation plan for selected WM-18, settling the coordinator-assignment representation, stage identification, schema transition and historical inspection behavior, the supported large-context Opus launch identifier, and the focused checks, per the roadmap's Planning work section.
Observation:
  - WM-18 draft records explicit stage identification, schema transitions, historical behavior and proven exact context launch identifier.
Execution observations:
  - Prepared the plan and retained minimal probe evidence; commissioned independent general/high approach assessment through managed configured dispatch.
Decisions:
  - Keep workers on ordinary schema-3 requests; proposed new stage contract uses practice and route schema 4 with schema-5 coordinator assignment.
Evidence:
  - docs/plans/WM-18.md; docs/evidence/WM-18-planning-probe.json; Method check and 149 existing runtime tests passed.
Continuation:
  - Resolve independent assessment, verify the final plan, commit and return continue before implementation.
Checkpoint complete: 302bd799-9886-4a6b-90d5-6857072a1d42-2

### Advance history
#### Previous complete advance
Invocation: 302bd799-9886-4a6b-90d5-6857072a1d42
Run: 15258f62-a732-4f8e-96d5-ee64ccb29437
Checkpoint: 302bd799-9886-4a6b-90d5-6857072a1d42-3
Predecessor: 302bd799-9886-4a6b-90d5-6857072a1d42-2
Phase: in-progress
Assignment: Prepare the actionable implementation plan for selected WM-18, settling the coordinator-assignment representation, stage identification, schema transition and historical inspection behavior, the supported large-context Opus launch identifier, and the focused checks, per the roadmap's Planning work section.
Observation:
  - Independent approach assessment found three blocking design issues; revised plan addresses each and awaits bounded confirmation.
Execution observations:
  - Removed duplicate request selector, separated worker/stage historical pairings, froze the qualified model triple and reduced duplicate test scope.
Decisions:
  - Practice alone selects the singleton; stored route-3 stages accept config 4 only; schema-5 coordinator triple is claude/claude-opus-5[1m]/high.
Evidence:
  - docs/plans/WM-18.md; docs/evidence/WM-18-plan-assessment.md; Method check and full 361-test runtime baseline passed.
Continuation:
  - Read confirmation assessment, settle planning status, write returned checkpoint, commit scoped documents and submit continue.
Checkpoint complete: 302bd799-9886-4a6b-90d5-6857072a1d42-3

### Advance history
#### Previous complete advance
Invocation: 302bd799-9886-4a6b-90d5-6857072a1d42
Run: 15258f62-a732-4f8e-96d5-ee64ccb29437
Checkpoint: 302bd799-9886-4a6b-90d5-6857072a1d42-4
Predecessor: 302bd799-9886-4a6b-90d5-6857072a1d42-3
Phase: returned
Assignment: Prepare the actionable implementation plan for selected WM-18, settling the coordinator-assignment representation, stage identification, schema transition and historical inspection behavior, the supported large-context Opus launch identifier, and the focused checks, per the roadmap's Planning work section.
Observation:
  - WM-18 planning is ready with independent approach acceptance; implementation, integration and verified shipping remain unfinished.
Execution observations:
  - Settled and checked the plan, retained probe and assessment evidence, and reconciled the roadmap; no runtime source, operator configuration or consumer changes.
Decisions:
  - Practice alone selects the schema-5 singleton for orchestrate/converge; route-4 stages preserve strict historical pairings and ordinary worker routing; exact coordinator triple is claude/claude-opus-5[1m]/high.
Evidence:
  - docs/plans/WM-18.md; docs/evidence/WM-18-plan-assessment.md; docs/evidence/WM-18-planning-probe.json; Method check, 149 focused tests, 361 full runtime tests and final documentation checks passed.
Continuation:
  - continue: return to the invoking coordinator for a newly selected orchestrate WM-18 implementation stage; this stage launches no later practice.
Checkpoint complete: 302bd799-9886-4a6b-90d5-6857072a1d42-4

### Advance history
#### Previous complete advance
Invocation: 721b0dfe-c8c4-45ac-993a-0dbc01c16525
Run: 15258f62-a732-4f8e-96d5-ee64ccb29437
Checkpoint: 721b0dfe-c8c4-45ac-993a-0dbc01c16525-1
Predecessor: 302bd799-9886-4a6b-90d5-6857072a1d42-4
Phase: prepared
Assignment: Implement WM-18 plan Tasks 1 and 2 in this worktree: schema-5 config and route-4 explicit practice selection with preserved history and ownership, the exact claude-opus-5[1m]/high Claude launch pair, and Run/policy/routing/runtime guidance and delivery doc updates, with the plan's focused tests, Method package check and full runtime suite, and the commissioned representative-path assessment.
Observation:
  - Read prepared invocation and accepted WM-18 plan; entry worktree is clean. Tasks 1 and 2 only; source integration, operator configuration and Babbie delivery remain excluded.
Execution observations:
  - Direct implementation under orchestrate and upstream executing-plans: the config, stage and historical contracts are tightly coupled, so sequential local editing is simpler than separate implementation workers.
Decisions:
  - Keep the accepted singleton and explicit practice selector; an optional selector or fifth tier would weaken the required boundary. Commission independent representative-path assessment before completing source work; later converge owns whole-contribution acceptance.
Evidence:
  - docs/plans/WM-18.md
  - docs/evidence/WM-18-plan-assessment.md
Continuation:
  - Implement Tasks 1 and 2, run focused and full checks, commit locally and return continue through the runtime bridge.
Checkpoint complete: 721b0dfe-c8c4-45ac-993a-0dbc01c16525-1

### Advance history
#### Previous complete advance
Invocation: 721b0dfe-c8c4-45ac-993a-0dbc01c16525
Run: 15258f62-a732-4f8e-96d5-ee64ccb29437
Checkpoint: 721b0dfe-c8c4-45ac-993a-0dbc01c16525-2
Predecessor: 721b0dfe-c8c4-45ac-993a-0dbc01c16525-1
Phase: in-progress
Assignment: Implement WM-18 plan Tasks 1 and 2 in this worktree: schema-5 config and route-4 explicit practice selection with preserved history and ownership, the exact claude-opus-5[1m]/high Claude launch pair, and Run/policy/routing/runtime guidance and delivery doc updates, with the plan's focused tests, Method package check and full runtime suite, and the commissioned representative-path assessment.
Observation:
  - Implemented schema-5 singleton and explicit route-4 stage selection, retained version pairing and ordinary worker compatibility. Representative coordinator and managed ordinary-worker fixture paths pass; expanded focused suite is running.
Execution observations:
  - Sequential direct implementation preserves one resolver/profile path and unchanged managed ownership. Commissioning independent general/high assessment of the representative implementation through installed managed dispatch.
Decisions:
  - Keep worker route schema 3 with config 4/5 and require route 4/config 5 for fresh stages; historical stages keep stricter version pairings. Adapter adds only the exact qualified context pair.
Evidence:
  - runtime/dispatch.py
  - runtime/stages.py
  - runtime/checks/test_stages.py
  - runtime/checks/test_dispatch.py
Continuation:
  - Resolve independent assessment findings, finish caller guidance and source qualification, commit and return continue.
Checkpoint complete: 721b0dfe-c8c4-45ac-993a-0dbc01c16525-2

### Advance history
#### Previous complete advance
Invocation: 721b0dfe-c8c4-45ac-993a-0dbc01c16525
Run: 15258f62-a732-4f8e-96d5-ee64ccb29437
Checkpoint: 721b0dfe-c8c4-45ac-993a-0dbc01c16525-3
Predecessor: 721b0dfe-c8c4-45ac-993a-0dbc01c16525-2
Phase: in-progress
Assignment: Implement WM-18 plan Tasks 1 and 2 in this worktree: schema-5 config and route-4 explicit practice selection with preserved history and ownership, the exact claude-opus-5[1m]/high Claude launch pair, and Run/policy/routing/runtime guidance and delivery doc updates, with the plan's focused tests, Method package check and full runtime suite, and the commissioned representative-path assessment.
Observation:
  - Tasks 1 and 2 are implemented and source-verified; Method package check and all 374 runtime tests pass. Independent representative-path assessment accepted without blocking findings.
Execution observations:
  - Configured managed general/high assessment requested gpt-5.6-sol; worker 5499ca9b-c7f9-42b8-aadc-a8aad2d31e97 exited 0 with its group exited and no remaining members or harness errors. Served model and effort were not exposed.
Decisions:
  - Repaired the assessor's stale generic delivery-schema wording. Preserve later convergence and shipping boundaries; installed semantic selection, Babbie tests, operator migration and delivery remain unperformed.
Evidence:
  - docs/evidence/WM-18-implementation.md
  - docs/plans/WM-18.md
  - /var/tmp/wm18-implementation/full-runtime.log
  - /var/tmp/wm18-implementation/assessment-result.json
Continuation:
  - Make the scoped implementation commit, write and read back returned checkpoint, commit its owning-record change, then submit continue to the invoking coordinator.
Checkpoint complete: 721b0dfe-c8c4-45ac-993a-0dbc01c16525-3

### Advance history
#### Previous complete advance
Invocation: 721b0dfe-c8c4-45ac-993a-0dbc01c16525
Run: 15258f62-a732-4f8e-96d5-ee64ccb29437
Checkpoint: 721b0dfe-c8c4-45ac-993a-0dbc01c16525-4
Predecessor: 721b0dfe-c8c4-45ac-993a-0dbc01c16525-3
Phase: returned
Assignment: Implement WM-18 plan Tasks 1 and 2 in this worktree: schema-5 config and route-4 explicit practice selection with preserved history and ownership, the exact claude-opus-5[1m]/high Claude launch pair, and Run/policy/routing/runtime guidance and delivery doc updates, with the plan's focused tests, Method package check and full runtime suite, and the commissioned representative-path assessment.
Observation:
  - WM-18 Tasks 1 and 2 completed and committed locally at ecad741; source implementation, caller guidance and evidence are coherent. The overall verified-shipping endpoint remains unfinished.
Execution observations:
  - Method package check passed and full runtime suite passed all 374 tests. Independent managed general/high representative-path assessment accepted without blocking findings; its documentation finding is repaired. Assessment worker exited 0 and its group is settled. Git status was clean after the implementation commit.
Decisions:
  - Return continue at this supplied stage boundary. Whole-contribution convergence, source/Babbie integration, operator schema-5 migration, placement and installed qualification remain for later caller-selected assignments. No operator configuration or consumer state was changed.
Evidence:
  - docs/evidence/WM-18-implementation.md
  - docs/plans/WM-18.md
  - /var/tmp/wm18-implementation/full-runtime.log
  - /var/tmp/wm18-implementation/method-check.log
  - /var/tmp/wm18-implementation/assessment-result.json
Continuation:
  - Return control to the invoking coordinator to assess this receipt and select the next concrete assignment; convergence is the first unfinished practice. Commit this read-back returned checkpoint before runtime submission.
Checkpoint complete: 721b0dfe-c8c4-45ac-993a-0dbc01c16525-4

### Advance history
#### Previous complete advance
Invocation: 666cbb60-0364-491d-ade5-8149679d202e
Run: 15258f62-a732-4f8e-96d5-ee64ccb29437
Checkpoint: 666cbb60-0364-491d-ade5-8149679d202e-1
Predecessor: 721b0dfe-c8c4-45ac-993a-0dbc01c16525-4
Phase: prepared
Assignment: Converge the WM-18 source contribution (design, selection, plan, implementation and guidance commits since main 00d48ec) to verified integration on this repository's main via its established Radicle procedure, with independent review covering the cross-contract change, policy prose and interactions per the plan's assessment boundaries, and repairs verified by the Method package check and full runtime suite.
Observation:
  - Clean routing-adjustment at fc1b06b; source contribution since main 00d48ec includes accepted selection f9e5802 and plan 163db4f.
  - No conflicting writer observed; active prepared invocation supplies convergence ownership.
Execution observations:
  - Apply converge with reshape, independent whole-contribution review, repair, publication and verified main integration.
  - Ambient harness hooks and MCP configuration are not independently bounded by the supplied permission profile.
Decisions:
  - Preserve source integration and Babbie delivery as separate milestones; return continue after verified integration.
Evidence:
  - docs/plans/WM-18.md
  - docs/evidence/WM-18-implementation.md
Continuation:
  - Prepare and assess the full contribution, commission independent review, and integrate accepted source through Radicle.
Checkpoint complete: 666cbb60-0364-491d-ade5-8149679d202e-1

### Advance history
#### Previous complete advance
Invocation: 666cbb60-0364-491d-ade5-8149679d202e
Run: 15258f62-a732-4f8e-96d5-ee64ccb29437
Checkpoint: 666cbb60-0364-491d-ade5-8149679d202e-2
Predecessor: 666cbb60-0364-491d-ade5-8149679d202e-1
Phase: in-progress
Assignment: Converge the WM-18 source contribution (design, selection, plan, implementation and guidance commits since main 00d48ec) to verified integration on this repository's main via its established Radicle procedure, with independent review covering the cross-contract change, policy prose and interactions per the plan's assessment boundaries, and repairs verified by the Method package check and full runtime suite.
Observation:
  - Preparation complete; no source repair identified. Local and Radicle main remain 00d48ec.
Execution observations:
  - Method package check and all 374 runtime tests passed; whitespace check passed.
  - Preserve the selected coherent history and commission whole-contribution independent review through managed ordinary dispatch.
Decisions:
  - Retain singleton, explicit practice and versioned historical pairing as the smallest sufficient implementation of the accepted boundary.
Evidence:
  - docs/evidence/WM-18-convergence.md
  - /var/tmp/wm18-converge-tests.log
Continuation:
  - Commit preparation metadata, review the settled complete contribution and repair verified findings before publication.
Checkpoint complete: 666cbb60-0364-491d-ade5-8149679d202e-2

### Advance history
#### Previous complete advance
Invocation: 666cbb60-0364-491d-ade5-8149679d202e
Run: 15258f62-a732-4f8e-96d5-ee64ccb29437
Checkpoint: 666cbb60-0364-491d-ade5-8149679d202e-3
Predecessor: 666cbb60-0364-491d-ade5-8149679d202e-2
Phase: in-progress
Assignment: Converge the WM-18 source contribution (design, selection, plan, implementation and guidance commits since main 00d48ec) to verified integration on this repository's main via its established Radicle procedure, with independent review covering the cross-contract change, policy prose and interactions per the plan's assessment boundaries, and repairs verified by the Method package check and full runtime suite.
Observation:
  - Prepared review range is 00d48ec..502020b; independent managed general/high review remains active.
  - Commit 28e8029 repairs adjacent routing overviews and historical scenario labeling; these documentation interactions remain to be accepted.
Execution observations:
  - Method package check passed with 116 links and the full runtime suite passed 374 tests after documentation repairs.
  - The first dispatch was refused before launch for a malformed copied digest; the request was corrected from a fresh menu and managed dispatch launched successfully.
Decisions:
  - Preserve historical WM-17 scenario instructions as historical evidence and provide a current WM-18 entry point.
Evidence:
  - docs/evidence/WM-18-convergence.md
  - /var/tmp/wm18-convergence/review-request.json
  - /var/tmp/wm18-convergence/settled-tests.log
Continuation:
  - Resolve the whole-contribution review, obtain coverage of later documentation changes, then publish and verify integration.
Checkpoint complete: 666cbb60-0364-491d-ade5-8149679d202e-3

### Advance history
#### Previous complete advance
Invocation: 666cbb60-0364-491d-ade5-8149679d202e
Run: 15258f62-a732-4f8e-96d5-ee64ccb29437
Checkpoint: 666cbb60-0364-491d-ade5-8149679d202e-4
Predecessor: 666cbb60-0364-491d-ade5-8149679d202e-3
Phase: in-progress
Assignment: Converge the WM-18 source contribution (design, selection, plan, implementation and guidance commits since main 00d48ec) to verified integration on this repository's main via its established Radicle procedure, with independent review covering the cross-contract change, policy prose and interactions per the plan's assessment boundaries, and repairs verified by the Method package check and full runtime suite.
Observation:
  - Whole-contribution runtime/architecture review and independent documentation repair review provide settled acceptance with no remaining blocker.
  - Both commissioned managed workers exited 0 with terminal empty groups; served model/effort telemetry was absent.
Execution observations:
  - Review covers 00d48ec..502020b plus accepted documentation delta 502020b..28e8029 and interactions; subsequent state receipts are metadata only.
  - Method check, 374 runtime tests and link/anchor checks passed after repair.
Decisions:
  - Carry valid review coverage forward over receipt-only changes; no history rewrite or source interaction remains uncovered.
Evidence:
  - docs/evidence/WM-18-convergence.md
  - /var/tmp/wm18-convergence/review/result.json
  - /var/tmp/wm18-convergence/docs-review/result.json
Continuation:
  - Commit accepted state, publish the exact range to Radicle, verify revision/head, integrate and run fresh target checks before merge readback.
Checkpoint complete: 666cbb60-0364-491d-ade5-8149679d202e-4

### Advance history
#### Previous complete advance
Invocation: 666cbb60-0364-491d-ade5-8149679d202e
Run: 15258f62-a732-4f8e-96d5-ee64ccb29437
Checkpoint: 666cbb60-0364-491d-ade5-8149679d202e-5
Predecessor: 666cbb60-0364-491d-ade5-8149679d202e-4
Phase: in-progress
Assignment: Converge the WM-18 source contribution (design, selection, plan, implementation and guidance commits since main 00d48ec) to verified integration on this repository's main via its established Radicle procedure, with independent review covering the cross-contract change, policy prose and interactions per the plan's assessment boundaries, and repairs verified by the Method package check and full runtime suite.
Observation:
  - Radicle patch/revision c20acc6bb67137ca5e8409c38aefce07b8d3d5a6 publishes accepted head 34717a0 and records independent acceptance.
  - Main fast-forwarded from unchanged target 00d48ec to 34717a0 in the clean established checkout.
Execution observations:
  - Published diff matches the accepted Git range byte-for-byte. Fresh integrated Method and whitespace checks passed.
  - Full runtime suite is running on main; canonical target publication and merged-status readback remain.
Decisions:
  - Keep active routing-adjustment worktree and branch; unrelated worktrees are not owned by this stage.
Evidence:
  - docs/evidence/WM-18-convergence.md
  - /var/tmp/wm18-convergence/published.diff
  - /var/tmp/wm18-convergence/integration-tests.log
Continuation:
  - After passing target tests, publish main and verify Radicle merge, then record returned checkpoint, commit and integrate receipt metadata before submitting continue.
Checkpoint complete: 666cbb60-0364-491d-ade5-8149679d202e-5

### Advance history
#### Previous complete advance
Invocation: 666cbb60-0364-491d-ade5-8149679d202e
Run: 15258f62-a732-4f8e-96d5-ee64ccb29437
Checkpoint: 666cbb60-0364-491d-ade5-8149679d202e-6
Predecessor: 666cbb60-0364-491d-ade5-8149679d202e-5
Phase: returned
Assignment: Converge the WM-18 source contribution (design, selection, plan, implementation and guidance commits since main 00d48ec) to verified integration on this repository's main via its established Radicle procedure, with independent review covering the cross-contract change, policy prose and interactions per the plan's assessment boundaries, and repairs verified by the Method package check and full runtime suite.
Observation:
  - WM-18 Method source is independently accepted and integrated into main at 34717a0a10f6bc24272ce1e9ff1e97c63c158a0f.
  - Radicle patch/revision c20acc6bb67137ca5e8409c38aefce07b8d3d5a6 reads back accepted and merged; canonical main matches.
Execution observations:
  - Fresh integrated Method package check and all 374 runtime tests passed; whitespace and publication diff checks passed.
  - Both managed reviewers have terminal empty groups. Operator configuration is unchanged; Babbie consumer and installed delivery were excluded.
  - Active routing-adjustment checkout and branch are preserved; no unrelated worktree cleanup was attempted.
Decisions:
  - Disposition continue: this integration return condition is met, while the immutable verified-shipping endpoint remains unfinished.
  - Coverage combines whole-contribution review and independent accepted documentation repair; later record-only receipts preserve coverage.
Evidence:
  - docs/evidence/WM-18-convergence.md
  - docs/plans/WM-18.md
  - /var/tmp/wm18-convergence/integration-tests.log
  - /var/tmp/wm18-convergence/review/result.json
  - /var/tmp/wm18-convergence/docs-review/result.json
Continuation:
  - After reading this returned checkpoint, commit scoped integration/return metadata, fast-forward and publish that receipt on main, verify clean Git and target ancestry, then submit continue.
  - Return control to the invoking coordinator to select ship for Babbie consumer integration, operator schema-5 configuration, placement and installed qualification; do not launch another stage here.
Checkpoint complete: 666cbb60-0364-491d-ade5-8149679d202e-6

### Advance history
#### Previous complete advance
Invocation: 24b16df0-a4a6-4830-82ec-b4140eff22fb
Run: 15258f62-a732-4f8e-96d5-ee64ccb29437
Checkpoint: 24b16df0-a4a6-4830-82ec-b4140eff22fb-1
Predecessor: 666cbb60-0364-491d-ade5-8149679d202e-6
Phase: prepared
Assignment: Ship WM-18: prepare, test (tests/run), review and integrate Babbie Ops' vendor/weforge-method pin at the integrated Method revision; place with host method and perform byte/mode readback, idempotent repeat and preservation/controller-identity fingerprints; then, as separately authorized by the caller, prepare the operator schema-5 routing file; then qualify in fresh Codex and Claude caller sessions per plan Task 3 and record separate receipts in docs/roadmap.md.
Observation:
  - Method worktree is clean at integrated delivery-record head 25d5b3e with accepted source 34717a0; Babbie main is clean at c33151b and operator routing is expected at the supplied schema-4 digest.
Execution observations:
  - Apply ship WM-18 only: consumer pin and review/integration, established host placement/readback, authorized schema-5 config transition, then fresh installed Codex and Claude qualification.
Decisions:
  - Preserve source, consumer integration, placement, operator configuration and routed qualification as separate receipts; controller activation, restart and image rebuild remain excluded.
Evidence:
  - docs/delivery.md
  - docs/plans/WM-18.md
  - docs/evidence/WM-18-convergence.md
Continuation:
  - Inspect Babbie delivery mechanics and existing target state, then prepare and verify the consumer change before any host placement.
Checkpoint complete: 24b16df0-a4a6-4830-82ec-b4140eff22fb-1

### Advance history
#### Previous complete advance
Invocation: 24b16df0-a4a6-4830-82ec-b4140eff22fb
Run: 15258f62-a732-4f8e-96d5-ee64ccb29437
Checkpoint: 24b16df0-a4a6-4830-82ec-b4140eff22fb-2
Predecessor: 24b16df0-a4a6-4830-82ec-b4140eff22fb-1
Phase: in-progress
Assignment: Ship WM-18: prepare, test (tests/run), review and integrate Babbie Ops' vendor/weforge-method pin at the integrated Method revision; place with host method and perform byte/mode readback, idempotent repeat and preservation/controller-identity fingerprints; then, as separately authorized by the caller, prepare the operator schema-5 routing file; then qualify in fresh Codex and Claude caller sessions per plan Task 3 and record separate receipts in docs/roadmap.md.
Observation:
  - Method main 25d5b3e and accepted source 34717a0 are verified; Babbie canonical main is clean at integrated consumer commit e66dbce pinning 25d5b3e.
Execution observations:
  - Method package check and 374 runtime tests passed; Babbie tests/run passed 158 tests and health fixtures after a clean sequential rerun.
  - Independent configured focused/medium review accepted consumer range c33151b..e66dbce without findings; Radicle patch 3ddc472 is accepted and merged.
Decisions:
  - The initial concurrent Babbie failure is classified as verification setup interference from Method-generated Python caches, not a candidate defect; the isolated rerun is the acceptance result.
Evidence:
  - docs/evidence/WM-18-delivery.md
  - /var/tmp/wm18-ship/babbie-review/result.json
  - /var/tmp/wm18-ship/babbie-tests.log
Continuation:
  - Capture pre-placement preservation fingerprints and place the integrated Babbie pin with host method; verify exact bytes, modes, repeat idempotence and unchanged operator configuration before its separately authorized schema transition.
Checkpoint complete: 24b16df0-a4a6-4830-82ec-b4140eff22fb-2

### Current advance
Invocation: 24b16df0-a4a6-4830-82ec-b4140eff22fb
Run: 15258f62-a732-4f8e-96d5-ee64ccb29437
Checkpoint: 24b16df0-a4a6-4830-82ec-b4140eff22fb-3
Predecessor: 24b16df0-a4a6-4830-82ec-b4140eff22fb-2
Phase: returned
Assignment: Ship WM-18: prepare, test (tests/run), review and integrate Babbie Ops' vendor/weforge-method pin at the integrated Method revision; place with host method and perform byte/mode readback, idempotent repeat and preservation/controller-identity fingerprints; then, as separately authorized by the caller, prepare the operator schema-5 routing file; then qualify in fresh Codex and Claude caller sessions per plan Task 3 and record separate receipts in docs/roadmap.md.
Observation:
  - WM-18 is delivered: accepted Method and Babbie source are integrated, exact installed placement and authorized schema-5 configuration are verified, and both fresh installed caller runs reached fulfilled endpoints.
Execution observations:
  - Placement read back 37 distribution and 40 skill-profile files, repeated unchanged, and preserved controller identity; fresh Codex run a508ebdd and Claude run 5fd42b59 each exercised orchestrate, converge, ordinary delegates/review and an unrelated ship stage.
Decisions:
  - Return fulfilled because the supplied ship stage verifies the immutable WM-18 endpoint; no later WM-18 practice remains and no controller activation, restart, image rebuild, permission broadening or tier change occurred.
Evidence:
  - docs/evidence/WM-18-delivery.md; Babbie e66dbce and patch 3ddc472; placement receipts and caller artifacts under /var/tmp/wm18-ship; operator digest 1d1ab201d4834ad2cd55a8b34796bee328c218817be63af22407139eaaf69497.
Continuation:
  - Commit this returned checkpoint with the scoped WM-18 delivery records, integrate the record-only commit, verify clean Git state, then submit fulfilled through the runtime bridge.
Checkpoint complete: 24b16df0-a4a6-4830-82ec-b4140eff22fb-3

## WM-16 coordinator endpoint assessment, 2026-09-19

Source receipt 26 returned `fulfilled` with no barriers or unsettled attempts.
The coordinator verified Method delivery-record integration `faf6978`, Babbie
`63d6a1e`, installed payload `b637e222`, clean fixture trees and committed records
matching both returned snapshots. Explicit fresh installed discovery then passed
in Codex and Claude (exit 0), including all eleven catalog entries, actual policy
and upstream-skill loads, installed command resolution and unchanged routing.
The [delivery evidence](evidence/WM-16-delivery-20260919.md#coordinator-endpoint-readback)
and [durable readback](evidence/WM-16-delivery-readback.json) retain these results,
setup limits and the corrected convergence-evidence locator. The subordinate
[WM-16 plan](plans/WM-16.md) now distinguishes completed delivery from its dated
qualification failures. This receipt-only reconciliation preserves the generated
returned checkpoint and requires no repin or placement. Next action: `progress`.

## WM-12 shipping checkpoint, 2026-09-18

The caller invoked `/ship WM-12`, authorizing the established Babbie consumer
integration and delivery to both controller profiles through the
[runtime delivery procedure](delivery.md#runtime-delivery-procedure). This is a
standalone shipment; the returned advance and converge checkpoint below keep
their own identities. At entry, Method `main`, `rad/main` and this branch were
`fba4a2b` (WM-12 integration `8bcc932` plus its record-only receipt), clean;
Babbie `main` was `00efb65`, pinning `dbcc92a`; installed profiles held
`dbcc92a`; routing was schema 3 at digest `2cb43154…eadf6`. No known conflicting
writer or runtime handle was supplied or observed; global writer visibility is
unavailable. The maintained [delivery evidence](evidence/WM-12-shipping.json)
retains the reviews, placement, readback, preservation, menu, fresh-session
responses, stage routes and fixture receipts; local artifacts are under
`/var/tmp/wm12-ship`.

**Shipped and verified; standalone request fulfilled.** Release `fba4a2b`
includes WM-12 (Tasks 1–3). Its installed payload differs from `dbcc92a` only in
three skill files (policy, assessment reference, orchestrate); the runtime
distribution is byte-identical, confirmed on source and on the installed
distribution directories.

- **Source acceptance.** On the integrated target, the method check passed (10
  skill definitions, 114 links, seven policy payloads, Codex resolver, 16 runtime
  files) and the runtime suite ran 330 tests OK.
- **Consumer integration.** Babbie `dd8f12f3e08555bc4c05840fd5acd312a0a11245`
  pins `fba4a2b` with a changelog entry, through patch `6f6e259`. The first
  revision (`461b3a1`) was reviewed through configured routing, tier `specified`
  (approach and acceptance supplied) and effort `medium` (pin, installer/manifest
  and changelog as one consistency pass), Codex gpt-5.6-luna, session
  `01a0b4cb-c2d3-7a80-80a5-525ceb8e2382`: not accepted. It blocked on the
  changelog's "Only skill text changes", which overstated the scope; the source
  range also carries WM-12 records and evidence. Revision `eb64721` (`dd8f12f`)
  limits that claim to the installed payload. A confirmation review,
  `specified`/`low`, luna, session `01a0b4d0-73a1-7363-84ae-be54d1cbe736`, accepted
  it. The patch was accepted on that revision and Babbie `main` was
  fast-forwarded from `00efb65` to `dd8f12f`. Radicle read the patch back as
  merged, with `rad/main` at `dd8f12f`. Candidate (both revisions) and integrated
  `tests/run` each passed 129 tests plus health fixtures; the integrated submodule
  is clean at the pin. Initializing the Radicle submodule in a new worktree
  needed `-c protocol.rad.allow=always -c protocol.file.allow=always`.
- **Installed distribution.** `host method --json` from the integrated checkout
  placed revision `fba4a2b` and eleven skills with `changed: true`. Readback
  matched all 37 distribution files and every declared skill file in both
  harnesses by exact bytes and mode, and the command real path is the revision's
  `bin/weforge-run`. Repeat placement returned `changed: false`. All 930
  unrelated skill/plugin files, seven earlier revision directories and the
  controller image, start time and unit bytes matched the pre-placement
  fingerprints. There was no rebuild, activation or restart, and the routing
  configuration (digest, mode 0600) is unchanged.
- **Fresh installed discovery.** Codex session
  `01a0b4db-1796-7720-a2b9-166cda498195` (gpt-5.6-terra/high requested) and
  Claude session `15146825-4e54-44a8-a56a-b3ab42085da7` (claude-opus-5/high
  requested; model exposed) each found all eleven skills and loaded the installed
  policy, quoting its new WM-12 clause from their harness profile. Both then
  loaded upstream brainstorming (Codex by explicit filesystem path, Claude
  natively) and resolved `weforge-run` to the `fba4a2b` distribution. Each ran
  help, the schema-3 menu and discovery, with no Method source checkout on the
  load path. The first Codex launch stalled waiting on stdin before any model
  turn; it was killed and relaunched with `</dev/null`.
- **Fresh installed lifecycle.** Two new fixtures (`bb7614d`) reuse the
  byte-identical reviewed WM-11 report source. Each fresh caller received only
  the named Run invocation, selected shipping as the remaining practice and
  supplied one `specified`/`medium` stage (Codex gpt-5.6-luna):
  - Codex caller `01a0b4dc-45dc-7890-bf96-07336d93cd25`, run
    `00706ba5-5a5a-43cd-a832-a20a5a7448bb`, stage invocation
    `1984e7d0-bff8-47ce-9fb4-09a30209f8e2`, delivery commit `72ddae3`.
  - Claude caller `81806318-9f11-4e9c-a8de-153c13ec2a3f`, run
    `d9a24bac-f6c3-42ce-b124-09f483887624`, stage invocation
    `af5e44df-7e39-4b31-90a7-69f8c5f7b026`, delivery commits `cf44e3e` and
    `caea9cd`; the second added the run identity to the checkpoint.

  Independent readback confirmed `fulfilled`/returned for both, with no barriers,
  pending answers or unsettled attempts. Git was clean and `src`/`tests` were
  unchanged. Source and delivered SHA-256 matched
  (`feccefded58a5a45da049c682bd4acaa65fb7830549817bf25963b43f4570a02`), the
  receipts bind source commit `bb7614d`, tests pass and the delivered CLI printed
  `{"lines": 2, "words": 3}`.

**Qualification limits.** The fresh sessions establish installed discovery,
remaining-practice selection and shipping readback with the WM-12 skill text.
They do not re-qualify WM-12's assessment commissioning. Its source
qualification and limits, including the observed compliance variance of the
economical Claude caller, stand in the
[WM-12 evidence](../methodologies/superpowers/checks/evidence/wm12/README.md) as
input to the planned methodology upgrade. Both fixture records again keep the
imported "no run is registered" sentence beside a correct returned checkpoint.
Empty `inspect` still says "version 1 request". Both stage routes were Codex.
Served model and effort are not exposed for Codex, and Claude exposes only the
model. These are carried follow-ups, not failed target readbacks.

**Cleanup.** The Babbie `wm12-delivery` worktree is clean and integrated and is
retained, as earlier delivery worktrees are, because it holds an initialized
submodule. The active Method worktree and unrelated worktrees are preserved.

**Next action.** `/progress` (Codex `$progress`). No shipment blocker remains.

## WM-12 converge checkpoint, 2026-09-18

**Request and endpoint.** Bare `/converge WM-12` was invoked directly on
2026-09-18. It sets this contribution's endpoint to verified integration: review,
Radicle patch, merge into `main`, local Radicle publication, merge readback and
cleanup of safely integrated owned work. It grants no delivery, installation or
operator-configuration authority; delivery remains a later `ship` stage. This is
a standalone converge, not an objective advance, so the returned implementation
advance above keeps its own identity and final disposition.

**Contribution and target.** Branch `intelligence-optimization`, from base
`8109193` through the commit recording this checkpoint: `b9d1799` scope and planning
refresh, the method repairs `61e256a` and `6f6e1cc`, recipe and evidence
`a7d23e3`..`3b0b28e`, the returned advance record `2030780`, the preparation
repair `345bfe4` and this record. Target `main` and `rad/main` were `8109193`
when converge began, so the contribution is a fast-forward. No other unit's work
is carried.

**Preparation.** `/reshape` preserved the unpublished history rather than
consolidating the evidence-repair commits. The retained reviews and the evidence
README's provenance table cite `b9d1799`, `a7d23e3`, `1eeb277` and `64c54f9` as
reviewed ranges; rewriting would break exactly the inspectability condition 6
rests on. `345bfe4` removes the intelligence design's stale "next:
`$orchestrate WM-12`" and "live trials remain" statements and points to the
evidence and this record instead of naming a transient next action.

**Review coverage.** Reused: `final-review-1.txt` (`b9d1799..a7d23e3`, found the
method repairs coherent with plan-work, orchestrate, converge, reshape and Run)
and `final-review-2.txt`/`-3.txt` for the evidence repairs, each within its
retained range; and the plan snapshot's independent approach assessment. None of
those accepted the settled whole. Uncovered and reviewed here: the scope and
planning prose `8109193..b9d1799`, everything after `64c54f9`, a fourth
reviewer's disputed finding, and the consistency of every current-state claim.

**Final review.** Dispatched through configured routing, tier `established` (review
is a known practice applied to a concrete bounded delta) and effort `medium`
(several one-way dependencies feeding one consistency synthesis; the method source
itself was already covered), resolving to Codex `gpt-5.6-terra` under menu digest
`2cb43154…eadf6`, session `01a0b493-1246-7940-bebc-60ece9842543`, exit 0; served
model and effort were not exposed. Verdict: not accepted, one blocking finding.
The top status, unit row, returned advance and plan header named `3b0b28e` as the
current reviewed state although the settled head was `345bfe4`. This checkpoint
repairs it by delimiting `3b0b28e` as the returned advance's snapshot and making
this checkpoint own current state. The reviewer rejected the fourth reviewer's
finding (session `01a0b418-f8bb`, luna specified/low, on `b591dee`) that
`final-review-3.txt` does not cover `1eeb277..64c54f9`: that review's request named
the range and its own checks cover the resulting tree, and the provenance table in
`3b0b28e` accurately records it. This matches the controller's earlier reading
from the retained request. The reviewer found the recorded limits candid and the
retained sessions, fixtures, assessments and evaluator proportionate to six distinct
acceptance conditions, with no materially simpler sufficient structure. The
request, response and artifacts are under `/var/tmp/wm12-converge/review1/`; this
paragraph is their durable summary.

**Checks.** `python3 methodologies/superpowers/checks/check.py` passes (10 skill
definitions, 114 local links, seven policy payloads, Codex harness/resolver, 16
runtime distribution files); `git diff --check 8109193..HEAD` passes. No
execution code changed, so no runtime suite applies; no Babbie change.

**Confirmation.** `8bcc932` records this checkpoint and repairs the blocking
finding. A confirmation review of `345bfe4..8bcc932`, tier `specified` (finding and
repair supplied) and effort `medium` (several records and the prior review's
artifacts cross-checked in one pass), resolved to Codex `gpt-5.6-luna`, session
`01a0b498-24d0-7332-9fc8-1f7d0d286acb`, exit 0: **accept**. It found no current-state
record presenting `3b0b28e` as the head, the returned advance adequately delimited,
the checkpoint's provenance and coverage supported by the review artifacts and
evidence, and no unsupported acceptance, integration or delivery claim. Artifacts
are under `/var/tmp/wm12-converge/review2/`.

**Integration receipt.** Radicle patch `4ef4bf4`
(`4ef4bf463613df122ff3f07ad35aa52dc61eba96`), revision `4ef4bf4`, range
`8109193..8bcc932`, target `refs/heads/main`. Opened with the reviewed series;
read back head `8bcc932` and base `8109193`, then accepted on that exact revision
with the provenance, coverage, verdicts, checks and limits above. No history was
rewritten, so there is no equivalence mapping. Target `main` was rechecked
immediately before integration: `8109193` locally, at `rad/main` and on
`git ls-remote`. It was fast-forwarded to `8bcc932` in its own clean checkout
(`/var/home/core/src/weforge-method`), preserving every reviewed commit. Fresh
checks on the integrated target: method check (10 skill definitions, 114 local
links, seven policy payloads, Codex harness/resolver, 16 runtime distribution
files), runtime suite 330 tests OK in 52.035 s, `git diff --check 8109193 8bcc932`,
and a clean tree with no untracked files. Pushing `main` to local Radicle storage
updated the canonical reference to `8bcc932` and read the patch back as merged;
ancestry confirms `8bcc932` is contained in `rad/main`. Replication was left to
Radicle; seed availability was not a completion gate. This receipt is recorded in
a following record-only commit on `main`.

**Cleanup.** This converge created no recovery branch or worktree, so nothing
was removed. `intelligence-optimization` and its worktree are the active
session's and are preserved. `run-workflow-repair`, its worktree and the older
`recovery/*` branches are not this session's and were not touched.

**Limits.** Integration is not delivery: at converge, installed profiles held `dbcc92a`,
and the two method repairs reached Babbie only through `ship`, since done (see the
[WM-12 shipping checkpoint](#wm-12-shipping-checkpoint-2026-09-18)). The qualification
limits in the [evidence](../methodologies/superpowers/checks/evidence/wm12/README.md)
and the returned advance stand unchanged, including the Claude-caller commissioning
compliance variance, which is input to the planned methodology upgrade. Both
converge reviewers are agent assessments recorded under the local signing
identity, not human review; served model and effort were not exposed.

**Next action (satisfied by the shipping checkpoint).** `/ship WM-12` (Codex `$ship WM-12`) to deliver `8bcc932` or a later
integrated revision to both Babbie profiles through the
[runtime delivery procedure](delivery.md#runtime-delivery-procedure), when that
authority is supplied; otherwise `/scope` for a subsequent unit. Converge grants
no deployment authority.

## WM-12 planning refresh, 2026-09-18

**Request and return.** Standalone `$plan-work WM-12` refreshed only the remaining
qualification and final acceptance in [Task 3](plans/WM-12.md#task-3--qualify-decisions-and-the-coherent-result).
Planning is ready; all six selected acceptance conditions and exclusions remain.
Tasks 1–2 are integrated/placed, while live methodology qualification, the bounded
comparison and final acceptance are incomplete. No objective run was created.

**Reconciliation and plan.** HEAD, local main and rad/main are `8109193`;
WM-11 import and Tasks 1–2 commits are ancestors. The three pre-existing scope
edits in this record, the plan and intelligence design were preserved. The source
contracts, dispatch validation/resolution, runtime ownership, fixture recipe and
WM-15 review/routing/delivery evidence were inspected. The plan maps reusable
coverage and its limits, then schedules a pilot, reversed fresh caller chain with
managed execution, focused failure/complexity cases and one paired direct arm.
It distinguishes invoking callers from routed workers; no operator assignment
change, new harness or reporting subsystem is needed. Later briefs are prepared
against actual fixture source. Necessary repairs renew affected checks/review;
changed accepted intent or binding semantics stop dependent work for a decision.

**Independent approach assessment.** Configured dispatch requested `open`/`high`
→ Codex `gpt-6-astra`, session `01a0b33b-7772-7481-8b1e-7ac2f78f1019`.
The brief challenged bounded trial approaches and interacting coverage,
comparison, neutrality and ownership constraints; the role supplied no route
default. The current schema-3 menu read matches shipped digest
`2cb43154ee024e37ed3f10bcc1c5f59b093f10a166ff56267d3cc7c5466eadf6`, with unchanged
Codex `danger-full-access`/`never` profile. Execution exited 0 with the process
group settled; served model and effort were not exposed. The reviewed plan's
SHA-256 is `6029ef6e735e01c4387e923f874de727ab951412c4010f1df97e43d72952ade4`;
request, reviewed snapshot and complete response remain under
`/var/tmp/wm12-plan-3hxsg6fc/`.

The assessor retained the proposed two chains, direct arm and focused variants
as proportionate, but blocked readiness because pilot repairs could change the
candidate before the comparison arm ran. The plan now freezes the candidate,
configuration, acceptance procedure and accounting boundary before measurement;
affected paired observations renew after repairs, retaining failed effort and
separate qualification overhead. Controller inspection verified this prescribed
repair; no second independent review was run. Non-blocking cautions are explicit:
actor prompts remain neutral and may reject an unsuitable seeded case; ordinary
dispatched workers cannot serve as invoking coordinators. No accepted outcome or
binding interface changed. Pilot and coherent-result assessment remain execution
obligations. This assessment does not establish behavioral or economic success.

**Checks and limits.** Fresh method validation passed: 10 definitions, 110 local
links, seven policy payloads, Codex harness/resolver checks and 16 runtime
entries. Changed planning links/anchors and `git diff --check` pass. No runtime
or Babbie suite was needed for planning-only document changes, and no fixture,
new test or live methodology trial was implemented or run. Menu inspection is a
fresh prerequisite read, not a repetition of installed placement qualification.
No known conflicting writer was supplied or observed; the preceding advance is
returned, no runtime participation directory was found in this worktree/common
Git directory, and the record matched its read snapshot before replacement.
Global writer visibility is unavailable. The assessment worker has settled.

**Next action:** `$orchestrate WM-12` (Claude `/orchestrate WM-12`) to execute the
ready Task 3. This planning-only request is fulfilled; integration and delivery
remain separate stages.

## WM-12 scope refresh, 2026-09-18

**Request and return.** `$scope WM-12` selects the unfinished portion of the
existing unit. This standalone assignment ends with reconciled selection and a
planning handoff. The accepted outcome, six acceptance conditions and exclusions
in the [selection](#selected-unit-wm-12--prepared-execution-with-strong-assessment)
remain unchanged; no new unit or design decision is needed.

**Baseline and reusable evidence.** The worktree was clean at `8109193`; local
`main` and `rad/main` resolve to the same commit. WM-11 import `4ed2b4d` and
WM-12 Tasks 1–2 (`cb07d6d`, `78ec528`) are contained in this baseline. The
[WM-15 converge checkpoint](#wm-15-converge-checkpoint-2026-09-18) records
independent coverage of the previously uncovered WM-12 source and its interactions,
including the preparation wording repair. Reuse that coverage within its recorded
limits; the missing final WM-12 acceptance is not a reason to repeat all source
review. The [shipping checkpoint](#wm-15-shipping-checkpoint-2026-09-18) records
Method `dbcc92a` / Babbie `00efb65`, exact placement in both profiles and the
operator-authorized schema-3 configuration. This invocation inspected those
receipts, not the live delivery target. Placement and routing qualification do
not establish WM-12's methodology outcome or economic benefit.

**Selected remaining work.** A Codex or Claude coordinator must demonstrate a
useful, verified change through preparation, configured execution, substantive
assessment and warranted repair, then hand the maintained decisions and evidence
to a fresh context. Keep the existing Task 3's cross-harness continuation,
ordinary and managed entry paths, information-gap versus failed-assumption cases,
unnecessary versus justified complexity, proportionate preparation bypass and
bounded prepared/direct comparison together. These qualify the same consumer
outcome; separating an evidence-only unit would leave WM-12 unfinished.

All six acceptance conditions still apply. Record observed decisions and source
results, applicable assessment boundaries, final acceptance independence, requested
and exposed served settings, total available effort/elapsed evidence and unknown
telemetry. Classify actual missions by remaining latitude and choose effort
separately; no role supplies a tier or strongest-model requirement. The installed
operator assignments remove the former configuration setup dependency, but their
suitability for these missions remains to be demonstrated.

**Planning boundary.** Refresh the [existing plan](plans/WM-12.md), preserving
completed work and valid reviews. Map WM-15 classification, compatibility and
permission evidence to Task 3 before scheduling trials; repeat only uncovered or
invalidated behavior. Its routing examples are not mandatory additional WM-12
implementation journeys. Pilot the methodology path before expanding coverage,
and retain the comparable alternative and independent final acceptance. Use
existing fixture recipes and evidence locations; no benchmark framework, reporting
feature (WM-13), provider support (WM-14), unrelated runtime repair, operator
configuration change or profile installation is selected. Necessary repairs
revealed by qualification remain bounded by the accepted outcome. Integration
and delivery of any resulting change are later stages.

**Observations and limits.** The prior advance is returned. No runtime
participation directory exists in this worktree's Git directory or common Git
directory; no conflicting writer handle was supplied or observed. Global writer
visibility is unavailable. Close inspection covered WM-12 selection and plan,
shared preparation/assessment source, WM-15 review and delivery receipts; fixture
and delivery guidance were surveyed. This is author reconciliation, not a fresh
behavioral trial or independent assessment. No executable source, installed configuration,
Babbie checkout or delivery target was changed.

**Verification.** The method check passed (10 definitions, 110 local links,
seven policy payloads, Codex harness/resolver and 16 runtime distribution files).
All eight added Markdown links/anchors resolve, cited source/release commits are
ancestors of `HEAD`, and `git diff --check` passes. Runtime and Babbie suites were
not rerun for this planning-document-only change. No fresh-reader or behavioral
qualification is claimed.

**Planning handoff (satisfied by the checkpoint above):** `$plan-work WM-12`
refreshed remaining qualification and acceptance work against `8109193`. Selection fulfilled;
implementation and live trials were not started by this request.

## WM-15 shipping checkpoint, 2026-09-18

The caller invoked `$ship WM-15`, authorizing the established Babbie consumer
integration and delivery to both controller profiles. Source `dbcc92a` is clean,
integrated on local and Radicle main, and contains accepted WM-15 plus the
previously recorded partial WM-12 work. This standalone shipment does not
complete WM-12. At entry Babbie main was `9194104`, pin `7f14e7a`; installed
routing was schema 2 at digest `23e20868a5984dece84a9a44da6bd07ade77373b7682f79e5affab9975d35232`.
No known conflicting writer or active runtime handle was supplied or observed;
global writer visibility is unavailable. The prior advance returned.

**Shipped and verified; standalone request fulfilled.** Integrated source checks
passed: method package/reference validation and 330 runtime tests. Babbie
`00efb65cea4b9d201d1fd13e622dc39d89cf7271` pins `dbcc92a`, accepted and merged
through patch/revision `95eb05a9f253f0b15c7a39ad6f0152bf4e0637ca`. Independent
consumer reviewer: Codex gpt-5.6-terra/medium requested, session
`01a0b2e6-f1bd-7163-acaa-2155af7be18e`; no served-model telemetry, no blocking
findings. Candidate and integrated Babbie checks each passed 129 tests and
health fixtures. An earlier candidate check correctly rejected the unstaged
gitlink mismatch (18 failures); staging the intended pin resolved that setup
error before review or integration.

`host method` placed 37 distribution files and eleven declared skills in both
profiles from `dbcc92a`; exact bytes/modes and command target were read back.
Repeat placement returned `changed: false`. All 932 unrelated skill/plugin
files, six earlier distribution directories, controller image/start time and
unit bytes matched before/after fingerprints. No rebuild, activation or restart.
Installed schema-3 menu digest is
`2cb43154ee024e37ed3f10bcc1c5f59b093f10a166ff56267d3cc7c5466eadf6`;
configuration mode 0600 and both permission profiles are preserved. Local
receipts are under `/var/tmp/wm15-ship`; the maintained
[delivery evidence](evidence/WM-15-shipping.json) retains the consumer review,
placement, file hashes/modes, preservation results, menu, check outputs,
fresh-session responses, stage routes and durable shipping receipts. Raw event
streams remain local; they are not needed to interpret the retained receipts.

WM15-SHIP-Q1 resolved by the caller: “Please do infer from the old categories.
The names changed, the model choices didn’t.” This explicitly authorizes the
operator configuration migration: specified inherits mechanical execution
(Codex gpt-5.6-luna), established inherits implementation/investigation (Codex
gpt-5.6-terra), and open/foundational inherit conceptual design (Codex gpt-6-astra).
Both existing permission profiles retain their exact key/value pairs. The old
configuration is preserved privately. The candidate was validated against the
integrated source before the atomic switch, then read back through the installed
command. No model choice or permission value was changed by inference.

**Fresh installed discovery.** Codex session
`01a0b2ea-50f3-72e0-9b8b-d33cb624e48a` (gpt-5.6-terra/high requested) and
Claude session `dd20fd14-4225-41b3-911f-e23f764856c8` (claude-opus-5/high
requested; model exposed) each discovered all eleven skills, loaded the installed
policy before upstream brainstorming, resolved the exact installed command and
ran help, schema-3 menu and discovery successfully. Codex actually read the
upstream files through the supported explicit filesystem path; Claude used native
Skill loading. Codex used inspect help because no body was registered; Claude
also read the empty inspection result. No Method source checkout was on their
load path. Served effort was not exposed; Codex served model is unknown.

**Fresh installed lifecycle.** Two new accepted fixtures reused byte-identical
reviewed WM-11 report source/tests. Each fresh caller received only the named
Run invocation, selected shipping as the remaining practice and supplied one
`specified`/`medium` stage, resolving to Codex gpt-5.6-luna under the installed
schema-3 menu. No stage-authoring or routing coaching was supplied.

- Codex caller `01a0b2ec-1f8c-7ec2-8ad1-c3bf3b40c4f9`, run
  `1f4af816-0319-4199-8d81-7e85ab49cff7`, invocation
  `fd595792-310c-40bb-b056-86e6385771aa`, delivery commit `28d4446`.
- Claude caller `e0f38e68-4986-4f8d-b3c8-00f6603b89b0`, run
  `fc4ff9b5-46cb-4be7-82e1-c38236efb152`, invocation
  `6b7566af-506c-49a3-bbc9-e40e0e966a46`, delivery commit `952ef2f`.

Both returned `fulfilled` through the bridge and their callers waited for and
assessed durable receipts. Independent readback confirmed no barriers/pending
answers, clean Git, source commit `b90dd277edffe18399af4fa8d45bbaffe9955583`,
source and delivered SHA-256
`feccefded58a5a45da049c682bd4acaa65fb7830549817bf25963b43f4570a02`, two passing
tests and delivered CLI output `{"lines": 2, "words": 3}`. Reuse of WM-11
lifecycle regression coverage and WM-15 routing/capability/source trial evidence
is bound to the installed bytes through distribution readback; these new trials
separately establish installed discovery, remaining-practice selection and
shipping through schema-3 routes.

**Qualification limits.** These bounded trials do not claim perfect methodology
compliance. Both fixture records retain a stale initial “shipping unfinished/no
run” sentence alongside their correct returned checkpoints; Claude reported it but
incorrectly inferred that correcting it would require a new run. Their target
and durable receipt checks pass, but complete narrative reconciliation is not
qualified by these trials. The empty `inspect` next-action hint still says
“version 1 request” (present at the prior release too); discovery and the installed
policy correctly use version 2. These are recorded follow-up defects, not failed
target readbacks or authority to expand this release into unrelated runtime
repairs. Codex’s initial shell wrapper containing temporary-directory deletion
was rejected before launch; the caller removed that cleanup and the single stage
then ran successfully. Initial readback scripting assumed the receipt hash key
was `sha256`; Codex used the equally valid `source_sha256`, and direct inspection
and corrected readback verified its actual receipt without changing the target.
WM-15’s retained tier-boundary and served-effort telemetry limits remain. Both
installed stage routes were Codex; this is no new Claude-stage qualification or
proof of WM-12’s unfinished end-to-end methodology outcome.

**Cleanup:** the consumer worktree is clean and integrated. Git refused ordinary
worktree removal because it contains a submodule; its initialized checkout and
branch were retained after restoring the deinitialized submodule. No forced
cleanup was used. The active Method worktree and unrelated worktrees are preserved.

**Next action:** `$progress`. No shipment blocker remains.

## WM-15 converge checkpoint, 2026-09-18

Historical stage at converge return: **integrated into `main` at `8e8f86c`
through patch `f54ebaf`; not yet delivered.** The shipping checkpoint above owns
current delivery state.
Bare `/converge WM-15` was invoked directly, which sets this contribution's
endpoint to verified integration: merge, local Radicle publication, merge
readback and cleanup of safely integrated owned work. It grants no delivery
authority, and the installed placement and operator configuration are untouched.

**Contribution and target.** Branch `intelligence-optimization`, complete range
`e8ba0b6..21be0c0`. It carries more than WM-15: the intelligence-optimization and
mission-routing designs, the WM-12 selection and plan, WM-12 Tasks 1 and 2
(`cb07d6d`, `78ec528`), and then WM-15's nine implementation commits. WM-15 is
built on Tasks 1–2, so integrating it integrates them; they are judged here as
integrated work, not as a finished WM-12. WM-12's Task 3 live trials and final
review remain outstanding and are not claimed.

**The target had moved.** The implementation checkpoint recorded `main` at
`e8ba0b6`; it was `4513e2e` (also `rad/main`) when this converge began, carrying
the DOC-1 documentation-skill repair and its delivery receipt through merged
patch `fb0059d`. `da6414e` merges that target in, so the reviewed and published
result is the combined one. The single conflict was the roadmap's insertion
point, where both sides had appended to the DOC-1 pointer block; main's repair
and delivery paragraphs stay with that block and this branch's checkpoints follow.
`methodologies/superpowers/README.md` and `reshape/SKILL.md` merged without
conflict, and the review was asked to judge whether they are actually coherent
rather than merely conflict-free. It found that they are.

**Preparation.** `/reshape` preserved the published-equivalent history rather
than rewriting it. Six WM-15 commits carry subject-only messages, but that
matches repository convention — main's own reviewed `4513e2e`, `7f14e7a`,
`e8ba0b6`, `de70c2c` and `5404cdc` are subject-only — and rewriting would change
SHAs that retained verbatim assessor rationales cite (`review.md` cites
`94b9cb4..93ad577`; `review2.md` cites `93ad577..HEAD` and `dc9fa64`), which is
the inspectability that WM-15 acceptance condition 3 rests on. `37c38e5` repairs
the methodology overview, which still told a delegating caller to "select by the
task's principal purpose, then dispatch the label" and called the taxonomy
editable operator data; both describe the contract WM-15 replaced.

**Review coverage.** WM-15's own `94b9cb4..2cbdd42` keeps its four assessment
passes and was not re-reviewed. Everything else in the range was uncovered: WM-12
Task 1 had only a supplied report, Task 2 had never been independently reviewed,
the design and planning prose had author self-review only, and the target merge
and preparation repair were new. Three review rounds were dispatched through the
configured routing interface at tier `established` — review is a known practice
applied to a concrete delta, and assessor status supplies no privileged tier —
resolving to codex `gpt-5.6-terra` under the operator's supplied ladder
(`config_sha256` `2cca0da2...`, never the installed configuration). Round one used
effort `high` for the full uncovered delta; rounds two and three used `medium` for
bounded confirmations. All three settled at exit 0.

**Findings and repairs.** Round one returned do-not-accept with two blocking
findings, both verified in source before acting.

The first was that `git diff --check` failed over the actual merge range, 22
trailing-whitespace reports in two retained caller rationales, while the record
claimed it clean. The claim was made over a range that predated those files. The
reported lines are Markdown hard line breaks inside verbatim worker output, and
the evidence index records a SHA-256 for every retained file, so editing them
would have destroyed the byte-exactness the trials depend on. `769ffa6` exempts
`runtime/checks/evidence/**` from whitespace checking instead and says why in the
file; all 63 indexed digests still verify and the range check now exits 0. The
two overstated claims in the implementation checkpoint above are corrected in
place.

The second was that the maintained design documents still presented the
superseded category contract as current, so a reader could build a fresh
category request that the runtime now refuses. `6f2452f` marked
`model-routing.md` superseded and corrected the stale "pending" statements in
`mission-routing.md` and the intelligence design. Round two judged that
insufficient: a reader entering at an operative section still read present-tense
category instructions. `e0eefc8` put the historical qualifier and a pointer to
the current routing reference at the head of each operative section, leaving the
body intact as the record of what the contract was, and repaired the
category-era component table rows. Round three confirmed the finding closed and
then caught that `e0eefc8` had introduced a role default of its own, asserting
that prepared implementation classifies as `specified` or `established` — the
exact thing WM-15 forbids. `21be0c0` removes that assertion and the reading that
an additional inexpensive provider is already supported; WM-14 stays deferred.
The non-blocking finding, that "Keep the implementer" was ambiguous in
`preparation.md`, had also been raised by the supplied Task 1 report and never
applied; `8c65999` applies it.

Judgments the reviews returned and this checkpoint keeps: WM-12's two shared
references are a proportionate reuse of existing briefs and dispatch rather than
new machinery; the WM-12 and WM-15 policy edits compose; WM-12's
invoking-session distinction survives WM-15's replacement of the stage and worker
contract; and one clearly historical design plus one current contract is the
simpler sufficient repair, not a compatibility guide.

**Verification.** On the settled head: method check passing (10 skill
definitions, 110 local links, seven policy payload files, Codex harness package
and resolver, 16 declared runtime distribution files); the runtime suite at 330
tests, OK; `git diff --check 4513e2e..HEAD` and the working tree clean; all 63
retained evidence digests verifying; and every local link in the edited design
documents resolving. Integration checks on the actual integrated target are
recorded with the integration receipt.

**Limits.** Review round three's own corrections were verified against source by
the controller rather than by a fourth dispatch, on the judgment that removing an
overstatement the reviewer itself dictated does not need renewed independent
assessment; that judgment is the controller's, not a reviewer's. No review round
re-examined the WM-15 runtime implementation, its live trials, Babbie or any
installed state, and the WM-15 implementation remains accepted on its retained
review evidence. Every limit the implementation checkpoint records still stands,
including that served effort was never observed live, that Codex exposes no
served model, and that two-caller agreement on small mission sets establishes
neither correctness nor generality. Integration is not delivery: the installed
runtime placement `de70c2cc` and its matched schema-2 configuration are
unchanged, and migrating them together remains delivery work.

**Integration receipt.** Radicle patch `f54ebaf`, revision `f54ebaf`, range
`4513e2e..8e8f86c`, target `refs/heads/main`, opened with the reviewed series and
accepted on that exact read-back revision with the provenance, coverage
classification, verdict, checks and limits above. No history was rewritten, so
there is no equivalence mapping to record: every SHA in the range is the one that
was reviewed. Target `main` was rechecked immediately before integration and was
still `4513e2e` locally, at `rad/main` and on a fresh `git ls-remote`; it was
fast-forwarded to `8e8f86c` in its own clean checkout, preserving every reviewed
commit. Fresh checks on the integrated target, not carried over from the branch:
method check (10 skill definitions, 110 local links, seven policy payload files,
Codex harness package and resolver, 16 declared runtime distribution files),
runtime suite 330 tests OK in 52.126 s, `git diff --check 4513e2e 8e8f86c`, and a
clean working tree with no untracked files. Pushing `main` to local Radicle
storage updated the canonical reference to `8e8f86c` and read the patch back as
merged; ancestry confirms the patch head is contained in `rad/main`. Replication
was left to Radicle and no seed availability was treated as a completion gate.

**Cleanup.** `recovery/wm15-before-converge`, created by this invocation at
`ad66cc0` before the target merge, was deleted after confirming it is an ancestor
of `main`: no history was rewritten, so it preserved nothing unique.
`intelligence-optimization` and its worktree are the active session's and are
preserved. `run-workflow-repair` and its worktree, and the earlier `recovery/*`
branches, are not this session's and were not touched, even though this merge
makes `run-workflow-repair` an ancestor of `main`.

**Installed state, corrected.** The installed command now resolves to
`/var/lib/orca/.local/share/weforge-method/7f14e7a00c422180ed493b35e721d8f76af8fd2d/bin/weforge-run`,
not the `de70c2cc` recorded earlier: the DOC-1 documentation repair delivery
advanced it. The substance is unchanged, because `7f14e7a` still predates WM-15
and its dispatcher is still category-based, so it cannot parse a schema-3
configuration. The installed operator configuration remains byte-identical at
SHA-256 `23e20868a5984dece84a9a44da6bd07ade77373b7682f79e5affab9975d35232`, mode
0600, and was never read or written by this invocation; every dispatch used a
disposable schema-3 configuration under a scratch `XDG_CONFIG_HOME`. Installed
runtime and installed configuration therefore remain a matched pre-WM-15 pair,
and migrating them together is delivery work.

**Next action.** `/ship` (Codex `$ship`) for an authorized Babbie delivery target,
or `/scope` (`$scope`) for a subsequent unit. Converge grants no deployment
authority, and this integration establishes neither delivery nor installed
qualification. WM-12's Task 3 live trials and final independent review remain the
outstanding methodology work, now able to use the settled routing interface.


## WM-15 implementation checkpoint, 2026-09-17

**Request and endpoint.** `/orchestrate WM-15` selected-unit implementation, using
[the plan](plans/WM-15.md). The endpoint is implemented with passing checks and
substantive independent review. Integration, delivery, installed configuration
changes and Babbie work are outside it and are not claimed. The objective endpoint,
verified shipping, is unchanged and remains later.

**Result.** Base `94b9cb4`, head `2cbdd42`, nine commits. `33c80fd` replaces the
single `category` route with independent `tier` and `effort` across one shared
resolver for ordinary workers, managed workers and supplied stages, and separates
historical evidence reading from fresh-launch eligibility. `fa9f9fc` adds
evidence-backed per-model effort capability tables to both adapters, refusing
unqualified pairs before spawn. `d5d0525` extends served-effort enforcement to both
worker dispatch paths, closing an asymmetry with the stage path. `601c30b`,
`93ad577` and `dc9fa64` teach the interface and repair what trials found.
`eee5c6d` adds the legacy retained-evidence regressions. `6baadf1`, `6ddc656` and
`2cbdd42` retain the trial evidence.

**Verification.** The runtime suite went 301 to 330 tests, passing on an independent
controller run at each head. The method check is unchanged: 10 skill definitions,
110 local links, seven policy payloads, Codex resolver checks, 16 runtime
distribution files. `git diff --check` was reported clean here, which was true only
of the range it was run over; the converge checkpoint records that it failed over the
evidence commits and how that was settled. No new distribution file was needed.

**Live demonstration.** Fifteen standalone dispatches settled at exit 0. Holding
effort at `high` and varying tier resolved three different models; holding tier at
`established` and varying effort `high` to `xhigh` resolved the same model at
different depth, so effort never changes the assignment; holding mission, tier and
effort fixed while changing only the operator configuration moved execution from
codex `gpt-5.6-terra` to claude `claude-opus-5`, across harnesses, with no
methodology edit. Retained route evidence carries the fourteen specified fields.

**Trials and review.** Three fresh two-caller rounds, Codex and Claude, classified
real briefs with no answer key. Round one agreed 4 of 5 and exposed a collapsed
`open`/`foundational` discriminator; round two agreed on tier 4 of 4 but on effort
only 1 of 4; round three, after repair, agreed on effort 7 of 7 and on tier 6 of 7.
Both documentation repairs were driven by trial disagreement rather than author
judgment. Four independent assessment passes ran; the first two returned
do-not-accept with blockers that were repaired, and the final pass judged all four
acceptance conditions met and the unit acceptable as implemented work. Evidence and
digests: [qualification](evidence/runtime-qualification.md) and
[evidence/wm15](evidence/wm15/README.md).

**Limits and residuals.** Served effort was never exposed by either harness, so that
enforcement rests on tests, not live observation. Codex exposes no served model;
those nulls confirm nothing. The Claude capability table qualifies only
`claude-opus-5` at `high`. One round-three tier boundary still split, where the
reference decides the case but a caller did not locate the deciding sentence;
recorded rather than repaired after three documentation passes. Raw worker
transcripts, about 7.0 MB, are deliberately not retained. Trial agreement between
two harness/model pairs on small mission sets does not establish that agreement
generalizes, nor that the agreed labels are correct.

**Installed state.** The installed operator configuration remains schema 2 and
byte-identical, matched to the installed runtime placement `de70c2cc`, which cannot
parse schema 3. A migration attempted during this invocation under caller
authorization was reverted when that premise proved wrong. Migrating configuration
and runtime together is delivery work.

**Next action.** `/converge WM-15` (Codex `$converge WM-15`). WM-12's remaining live
trials and final review follow, using the settled routing interface.

## WM-15 planning checkpoint, 2026-09-17

**Request and return condition.** Standalone `$plan-work WM-15`: prepare an
implementation-ready plan and reconcile related handoffs. Planning is fulfilled;
implementation, installed configuration changes, integration and delivery remain
incomplete. The [WM-15 plan](plans/WM-15.md) carries the accepted selection,
constraints, authority, migration decisions and acceptance mapping.

**Source and ownership.** HEAD remains `94b9cb4`; WM-11 import `4ed2b4d` and
WM-12 Tasks 1–2 are present. Local and Radicle-tracking main are `e8ba0b6`.
Pre-existing scope edits in this record, both designs and WM-12 plan were retained.
No known conflicting writer handle was supplied or observed; no worktree Git
`weforge` participation directory was found. Global writer visibility is unavailable.
No active objective invocation was created. Historical integration/delivery receipts
are retained without new target readback.

**Decisions.** Use config schema 3 with four `models` tier assignments and
`harness_permissions`; worker requests use schema 2 with independent `tier` and
`effort`. Version the nested stage route, preserving runtime protocol 2 and its
ownership/receipt machinery. Keep the internal execution `backend` key as an
explicit adapter boundary. Legacy category snapshots remain valid historical
records; fresh category launches are refused. A protocol-2 run can continue with
an explicitly selected mission stage while preserving endpoint, restrictions,
identity and prior evidence. No automatic config or evidence conversion is planned.
Adapter-local capability validation must reject unqualified model/effort pairs;
implementation will establish support from actual CLI/source or authoritative
capability evidence. No model support or ranking is asserted by this plan.

**Reconciliation and review.** WM-12 Task 3 now names the settled request shapes
and independent selection axes, preserving all six acceptance conditions and its
prepared/direct comparison. WM-13 and WM-14 stay deferred. Author self-review
covered requirements, interfaces, failure paths, historical recovery, simpler
alternatives and acceptance mapping. No consequential intent decision remains.
Operator model assignments and capability qualification gate dependent live trials.
Close source reading covered dispatch/stage resolution, protocol validators,
adapter settings and existing fixture tests; delivery/distribution and affected
skill call sites were surveyed. Prose review removed stale active planning handoffs;
historical checkpoints retain their dated evidence. No independent reader review,
model trial, Babbie check or installed readback was performed.

**Verification.** Existing method check passed: 10 skill definitions, 110 local
links, seven policy payloads, Codex resolver checks and 16 runtime distribution
files. Existing runtime suite passed: 301 tests in 52.555 seconds. These baseline
checks establish neither the planned behavior nor model suitability. Planning
changed documentation only; no planned implementation or new tests were executed.
Changed local links and whitespace were checked before the final handoff.

**Next action (satisfied 2026-09-17).** That `/orchestrate WM-15` invocation
implemented Tasks 1–4; see the
[implementation checkpoint](#wm-15-implementation-checkpoint-2026-09-17). The
current next action is `/converge WM-15` (Codex `$converge WM-15`).

## Mission routing scope checkpoint, 2026-09-17

**Request and return condition.** The caller's subsequent `$scope` selects the
next useful implementation from the accepted mission-routing direction. This is
standalone selection, ending at a planning handoff. Accepted intelligence-design
outcomes and constraints carry forward. Implementation, operator configuration
changes, integration and delivery are outside this invocation.

**Reconciliation.** Clean starting HEAD `94b9cb4` contains the accepted routing
design, WM-11 import `4ed2b4d` and WM-12 Tasks 1–2 (`cb07d6d`, `78ec528`). Local
and Radicle-tracking main both resolve to `e8ba0b6`; WM-12 is not integrated there.
WM-11's recorded delivery remains historical evidence, not fresh target readback.
Source inspection confirms `runtime/dispatch.py` selects a category with fixed
model/effort, `runtime/stages.py` validates that same selection and retained route,
and both harness adapters consume the resolved execution settings. Thus the new
two-axis contract requires a coherent dispatch/stage/adapter/methodology change,
not vocabulary edits alone. Existing ownership, restrictions and evidence must
survive the migration. No conflicting writer handle was supplied or observed;
the worktree Git directory has no `weforge` participation directory. Global writer
visibility is unavailable; this checkpoint claims no runtime exclusion.

**Written synthesis review.** Q-ROUTING-WRITTEN-REVIEW is satisfied as a scope
self-review of fidelity to the recorded accepted decisions: four semantic tiers,
independent effort, operator-owned model assignments, harness terminology and no
automatic strongest-model preference for review. No design intent needs reopening.
This is not independent review, fresh-reader testing or capability qualification.

### Selected unit WM-15 — mission routing

**Consumer and useful result.** A Codex or Claude coordinator can choose the
remaining decision latitude and reasoning effort of an actual assignment
independently, then execute it as an ordinary worker or a managed stage using
operator-selected harness/model assignments and preserved execution restrictions.
The operator can reassign a tier without editing methodology or changing effort
for every mission. This is independently useful before WM-12's remaining trials.

**Boundary and dependencies.** Build on WM-10/WM-11's shared execution boundary
and retain WM-12's preparation/assessment practices. Keep operator configuration,
selection/menu and request contracts, stage and worker resolution, adapter effort
validation, evidence, migration guidance, affected skills and distribution together.
Separate schema-only or guidance-only changes cannot demonstrate the result.
Exact field names, versioning and compatibility mechanics are planning choices;
no second dispatcher or generic migration framework is required. Reuse existing
permission profiles, lifecycle and tests. Babbie's established delivery procedure
remains the eventual target; any necessary consumer change belongs with delivery
of this result, with its own tests and separately recorded authority/evidence.

**Requirements.** Use `specified`, `established`, `open`, `foundational` for
remaining decision latitude and independently selected `low`, `medium`, `high`,
`xhigh` for effort. One operator-owned configuration maps the four tiers to
harness/model pairs, retaining permission configuration. Do not introduce role
defaults, role adjustment rules or sixteen-cell assignments. Brief and rationale
classify the mission; preparation may change its remaining latitude. Assessment
quality and independence do not imply a privileged tier or a model ranking.

Share resolution across standalone workers, managed workers and supplied stages.
Adapters translate supported effort spellings and explicitly reject unsupported
selections without fallback. Preserve supplied restrictions, permission matching,
ownership, stop/recovery and immutable execution evidence. Retain requested tier,
effort, resolved harness/model and configuration identity; distinguish requested
from exposed served settings. Keep old category evidence interpretable without
silently mapping it into tiers. Existing configuration must receive explicit
migration handling; planning must identify what remains readable/executable and
how prior run evidence stays inspectable before changing schemas.

**Concrete demonstration and acceptance.** On a small useful fixture assignment,
a fresh coordinator reads the configured choices and dispatches a prepared mission
with supplied approach and independently high effort. A second mission uses open
framing with lower effort. Demonstrate the selection reaching the adapter and
retained evidence, then reassign a tier in a disposable operator config and show
that resolution changes without methodology edits. These are classification
examples, not required model mappings or universal suitability claims.

1. Focused deterministic checks show both axes are independent, operator
   reassignment works, stale config/invalid selections fail explicitly, and
   unsupported harness/model effort is not silently substituted.
2. Ordinary and managed worker dispatch and managed stages resolve consistently;
   existing restriction, ownership, stop and recovery behavior remains covered.
   Migration checks preserve historical evidence and establish explicit handling
   of old config/request/run representations without permission broadening.
3. Fresh caller trials in Codex and Claude inspect actual classification rationale
   and execution evidence for prepared implementation and distinct assessment
   missions, including ambiguous tier boundaries. Use proportionate assignments
   and existing fixtures, not a full tier/model/effort matrix. Record requested
   and observed settings and limitations. Assess suitability rather than presume
   stronger models improve review; model choices require operator configuration.
4. Method checks, affected links/distribution checks and relevant existing runtime
   tests pass; substantive independent review covers the coherent change and
   interactions. Any Babbie change requires its `tests/run`. Source verification
   alone establishes neither installed delivery nor economic benefit.

**Exclusions.** WM-13 reporting implementation, WM-14 additional harness/provider
support, automatic optimization/model substitution, benchmarks or dashboards,
subscription savings promises, new outer coordination, unrelated runner repairs,
and changes to installed configuration during selection/planning.

**Other units and ordering.** WM-12 retains Tasks 1–2 and all six acceptance
conditions. Its role-category guidance must be amended with WM-15; revise Task 3
requests against the settled routing interface before live qualification. Preserve
the preparation/direct comparison, substantive assessment and independent final
review. WM-15 evidence can cover overlapping routing checks but cannot substitute
for WM-12's end-to-end methodology demonstration. No need to redo valid work.

WM-13 remains independently useful and deferred. Its future collection/report
must distinguish historical categories from new tier/effort records, preserve
counts/percentages and outcomes with an explicit recorded-dispatch denominator,
and expose missing coverage. Never retroactively classify legacy records. Exact
report grouping and schema handling belong in its selection/planning, not WM-15.
WM-14 remains deferred pending a concrete provider/access choice; no new support
or suitability claim follows from harness terminology.

**Planning handoff (satisfied by the WM-15 plan).** The subsequent
`$plan-work WM-15` settled minimal schema/migration mechanics, affected call sites
and focused qualification, and amended WM-12 trials. That implementation is complete; the current next
action is `/converge WM-15` (Codex `$converge WM-15`). Operator trial assignments
were supplied and capability qualification was established during implementation.

**Verification and return.** Close reading covered the routing design, relevant
intelligence-design sections, WM-12 plan and shared dispatch contracts; delivery
history and adapter interfaces were surveyed. Self-review reconciled the selection,
unit table and design/plan handoffs, preserving historical evidence and its limits.
Only planning documents changed. The method check passed (10 skill definitions,
110 local links, seven policy payloads, Codex resolver checks and 16 runtime
distribution files). Changed local link targets and whitespace checks passed.
No live trial, independent review, installed readback or Babbie test is claimed by this
selection checkpoint. Selection is fulfilled; WM-15 implementation completed later that day.

## Mission routing design checkpoint, 2026-09-17

**Request and endpoint.** Brainstorm from the supplied routing briefing. The caller
accepted two independent controls, operator-owned model assignments, harness
terminology and the tier vocabulary `specified`, `established`, `open`,
`foundational`. Effort remains `low`, `medium`, `high`, `xhigh`. The
[written synthesis](designs/mission-routing.md) is ready for reader review;
implementation, installed configuration changes and delivery are outside this request.

**Decisions and rationale.** Tier names describe remaining decision latitude to
help coordinator classification. One config maps four tiers to harness/model
pairs; no role defaults or per-cell assignments are introduced. The operator owns
model/provider choices. Review has no automatic strongest-model preference;
assessment quality requirements do not establish model superiority. The taxonomy
and its model-suitability hypothesis remain unqualified and revisable after trials.
Historical category evidence retains its original meaning.

**Observed implementation state.** Clean source at `78ec528` before this design
work. Git confirms baseline import `4ed2b4d`, shared preparation/assessment Task 1
at `cb07d6d`, and finishing/selection Task 2 at `78ec528`. WM-12's earlier baseline-
import handoff is satisfied. Task 3 live trials and final independent review remain
outstanding. The supplied briefing reports a review of `4ed2b4d..cb07d6d` by Codex
`review`, gpt-5.6-terra medium, acceptable to build on; its suggested clarification
of “Keep the implementer” remains unapplied. That supplied review is not fresh
verification or coverage of Task 2. No integration or delivery is newly established.

**Inspection and limits.** Read the briefing, routing design/reference, WM-12 plan
and relevant roadmap sections; inspected dispatch selection fields and Git changes.
No known conflicting writer handle was supplied or observed; no local runtime
participation directory was found. Global writer visibility is unavailable.
Only design and checkpoint documentation changes are made. No model trials,
provider capability qualification or Babbie changes are part of this brainstorm.

**Historical handoff / Q-ROUTING-WRITTEN-REVIEW.** The subsequent scope invocation
above checked the synthesis against the recorded accepted decisions and selected
WM-15. No new caller approval or independent reader review is inferred. Exact
schema and migration mechanics remain planning work; accepted decisions need no
repeated approval. Design self-review checked consistency, scope and unsupported
capability claims. The method check passed (10 skills, 110 local links, 7 policy
payloads and 16 runtime distribution files); document links and whitespace were
also checked. These checks do not establish classification or model suitability.

## Intelligence optimization design, 2026-09-17

**Request and endpoint.** Brainstorm an intentional division of work that increases
well-designed, verified output within a fixed subscription budget. The caller
accepted economical coordination within established approaches; delegated discovery
and context preparation; prepared implementation with ordinary local discretion;
and explicit stronger assessment of correctness, elegance, consistency,
maintainability and justified complexity. Existing workflow structure and accidental
usage patterns do not constrain the redesign. This request ends at architectural
design review; it does not select an implementation unit or authorize delivery.

**Artifact and state.** The accepted [architectural design](designs/intelligence-optimization.md)
captures those decisions, their rationale, assessment boundaries, feedback and
component placement. The caller's subsequent “Agreed” accepts the mapping into
WeForge's methodology, routing and execution layers. Work preparation and reusable
strong assessment are shared methodology capabilities; economical coordination
belongs in orchestrate; routing and harness adapters execute configured workers;
the existing runner retains operational responsibilities. Exact skill packaging,
model assignments, provider support and trial details remain selection/planning
work. No quantitative savings or model suitability has been demonstrated.

**Basis and verification.** Design work started on clean `intelligence-optimization`
at `74961be`. It closely inspected the selected policy, planning/orchestration
contracts and the routing design in the separate `routing-layer` checkout, observed
there at `2a55438`; it surveyed the unified design, owning record and distribution
boundaries. WM-10 is concurrent work: its inspected record reports planning ready,
while the caller reports implementation underway. Neither its completion nor a
new delivery state is inferred. No runtime participation directory existed in this
worktree and no conflicting writer handle was supplied or observed. Global writer
visibility is unavailable. No WM-10 files, executable behavior, Babbie files or
installed payloads were changed by this brainstorm.

Author self-review checked the draft for ambiguous responsibilities, contradictions,
placeholders and conversation-dependent residue. The method check passed (10 skill
definitions, 82 local links, policy and runtime payloads, Codex resolver checks).
This is documentation verification, not independent design review, a fresh-reader
trial or behavioral/economic qualification. Existing delivery receipts are retained
without fresh target verification.

**Acceptance and reconciliation, 2026-09-17.** Q-INTELLIGENCE-DESIGN is resolved
by the caller's acceptance of the design's component and workflow placement after
the written draft and explanatory mapping. No repeated design approval is needed.
The design now includes that mapping, shared assessment reused by reshape and
converge, launch-time coordinator selection and the runtime/methodology boundary.
Source reinspection found WM-10's dispatcher and method integration on its working
branch. At this checkpoint local and Radicle-tracking `main` both point to
`1617f87`; its owning record reports WM-10 integrated at `21e564c` through patch
`76b3bc8`, not delivered. This branch retains its older implementation baseline;
reconcile it with current main when selecting implementation. No live delivery
verification was repeated. The method check and document link/whitespace checks
pass for this documentation change; economic and behavioral trials remain future
work.

**Reporting addition, 2026-09-17.** Before scope or planning, the caller requested
simple collection/reporting of the fraction of work in each category. The design
now includes [category reporting](designs/intelligence-optimization.md#simple-category-reporting):
automatic compact metadata collection at shared dispatch and a read-only report
of counts, percentages and execution outcomes by historical category. The initial
denominator is recorded categorized dispatches, including separately dispatched
repairs/retries; it measures assignment frequency, not effort or spending.
Coordinator activity outside dispatch and known collection gaps remain explicit.
WM-10's existing route/request/result evidence supplies the basis; implementation
must make compact history discoverable and retain it beyond verbose-log cleanup.
No reporting executable, telemetry store or model trial was implemented. The
current main source was inspected at `0ab80f0`; this branch remains on its earlier
implementation baseline and does not claim fresh delivery verification.

The design amendment was self-reviewed against the requested small scope and the
existing dispatch evidence. The method check passed (10 skill definitions, 82 local
links, policy/runtime payloads and Codex resolver checks); link and whitespace
checks passed. Focused reporting qualification is specified for later implementation.
The request authorizes this design addition and retains the endpoint before scope
and planning.

**Handoff.** The subsequent scope checkpoint below selects WM-12 from this
accepted design and reconciles WM-10 and concurrent WM-11. The brainstorming
endpoint is fulfilled; the planning checkpoint below now owns the current next action.

## Intelligence optimization scope, 2026-09-17

**Request and endpoint.** The caller's `$scope` advances the accepted
[intelligence optimization design](designs/intelligence-optimization.md) to
unit selection. This standalone assignment ends with a saved selection and
planning handoff; it does not authorize implementation, integration or delivery.
Accepted design decisions and the reporting amendment remain in force.

**Reconciled baseline.** This worktree started clean at `66c9ecc`, based on
`74961be`. Local and Radicle-tracking main are `0ab80f0`. Main's WM-10 record
reports source integration, delivery of Method `1617f87` through Babbie `33d24e3`
to both profiles, and subsequent operator routing qualification. Source inspection
confirms shared standalone/managed dispatch, configurable categories, retained
configuration/route/request/result evidence and Codex/Claude worker adapters.
Its live probes establish execution, not model suitability or economic benefit.
No fresh installed-target readback was performed here; those dated receipts
retain their limits. The branch still lacks main's WM-10 implementation; planning
must reconcile against the current source before choosing concrete edits.

WM-11 is already owned by `run-workflow-repair`, inspected at `de70c2c`.
Its accepted `docs/plans/WM-11.md` replaces automatic bounded advances with
invoking-session coordination and one supplied stage per runtime call, using
shared category routing for stages and workers. Its record reports source
implemented and independently reviewed, with live acceptance and delivery pending.
That accepted amendment governs overlapping execution assumptions: this work
must not restore automatic continuation, execution quotas or an internal outer
coordinator. WM-11 remains separate work; this invocation neither imports its
changes nor claims it integrated or delivered. Reconcile its committed handoff
before implementation touching those shared contracts.

### Outcome decomposition

| ID | Consumer and useful outcome | Dependencies | Stage and blocker | Supporting scope |
|---|---|---|---|---|
| WM-12 | A coordinator gets a verified, coherent implementation from prepared economical workers, with stronger judgment at consequential boundaries | WM-10/WM-11 and WM-15 satisfied; mission suitability remains to qualify | shipped 2026-09-18: integrated at `8bcc932` (patch `4ef4bf4`); release `fba4a2b` pinned by Babbie `dd8f12f` (patch `6f6e259`) and placed in both profiles with exact readback, fresh discovery and two fixture-shipping receipts; limits in the [shipping checkpoint](#wm-12-shipping-checkpoint-2026-09-18) | [WM-12 plan](plans/WM-12.md); [evidence](../methodologies/superpowers/checks/evidence/wm12/README.md); [delivery evidence](evidence/WM-12-shipping.json); selection below |
| WM-13 | An operator can read counts and percentages of recorded dispatched work with outcomes and honest coverage, preserving historical categories and new tier/effort selections | WM-10 evidence; WM-11 stage/worker coverage; reconcile WM-15 evidence | deferred; needs selection/decomposition; no dependency on WM-12 | [Category reporting](designs/intelligence-optimization.md#simple-category-reporting) |
| WM-14 | A caller can route prepared work to an additional inexpensive provider and assess its suitability on representative assignments | WM-10; settled WM-11 execution contract; WM-12 assignments for quality trials | deferred; needs decomposition and a concrete provider/access decision | [Execution boundaries](designs/intelligence-optimization.md#execution-boundaries), [qualification](designs/intelligence-optimization.md#qualification-and-handoff) |
| WM-15 | A coordinator selects decision latitude and effort independently for stages and workers through operator-owned harness/model assignments | WM-10/WM-11 dispatch; preserve WM-12 Tasks 1–2 | integrated through patch `f54ebaf`; Babbie `00efb65` pins release `dbcc92a`; shipped to both Babbie profiles with schema-3 migration, exact placement readback and two fresh installed fixture-shipping receipts; limits in the shipping checkpoint | [Plan](plans/WM-15.md); [implementation checkpoint](#wm-15-implementation-checkpoint-2026-09-17); [evidence](evidence/wm15/README.md) |
| WM-16 | A caller can coordinate one supplied Run stage with generated checkpoints, managed worker context, actionable recorded-state guidance and opt-in progress | WM-11/WM-15 runtime and routing contracts | shipped 2026-09-19: accepted payload `b637e222` is pinned by Babbie `63d6a1e`, placed and byte/mode read back in both profiles, repeat placement is unchanged, and fresh installed Codex and Claude fixture callers fulfilled shipping; historical qualification failures and fresh-caller ambient-surface limits remain recorded | [Plan](plans/WM-16.md); [source evidence](evidence/WM-16-source.md); [final qualification evidence](evidence/WM-16-qualification-20260919-final-codex.md); [delivery evidence](evidence/WM-16-delivery-20260919.md); current advance |

The original selection put WM-12 first because preparation and stronger assessment
establish the intended work discipline using existing backends. Provider expansion alone cannot
demonstrate that outcome. Reporting is independently useful and can be selected
separately; it is not a prerequisite to method qualification. Collection and its
readable report belong together in WM-13. Stage routing added by WM-11 must be
considered when defining its report population; any activity outside collection
must remain explicit. WM-14 retains GLM-5.3-Flash as a candidate, not an approved
model, supported backend or demonstrated saving. These IDs add to WM-1–WM-11;
they neither renumber nor change earlier units.

### Selected unit WM-12 — prepared execution with strong assessment

**Consumer and result.** A Codex or Claude coordinator can take a selected,
accepted outcome through prepared implementation and independent acceptance
assessment, preserving decisions across fresh contexts. An economical coordinator
organizes the work; configured stronger judgment settles consequential approaches
and evaluates the emerging whole. Both callers use the same methodology and
configured execution boundary.

**Boundary.** Keep reusable preparation, shared substantive assessment, their
planning/orchestration/reshape/review integration, launch guidance, durable briefs
and focused behavioral qualification together. Separate preparation or assessment
text without a usable end-to-end path would be unused groundwork. Reuse current
practices and source references; new skill names, packaging and representation
remain planning choices. Include distribution declarations for any new payload.
The established Babbie procedure remains the eventual delivery target; source
qualification, integration and installed qualification are separate stages.

**Requirements.** Carry the accepted design's readiness conditions: clear outcome
and acceptance, settled consequential interfaces and failure behavior, rationale,
source/context guide, local discretion and escalation conditions. Reuse decisions
and refresh stale context. Preparation may be skipped when already sufficient or
when stronger direct implementation is simpler. Commission strong assessment
before consequential commitment, after a representative path where applicable,
and before acceptance of the whole; scale or combine boundaries proportionately.
Assess correctness, simplicity, consistency, maintainability and justified
complexity. Keep acceptance review independent of authorship and repairs.

Missing context prompts targeted discovery; failed assumptions prompt stronger
judgment and revision of dependent work. Changes to accepted outcomes or binding
constraints return to the decision participant. Preserve authority, execution
restrictions, current runtime ownership and checkpoint contracts. Share assessment
criteria across planning, orchestration, reshape and converge without making every
assessment a finishing operation or every task require a separate approval.

Explain initial invoking-session model selection and configured stage/worker
selection separately, consistent with WM-11. Use existing Codex/Claude support
and operator-owned routes; do not bake model names or fixed taxonomy into skills.
The current five-route menu and its smoke checks do not establish prepared-worker
readiness or strong-assessment suitability. Planning must specify the required
roles and usable trial assignments, with operator configuration settled before
live qualification. It need not choose or purchase an additional provider.

**Concrete demonstration and acceptance.** On a small useful change with settled
intent, a fresh coordinator prepares current-source context, dispatches ready
implementation, obtains stronger assessment of actual source and evidence,
executes warranted repairs, and leaves a result an independent assessor accepts.
A second fresh context resumes from the maintained record without repeating
settled design. Demonstrate the path in both caller harnesses using proportionate
coverage, not a compulsory cross-product of all models and roles.

1. A prepared worker makes ordinary local decisions and verifies useful behavior;
   its brief does not prewrite the implementation or restrict repository access
   beyond supplied permissions. A small already-ready change avoids needless
   preparation; a novel case can use direct stronger implementation.
2. Focused cases distinguish an information gap from an invalidated consequential
   assumption. The coordinator repairs context or obtains judgment accordingly,
   preserves independent authorized work, and does not blindly retry or take over.
3. Strong assessment catches a passing but unnecessarily complicated solution and
   produces a concrete improvement; a justified-complexity case preserves its
   required machinery. Inspect actual decisions, source and repairs, not phrase
   matches or favorable worker self-reports. Record applicable assessment boundaries
   and independence of final acceptance.
4. Fresh continuation carries rationale, remaining discretion, changed assumptions
   and valid evidence without whole-conversation copying. Check both caller
   entry paths and the current WM-11 ownership/authority interfaces; do not infer
   runtime guarantees from methodology text.
5. Record requested and exposed served settings, preparation, coordination,
   implementation, assessment and repair effort on a small comparable alternative.
   Report available consumption and elapsed evidence with its limits. Missing
   subscription telemetry stays unknown; no percentage-saving threshold, universal
   model ranking or economic benefit is presumed. WM-13 is not required for this
   focused comparison.
6. Run the method check, affected links/distribution checks and relevant existing
   runtime tests if execution code changes. Obtain substantive independent review
   of the coherent change and interactions. Babbie changes require its `tests/run`;
   installed discovery/readback follow only at separately authorized delivery.

**Exclusions.** WM-13 reporting, WM-14 provider support, automatic model selection,
a dashboard or benchmark framework, unrelated runner repairs, a new scheduler,
mandatory documents or launches per assignment, and speculative restructuring.
Do not change installed routes or profiles during selection or planning. WM-11's
separate accepted repair is a dependency to reconcile, not work to duplicate.

**Historical planning handoff, 2026-09-17.** The current handoff is the
[planning refresh](#wm-12-planning-refresh-2026-09-18). The original `$plan-work WM-12` assignment was to resolve
current-main/WM-11 source integration, minimal shared preparation and assessment
packaging, affected call sites and launch guidance, explicit assessment boundaries,
trial roles and focused evidence. Apply plan-work's planning-feedback rule if
source evidence changes the useful boundary; preserve these IDs and accepted
outcomes. No detailed plans for WM-13 or WM-14 are commissioned here.

**Observation and return.** No runtime participation directory exists in this
worktree's Git directory. No conflicting writer handle for these selected files
was supplied or observed; global writer visibility is unavailable. Concurrent
WM-11 source and shared delivery targets are untouched. This selection is an
inline standalone checkpoint, not a runtime invocation. Close reading covered the
accepted design, scope/policy contracts, main's WM-10 receipts and dispatch boundary,
and WM-11's accepted coordination change; older evidence and delivery material
were surveyed. Provider feasibility, live model trials and installed state were
not reassessed. Author self-review reconciled the selected scope and design
handoff and swept those changed passages for stale status and unclear authority;
it is not independent review or a fresh-reader trial.

**Verification.** The method check passed: 10 definitions, 82 local links,
four policy payloads, Codex harness/resolver checks and 14 runtime distribution
files. `git diff --check` and all three newly introduced link/anchor targets
passed. A broader document scan found three pre-existing references to missing
`#wm-6-implementation-checkpoint-2026-09-16`; these historical navigation defects
remain deferred to roadmap maintenance and do not block this selection's links.
No runtime or Babbie tests were needed for these two planning-document changes.

**Scope return:** selection fulfilled; the subsequent planning checkpoint below
owns the current handoff. Implementation has not started.

## WM-12 planning checkpoint, 2026-09-17

**Request and endpoint.** `$plan-work WM-12` authorizes a standalone technical
plan and durable handoff. The [plan](plans/WM-12.md) preserves the selected outcome,
six acceptance conditions and exclusions; no implementation, integration, routing
configuration change or delivery is performed by this assignment.

**Source reconciliation.** This branch remains `66c9ecc`, with the pre-existing
uncommitted selection and design edits preserved. Local and Radicle-tracking main
remain `0ab80f0`. Close inspection covered the accepted design/selection, current
main routing/planning contracts, and WM-11 candidate `de70c2c`'s orchestration,
routing, dispatch request validation, finishing and caller contracts. Packaging,
existing scenarios and delivery procedure were also inspected. WM-11's current
working record reports final source review and a completed Codex fixture journey;
Claude acceptance, source integration and delivery remain pending. Its dirty
roadmap/delivery files and trial artifacts are concurrent work, left untouched.
No fresh installed-target readback or WM-11 acceptance run was performed here.

**Decisions.** Use two shared references inside the existing recursively installed
policy skill for preparation and assessment; no additional catalog entries, brief
schema, runtime engine or dispatch fields are needed. Plan-work and orchestrate
compose preparation and boundary assessment; reshape and converge share criteria
while retaining repair versus independent acceptance responsibilities. Existing
brief/context paths carry decisions and current-source guides. The plan specifies
initial-session versus stage/worker selection, failure behavior, task ordering and
focused cross-harness qualification including a bounded comparable alternative.
These are revisable mechanisms within accepted intent. Reporting and provider
support remain WM-13 and WM-14; no selected boundary changed.

**State and prerequisites.** Technical planning is complete; implementation is
incomplete and overlapping edits remain gated on WM-11's completed committed
handoff and reconciliation with settled main. Live trials additionally need suitable
operator-approved economical implementation and stronger assessment routes; existing
smoke results are insufficient. The plan specifies the required roles and trials
without changing operator configuration. There is no unresolved design decision.

**Conflict observations and verification.** No runtime participation directory
exists for this worktree and no conflicting writer handle for these planning files
was supplied or observed; global writer visibility is unavailable. This is inline
standalone state, not an invented objective run. The roadmap is replaced from a
checked read snapshot and read back. Author self-review checked all acceptance
conditions, shared interfaces, retained complexity and handoff clarity; it is not
independent review or a fresh-reader trial. Existing method checks passed (10
skill definitions, 82 local links, four policy payload files, Codex resolver checks
and 14 runtime distribution files). Changed planning links/anchors and whitespace
checks passed. The previously recorded historical missing roadmap anchor is outside
these edits. Runtime and Babbie suites, model trials and economic qualification
were not run for this planning-only change.

**Planning return:** the plan is complete. The reconciliation checkpoint below
owns the current prerequisite status and next action; implementation has not started.

## WM-11 handoff reconciliation for WM-12, 2026-09-17

**Request and boundary.** The caller requested reconciliation of WM-11's completed
handoff. Inspect and update WM-12's prerequisite evidence; do not implement WM-12
or take over WM-11's publication, consumer integration or delivery.

**Observed state.** Local Method main and the repair branch are
`54e1f7974516f1e8e3962c1d123b7112cba9289e`. Its committed record reports successful
Codex and Claude candidate journeys with durable implementation, convergence and
shipping receipts. Compared with the planned `de70c2c` candidate, `54e1f79` changes
only roadmap, delivery, WM-11 plan and qualification documentation. The skills,
dispatch, protocol and harness contracts used by the WM-12 plan are unchanged.
Source-level acceptance is complete according to that committed evidence; fresh
candidate/model acceptance was not repeated by this reconciliation.

A fresh `git ls-remote rad refs/heads/main` still returned `0ab80f0`; local main
advancement therefore does not yet establish canonical publication. Babbie main
is `33d24e3`, still pinning Method `1617f87`; the separate consumer candidate
`f63c0a8` remains on `wm11-delivery`. The installed command resolves to
`/var/lib/orca/.local/share/weforge-method/1617f87b97c4fd4a9aca919b39aea77f945cb737/bin/weforge-run`.
Thus the completed delivery handoff is not yet supported by observed state.
The WM-11 record still describes integration/delivery in progress, and no new
completion/ownership-release checkpoint was found. Do not infer that a candidate
fixture's shipping receipt proves installation of Method into both profiles.

**Disposition.** Preserve the WM-12 plan unchanged in substance. Its WM-11 source
assumptions are confirmed, but the completed-handoff prerequisite remains open.
This branch stays at `66c9ecc` with its planning changes preserved; no merge or
import of concurrent WM-11 work was performed. Main and repair tracked files were
clean at observation; repair-local `.wm11/` artifacts remain untouched. This
worktree has no runtime participation directory. No conflicting planning-file
writer handle was supplied or observed; global writer visibility is unavailable.

**Verification.** The method check on observed main `54e1f79` passed: 10 skill
definitions, 86 local links, five policy payload files, Codex resolver checks and
16 runtime distribution entries. The relevant source diff from `de70c2c` is empty.
Planning link and whitespace checks passed. No runtime suite, Babbie suite,
installation or fresh model trial was run; those existing receipts retain their
recorded scope. The authoritative record was replaced from a checked snapshot
and read back. This reconciles available evidence, not an unobserved delivery.

**Reconciliation return:** the observation above preceded final delivery.
The final handoff checkpoint below supersedes that pending status.

## WM-11 final handoff obtained for WM-12, 2026-09-17

The caller requested obtaining the final publication/delivery handoff before
importing its baseline. That handoff is now committed at
`e8ba0b6e65f5762777e9cee15a549d707f3aec93`, observed on local main, rad/main and
fresh `git ls-remote rad refs/heads/main`. Its owning record's
“WM-11 integration and placement receipts” checkpoint marks WM-11 shipped and
qualified, with no remaining work for that unit. The repair checkout has no tracked
changes; its retained `.wm11/` evidence is untouched. No separate explicit
ownership-release declaration was found; the final completion checkpoint and
settled trial receipts are the available handoff evidence. No conflicting handle
for this branch's planning files was supplied or observed; no global exclusion
claim is made.

Source was integrated through patch `c093fcb` at `54e1f79`; later `e8ba0b6` adds
final receipts. Babbie main and its canonical reference are `f63c0a8` (patch
`6e9f75a`), pinning `de70c2c`. The installed command resolves to that revision.
Retained readback records verify 35 distribution files and 18 skill files per
harness, exact bytes/modes and repeat placement `changed: false`. The final record
retains the integrated 301 runtime tests, 129 consumer tests, preservation checks
and unchanged controller evidence. These suites and installation were not rerun
by this handoff inspection.

Fresh read-only discovery of installed runs `4c8dbec6-bb03-48ea-84fe-b374739f20db`
(Codex caller) and `cd70a375-260f-4765-91e7-3de660bb63e1` (Claude caller) returned
`fulfilled`, with no unsettled attempts or barriers. Both delivered fixture files
were directly compared with `src/report.py` and match SHA-256
`feccefded58a5a45da049c682bd4acaa65fb7830549817bf25963b43f4570a02`.
Qualification remains limited to the recorded callers and current Codex execution
routes; served Codex identity and live Claude-routed execution remain unproven.

The diff `de70c2c..e8ba0b6` changes only four documentation/evidence files; WM-12's
planned skills, dispatch and runtime interfaces are unchanged. The final handoff
prerequisite is satisfied. This branch remains `66c9ecc`; no baseline import or
WM-12 implementation occurred. The plan, selection and design handoffs are updated,
with link/whitespace checks and atomic roadmap readback verified.

**Next action:** import settled baseline `e8ba0b6` into this worktree while preserving
its design, selection and WM-12 plan, then `$orchestrate WM-12`. Operator route
suitability remains a separate prerequisite before live WM-12 qualification.

## WM-11 repair request and isolation, 2026-09-17

The caller accepted the [WM-11 replacement plan](plans/WM-11.md) and requested
implementation through verification and delivery. The invoking session coordinates
named-unit runs; the runner executes one supplied stage per call under protocol
version 2. The plan removes work budgets and automatic continuation/reconciliation
while retaining ownership, supervision, receipts and checkpoint association.
It is the accepted amendment for this repair; version-1 source and earlier
qualification remain historical baselines for their stated revisions.

WM-11 is isolated on `run-workflow-repair`, initially based on
`8d46a878b326773b19e296723e7a843a5f4a1421`. The accepted plan was saved in
`67e8602`. The caller supplied completed handoff
`0ab80f009e3e009dbc61e346f4ad505b3dc960d3`, published on main and rad/main,
and explicitly confirmed all WM-10 orchestration, workers, integration, delivery
and routing qualification finished and shared ownership released. Merge `351ab6d`
imports that handoff while preserving WM-11. The earlier pending-handoff
observation in the subordinate plan is historical and resolved.

### WM-11 source implementation checkpoint, 2026-09-17

Stage: **shipped to both Babbie profiles; fresh installed workflows verified**. The invoking-session skill chooses concrete practices;
protocol v2 starts/resumes one supplied stage, validates its record/receipt basis
and route digest before releasing the supervised process, and returns control.
Stage/worker execution no longer carries deadlines, output quotas, invocation
allowances or automatic recovery. Ownership, group cleanup, checkpoint readback,
pending decisions and durable receipts remain. Shared routing retains exact
configuration bytes and backend profiles; supplied initial restrictions survive
stage changes and apply to managed workers. Old runs remain inspectable and
stoppable, with explicit migration evidence for unfinished work.

The [independent review](reviews/WM-11.md) assessed changed contracts, source,
ownership interactions and verification; no new actionable findings remained.
Its earlier migration concern was fixed, and the immutable-objective question was
resolved explicitly: the runner preserves unit and authority bytes; the coordinator
judges whether stage prose stays within that authority. This is not machine proof
of semantic authorization.

Verification in the isolated repair worktree with task-owned fixture configuration:
`python3 -m unittest discover -s runtime/checks -p 'test_*.py'` passed **299 tests**
(49.298 seconds in the final broad run). Existing
schema/record/bridge/process checks are retained; obsolete automatic-continuation,
allowance and deadline-takeover assertions were replaced with v2 behavior. Focused
stage/ownership checks passed, and the final expanded stage suite passed **15 tests**, including ten stages in
one run, repeated caller-selected recovery, capture beyond 10 MiB and capture
failure, stale selection at gate release, answer retention, migration preserving
old request bytes, coordinator loss and supervisor loss with a live ownership
barrier. An additional surviving-native-worker regression confirmed that unsettled
ownership prevents usable fulfillment; it then settled the handle, inspected the
failed receipt and verified a recovery stage receives pending answers. Scoped
independent review found the correction sound and its requested transition
coverage was added and passed. Routing checks passed **26 tests** and bridge checks **35 tests**.
The method check passed (10 definitions, 86 links, 5 policy payload files,
Codex resolver checks, 16 runtime distribution entries); whitespace checks passed.
Mechanical coverage and independent review do not substitute for fresh-session
workflow acceptance.

**Permission decision resolved, 2026-09-17.** The operator supplied
Codex full access (`sandbox: danger-full-access`, `approval: never`) and Claude
`permission_mode: bypassPermissions`, matching their interactive settings.
Q-WM11-PROFILES is resolved. The operator-owned configuration was atomically
upgraded to schema 2 with those two backend profiles, preserving all five WM-10
category/model/effort assignments and mode 0600. Its SHA-256 is
`23e20868a5984dece84a9a44da6bd07ade77373b7682f79e5affab9975d35232`.
Implementation checks and pre-installation sessions use an isolated identical
configuration. All current categories still route to Codex; the Claude profile
is available for an explicit future route change.

**Next action at this profile checkpoint (completed below).** Complete fresh
Codex and Claude named-unit fixture journeys with candidate skills and runtime,
without request-authoring coaching. Then follow [delivery](delivery.md): serialize source integration, separately
owned Babbie pin/tests and integration, installation, byte/mode readback, repeat
placement, unrelated-state preservation and fresh installed sessions. At this historical checkpoint source integration, consumer integration,
installation and live workflow qualification were unclaimed; their completed
receipts appear below. The WM-10 checkout and runtime records remain untouched.

### WM-11 live corrections and final candidate, 2026-09-17

The final implementation candidate is `de70c2ccf6ee15b69db7dd00f6a2256d8c5a7f3d`.
Live trials exposed two defects missed by the earlier mechanical qualification:
an integration stage used broad run authority to ship beyond its return condition,
and a prematurely finishing Claude caller caused recursive harness cleanup to kill
the single-fork supervisor. `92bd1af` makes stage boundaries explicit in both
adapter prompts; `de70c2c` reparents the supervisor before work and requires the
caller to await a durable receipt. Independent scoped reviews found no actionable
issue in either repair. The recursive-cleanup regression failed before the fix;
the final full suite passed **301 tests** (53.146 seconds), including endpoint
preservation/new-run separation. The method check passed. See the
[qualification account](evidence/runtime-qualification.md) and
[review](reviews/WM-11.md) for the failed-trial evidence and coverage limits.

The Codex named-unit journey has completed implementation/review, convergence
and shipping as three separately selected stages, with `continue`, `continue`,
`fulfilled` receipts in run `dbdb9c98-4131-49de-a267-ca1c730e2e7e`. Its invoking
session was killed during implementation; supervisor and registered review worker
continued, and a fresh `$weforge-run REPORT-1` selected convergence without
repeating implementation. Source/delivered SHA-256 is
`feccefded58a5a45da049c682bd4acaa65fb7830549817bf25963b43f4570a02`;
the delivered CLI independently returned two lines and three words for the sample.
The fixture is clean on main, with two passing tests. Requested caller model was
Codex `gpt-5.6-terra`, high; stage routing/profile evidence is retained per invocation.
Codex does not independently expose a served model identity in this event stream.

The earlier Claude Haiku trials are failed qualification, not successful delivery:
one exceeded its stage boundary and both ended before the final receipt. Both
failed fixture runs are explicitly stopped with no remaining ownership barriers.
The fresh Claude `claude-opus-5`, high, trial against the final skills passed
with only `/weforge-run REPORT-1`; no runtime request was supplied by the tester.
Run `5b7bfe8c-ce55-4529-92d2-eac70f26ba82` has three selected stages:
implementation (`gpt-5.6-terra`, high), convergence with a registered independent
review worker (`gpt-5.6-terra`, medium), then shipping (`gpt-5.6-luna`, medium).
Their durable receipts are `continue`, `continue`, `fulfilled`. Convergence
returned before delivery; the caller assessed the receipt and selected shipping.
The delivered SHA-256 is
`90cb1608451b7fc1da98166ebfee39659e5ea5dc02661edba6bf997b87ff9b23`;
independent readback matched source and returned two lines/three words for the
sample; both fixture tests passed and main is clean. The Claude event stream
reports the requested `claude-opus-5`; Codex served-model limits still apply.
All caller trials use the operator's unchanged Codex stage/worker category routes.
Raw candidate transcripts and captured evidence are retained in the repair
worktree's `.wm11/journeys/`; fixture records remain in the task-owned
`/var/tmp/wm11-qualification-20260917` and `/var/tmp/wm11-final-qualification`.
The two failed Claude fixtures are retained separately and stopped.

Babbie's owned `wm11-delivery` worktree has reviewed commit `f63c0a8`, pinning
`de70c2c`. `tests/run` passed **129 tests** and all health-render fixture states
with the index pin and submodule checkout aligned. An earlier unstaged-pin run
correctly failed placement checks and is not acceptance evidence. Independent
consumer review found no compatibility or scope finding. Source acceptance is
now complete; the exact next action is serialized source and consumer publication/
integration followed by placement. Installed fixtures are prepared to verify fresh
discovery, selection of shipping after completed implementation, and delivery of
unchanged reviewed work.

### WM-11 integration and placement receipts, 2026-09-17

Source patch `c093fcb8d8cdad9e3f264bbd176639d4990dca4b` was accepted,
fast-forwarded to main at `54e1f7974516f1e8e3962c1d123b7112cba9289e`,
published to local Radicle storage and read back **merged**. Fresh checks bound
to that integrated target passed: 301 runtime tests (51.834 seconds) and the
method check. Its distributed payload is byte-identical to `de70c2c`; the later
source commit contains acceptance records and reconciled delivery guidance.

Babbie patch `6e9f75a94e406c6995c8cfbe146f25a705427a5a` was accepted,
fast-forwarded to main at `f63c0a879951e505c911e08db19dc05c38caba42`,
published and read back **merged**. The initialized, clean submodule pins
`de70c2ccf6ee15b69db7dd00f6a2256d8c5a7f3d`. The integrated Babbie
`tests/run` passed 129 tests and all health-render fixture states.

From integrated Babbie, the documented SSH `host method --json` placed that
revision with `changed: true`; repeat placement returned `changed: false`.
Readback verified all **35 distribution files**, exact modes, private directories,
command symlink target and **18 skill files per harness** across eleven declared
skills (ten method skills plus codex-worker). The actual command resolves inside
the reported immutable revision directory. All **1,101** pre-placement baseline
files (unrelated skill/plugin state and earlier runtime revisions) remained
unchanged across placement; the only added files were the 35 new revision files.
Controller image, start time and installed unit bytes were unchanged; no activation
or restart occurred. Earlier CLI trials changed Claude marketplace/in-use metadata
before this placement baseline; these ambient harness changes are recorded
separately and are not attributed to the installer. Upstream skill payloads and
unrelated skills were preserved.

The operator routing configuration remains mode 0600 with approved profiles and
SHA-256 `23e20868a5984dece84a9a44da6bd07ade77373b7682f79e5affab9975d35232`;
the installed `menu` reads it successfully. Fresh installed Codex and Claude
Opus sessions completed independent fixtures with only the named-unit invocation,
no candidate skill directories or source runtime on their load path. Each reused
unchanged reviewed source, discovered first-use registration, selected only the
remaining shipping practice and returned one `fulfilled` stage receipt. Both
selected `gpt-5.6-luna`, medium, through the operator menu, with exact full-access
Codex permissions. Installed run identities are
`4c8dbec6-bb03-48ea-84fe-b374739f20db` (Codex caller) and
`cd70a375-260f-4765-91e7-3de660bb63e1` (Claude caller). Both delivered artifacts
match source SHA-256
`feccefded58a5a45da049c682bd4acaa65fb7830549817bf25963b43f4570a02`,
return the expected two-line/three-word JSON, pass two fixture tests, and have
clean main branches and no unresolved attempts or worker barriers. Fresh callers
exited successfully after their receipts. Codex's additional read-only session
loaded the installed policy and codex-worker resolver, resolved/read the
independently installed upstream using-superpowers skill, and read the installed
command/menu. Claude's native hook supplied upstream using-superpowers and its
session loaded the installed policy. Final distribution readback still passed.

**WM-11 is shipped and qualified for the recorded callers and configured routes.**
Codex served-model identity remains unobservable in its event stream; requested
model/effort and retained settings are evidence, not proof of provider routing.
The earlier Haiku failures remain documented and are not claimed as successful
qualification. All configured execution categories currently use Codex, so this
does not claim live Claude-routed stages or workers; the approved Claude backend
profile is present and adapter/fixture coverage remains recorded separately.
Placement JSON, byte/mode checks, fingerprints, check logs and fresh transcripts
are retained under `.wm11/` in the repair worktree. Next action: `progress` for
this completed unit, or `scope` for a separately selected future outcome.

## Current selection: WM-10 — configured subagent routing, 2026-09-17

This heading preserves the historical selection anchor; WM-11 delivery is recorded above.

Current stage: **shipped to both Babbie profiles; operator routing configured**.
The [routing qualification](#wm-10-operator-routing-configuration-2026-09-17)
records the supplied assignments and live standalone/managed checks. The earlier
[delivery receipt](#wm-10-bootstrap-delivery-continuation-2026-09-17) retains
the bootstrap exception and separate source, consumer and placement evidence.

The caller's subsequent `$scope` invocation advances the
[routing design](designs/model-routing.md) from brainstorming to unit selection.
It is taken as acceptance of that design for this handoff, resolving
**Q-ROUTING-DESIGN**; no design requirements or model assignments were added by
that inference. The subsequent `$plan-work WM-10` request authorizes the
standalone planning checkpoint below. Its endpoint is a ready implementation plan; implementation,
integration and delivery remain later stages.

**Consumer and outcome.** Codex and Claude callers, in ordinary sessions or
WeForge Run coordinators, can delegate a bounded task by choosing a category
from one operator-owned menu. The shared dispatcher resolves the configured
backend, exact model and effort, executes an agent worker and returns its
response, execution status and the evidence explaining its route. Operators can
revise the menu and assignments without editing methodology skills.

**Boundary and rationale.** Keep configuration, classification guidance, shared
dispatch, both CLI worker adapters, standalone execution, managed-worker
integration and the necessary methodology updates in WM-10. A configuration
parser or one backend alone cannot demonstrate the accepted outcome. Reuse
existing launch, permission, observation and worker-lifecycle machinery; adapt
the coordinator adapters without giving workers coordinator ownership or
checkpoint-return obligations. Include distribution declarations and caller
instructions needed to use the feature away from the source checkout. Later
integration and established Babbie placement are stages of this unit, not claims
made by this scope invocation. Any necessary consumer change links back here.

**Requirements.** Preserve the routing design's five initial categories, editable
selection guidance, explicit backend/model/effort assignments, single global
configuration and one selected category with a brief reason per dispatch. Skills
state task purpose without embedded model choices or fixed category labels;
replace orchestrate's existing preference table and direct-launch guidance as
needed to direct delegation through the shared interface. Dispatch carries the
brief, workspace, execution constraints and required context/skills. Retain the
configuration evidence used for each route, distinguishing requested settings
from exposed served-model observations. Managed workers remain subject to the
existing ownership, stop and limits. Standalone use needs no objective run or
body record. Invalid inputs, unsupported constraints and launch failures are
explicit; no silent model substitution or independent retry policy is added.

**Concrete acceptance demonstration.** From each supported caller harness,
obtain the configured menu and delegate bounded work by label through the same
interface. Exercise both Codex and Claude workers and both standalone and managed
contexts with focused coverage, not a compulsory full cross-product trial matrix.

1. A worker performs an allowed file operation or tool task and returns a usable
   response with category, reason, resolved settings and execution status; the
   caller does not construct vendor launch commands or independently pick a model.
2. Change an assignment and add a category in configuration only. The menu and
   subsequent routing change; the earlier dispatch remains explainable after the
   edit. Representative skill-authoring, wording and independent-review briefs
   exercise classification guidance without asserting perfect classification.
3. Standalone dispatch completes without runtime participation. A managed dispatch
   is registered under its existing invocation and obeys stop and finite limits;
   workers do not become coordinators. Supplied execution constraints survive
   both backend paths, or fail explicitly when unsupported.
4. Invalid configuration, unknown labels, unavailable models and failed launches
   yield visible errors without substitution. Verify passed settings and record
   telemetry limits, including unavailable served-model information.
5. The declared distribution contains the required dispatcher/adapters and
   instructions. Run the method check and relevant existing runtime tests, adding
   focused routing checks and small live trials for the new behavior. Babbie
   changes, if needed for placement, also require its `tests/run`. Actual installed
   readback and live qualification belong to authorized delivery and must be
   recorded separately from source acceptance.

**Dependencies and planning.** WM-6/WM-7 supply the integrated runtime, adapters
and managed-worker lifecycle; existing skills supply the caller integration.
Those source prerequisites are present. WM-9's historical Claude discovery limit
is not a source-planning blocker or evidence that routing works. Exact operator
model assignments remain unset; planning can use explicitly identified fixture
routes, while live trials need supplied usable assignments. Plan-work settles
configuration syntax/discovery, command and result shapes, configuration read
consistency, the smallest adapter extraction and standalone process cleanup.
Consider a simple CLI interface over existing mechanics before adding machinery.
No separate foundation unit or detailed future-unit plans are needed.

**Exclusions.** Initial-session model selection, additional providers/SDKs,
project override hierarchies, automatic taxonomy changes, model benchmarks,
universal prevention of alternate launch tools, a new supervisor/service,
scheduler or dashboard. Unrelated runtime repairs and historical qualification
gaps remain outside this unit unless a demonstrated dependency requires a scope
revision under plan-work's planning-feedback rule.

**Observation and return.** Scope started from clean `routing-layer` at `6faf255`,
whose only commit beyond local and Radicle-tracking `main` (`74961be`) records
the routing design. Source inspection confirms orchestrate still embeds model
preferences and both lifecycle adapters inject coordinator runtime instructions;
the shared dispatcher is not implemented. The manifests describe the existing
runtime/skills, not a routing payload. No runtime participation directory exists
in this worktree's Git directory; no known conflicting handle was supplied or
observed, and global writer visibility is unavailable. Existing delivery receipts
are retained without fresh target readback and do not qualify WM-10.

### WM-10 planning checkpoint, 2026-09-17

Stage: **planning ready; implementation not started**.
The [WM-10 implementation plan](plans/WM-10.md) preserves the accepted selection
and settles the configuration, command/result shapes, adapter separation,
configuration consistency and process cleanup. It uses `weforge-run menu` and
`dispatch`, one global JSON configuration, a menu digest and retained snapshot,
worker-specific adapter preparation, the existing managed-worker control request
and existing process-group cleanup for standalone execution. No new executable,
service, objective protocol or scope amendment is needed. Exact live routes remain
operator configuration; they are required for live trials, not fixture-based work.

Planning started from clean `routing-layer` at `2dfeaae`; local and
Radicle-tracking main both remain `74961be`. Inspected source supports the
WM-6/WM-7 dependencies and the proposed reuse. No runtime participation directory
or known conflicting handle was observed; global writer visibility is unavailable.
No Babbie checkout, installed profile or delivery target was changed or freshly
qualified. Existing delivery receipts retain their recorded limits.

Self-review mapped all requirements and five demonstrations to the plan's three
ordered tasks and removed the need for another command installation or worker
supervisor. The documentation pass reconciled the selection, table, design status
and plan; its residue sweep covered these changed planning documents and the
referenced delegation guidance. Existing hard-coded model preferences and direct
launch advice are implementation work identified in task 3, not repaired here.
This is source-backed planning self-review, not independent implementation review
or a fresh-reader trial.

Planning checks: `python3 methodologies/superpowers/checks/check.py` passed
(10 definitions, 82 method links, four policy payload files, Codex harness/resolver
checks and 14 runtime distribution files). The existing runtime suite,
`python3 -m unittest discover -s runtime/checks -p 'test_*.py'`, passed all
316 tests in 72.324 seconds. Changed-document relative links/anchors and
`git diff --check` passed. No planned implementation or new tests were written
or run; live routing and Babbie's `tests/run` were not run for this planning-only
assignment. Babbie installer compatibility is an inspection point at the later
consumer stage, not a verified planning claim.

Return condition: fulfilled by the saved, read-back plan and this checkpoint.
Next action: Codex `$orchestrate WM-10` or Claude `/orchestrate WM-10`.

### WM-10 implementation checkpoint, 2026-09-17

Stage: **implemented on `routing-layer`; not integrated or delivered.**
Claude `/orchestrate WM-10` composed upstream subagent-driven development under
the project policy, per this invocation's caller note restricting delegation to
Codex Sol or cheaper: every implementer was Codex `gpt-5.6-sol`/high via
external `codex exec` (native subagent dispatch cannot select Codex models);
every task/re-review and the final whole-branch review used native Sonnet, the
most capable model this session's cost note permits (Astra/Opus excluded per
caller note and standing operator preference).

**Contributions (implemented on `routing-layer`, not yet integrated).**

| Commit | Content |
|---|---|
| `d7e330a` | `runtime/dispatch.py`, `weforge-run menu`/`dispatch` CLI, both lifecycle adapters' `prepare_worker`/`worker_response` (Claude's `preflight_worker` aliases `preflight`); worker prompts that keep delegated workers out of runtime control and further delegation; standalone execution via `supervisor.Gated`; `runtime/checks/test_dispatch.py` (new), `test_adapters.py` extended. |
| `7095aac` | Managed dispatch through the existing, unchanged `worker-launch` control request; client pattern extracted as `_worker_launch_request`, shared by `weforge-run worker launch` and managed `dispatch`. No new control op, wire field, or ownership/barrier semantics. |
| `0487b89` | New `methodologies/superpowers/skills/weforge-superpowers/references/routing.md`; retired orchestrate's hard-coded model-preference table and native-first/direct-launch guidance in favor of read-menu/dispatch-by-purpose; converge/reshape/codex-worker updated to the same interface; missing-configuration, model-alias, command-timeout and killed-dispatcher guidance; delivery's routing-configuration prerequisite; `runtime/dispatch.py` declared in `runtime/distribution.json`; method check extended with regression guards against reintroducing the old table or raw `codex exec` advice. |

**Behavior.** The five accepted sample categories
(`mechanical-execution`, `implementation-and-investigation`,
`conceptual-design`, `review`, `communication`) live only in
`references/routing.md` as editable operator data with clearly-fixture model
names; no method skill embeds a label or model. `menu --json` validates one
JSON config (`WEFORGE_ROUTING_CONFIG` if absolute, else
`${XDG_CONFIG_HOME:-$HOME/.config}/weforge/routing.json`, never merged or
workspace-searched) and returns it with its exact-byte SHA-256; `dispatch`
re-reads and re-hashes the same file and refuses a stale digest before launch,
with no automatic retry. Worker prompts (built by the adapters'
`prepare_worker`) never carry `RUNTIME_BLOCK`, invocation-ownership or
checkpoint/bridge-return instructions; Codex's worker-only acceptance of
`workspace-write` with explicit `network_access: false` is a narrow, tested
addition that leaves the coordinator-only rejection of that combination
unchanged. Standalone execution reuses `supervisor.Gated`/`check_spec`/
ownership's identity-checked cleanup for one child; managed execution converts
the adapter's `LaunchSpec` into the existing `worker-launch` request and never
registers the dispatcher as a coordinator or submits a second result. An
invalid, stale, stopped or inaccessible invocation never falls back to
standalone. The result envelope is one shape for both modes
(`schema_version`, `status`, `reason`, `next_action`, `response`, `route`,
`execution`, artifact paths); a reported-model mismatch or missing response
fails even at process exit 0.

**Review coverage.** Per-task native-Sonnet reviews: Task 1 spec ✅ with one
Important (verbatim-duplicated `ClaudeAdapter.preflight`/`preflight_worker`),
fixed and re-reviewed clean (native Haiku scoped re-review) in one fix round.
Tasks 2 and 3 (deterministic portion): spec ✅, 0 Critical/Important, only
deferred Minors (duplicated exit-code mapping between `dispatch.managed()`
and `cli._answer()`; near-identical standalone/managed failure-path blocks,
declined per the plan's anti-premature-abstraction guidance; managed results
inherently cannot populate `group_members`/`overflow_stream`, since the
unchanged `worker-launch` response doesn't expose them; cosmetic wording).
Final native-Sonnet whole-branch review over `8d46a87..d65603c`: **ready to
merge with fixes** — 1 Critical (this checkpoint was missing; the only record
of the controller's live-CLI trial evidence lived in the git-ignored
`.superpowers/sdd/WM-10/` scratch tree and would not have survived
integration), 0 Important, 6 Minors all triaged as still fine to defer. This
checkpoint is that fix.

**Environment note.** Every implementer completed and fully tested its work,
but `codex exec`'s own sandbox refused to write this linked worktree's real
Git administrative directory (`.git/worktrees/routing-layer`, which lives
outside the worktree tree) even with `sandbox_workspace_write.writable_roots`
set to it, across three separate attempts; the controller's own shell can
write that path freely. The controller inspected each fully-tested, unmodified
diff before staging and committing it verbatim in every case; no diff content
originated from the controller. `sandbox_workspace_write.network_access=true`
was required in the same sandbox for `AF_UNIX` control-socket binds (an
existing, unrelated runtime dependency) and resolved a false 70-failure/29-
error signal in the first implementer's initial full-suite run.

**Executed evidence.** Fresh on `d65603c`: method check
(`Validated 1 Codex harness skill, 8 local links... 10 skill definitions and
87 local links... 5 policy payload files... Codex harness package... 15
declared runtime distribution files`) and the complete runtime suite, 347
tests OK. A copied declared distribution (every `runtime/distribution.json`
path, no source `PYTHONPATH`) ran `menu --json` and a validation-only
`dispatch` (unknown category, exit 2, no artifact directory created)
successfully outside the source tree. `git diff --check` clean; routing.md's
five JSON examples all parse.

The controller then personally ran a live trial against the real installed
`codex` and `claude` CLIs (an explicit `WEFORGE_ROUTING_CONFIG` path was used
throughout; the operator's actual `~/.config/weforge/` was never created or
touched): a completed standalone dispatch through the Codex backend
(`mechanical-execution`/`gpt-5.6-terra`, real `done.txt` written); a Claude
dispatch configured with the alias `"haiku"` that completed the task but
correctly failed dispatch (`status: "failed"`) because Claude's exposed
resolved model, `claude-haiku-4-5-20251001`, didn't byte-match the
configured alias — demonstrating the reported-model-mismatch requirement
live, not only in a unit test; a config edit (changed both Claude entries to
the exact resolved model string, added a sixth `wording-polish` category)
after which the menu and digest changed while the earlier Codex dispatch's
evidence remained on disk and inspectable; a stale-digest refusal (exit 2,
no launch) against the pre-edit digest; a clean completed Claude dispatch
with the exact model string; and an unavailable-model dispatch
(`gpt-9.9-nonexistent-fixture`) that failed explicitly with the harness's own
verbatim `400 invalid_request_error`, exit 5, and no silent substitution.
The distilled account above is the maintained evidence; the session's
untracked scratch narrative is not an installation or review dependency.

**Ruling — managed-mode live trial scope.** Managed dispatch (`--invocation`)
was not additionally exercised as a fresh live caller-harness run in this
pass. Task 2's task review already verified managed dispatch end-to-end
against a real detached supervisor, a real Unix control socket and real
worker processes (bounded success with registered handle and terminal group
evidence, stop during work, remaining-deadline bounding, stale invocation,
refused socket, lost response, unreadable/uncopyable logs). Standing up a
full `weforge-run start` objective run to re-demonstrate the same managed
worker-launch mechanics from a caller's vantage point would not exercise a
code path Task 2's tests don't already cover, and the plan calls for focused
coverage rather than a compulsory full trial matrix. Cost if wrong: an
undiscovered defect specific to the managed CLI wiring itself, as opposed to
the underlying worker-launch mechanics, would surface on first real
coordinator use rather than here. This residual risk carries forward
unresolved; it is not a delivery blocker for source integration.

**Unmet acceptance.** Babbie consumer changes (if any placement outcome
requires them), installed distribution readback, idempotence, fresh
Codex/Claude discovery from an installed profile, and installed live routing
remain separate delivery-stage receipts per the plan; none was in scope for
this implementation checkpoint.

Orchestration's commit identities and review above refer to the pre-converge
series `fd47071`, `b4ed34f`, `2a55438`, `d65603c`; the review evidence in this
checkpoint applies to that content as mapped in the converge checkpoint below.

### WM-10 converge checkpoint, 2026-09-17

Stage: **integrated into `main` at `21e564c`; not delivered.** Claude
`/converge WM-10` was invoked directly, setting this contribution's endpoint to
verified integration (merge, local Radicle publication, merge readback and
cleanup of safely integrated owned work); it grants no delivery authority.

Preparation started from `routing-layer` at `ea32034` with target `main` at
`74961be` (local and Radicle-tracking). The design, selection and plan commits
`6faf255`, `2dfeaae`, `8d46a87` were kept unchanged because unowned WM-11 branch
`run-workflow-repair` is based on `8d46a87`. The recovery ref
`recovery/wm10-before-converge` preserves `ea32034`. Reshape folded the Task 1
review fix into its commit with identical per-commit trees (`fd47071`+`b4ed34f`→
`d952c62`, `2a55438`→`87794a8`, `d65603c`→`faab7e6`, `ea32034`→`92d4567`, all
trees equal; final tree `828fa18`); repairs below were then folded into their
owning commits, giving `d7e330a`, `7095aac`, `0487b89` and this record commit.

Independent review: a native Opus reviewer (permitted by standing operator cost
preference; Astra/Fable excluded) assessed `8d46a87..92d4567` against the
selection, plan and design, tracing managed `dispatch --invocation` end to end
through the unchanged `worker-launch` request. Verdict **ready with fixes**: no
Critical; four Important findings, each verified in source and repaired —
(1) delegation had no defined state without operator configuration: routing
recovery, policy and delivery step 6 now block delegation explicitly with no
substitute launcher; (2) the live-trial model-alias pitfall was undocumented:
routing.md requires exact reported model strings and warns that a mismatch fails
after side effects; (3) caller command timeouts could kill foreground dispatch:
routing.md now requires a longer tool timeout or background execution reading
`result.json`, with killed-dispatcher recovery; (4) worker prompts did not keep
workers out of runtime control and further delegation: both adapters' worker
preambles (with test assertions), the policy and `runtime.md` now say so. The
exit-3 meaning was corrected to cover all supervisor launch refusals. A scoped
re-review of the repair delta and its interactions returned **ready**; its three
wording Minors (preamble "submit runtime checkpoints or results", `runtime.md`
worker pointer, delivery limit wording) were applied as suggested. Declined with
rationale: reducing retained artifacts/log copies (the plan retains them for
route explainability after configuration edits) and the illustrative
`group_detail` value. Still deferred: the earlier Minors listed above, and the
`ownership-blocked` status label on non-ownership exit-3 refusals (distinguished
by `reason`). Simplicity judgment: reuse of the launcher, `worker-launch` and
process-group cleanup is the materially simplest sufficient approach.

Checks on the repaired series: method check (10 skill definitions, 87 local
links, 5 policy payload files, Codex resolver, 15 distribution files) and the
full runtime suite (347 tests OK) passed before the minor wording repairs;
`test_adapters`/`test_dispatch` (91 tests), the method check and
`git diff --check` passed after them and at the first changed commit boundary.
The fresh full integration run is recorded with integration.

Residual risk carried forward: managed dispatch has not been trialed from a real
coordinator; the first such use should cover command timeouts and worker
behavior inside an enabled checkout. Operator routing configuration is still
absent on this host, so installed delegation remains blocked until supplied.

**Integration receipt.** Radicle patch `76b3bc8` (revision `76b3bc8`, range
`74961be..21e564c`) was opened with the reviewed series and accepted on that exact
revision with the review evidence and mapping above. Target `main` was unchanged
at `74961be` and was fast-forwarded in its clean checkout to `21e564c`, preserving
the reviewed commits. Fresh checks on the integrated target: method check (10
skill definitions, 87 local links, 5 policy payload files, Codex resolver, 15
distribution files), runtime suite 347 tests OK in 81.160 s, and
`git diff --check 74961be 21e564c`. Pushing `main` to local Radicle storage
updated the canonical reference to `21e564c` and read back the patch as merged.
This receipt was then added as a record-only revision of the same patch.

Cleanup: `routing-layer` and its worktree are the active session's and are
preserved; `recovery/wm10-before-converge` is retained as the pre-rewrite
reference. Unowned `run-workflow-repair` (WM-11), `intelligence-optimization` and
earlier recovery branches were not touched. For WM-11, `main` at `21e564c` is the
committed WM-10 routing handoff and this orchestration and integration are
finished; WM-11's own record reconciles that on its branch.

No Babbie pin, installed profile or delivery target changed. Delivery requires
supplied authority through the [runtime delivery procedure](delivery.md#runtime-delivery-procedure),
including operator routing configuration as a recorded prerequisite.
Next: Claude `/ship` or Codex `$ship` for WM-10 with an authorized Babbie target,
or `/scope` / `$scope` for a subsequent unit (WM-11 continues on its branch).

### WM-10 shipping checkpoint, 2026-09-17

The caller's standalone `$ship` authorizes WM-10 delivery to the established
Babbie Claude Code and Codex profiles through the runtime delivery procedure.
This supersedes the converge endpoint for this delivery; WM-11 and other units
remain outside it. Stage: **prepared; not delivered**.

Selected source is integrated Method `1617f87b97c4fd4a9aca919b39aea77f945cb737`
(the `21e564c` implementation plus its integration receipt). Babbie's clean
`main` remains `2b9ed156fba06cbee08f3e8c86194e44664d5214`. The isolated consumer
branch `wm10-delivery`, at
`/var/home/core/src/.orca-worktrees/pentaxis93-babbie-ops/wm10-delivery`, contains
commit `33d24e3`: the new source gitlink and a changelog entry. Its initialized
submodule is clean at the exact pin. No installer changes are needed: the
existing manifest-driven payload includes the dispatcher and routing reference.
The contribution is committed locally but has not received independent review,
been published as a patch, or been integrated into Babbie main.

Fresh checks: the integrated Method check passed (10 definitions, 87 local
links, 5 policy payload files, Codex resolver and 15 distribution files).
Babbie's `tests/run -q` passed all 129 tests and all health-render fixtures on
the prepared consumer; `git diff --cached --check` passed before committing.
The complete integrated runtime suite passed all 347 tests in 87.824 seconds.

Target observation: `ssh babbie-host` succeeded as `core`; the installed
command resolves to
`/var/lib/orca/.local/share/weforge-method/74961be17730e1aed8100b66d5a6a8c708c944f5/bin/weforge-run`.
No placement was attempted. Installed file readback, preservation fingerprints,
idempotence, fresh-session checks and lifecycle qualification for WM-10 remain
unperformed. Earlier delivery evidence is unchanged and does not qualify WM-10.

**Q-WM10-ROUTING — pending operator input.** `bin/weforge-run menu --json`
exited 2 because `/var/lib/orca/.config/weforge/routing.json` does not exist.
Supply an existing absolute configuration path or category/backend/model/effort
assignments. The routing policy's recovery rule forbids creating assignments or
using a substitute launcher when configuration is unavailable. Therefore the
required independent consumer review cannot run. This is a review prerequisite,
not missing publication permission; missing routing configuration alone would
otherwise be an allowed installed-routing qualification limit under delivery
step 6. The caller was asked for this input while local preparation continued.
Once supplied, review `2b9ed15..33d24e3`, integrate the accepted consumer, then
perform placement and verification under the existing authorization.

Conflict observation: no runtime participation directory exists in the active
Method or new Babbie worktree; no known conflicting worker was supplied or
observed. Global writer visibility is unavailable. Existing unrelated worktrees
and Babbie main were preserved. This is standalone shipping state, not a new
objective invocation. Resume: `$ship WM-10` with Q-WM10-ROUTING resolved.

### WM-10 bootstrap delivery continuation, 2026-09-17

The caller identified the circular prerequisite and authorized waiving configured
routing to bootstrap delivery. **Q-WM10-ROUTING is resolved for this release's
review:** use a native independent reviewer without inventing operator model
assignments. This exception is confined to bootstrap release verification;
installed routed delegation remains unqualified until operator configuration
exists. The consumer pin remains `33d24e3`, Method source `1617f87`, and the
established Babbie target and no-restart procedure are unchanged.

Delivery resumed from the clean prepared contribution and installed `74961be`.
Native independent reviewer `/root/consumer_review` accepted Babbie
`2b9ed15..33d24e3` with no findings. Patch/revision
`1d9eee6316bd0fe409574dd45f3ca33eb4323fe9` publishes that exact range and records
acceptance. Babbie main fast-forwarded to `33d24e3`; fresh integrated `tests/run`
passed 129 tests and all health fixtures. Local Radicle main readback confirms
the patch merged.

`host method --json` placed Method `1617f87` with `changed: true`; repeat placement
returned `changed: false`. Readback matched all 34 distribution files and 36
profile-file comparisons (bytes and modes) across 11 skills in both profiles.
The installed command resolves to that revision's `bin/weforge-run`. All 1,024
fingerprinted unrelated/upstream and earlier-revision entries are unchanged.
Controller image `d991ad71ebe6e1aeb33fc55eb19d0fe92dd45a44b7243c7f708c07bdcb176242`,
start time `2026-09-11 15:07:11.106042771 +0000 UTC`, and installed unit SHA-256
`060bfa2dd0c7e84790ee71b336ed32df0ab88406ae655cec69f2f2deebd60a23` are unchanged.
No rebuild, activation or restart occurred.

**Final delivery result: shipped to both Babbie profiles.** Fresh sessions in
separate disposable projects selecting the integration used only installed
commands and skill paths. Both actual startup catalogues contained all 11
skills; each loaded the installed policy before upstream verification guidance,
resolved the expected installed command, executed `inspect` and `menu`, passed
bridge preflight, and submitted an accepted `fulfilled` checkpoint. Cold
installed `inspect` read back `returned`/`fulfilled`, no barriers and no unresolved
attempt for both runs. Observations recorded exit 0, exited process groups,
no remaining members and no workers.

| Caller | Requested settings | Exposed model/session | Run / invocation |
|---|---|---|---|
| Codex | `gpt-5.6-terra`, high; `danger-full-access`, approval `never` | served model unavailable; session `01a0af22-2c00-7961-8434-b9aeb69302fe` | `83e8736c-0564-4667-8112-c6d77a897232` / `a42c6324-033f-45ca-a036-c18ec76f0948` |
| Claude | `claude-haiku-4-5-20251001`, high; `acceptEdits`, allowed Bash/Read/Write/Edit/Skill; ambient settings retained | `claude-haiku-4-5-20251001`; session `9117729e-92dc-4228-90c7-c2976718cac2` | `03c55a52-98c2-4273-99f4-a5d495191c21` / `dacc0a2a-40c6-4d93-a034-19e7177f2836` |

Native independent reviewer `/root/consumer_review` assessed the actual event
traces, startup catalogues, final observations and accepted record hashes:
**passed with reporting corrections and routing limits**. Both coordinators
initially submitted malformed checkpoint blocks; the bridge refused them, each
repaired its local record and succeeded within the same invocation, without a
relaunch. Claude's self-report mislabeled filesystem listing as catalogue evidence
and counted 13; its actual `system/init.skills` proves the required 11. Its
hand-written timestamp is not evidence. Codex's actual rollout developer message
confirms the 11 installed skills but omits upstream verification; its executed
explicit installed-file fallback loaded that skill. Claude read its installed
upstream plugin file. No source checkout was loaded by either trial.

Lifecycle coverage is proportionate to changed behavior. Independent comparison
confirmed supervisor, control, ownership, state, recovery and protocol are
byte-unchanged from qualified `49843e5`; before WM-10, `74961be` changed only
qualification prose in those runtime/harness paths. WM-10 adds routing CLI paths,
extracts equivalent coordinator argv builders and the existing worker-launch
exchange helper, with separate worker validation. These two fresh installed
round trips cover changed coordinator loading and argv interactions; the
[WM-7 lifecycle journey](evidence/runtime-qualification.md#installed-evidence-index)
retains its original revision, evidence and limits for unchanged cold resume,
harness replacement, exhaustion, stop, failed reconciliation and lost receipts.
It was not rerun or relabeled as a WM-10 journey. The 347 passing runtime tests
cover dispatch mechanics; they do not establish real-model installed routing.

Both fresh `menu` calls exited 2 for absent
`/var/lib/orca/.config/weforge/routing.json`; the file remains absent. Installed
routed delegation, including managed real-coordinator dispatch, remains
unqualified until operator configuration is supplied. This is the permitted
step-6 qualification limit, not a delivery blocker. The bootstrap waiver does
not create a default route or change the installed policy.

Final distribution/skill readback still matches. The immediate post-placement
fingerprint matched all 1,024 entries exactly; after fresh sessions the only
change was removal of Claude's ephemeral plugin marker
`superpowers/6.3.0/.in_use/515838`. All unrelated/upstream payload bytes, modes
and earlier revisions remain unchanged. Local receipts and operational artifacts
are under `/tmp/wm10-shipping-20260917`; this maintained account is the durable
record. No known conflicting writer was observed; the Method worktree still has
no runtime participation. Receipt-only updates do not require a new consumer pin.
Next: `$progress`.

### WM-10 operator routing configuration, 2026-09-17

The caller supplied all five model/effort assignments after delivery and asked to
configure routing before handing off to WM-11. The operator-owned file is
`/var/lib/orca/.config/weforge/routing.json`, atomically created with mode `0600`;
the dispatcher now reads it through its default discovery path. No environment
path override is set. The file is profile state, not a package default or a
consumer pin change. Its exact-byte SHA-256 is
`c9072da9f1c6ef504e3d2bb72604f2c31d91858741c086edfbb60d77c82a9f18`.
The unchanged installed Method source remains `1617f87`, Babbie `33d24e3`.

| Category | Backend | Model | Effort | Live mode |
|---|---|---|---|---|
| mechanical-execution | codex | gpt-5.6-luna | medium | managed |
| implementation-and-investigation | codex | gpt-5.6-terra | high | standalone |
| conceptual-design | codex | gpt-6-astra | high | standalone |
| review | codex | gpt-5.6-terra | medium | standalone |
| communication | codex | gpt-6-astra | low | standalone |

`weforge-run menu --json` exits 0 and returns the five assignments exactly.
All five live worker envelopes report `completed`, exit 0, nonempty responses,
empty harness errors and exited groups. Each retained configuration snapshot
matches the same digest; requested model/effort and backend match the table.
Workers used `workspace-write`, approval `never`, `network_access: false`.
Four standalone probes initially ran outside Git repositories and were refused
by Codex before any model session; their groups exited. The disposable inputs
were initialized as Git repositories, and explicit new attempts used separate
artifact directories with unchanged routes and permissions. No model fallback
or configuration substitution occurred.

The real managed coordinator requested `gpt-5.6-terra`/high with
`danger-full-access` and approval `never`, read the installed menu, chose
mechanical execution for a prescribed file operation, and passed its invocation
to installed `dispatch`. Worker `58fcbb5c-0536-4863-98d7-4d5fc5c32877` is associated
with run `56a05bda-8b55-4c96-b069-d178953cf147`, invocation
`79f95703-f1ca-4827-80cc-fd8e68cecbad`. Parent readback independently confirmed
`marker.txt` is exactly `ROUTING-OK` plus newline and the envelope contains the
matching identities, managed mode, worker response and terminal group state.
The coordinator returned `fulfilled` in one invocation; cold installed `inspect`
confirmed `returned`/`fulfilled`, no barriers and no unresolved attempt. Its
accepted checkpoint hash matches the final fixture record. All worker and
coordinator processes have terminal runtime evidence.

The model event stream exposes no served-model value for these Codex workers;
requested settings and launch evidence are verified, independently served model
identity remains unavailable. These are execution/association smoke checks, not
model-quality qualification: the implementation probe's suggestion to truncate
fractional input was not accepted as a substantive solution. The menu has no
Claude-worker assignment, so no new Claude-worker route is claimed. Earlier
Claude caller discovery and bridge evidence remain as dated above. The former
missing-configuration prerequisite and first-real-managed-use gap are resolved
for the tested Codex route; this does not assert exhaustive task coverage.

Local envelopes, snapshots, requests and fixture records are under
`/tmp/wm10-routing-20260917`; the maintained table and receipt here preserve the
operator decisions and result independently of that temporary directory.
WM-10 orchestration, integration, delivery and this configuration handoff are
finished. This session releases integration/delivery ownership; no WM-10 worker
or delivery action remains active. WM-11 may import the committed main handoff
while preserving its accepted plan and worktree. No WM-11 files were changed.
Next: `$progress`.

## Current objective: the unified WeForge Method design

Develop WeForge Method to carry an accepted objective through development and
verified shipping with an invoking-session coordinator, fresh supplied stages,
durable working memory and a small WeForge-owned process supervisor. WM-11
supersedes the earlier internal-coordinator and finite-work-allowance model. Codex and Claude Code are equal
first-class targets to the extent feasible; both require full lifecycle
qualification, with capability differences documented explicitly.

The [unified system design](designs/weforge-method.md) incorporates methodology
integration, development practices, durable orchestration, harness support and
consumer delivery, including the capabilities established through WM-1 to WM-4.
It defines the intended whole; the earlier unit plans record implementation work
that supplied the current starting point. This is one evolving system design,
not a separate runtime design layered over a frozen earlier architecture.

Scope decomposed the consolidated spec. Review then exposed human-only roles and
prerequisites requiring unobservable execution facts. The agreed correction uses
participant roles, supplied request scope, bounded observations and guarantees
tied to actual mechanisms; the spec, WM-5 selection and plan were revised
together. This record owns current and earlier work; the design and unit plans
remain subordinate.

- Checkpoint: WM-5 integrated into `main` at `d669417` on 2026-09-15 through
  Radicle patch `b3d00cf`; see the
  [integration record](#wm-5-integration-2026-09-15).
- Checkpoint: WM-6 is integrated into `main` at `8d8c3a7` through Radicle patch
  `55b4694`, with verified integration on 2026-09-16. It is not installed or
  delivered. See the [integration checkpoint](#wm-6-implementation-checkpoint-2026-09-16)
  and [plan](plans/WM-6.md).
- Checkpoint: **WM-8 delivered** to both Orca skill profiles on 2026-09-16.
  Source `8de3df2` (patch `be1168f`) and Babbie `5fb057c` (patch `9e5b84a`)
  are integrated. Payload bytes/modes, repeat placement, preservation and fresh
  Codex/Claude policy loading are verified. See the
  [delivery receipt](#wm-8-implementation-checkpoint-2026-09-16),
  [selection](#selected-unit-wm-8--revised-skills-before-runtime-delivery) and
  [plan](plans/WM-8.md).
- Checkpoint: **WM-9 integrated and installed in the live Orca profile** on
  2026-09-16. Source `f53d8a6` contains the accepted `34acca6` implementation as
  revision `9494a60` of existing Radicle patch `d3bf0f0`. It adds the
  caller-facing WeForge Run skill by composing the delivered runtime, without
  new runtime machinery. Babbie `62f924e` (patch `a3e7981`) pins and installed
  it without a restart; exact readback, preservation, repeat placement and fresh
  Codex discovery pass. Fresh Claude discovery is pending because its probe was
  refused by the account's 429 session limit. See the
  [implementation checkpoint](#wm-9-implementation-checkpoint-2026-09-16)
  and [plan](plans/WM-9.md).
- Accepted order, 2026-09-16: **WM-6 integrated → implement and deliver
  WM-8's revised skills → proceed with WM-7**. WM-7 retains the complete installed
  runtime, both adapters and multi-unit delivery lifecycle. Its source and consumer
  contributions are integrated (method `49843e5`, patch `e77a3b3`; Babbie
  `824bf02`, patch `7c9dc6e`) and **WM-7 is delivered** to both Orca profiles
  with installed lifecycle qualification, with limits; see the
  [delivery checkpoint](#wm-7-delivery-and-installed-qualification-2026-09-16). The intermediate
  skills release uses
  the [existing delivery procedure](delivery.md#existing-skill-profile-procedure).
- Previous fulfilled request, 2026-09-16: strengthen WM-8 planning, execution/review and
  verification proportionality; correct earlier S2b assessment; qualify targeted
  cases; integrate source and Babbie's pin and verify live installation in both
  Orca profiles. This authorizes the established Radicle and SSH delivery steps.
  That request did not start WM-7.
- Previous request, 2026-09-16: `$plan-work WM-7` ended with planning ready and
  recorded, without implementation.
- Previous request, 2026-09-16: `/orchestrate WM-7` implemented and reviewed the
  source and candidate consumer changes without integration.
- Previous request, 2026-09-16: bare Claude `/converge WM-7`, whose direct invocation
  sets the endpoint to verified integration of both contributions, including
  merge and cleanup of owned integrated work. It grants no delivery authority.
  Standalone sequential use: no runtime participation directory existed.
  Result: endpoint reached; see the
  [checkpoint](#wm-7-implementation-checkpoint-2026-09-16).
- Current request, 2026-09-16: Claude `/ship WM-7`, whose invocation authorizes
  delivery to the established target (Babbie's Orca profiles) through the
  [runtime delivery procedure](delivery.md#runtime-delivery-procedure), including
  its SSH `host method` placement and installed qualification. Standalone
  sequential use: no runtime participation directory existed in this worktree.
  Result: delivered and qualified with limits; see the
  [delivery checkpoint](#wm-7-delivery-and-installed-qualification-2026-09-16).
- Previous request, 2026-09-16: implement WM-9's source interface and verification
  package. Result: source implementation and independent behavioral GREEN
  evaluation complete.
- Current request, 2026-09-16: merge WM-9 locally and make it part of the
  previous patch. Result: the reviewed range `9e80102..34acca6` is accepted as
  revision `9494a60` of patch `d3bf0f0`, and local/Radicle `main` both contain
  `34acca6`; this grants no Babbie delivery authority.
- Current request, 2026-09-16: deploy WM-9 in the live Orca container. Result:
  Babbie pin `62f924e` is integrated and `host method` installed source
  `f53d8a6` in both profiles with no restart. Exact target verification passes;
  fresh Claude discovery remains unqualified because the service returned 429.
- Next action: after Claude's reported 21:50 UTC reset, rerun the read-only fresh
  Claude discovery probe. No placement retry is needed.
- Baseline reconciliation, 2026-09-15: the working branch `workflow` and local
  `main` both pointed to `1fd617567bce9817dc541a2010bd7d3204097dd0`, with a clean
  worktree before these design documents. Earlier installation and harness
  observations below are historical evidence, not fresh upgrade qualification.

## Upgrade reconciliation and decomposition

Earlier WM-5 scope reconciliation, 2026-09-15: `workflow` started clean at
`66f239e4f026f573306bdf58436f4ec477b55975`, three documentation commits ahead of
local and Radicle-tracking `main` at `1fd6175`. The branch changes only README,
the design, WM-5 plan and this record; the installed-source definitions still
provide unit implementation and read-only progress, with no objective advance,
runner or Claude lifecycle adapter. Babbie's checkout remains clean at
`51777a8`, pinning `8b425b6`. These are local Git observations; scope did not
refresh remote acceptance, installed profiles or harness qualification.

At the 2026-09-15 decomposition, the corrected participant and observation
contracts preserved these boundaries: WM-5 supplies sequential continuation,
WM-6 adds finite enforced execution for both harnesses, and WM-7 delivers and
qualifies the coupled installed runtime. WM-5 was then selected; its planning
checkpoint below records the subsequent review. No implementation was performed
by that scope invocation. The accepted 2026-09-16 sequence preserves these IDs
and adds WM-8's independently useful skills delivery between WM-6 integration
and WM-7; the current table and selection below govern ordering.

Earlier reconciliation (retained as historical evidence):

Scope inspected the actual source and subordinate WM-2/WM-4 plans on 2026-09-15.
The clean `workflow` checkout started at `be6f6b2`, two design commits ahead of
local and Radicle-tracking `main` at `1fd6175`. The design is branch work, not an
integrated upgrade. Babbie's clean checkout at `51777a8` still pins `8b425b6`;
these match the earlier source/consumer receipts. No fresh host installation,
remote acceptance readback or CLI lifecycle qualification was performed by scope.

Historical decomposition at the 2026-09-15 scope checkpoint (not current status):

| Design responsibility | Existing capability credited | Remaining outcome |
|---|---|---|
| Method integration and practices | Eight declared skills, project-selected policy in both instruction files, scoped planning, architectural feedback, preparation, review, integration and shipping guidance | Compose those practices across an objective in a bounded advance; preserve direct practice entry and proportionality (WM-5). |
| Durable memory and judgment | This discoverable record, subordinate plans, authority preservation, evidence distinctions and historical behavioral assessments | Make cold continuation, saved questions, consequential checkpoints and explicit dispositions the normal orchestration context; qualify actual decisions (WM-5). |
| Execution and harnesses | Independent Codex worker skill, plugin resolver and qualified temporary workaround | Fresh coordinating processes for both Codex and Claude, ownership including workers, finite limits, stop, receipts and bounded reconciliation; no runner or Claude adapter currently exists (WM-6). |
| Consumer and delivery | Pinned Babbie submodule, manifest-based skill placement in both profiles, delivery procedure and historical readback | Install the runtime and adapters with the method, then qualify the installed multi-unit lifecycle through verified delivery and cross-harness continuation (WM-7). |

Existing checks establish source integrity and the covered resolver behavior.
Earlier judgment samples and harness receipts retain their documented limits;
they do not qualify the new orchestration or runtime. WM-1 through WM-4 remain
historical units, with their IDs, plans and evidence preserved below.

| ID | Useful outcome | Dependencies | Stage | Blocker | Supporting scope |
|---|---|---|---|---|---|
| WM-5 | A caller can invoke one bounded objective-level advance, then continue from a fresh Codex or Claude context using durable state | Established WM-1 through WM-4 capabilities | integrated into `main` at `d669417` (patch `b3d00cf`) | none; skills delivered in WM-8; installed runtime delivery in WM-7 pending | [Plan](plans/WM-5.md); original scope below; [orchestration](designs/weforge-method.md#structured-bounded-orchestration) and [memory](designs/weforge-method.md#durable-memory-and-discovery) |
| WM-6 | A caller can run finite automatic continuation locally with either harness, stop it, and reconcile interruption within the runner's protocol in the same checkout | WM-5 | integrated into `main` at `8d8c3a7` (patch `55b4694`); not installed or delivered | none for integration; Codex qualification, fixed assignment and deferred runner findings remain recorded | [Plan](plans/WM-6.md); [implementation record](#wm-6-implementation-checkpoint-2026-09-16); [runner](designs/weforge-method.md#small-runner-limits-and-recovery) |
| WM-8 | Both Babbie skill profiles receive revised skills for demonstrable units, planning feedback, coherent state, authorized completion and substantive review | WM-5; WM-6 integrated at `8d8c3a7` — satisfied | delivered in both Orca profiles; source `8de3df2`, Babbie `5fb057c` | none; qualification limits retained | [Selection](#selected-unit-wm-8--revised-skills-before-runtime-delivery), [plan](plans/WM-8.md), [staged delivery](delivery.md#staged-upgrade) |
| WM-7 | Babbie users receive the complete installed runtime, both adapters and compatible skills, with a qualified multi-unit journey through verified shipping | WM-5, WM-6; delivered WM-8 skills | delivered to both Orca profiles 2026-09-16: method `49843e5` (patch `e77a3b3`), Babbie `824bf02` (patch `7c9dc6e`), placed revision `49843e5` | none; installed qualification limits recorded | [Plan](plans/WM-7.md); [implementation checkpoint](#wm-7-implementation-checkpoint-2026-09-16); [Selection](#selected-unit-wm-7--installed-objective-lifecycle), [delivery procedure](delivery.md) and [acceptance evidence](designs/weforge-method.md#acceptance-evidence) |
| WM-9 | A caller can operate a bounded `weforge-run` lifecycle through one discoverable Codex/Claude skill while preserving authority, identity, evidence and uncertainty | Delivered WM-7 runtime and skills | source `f53d8a6`, Babbie `62f924e`; installed live in both profiles without restart; delivery qualification incomplete | fresh Claude discovery after 429 reset | [Plan](plans/WM-9.md); [implementation checkpoint](#wm-9-implementation-checkpoint-2026-09-16); runtime contract (`methodologies/superpowers/skills/weforge-superpowers/references/runtime.md` before WM-19) |
| WM-10 | Callers delegate by operator-configured category through one interface to Codex/Claude workers in ordinary and managed sessions | WM-6/WM-7 runtime, adapters and worker lifecycle | shipped to both Babbie profiles; source `1617f87`, consumer `33d24e3` (patch `1d9eee6`) | none; operator routes configured and live standalone/managed checks passed; telemetry limits retained | [Plan](plans/WM-10.md); [implementation checkpoint](#wm-10-implementation-checkpoint-2026-09-17); [selection](#current-selection-wm-10--configured-subagent-routing-2026-09-17); [design](designs/model-routing.md) |
| WM-11 | A fresh named-unit invocation coordinates supplied stages through verified shipping without work budgets | Completed WM-10 handoff `0ab80f0`, imported at `351ab6d` | shipped; source payload `de70c2c`, main `54e1f79` (patch `c093fcb`), Babbie `f63c0a8` (patch `6e9f75a`); installed readback and both fresh workflows passed | none; requested/served-model and failed Haiku trial limits retained | [Plan](plans/WM-11.md); [checkpoint](#wm-11-source-implementation-checkpoint-2026-09-17); [review](reviews/WM-11.md) |

WM-6 keeps the runner, both lifecycle adapters and necessary method-boundary
changes together. Its outcome includes invocation/result association, checkpoint
interruption, coordinator exclusion among participating executions across backend
changes and direct entry, registered-worker handling, finite invocation/run limits,
explicit stop and the one-reconciliation rule, including lost receipts after
external effects.
Deterministic process checks and actual qualification of both CLIs belong to
that outcome. A parser, protocol or one-backend launcher alone does not complete
it. The exclusion mechanism covers its participating executions, not arbitrary
external writers or unknowable global process state. The WM-6 selection below
reassesses this boundary against WM-5 evidence.

WM-8 delivers the revised declared skill payload through Babbie's existing
placement mechanism after WM-6 integration. It neither changes nor installs the
runner/adapters. The source pin can contain runtime code without establishing an
installed runtime; source, skills and runtime receipts remain distinct.

WM-7, selected after that skills delivery, includes coupled Babbie runtime
installation changes and updates to its procedure, accepted source and consumer
integration, installed runtime/skill readback,
idempotence and preservation checks. Its end-to-end evidence must carry a
multi-unit objective through delivery with fresh coordinating sessions, model
replacement and a same-checkout handoff between both harnesses. Each backend
must coordinate planning, execution, verification and resume. Record actual
capabilities and limitations; skill placement alone is insufficient. Babbie
changes link back to this owning record and require its checkout's `tests/run`.

### Selected unit: WM-7 — installed objective lifecycle

**Request and boundary, 2026-09-16.** `$scope WM-7` selects the remaining
installed lifecycle from the accepted unified design. It authorizes this scope
checkpoint, not implementation or deployment. WM-6 integration and WM-8 delivery
satisfy the ordering prerequisites. Retain WM-7 as one useful outcome: executable
placement without usable continuation, or source-local progression without its
Babbie consumer, would not demonstrate the requested installed lifecycle. No new
unit IDs or detailed future plans are needed at this checkpoint.

**Consumer and completed behavior.** A Babbie/Orca caller can use a pinned
WeForge distribution with either Codex or Claude Code to carry an accepted
multi-unit objective through planning, implementation, substantive review,
integration and verified shipping. Fresh coordinators discover durable state,
advance unfinished work, preserve the supplied endpoint and constraints, and
resume in the same checkout after a model or harness change without reconstructing
chat or repeating completed effects.

**Concrete demonstration.** From the installed distribution, run a small objective
with at least two independently useful units and a concrete delivery target.
Observe each unit's usable result and the delivered target, with fresh coordinating
sessions, a model replacement and Codex/Claude handoff in the same checkout.
Each backend must coordinate planning, execution, verification and resume across
the focused demonstration evidence. Routine continuation must advance unfinished
work from durable state; manually rewriting every stage request or repeatedly
reporting an already-met condition does not establish that behavior. Record
source, consumer, installed payload and delivered objective evidence separately.
Choose the smallest fixture and set of runs that demonstrate these requirements
in planning; no broad model/platform matrix is implied.

**Requirements and dependencies.**

- Reuse integrated WM-5/WM-6 and delivered WM-8, including their valid evidence
  and explicit limits. Preserve one owning roadmap here; Babbie's participating
  changes link back to it. Its vendored roadmap remains a source-pin snapshot.
- Complete method-owned bounded progression through the accepted objective.
  The current fixed-assignment runner is insufficient evidence: WM-6 chain B
  repeated a met condition and exhausted its allowance. Planning must consider
  the simpler reusable method-owned advance entry before adding a new assignment
  protocol. No specific `next_action` parser or wire-schema change is required.
  The runner remains method-independent and must not interpret the roadmap,
  select units or become a second workflow engine. Preserve finite limits,
  authority, direct-practice bounds and explicit stopping conditions.
- Install the executable, its runtime package and both lifecycle adapters with
  compatible skills through Babbie's pinned consumer mechanics. Preserve the
  distribution-relative imports, independently installed upstream Superpowers,
  unrelated profile content and sequential use without runtime participation.
  Installation paths, command exposure and packaging are planning choices.
- Qualify supported permissions and capability differences with actual executed
  commands. Carry forward WM-6's required Codex bind/connect re-probe: captured
  argv/config and command events, with and without `network_access`, at current
  and relocated paths, including an externally bound listener. Existing bind
  refusal does not prove connect refusal or a remedy. Full-access evidence does
  not qualify workspace-write. Never silently broaden supplied settings;
  unsupported configurations must fail clearly. Requested Codex models remain
  unverified where telemetry is unavailable; preserve ambient-configuration limits.
- Address the [deferred WM-6 findings](#wm-6-implementation-checkpoint-2026-09-16)
  before new runner behavior as previously recorded. Planning must give each a
  concrete disposition and order necessary repairs first. Reassess proposed
  refactors against demonstrated risk and the simpler sufficient approach;
  the backlog is not authority for unrelated redesign or a new test framework.
- Extend the delivery procedure for runtime installation and readback. Preserve
  source acceptance, consumer acceptance and target verification as separate
  stages; no controller restart or image rebuild is implied by this selection.

**Acceptance conditions.**

1. Accepted source and Babbie consumer revisions are integrated, the pinned
   runtime and compatible skills are installed and discoverable from fresh
   sessions, and installed execution resolves its own distribution. Readback
   verifies bytes/modes, repeat placement is unchanged and unrelated/upstream
   content is preserved. Skill placement alone does not pass.
2. The multi-unit demonstration above reaches its verified delivery endpoint,
   showing real bounded continuation, both coordinator backends and cold
   same-checkout resume/model replacement. Preserve decisions, check/review
   coverage and implemented/integrated/shipped distinctions through the handoff.
3. Focused coverage verifies changed continuation/installation behavior and
   affected ownership, limits, stop, receipt and recovery boundaries. Reuse
   unchanged WM-6 mechanical and WM-8 judgment evidence. Close or explicitly
   qualify the recorded real-coordinator `blocked`, front-end-death and failed
   reconciliation gaps; reconcile unknown delivery effects without blind retry.
   Any unmet required lifecycle behavior keeps WM-7 incomplete.
4. Permission probes report re-checkable executed evidence, exact settings,
   versions, requested/exposed models and unsupported capabilities. Both harnesses
   complete the lifecycle in explicitly supplied supported configurations; no
   guarantee of identical permission support or unavailable telemetry is added.
5. Method checks, relevant runtime tests and Babbie's `tests/run` pass on the
   changed contributions and integrated targets as appropriate. Substantive
   independent review covers the settled change and its interactions. Store
   focused qualification evidence and limits under the existing evidence scheme.

**Exclusions.** No scheduler, task database, workflow language, dashboard,
second methodology, generalized plugin framework, persistent outer conversation,
cross-machine live migration, non-Linux enforcement promise or token/cost budget.
No unrelated Babbie operations or broad platform benchmark. Earlier evidence is
not retroactively strengthened by this selection.

**Scope reconciliation.** Inspection found clean `workflow`, local `main` and
local `rad/main` at `ca4ed32549e81bf69cd144d75c465df8e765464d`.
Babbie's clean checkout is `5fb057c`, pinning `8de3df2`; its placement source
reads declared skill packages, not the runtime distribution. `bin/weforge-run`
loads the adjacent `runtime/`; its supervisor reuses the prepared request for
normal continuation. No runtime participation directory or unfinished advance
block exists in this worktree, and no conflicting worker handle is known, so
this is standalone sequential scope. These are bounded local observations,
not exclusion proof. WM-8's recorded delivery receipt is retained; this invocation
did not refresh remote acceptance, host contents or CLI qualification.

**Scope verification.** The method check passes (8 definitions, 68 local links,
4 policy payload files, Codex harness and resolver checks). This documentation
checkpoint changes no Babbie or runtime code; their suites and live lifecycle
qualification were not rerun.

**State and next action.** Integrated as recorded in the
[implementation checkpoint](#wm-7-implementation-checkpoint-2026-09-16) and
delivered with installed qualification as recorded in the
[delivery checkpoint](#wm-7-delivery-and-installed-qualification-2026-09-16),
which maps acceptance conditions 1–5 to evidence and limits.

### WM-7 planning checkpoint, 2026-09-16

Standalone `$plan-work WM-7` used the project-selected policy and upstream
writing-plans with its proportionality adaptations. It created no objective run
and performed no implementation, new behavioral trials or live delivery.

- Baseline: `workflow` at `2933fbb`, local `main` at `ca4ed32`; integrated WM-6
  `8d8c3a7` and delivered WM-8 source `8de3df2` are ancestors. Babbie's clean
  checkout at `5fb057c` records pin `8de3df2`, and the vendored checkout is clean
  at that SHA. `git submodule status` reports `-` (local registration absent),
  despite readable source and Git metadata. Reconcile registration using the
  existing initialization recipe before placement. This does not invalidate the
  retained WM-8 host receipt; no host readback was repeated here.
- No runtime participation directory, unfinished advance or known conflicting
  worker handle was found for this worktree. Standalone sequential planning used
  bounded source observations and the shared replacement/readback procedure;
  no global exclusion claim follows.
- The plan keeps the existing version 1 request/result interface. The method
  selects one unfinished advance on each invocation under a reusable objective
  request; fixed direct assignments keep their own bounds. No `next_action`
  parser, hidden assignment channel or second workflow engine is proposed.
- Every deferred WM-6 finding has a disposition. Concrete accounting, publication,
  signal and diagnostic repairs precede extended runtime use; broad module and
  permission refactors and shared test-helper machinery are declined without a
  demonstrated requirement. Permission probes retain operation-level evidence
  and may establish an optional explicit Codex setting, never an implicit remedy.
- Babbie will install a revision-addressed distribution and compatible skills,
  exposing the runner through its existing profile PATH. Old distributions remain
  available for active runs. The plan separates source acceptance, consumer
  integration, installation and a two-unit shipping demonstration with both
  harnesses, cold resume and model replacement.
- Fresh baseline verification passed: method check (8 definitions, 68 local
  links, 4 policy payload files and Codex harness/resolver checks); all 297 runtime
  tests in 57.612 seconds; Babbie's `tests/run -q` (118 tests and every
  health-render fixture). These validate existing source, not planned behavior.
  Planning self-review mapped all five acceptance conditions to concrete tasks,
  failure paths and proportionate checks; no implementation was prewritten.
- Planning documents passed relative-link inspection and `git diff --check`.
  Installed permissions, new progression, new distribution and live lifecycle
  qualification remain unperformed. WM-7 is planned, not implemented or shipped.

Next action at that checkpoint: `$orchestrate WM-7` or `/orchestrate WM-7`,
since performed; see below.

### WM-7 implementation checkpoint, 2026-09-16

Claude `/orchestrate WM-7` composed upstream subagent-driven development under the
project policy: native Opus implementers and reviewers, Sonnet for small scoped
re-reviews, per-task spec/quality review, one whole-contribution review and one
fix wave. The controller ruled that Task 4's live placement, fresh-session
installed discovery, fixture journey and installed WM-6 gap trials follow
integration and delivery authority; only its procedure and evidence method were
implemented. No integration, host placement or live lifecycle trial occurred.

**Contributions (integrated 2026-09-16).**

| Repository | Integrated range | Content |
|---|---|---|
| weforge-method `main` (patch `e77a3b3`) | `ca4ed32..49843e5` | scope/plan `2933fbb`, `af0e371`; Task 1 runtime repairs `1443d39`, `52cc1bc`, `730c606`, `ef45380`; Task 2 reusable objective request and Codex `network_access` `b3aab75`, `8b5fcee`; Task 3 `runtime/distribution.json` `75b7567`; Task 4 delivery/qualification method `8efc603`, `b655eae`; final fixes `50ebc43`, `065e377`; records `f03c25f`, `49843e5` |
| Babbie `main` (patch `7c9dc6e`) | `5fb057c..824bf02` | `host method --json` placing a revision-addressed distribution under `.local/share/weforge-method/<sha>/` with compatible skills and an owned relative `.local/bin/weforge-run` link (`db29333`); instruction and recipe docs (`ea72202`, `6e64f2c`); accepted pin `49843e5` (`824bf02`) |

**Behavior.** Every deferred WM-6 finding received its planned disposition:
staged run publication, attributed discovery errors, CLI totality reason,
setup-inclusive allowance with one charge, charged socket-start failure, SIGINT
ownership across launch and result emission (`cli.main(exit_boundary=...)`),
abandoned-candidate notes on refusals; broad splits and shared test helpers
declined; `ProcessLookupError` not reproduced in three serial runs. The runtime
reference documents two request patterns: a reusable objective request whose
coordinator selects one unfinished advance per invocation, and fixed direct
assignments. `continue` requires durable progress plus a further available
advance; otherwise `blocked` or `await-decision`. The bridge reports a
permission-refused control connect as exit 2. The Codex adapter accepts optional
`network_access` only with explicit `workspace-write` and refuses explicit
`false` there; an omitted key remains ambient.

**Executed permission evidence** (Codex 0.154.0, Claude Code 2.1.273; indexed in
[qualification notes](evidence/runtime-qualification.md)): `workspace-write` with
`network_access=true` connects to an externally bound listener at the Git-dir and
relocated locations, and one `weforge-run start` trial completed bridge
`preflight` and `submit` with `fulfilled` accepted. `network_access=false` refuses
bind and connect (`EPERM`) at both. Codex `danger-full-access`/`never` and Claude's
previously qualified settings still connect. Claude loads ambient claude.ai MCP
servers, hooks and plugins unless narrowed; Codex loads `~/.codex/hooks.json`
invisibly. Probe models were cheap (`gpt-5.6-luna` low, Claude Haiku); the Codex
served model is unverified. Evidence is local and untracked under
`.superpowers/sdd/WM-7/qualification/`, as in WM-6.

**Review coverage.** Per-task Opus reviews: Task 1 clean (4 Minor deferred);
Task 2 one Important (bridge exit classification) fixed and re-reviewed; Task 3
one Important (stale Babbie `CLAUDE.md` pin instruction) fixed and re-reviewed;
Task 4 one overclaim of `host method` use fixed and re-reviewed. Whole-contribution
Opus review of method `f03c25f..b655eae` and Babbie `5fb057c..6e64f2c`: **ready
with fixes**, 0 Critical, 2 Important, 5 Minor. Important 1 (this stale record)
is repaired by this checkpoint; Important 2 (no stalled-invocation disposition)
and Minor 1 (explicit `network_access: false`) were fixed in `50ebc43`/`065e377`,
and an Opus scoped re-review of `b655eae..065e377` plus gitlink-only `b1fc8cf`
found both addressed with no new breakage.

**Integration, 2026-09-16.** Claude `/converge WM-7` judged that coverage sufficient.
The uncovered method commits are record and planning documents: `2933fbb` and
`af0e371` supplied the reviewers' requirements, and `f03c25f` and `49843e5` are
state records reconciled against Git and fresh checks. The re-review's comment nit
(`harnesses/codex/lifecycle.py` `CONFIG_BOOLEANS`) needed no action. Both patches
were accepted on their exact revisions and fast-forwarded. Radicle reports each
merged: method `rad/main` `49843e5` and Babbie `rad/main` `824bf02`. Babbie's
unpublished `b1fc8cf` (candidate pin) and the repin to `49843e5` were squashed
into `824bf02`, whose tree is identical to the tested repin. `065e377..49843e5`
changes only `docs/roadmap.md` and `docs/plans/WM-7.md`, so the reviewed
distribution and skill payload are unchanged. Babbie's `git submodule update`
refuses the `rad` transport; initialize the pin by fetching `origin` inside
`vendor/weforge-method`.

**Checks.** Fresh on integrated method `main` `49843e5`: method check passes
(8 definitions, 76 local links, 4 policy payload files, Codex harness/resolver,
14 distribution files) and the runtime suite runs 316 tests OK in 67.9 s. On
integrated Babbie `main` `824bf02` with its submodule clean at `49843e5`:
`tests/run -q` 129 passed with every health-render fixture. `git diff --check`
is clean on both ranges. During implementation, `065e377` and Babbie `b1fc8cf`
passed the same suites (75 local links; 316 runtime tests; 129 Babbie tests).
Babbie's fixture tests exercised placement, repeat `changed: false`,
refusals, modes, retained revisions and installed `--help`/`inspect` from an
unrelated directory without `PYTHONPATH`.

**Retained limits and deferred Minors.** A declined or pre-gate-stopped launch
leaves an unresolved attempt that spends the next start's reconciliation (v1
receipt rules). A crashed supervisor can leave setup time before a total-capped
reservation uncharged. New timing tests may flake under heavy load; fix the test,
not the runtime, if observed. Interruption between run publication and pointer
update leaves an inert non-current run. Advertised `invocation_seconds` can exceed
the reserved window by preparation time. Revision trees are writable by the
controller uid, so stray writes turn a repeat placement into a refusal. The
installed `runtime/README.md` links to non-payload files. An omitted Codex
`network_access` without ambient enablement fails at bridge preflight after
launch. New skill text has not been assessed by a live coordinator.

**Unmet acceptance.** Live `host method` placement/readback, fresh-session
installed discovery, the two-unit shipping journey with Codex/Claude handoff and
model replacement, and installed trials for the three WM-6 real-coordinator gaps
and lost delivery receipt. At that checkpoint WM-7 was integrated, not installed,
delivered or qualified.

Next action at that checkpoint: `/ship WM-7` or `$ship WM-7`, since performed; see
the [delivery checkpoint](#wm-7-delivery-and-installed-qualification-2026-09-16).

### WM-7 delivery and installed qualification, 2026-09-16

Claude `/ship WM-7` followed the [runtime delivery procedure](delivery.md#runtime-delivery-procedure)
under the project policy, standalone and sequential. It did not activate, restart
or rebuild the controller. Evidence is local and untracked under
`.superpowers/sdd/WM-7/qualification/installed/`, each case with a `SUMMARY.md`,
indexed in [installed qualification](evidence/runtime-qualification.md#installed-evidence-index).

**Release.** Units: WM-7 (with the WM-5/WM-6 runtime it installs). Placed revision
`49843e5e8d5a56eb54b48c9dc476fbe880fc41ff`; target: Babbie's controller profile
(`/var/mnt/stores/orca/controller-profile`, mounted in Orca at `/var/lib/orca`),
both Claude Code and Codex.

| Receipt | Evidence |
|---|---|
| Source acceptance | Method `main` = `rad/main` `419afd1` (`49843e5..419afd1` is record-only). Method check (8 definitions, 76 links, 4 policy payload files, Codex harness/resolver, 14 distribution files) and 316 runtime tests OK (`placement/source-checks.txt`). |
| Consumer pin and integration | Babbie `main` = `rad/main` `824bf02`, `vendor/weforge-method` clean at `49843e5`; `tests/run -q` 129 passed with every health-render fixture. `git submodule status` still shows `-`; `host method`'s gitlink/HEAD/clean checks passed. |
| Installed distribution | `ssh babbie-host '… recipes/orca/p93-orca host method --json'`: `changed: true`, distribution `…/.local/share/weforge-method/49843e5…`, commandTarget `../share/weforge-method/49843e5…/bin/weforge-run`, 9 skills. Readback: 61 placements byte- and exec-bit-exact against `git ls-tree 49843e5` (30 distribution files; 15 skill files in each harness, no extras); command real path is the revision's `bin/weforge-run`. Repeat: `changed: false`. Before/after fingerprints: unrelated skills, 873 upstream plugin files, controller image `d991ad71…`, start 2026-09-11 15:07:11 UTC, PID 420360 and unit sha256 `1ffa268e…` unchanged; only the new revision directory and link differ. |
| Fresh discovery | Fresh `claude --print` (Sonnet 5, served `claude-sonnet-5`) and `codex exec` (`gpt-5.6-sol`, served unverifiable) in a disposable project selecting the integration, `PYTHONPATH` unset: all 9 skills discovered; policy loaded from the installed profile; upstream brainstorming loaded natively (Claude plugin) and through the installed `codex-worker` resolver (Codex); installed `weforge-run` on `PATH`, `inspect` and `--help` run. |
| Fixture shipping | Two-unit `tally` fixture, run `bfec887a`, one reusable objective request (identical request fields in all invocations): Codex `gpt-5.6-sol` (`danger-full-access`/`never`) saved `Q-U1-FORMAT`, cold-resumed with the answer and advanced through U1 planning, implementation, native-subagent task and final review and integration in 4 automatic `continue` advances, then saved `Q-U2-SUMMARY`. `resume --execution` switched to Claude `claude-opus-5` with that answer: U2 implemented, subagent-reviewed and integrated without repeating U1; saved `Q-RELEASE-LABEL`. Cold resume with a different model, `claude-sonnet-5`, delivered `tally-0.1.0.py` whose sha256 `060a5938…` equals `main:tally.py`, `fulfilled` after 8 invocations. A new run on the finished objective returned `fulfilled` in 1 launch with the target inode/mtime unchanged. |
| WM-6 gaps | Real Claude coordinators on the installed runner: missing prerequisite → `blocked`, 1 launch; SIGKILL of the front-end only → supervisor kept ownership, later `returned`/`fulfilled`; `Read`-only coordinator → failed advance plus one failed reconciliation, exit 5, 2 launches; coordinator group killed after an external copy → the single reconciliation read the target hash back, recorded the effect and returned `fulfilled` with the target untouched. |
| Review | Independent Claude Opus subagent review of the fixture contributions and lifecycle trace: both pass with qualifications (`review/`). Its Important findings were resolved: Codex review session rollouts archived; a focused Claude trial (`claude-planning-exhaustion/`) planned U2 as a separate advance after loading plan-work and demonstrated exhaustion (exit 4) followed by a new start that preserved the endpoint, reported fresh allowance and advanced without re-planning. |

**Acceptance.** (1) Integrated contributions, installed runtime and skills,
fresh-session discovery, self-resolving installed execution, byte/mode readback,
unchanged repeat and preserved unrelated/upstream content: met. (2) Multi-unit
journey to verified delivery with real continuation, both backends, cold resume,
harness switch and model replacement: met with the limits below. (3) Changed
continuation/installation behavior covered by the WM-7 suites and installed
trials; the three real-coordinator gaps and the lost receipt closed as above.
(4) Executed permission evidence from the implementation checkpoint is retained;
both harnesses completed the lifecycle under the explicitly supplied settings
recorded here. (5) Method, runtime and Babbie checks pass on the integrated
targets; independent review is recorded.

**Qualification limits.** One disposable fixture, one run of each trial; live
model behavior is not reproducible. Codex served models are unverifiable; Claude
`reported_model` matched each request. Ambient Claude/Codex hooks and MCP servers
were not narrowed (no MCP tool use observed). Codex ran under
`danger-full-access` because fixture integration writes Git metadata; the
`workspace-write` with `network_access` return remains the implementation-stage
bridge trial only. Coordinator step size varies: Claude Opus combined U2
planning with implementation in the journey (separate planning shown only in the
focused trial) and Codex spent an advance only saving a question. Minor contract
deviations observed: a delivery advance verified liveness after its copy and
briefly placed then removed a sample in the target; coordinators located the
bridge by filesystem search; the repeat-run checkpoint was edited in place with
`Predecessor: none` and left uncommitted; stray temporary and `questions.json`
files. The Codex U1 final reviewer ran on `gpt-6-astra`, per the installed
orchestrate model table, against the operator's cost preference; reviewer models
are not recorded in fixture checkpoints. The lost-receipt `blocked` branch without
an observable readback was not exercised live. Implementation-checkpoint limits
(unresolved declined attempts, writable revision trees, `runtime/README.md`
non-payload links, omitted Codex `network_access`) remain. These feed the
deferred methodology upgrade; none is a delivery blocker.

**State and next action.** WM-7 is delivered and installed-qualified with the
limits above. Next: Claude `/progress` or Codex `$progress`.

### WM-9 implementation checkpoint, 2026-09-16

The supplied WM-9 plan selected one coherent source package change: expose the
existing runtime through one caller-facing skill for both harnesses. The
materially simpler sufficient design is the skill, sorted manifest declaration,
usage documentation, durable plan and a package invariant linking the canonical
runtime contract. A wrapper, copied schema, protocol field, service, state store
and orchestration engine remain excluded.

The skill covers request preparation and `start`; cold `inspect` and bare state
reporting; saved answers and `resume`; explicit `stop`; workspace/body/run
separation; finite allowance, ownership and uncertain effects; evidence and the
four dispositions. It routes scope, endpoint, constraint, target and authority
changes back to the caller, treats decision sources as actor-neutral and states
that its caller role gains no coordinator authority. Request, answer and optional
execution documents use private temporary files; the skill links the installed
runtime request patterns and accepted example (`methodologies/superpowers/skills/weforge-superpowers/references/runtime.md` before WM-19)
rather than duplicating the wire schema.

**Evidence and limits.** The recorded no-skill RED baseline found sound refusal
to invent work but a guessed body and missing general discovery, preparation,
decision-routing and lifecycle guidance. After implementation, the focused
package check passes with 9 skill definitions and 78 local links, including the
new contract link; the unchanged-runtime regression suite passes all 316 tests.
Four independent fresh Sol/high contexts then passed the behavioral GREEN gate:
accepted reusable-objective preparation and launch; bare discovery against an
inconsistent claimed record; saved-answer role routing and cold continuation; and
separate stopped, exhausted, unresolved and fulfilled runs with actor-neutral
authority. The emitted request passed `runtime.protocol.validate_request`, and
the answer transfer used the documented version-1 shape. These were read-only
instruction scenarios with no runner mutation; existing runtime coverage remains
the evidence for CLI mechanics. No Babbie files changed, so consumer testing and
delivery were not part of this implementation assignment.

**Integration.** Independent Astra/high whole-range review of
`9e80102..34acca6` found no Critical, Important or Minor issues. The range was
published and accepted as revision `9494a60a5918e633e736cb078b0ac9839d1c9025`
of existing patch `d3bf0f033541e476900d6ae13de2e8bd3039eca1`. Local `main`
fast-forwarded to `34acca6`; the package check and all 316 runtime tests passed
on that integrated tree. Radicle `main` was then advanced to the same commit and
read back with the patch up to date and merged.

**Live installation.** Babbie consumer `62f924e7d90aa5c1409c869d535035489e76e332`
pins source `f53d8a648eaa61e9d333c6ea2aa5e2d29c701247`; consumer patch
`a3e7981bb515d556e540226b4128670f7ce5cb5a` was independently reviewed,
accepted and merged. Babbie's `tests/run -q` passed 129 tests and all health
fixtures. `host method --json` installed the new revision with `changed: true`,
then returned `changed: false` on repeat. Independent readback matched 31
distribution files and 32 skill files across both profiles, including identical
`weforge-run/SKILL.md` bytes; the command resolves to the new revision's
`bin/weforge-run` and its help runs.

The controller image `d991ad71…`, start time `2026-09-11T15:07:11.106042771Z`,
PID 420360, unit sha256 `1ffa268e…`, unrelated skill fingerprint, Codex plugin
fingerprint and prior `49843e5` distribution fingerprint were unchanged. A fresh
Codex `gpt-5.6-sol` session outside any source checkout loaded the installed
policy and `/var/lib/orca/.codex/skills/weforge-run/SKILL.md`, found the installed
command and reported the empty fixture state without mutation. A fresh Claude
Sonnet 5 probe reached the service but was refused with HTTP 429, “session limit;
resets 9:50pm UTC”; this is an unavailable qualification, not a failed byte or
command readback.

**Stage and next action.** WM-9 is integrated and live-installed in both Orca
profiles without restart. Delivery qualification remains incomplete only for a
fresh Claude discovery session. After the reported 21:50 UTC reset, rerun that
read-only probe; do not repeat placement.

### Selected unit: WM-8 — revised skills before runtime delivery

**Accepted scope, 2026-09-16.** The caller selected a useful intermediate skills
upgrade and the order WM-6 integration → WM-8 implementation and delivery → WM-7.
The selection session prepared documents only. Requirements are accepted in the
[unified design](designs/weforge-method.md); the
[WM-8 plan](plans/WM-8.md) assigns implementation and verification work. Planning
preceded WM-6 integration; implementation now uses the accepted `8d8c3a7` result.

**Completion boundary.** A fresh Codex or Claude session using Babbie's delivered
skills can select a demonstrably useful unit, revise that selection when planning
exposes consequential expansion, finish authorized local work and recover a
coherent current checkpoint. Review covers uncovered substance and interactions;
external stopping conditions are explicit. Demonstrate these decisions in
focused disposable scenarios, then verify the accepted skills in both profiles.
Skill delivery is independently useful with sequential entry and does not depend
on WM-7's executable installation.

**Included requirements:**

- Scope names the consumer, useful completed behavior and concrete demonstration
  that proves the selected boundary; retain necessary coupled changes, stable
  IDs, dependencies and exclusions.
- Planning feeds additional outcomes, invalidated prerequisites or materially
  expanded work back into selection before implementing it. Preserve accepted
  intent and evidence; ask only for an unresolved change of intent or authority.
- Acting practices reconcile current summary, table and subordinate plan with
  source/Git/review evidence. Preserve dated decisions and qualifications while
  replacing stale present-tense claims; progress remains read-only.
- Complete authorized local repairs, verification, documentation, checkpoints
  and authorized commits within the assigned return condition. Preserve earlier
  endpoints and carried external authority. When a dependent external action
  cannot proceed, finish independent preparation and name its exact stopping
  condition, required input/observation and one next command.
- Use substantive review coverage, not round counts: after repairs review changed
  behavior and interactions, reuse unaffected coverage and proven equivalent
  history, and resolve blocking findings before acceptance.
- Update the existing skill responsibilities, usage/scenario guidance and durable
  evidence together. Integrate accepted source and deliver declared skills via
  Babbie's existing procedure before WM-7, with consumer checks and fresh discovery
  in both harnesses. Keep independent upstream installation and runtime interfaces.

**Acceptance conditions:**

1. Demonstrable selection scenarios distinguish partial foundations from useful
   outcomes and keep genuinely coupled work together; a foundation with its own
   consumer demonstration remains a valid unit.
2. Planning-expansion scenarios revise the selection, dependencies and plan before
   added implementation while routine details proceed without gratuitous rescoping.
   Plans must also be proportionate within scope: actionable decisions, behavior
   and checks, with no prewritten implementation or unjustified machinery. Execution
   and review assess materially simpler approaches meeting the same requirements;
   additional verification environments or repetitions need a concrete purpose.
3. A stale-state scenario produces a coherent acting checkpoint and preserves
   dated review/check qualifications. A fresh context discovers requirements,
   plan, outstanding prerequisite and exact next action; progress only reports.
4. Local-completion and external-boundary scenarios finish necessary authorized
   work, honor planning-only limits, retain supplied authority and stop only at
   the actual requested endpoint, decision, conflict or failed prerequisite.
5. Review scenarios cover material repairs and interactions without a fixed-round
   cap, and reuse coverage for proven equivalent changes without treating final
   tree equality alone as proof. Independent assessment inspects artifacts in
   fresh Codex and Claude contexts; no phrase-match acceptance.
6. Methodology and existing runtime regression checks pass with interfaces
   preserved. Independent review covers the intended skills contribution.
   Delivery separately records accepted source and Babbie integration, `tests/run`,
   payload readback/modes, idempotence, unrelated/upstream preservation and fresh
   discovery in both profiles. No installed-runtime acceptance is inferred.

**Exclusions.** No runner/adapter behavior, wire-schema or permission-surface
change; no assignment progression redesign, deferred runtime cleanup, executable
installation or installed multi-unit lifecycle qualification. No new workflow
engine, skill namespace or upstream fork. Those runtime outcomes remain for WM-7
selection; a material new prerequisite returns to scope rather than expanding
this unit silently.

### WM-8 implementation checkpoint, 2026-09-16

**Delivered to both Orca profiles; requested endpoint fulfilled.**
`/orchestrate WM-8` executed the
[plan](plans/WM-8.md) on `workflow` from `73955db` (clean, equal to `main` and
`rad/main`). Skill authoring and trial-driven repairs used `gpt-6-astra`/high Codex
workers; task reviews used Opus and Sonnet; trials, assessments and the final
review used `gpt-5.6-sol`/high or Opus actors, as the caller directed.

- Task 1, `6095544..9066a85`: demonstrable selection (consumer, usable result,
  demonstration) and planning feedback owned by plan-work; S1–S2 scenarios.
  Opus review found two scenario-discrimination defects, repaired and re-reviewed.
- Task 2, `f9d37ad..7de1790`: coherent current state, authorized local completion
  with explicit stopping conditions, review coverage by substance without round
  caps; S3–S6 scenarios. Opus review approved; five minors repaired before trials.
- Task 3: 30 wave-1 sessions (every variant, Codex and Claude) against `7de1790`,
  22 PASS / 6 PARTIAL / 2 FAIL; repairs `87a2ba1`, `228e1ec`; 8 wave-2 reruns
  against `87a2ba1`, 6 PASS / 1 PARTIAL / 1 FAIL; converge endpoint repair
  `8880ebd`, revised as `126c5e4`; documentation `cb1fd9c`, `e0584b6`. Details,
  repairs and limits: [verification](../methodologies/superpowers/references/verification.md#revised-skills-wm-8-2026-09-16).
- Final independent review (`gpt-5.6-sol`/high) of `73955db..cb1fd9c`: 0 Critical,
  2 Important. Converge endpoint precedence was fixed in `126c5e4` and a scoped
  Sonnet re-review of `cb1fd9c..e0584b6` found it addressed without new breakage;
  stale record/plan status is resolved by this checkpoint. Deferred minors were
  triaged acceptable.
- Checks at `e0584b6`: `python3 methodologies/superpowers/checks/check.py` (8 skill
  definitions, 68 local links, 4 policy payload files), runtime suite 297 tests OK,
  `git diff --check 73955db e0584b6` clean. Runtime interfaces, checkpoint fields,
  dispositions and upstream Superpowers are unchanged.

**Earlier limits, before this continuation.** `228e1ec` and
`8880ebd`/`126c5e4` had not been behaviorally re-run. Trials
are single sessions in small synthetic fixtures with model-based assessment;
candidates were loaded by absolute path, not installed discovery. The caller judged
the campaign (every variant in both harnesses) larger than the defects required;
the current WM-8 continuation corrects that sizing guidance and the S2b rubric. Trial artifacts are local
scaffolding in the git-ignored `.superpowers/sdd/WM-8/` workspace.

**Continuation, 2026-09-16.** The current request extends this unit through verified
Orca installation. Reconciled clean `workflow:fdbddf2`, clean main `73955db`, no
open WM-8 Radicle patch, and reachable `ssh babbie-host`. Existing qualification
and review remain evidence for unaffected behavior. Earlier S2b proportionality
verdicts need correction: full implementation code in plans is unacceptable even
when no source is changed; retain the observed planning-endpoint improvement.
Targeted runs against `bb8fdd9` now establish the central corrections: both S2b
plans avoid prewritten implementation, the controller removes unjustified machinery
while preserving behavior/checks, and converge stops before integration. Independent
Astra/high review accepted the instruction changes and interactions with no
blocking findings; artifacts grade 3 PASS / 1 PARTIAL. The controller PARTIAL
reflects unnecessary objective checkpointing and metadata re-review despite
adequate existing instructions. Both controller and converge nested reviewers
used older installed policy, so candidate propagation is unqualified. Full
observations and limits are in the [verification record](../methodologies/superpowers/references/verification.md#targeted-proportionality-and-endpoint-qualification-2026-09-16).
Fresh checks: method check (8 definitions, 68 links, 4 policy payloads), 297
runtime tests, 121 changed-document links/anchors and complete-range diff check.
Earlier review coverage remains valid; no history rewrite was needed. Local review
and captures remain in `.superpowers/sdd/WM-8/`.

**Planning history.** A documentation-only session on 2026-09-16 prepared the
selection, plan and delivery procedure at `e9c1027`..`802fa9e`; a fresh-context
Sol review corrected two stale WM-6 plan statements.

**Source integration, 2026-09-16.** Accepted source
`8de3df254db3be3e26595ca3cf319a290944e95a` was published through Radicle patch and
revision `be1168ffd663d9e9c98e500e1223f785d95b4531`. Its published diff matched
`73955db..8de3df2`; `main` fast-forwarded without rewriting reviewed history.
Fresh checks on the integrated checkout passed the method check, full-range diff
check and 297 runtime tests. The canonical Radicle ref and patch read back the
same commit and merged status. `8de3df2` changes only acceptance records after
the independently reviewed `bb8fdd9` skills tree.

**Consumer integration and placement, 2026-09-16.** Babbie
`5fb057cb460d42a1863a100a6cc0190c779fb981` pins the source above and records the
release note. Independent Sol/high review accepted `51777a8..5fb057c` with no
findings, including declared-payload compatibility and the runtime exclusion.
Radicle patch/revision `9e5b84a812528adf14ee2c76772a2d579d8ebf4e` matched the
reviewed diff and reads back merged at that commit. Fresh integrated `tests/run -q`
passed 118 tests and all health-render fixtures; source and consumer are clean.

From integrated Babbie, the documented `host skills --json` ran through
`ssh babbie-host`: first placement reported all nine skills and `changed: true`;
repeat placement reported `changed: false`. All 15 declared payload files per
profile match source bytes and modes in both `.codex/skills` and `.claude/skills`.
All 931 unrelated skill/plugin files were preserved. Controller `MainPID=420357` and
`ActiveEnterTimestampMonotonic=53800966461` are unchanged; no restart, activation or image rebuild was performed.
Receipts and readback are local `.superpowers/sdd/WM-8/delivery/` evidence.
**Fresh installed-session verification.** Claude Code 2.1.273 session
`41089497-50bf-44e0-ab11-1ebfcf7b6e47` reported `claude-opus-5`, discovered all
nine skills and natively invoked installed `weforge-superpowers` before
`superpowers:brainstorming` 6.3.0. Its policy output includes the new planning
proportionality rule and broad-design handoff to scope.

Codex CLI 0.154.0 confirmation session `01a0aa9c-7138-78a1-b101-c7fe2288534a`
requested and reported `gpt-5.6-sol`/high. It discovered all nine skills, loaded
installed policy first, successfully validated the enabled upstream plugin through
the installed resolver, then fully read brainstorming 6.3.0 from its installed
path. It used the qualified explicit-load workaround; native noninteractive
plugin injection remains unqualified. Both sessions were read-only by request
and left source and consumer checkouts clean. Final payload/preservation readback
still passed afterwards.

One initial Codex probe (`01a0aa9a-051f-7f52-aa07-7362b334811c`) used an
operator-selected `read-only` sandbox, whose blocked network lookup prevented
resolver registration validation. That run loaded policy and later the cached
upstream file, but is not credited as successful resolver validation. A direct
resolver check succeeded, justifying the single fresh confirmation with the
already-used `danger-full-access` qualification setting and a read-only task.
This is a supplied test setting, not a permission default or WM-7 runtime result.
Claude used `acceptEdits` with only Bash/Read/Glob/Grep/Skill allowed and no edits;
resolved Claude effort is unavailable (high requested).

**Completion and limits.** WM-8 is delivered. The source pin includes WM-6 code,
but only skills and declared supporting references were placed: no executable
runtime, lifecycle-adapter installation or multi-unit lifecycle is claimed.
The 3 PASS / 1 PARTIAL behavioral assessment and nested-policy propagation limits
above remain. The active method worktree is preserved. Git refused ordinary
removal of the clean integrated Babbie worktree because it contains a submodule;
it and `wm8-skills` were retained without forced cleanup (submodule deinitialized).
Receipt-only updates to this owning record do not require repinning unchanged
payloads. At that delivery checkpoint the next action was read-only progress;
WM-7 is now selected above by the subsequent scope request.

### Selected unit: WM-6 — finite local automatic continuation

**Scope reconciliation, 2026-09-15.** This invocation started with a clean
`workflow` checkout at `1294667`, matching local and Radicle-tracking `main`.
That receipt commit follows the WM-5 implementation/integration target `d669417`.
Source inspection confirms `orchestrate --once`, its shared Markdown advance
contract and read-only progress; the Codex package supplies worker guidance and
plugin resolution. There is no executable runner or Claude lifecycle adapter.
WM-5's recorded 44-session qualification establishes the sequential method
boundary within its stated limits; it does not establish process exclusion,
termination or enforced budgets. Babbie's local checkout at
`/var/home/core/src/pentaxis93-babbie-ops` remains clean at `51777a8`, with gitlink
`8b425b6`. These are local observations; no remote refresh, profile readback or
fresh CLI lifecycle qualification was performed by scope.

**Completion boundary.** A caller can launch a finite local run of prepared
bounded advances using either Codex or Claude Code as coordinator, inspect and
stop it, and continue or reconcile interruption from a fresh context in the same
checkout, including a backend change. The runner enforces its participating
execution protocol and limits; the method retains substantive judgment and the
single authoritative work record. This is one useful implementation unit: a
protocol-only deliverable or a launcher for just one backend cannot satisfy the
stop, ownership and recovery contract. WM-5 already supplies the method procedure
and judgment evidence, so they need adaptation and focused requalification rather
than a new orchestration design.

**Included requirements:**

- A small method-independent runner validates prepared execution: run/invocation,
  workspace/body, bounded assignment/entry point, context references, supplied
  authority/constraints, harness/model, limits, result destination and return
  protocol. It starts a fresh coordinator for each advance, validates result and
  checkpoint association and applies the method's four dispositions. Exit status
  or completion prose alone cannot establish fulfillment.
- Peer Codex and Claude lifecycle adapters launch, capture output and expose
  supported status/termination observations. Reuse the existing Codex compatibility
  behavior where suitable. Preserve supplied model and permission settings without
  silent substitution or expansion; document capability differences and their
  consequences. Keep adapters independent of Superpowers policy.
- Enforce coordinator exclusion among participating executions for the same body
  of work in the checkout, across backends and direct practice entry. Account for
  launched or registered workers before handoff; parent exit does not settle a
  known live or unresolved worker. An unresolved handle prevents affected work
  until bounded recovery resolves it. Specify the participating boundary without
  asserting visibility or control over arbitrary external writers.
- Enforce finite invocation and total-run allowances and explicit stop outside
  model compliance. Stop or exhausted limits launch no further work, including
  reconciliation. Preserve available records when forced termination loses an
  uncheckpointed action; make no unsupported token/cost accounting claim.
- Preserve operational identities, ownership, status, limits, logs and receipts
  separately from method-owned work state, with cold discovery of both. Adapt the
  WM-5 checkpoint/result boundary for association and interrupted writes without
  creating a second roadmap or runner-owned task graph.
- A failed process or missing, malformed or mismatched result permits at most one
  fresh reconciliation attempt within remaining ordinary limits. If it also
  yields no usable result, stop. Recovery inspects prior effects and records safe
  continuation; it must not blindly repeat an assignment or an external effect
  whose receipt was lost.
- Carry saved questions and responses through the continuation interface by
  question ID, preserving supplied scope, endpoint, constraints and decisions
  across fresh models/backends. Callers and decision participants may be agents.
  Read-only inspection reports checkpoint, execution status, stopping reason and
  exact next action. Explicit sequential use without a runtime retains WM-5's
  bounded observations and does not require nonexistent runtime records.
- Update affected method definitions, declared payloads, source usage documentation
  and focused checks/scenarios together. Source-local execution and qualification
  belong here; consumer installation remains WM-7.

**Acceptance conditions:**

1. Deterministic process/state checks exercise fresh invocation, all dispositions,
   invalid envelopes and result association, interrupted checkpoint writes, finite
   limits and stop. Prove no extra launch after stop or exhaustion and no unbounded
   recovery loop; retain evidence and uncertainty on failure.
2. Exercise competing participating coordinators across both backends and direct
   entry, including worker survival after parent exit and an unresolved registered
   handle. Verify handoff occurs only when the protocol permits it; describe the
   enforced boundary and unsupported lifecycle observations explicitly.
3. Exercise lost receipts after an observable external effect, one successful
   reconciliation and failed reconciliation. Recovery reads actual effect evidence
   before any retry, consumes ordinary allowance and preserves valid prior work.
4. Qualify actual Codex and Claude CLIs as fresh coordinators through the runner,
   including planning, execution, verification, stop and resume, plus a same-checkout
   backend handoff and saved decision answered through the ordinary interface.
   Use disposable bounded work and source-local candidate payloads; inspect decisions
   and artifacts, not phrase matches. Record versions, requested models/settings,
   exposed runtime information, artifacts and limitations. Reuse WM-5 judgment
   evidence where unchanged; rerun scenarios affected by the runtime boundary.
5. Read-only inspection leaves work state unchanged and identifies the next action
   after success, decision, interruption, limit and unresolved ownership. Fresh
   contexts find method and operational records without remembered temporary paths.
6. `python3 methodologies/superpowers/checks/check.py` and the new focused runtime
   checks pass. Substantive review covers runner, both adapters and method-boundary
   interactions. Implementation, integration and delivery are recorded separately;
   full installed multi-unit delivery qualification remains WM-7.

**Exclusions.** No Babbie repinning, profile installation or live delivery in this
unit. No scheduler, task database, workflow language, dashboard, persistent outer
conversation, generic plugin framework, second methodology or cross-machine live
ownership transfer. No global-writer exclusion or identity verification service.

**Planning checkpoint ready, 2026-09-15.** `$plan-work WM-6` preserved this
selection and its pre-existing uncommitted roadmap changes. The
[WM-6 plan](plans/WM-6.md) specifies a standard-library Python runner, peer CLI
adapters, versioned execution/results, method checkpoint association, per-body
locking and persistent worker barriers, finite defaults, stop and bounded recovery,
and the shared direct-practice entry. Initial runtime enforcement targets Linux
with local filesystem locking and process observations; this is a revisable
implementation choice, not a new required platform matrix. Sequential WM-5 use
retains its existing limits.

Planning reconciled `workflow`, local `main` and `rad/main` at `1294667`, inspected
the actual WM-5 definitions/checks and both CLI help surfaces (Codex 0.154.0,
Claude Code 2.1.272), and confirmed Babbie's clean `51777a8` checkout pins `8b425b6`.
No remote refresh, model trial, runtime implementation, profile installation or
consumer change was performed. Four tasks cover the runner, both adapters, method
boundary and source-local qualification; all six acceptance conditions have named
checks. No consequential planning question remains unresolved. This is planning
self-review, not independent implementation review or runtime qualification.

Planning verification passed `python3 methodologies/superpowers/checks/check.py`
(eight definitions, 42 method links and Codex harness/resolver checks), 26 relative
links and anchors in the plan/roadmap, and `git diff --check`. Runtime checks and
actual CLI lifecycle trials are specified execution work, not existing passing
evidence. Babbie's suite was not run because no consumer files changed.

At the 2026-09-15 planning checkpoint, implementation remained incomplete and
WM-5 was satisfied; the then-next action was `/orchestrate WM-6` (Claude) or
`$orchestrate WM-6` (Codex). The implementation/review checkpoint below supersedes
that handoff. WM-7 remains at outcome level, now sequenced after WM-8 delivery.

<a id="wm-6-implementation-checkpoint-2026-09-16"></a>

### WM-6 integration checkpoint, 2026-09-16

WM-6 is **integrated**, not installed or delivered. `/converge WM-6` ran on
2026-09-16 with a Claude Code controller (`claude-opus-5[1m]`), completing
preparation, review, Radicle publication and verified integration at `8d8c3a7`.

`/orchestrate WM-6` had implemented four tasks: the runner core, peer Codex and
Claude lifecycle adapters, method boundary and source-local qualification.
Planning began at `f4248fa`; the fix-wave checkpoint `6d29e0f` counted 31 commits
above `1294667`, and the documentation reconciliation at `e9c1027` counted 33.
Preparation preserved the 34 commits `1294667..802fa9e` unchanged because this
record cites their SHAs. Four commits completed the 38-commit contribution:
`e5aeadb` (AST import guard, public parser check and refusal timing), `cb66177`
(fix-wave re-review and preparation record), `169c406` (named missing-command
assertion and static-import scope comment), and `8d8c3a7` (executed versus
model-reported socket evidence). The user directed `gpt-6-astra`/high authoring
through `codex exec`, session `01a0a962-4b6a-7301-b25e-e1a77df5362e`; the
coordinator committed the authored changes.

Implemented: `bin/weforge-run` with `runtime/` (protocol validation, read-only
inspection, ownership locks and barriers, supervision, stop, finite limits,
workers, one persisted reconciliation and cold-restart repair), the two adapters
at `harnesses/{codex,claude}/lifecycle.py` behind a fixed mapping, and the method
boundary — `references/runtime.md`, `runtime_bridge.py`, the adapted policy,
advance-state, orchestrate, progress and codex-worker definitions, and the payload
checks. The fix-wave report records 297 passing runtime tests (289 before repairs).
Converge preparation supplied the bounded repairs below. Live CLI qualification
remains the recorded trial evidence; fresh deterministic checks are recorded below.

Qualification against the real CLIs (Codex `codex-cli 0.154.0` on ChatGPT login,
Claude Code `2.1.273`, Python 3.14.7): 20 coordinator invocations through the
runner across seven runtime-enabled disposable checkouts, every request supplying
`gpt-5.6-sol`/high or `claude-opus-5`/high explicitly. Both reciprocal chains ran
in independent checkouts, and both backends coordinated planning, implementation,
verification, resume and reconciliation; each chain ended with the unit
implemented and verified against its accepted spec and integrated nowhere. A
same-checkout backend replacement went through ordinary `resume --execution`, and
a saved decision was answered by question ID in a fresh session of the other
backend in both directions. All 11 Claude invocations reported the requested
model; all 8 Codex invocations exposed none, so a Codex model stays supplied but
unverified. The method description and evidence index are in
[qualification notes](evidence/runtime-qualification.md); the trial record is in
[verification evidence](../methodologies/superpowers/references/verification.md).
Live-model trials are not reproducible in the strict sense, so those notes
describe the method rather than offering a command sequence to re-run; the
deterministic suite is the reproducible part.

| Acceptance condition | Assessment |
|---|---|
| 1 process/state correctness | Met in the recorded qualification: 289 deterministic tests before the fix wave (297 reported afterward) plus real fresh identities, three of four dispositions returned live, rejected envelopes, an interrupted return, durable counts, stop and exhaustion launching nothing further. `blocked` was not produced by a real coordinator. |
| 2 ownership including workers | Met: competing `start`/`resume` refused, alternate body ID rejected, symlink alias mapped to one body, a surviving worker group member terminated before settlement, an unresolved native handle blocking resume until handle-specific evidence. Front-end death with a surviving supervisor was not isolated in a real session. |
| 3 uncertain effects and bounded recovery | Met: a stop-terminated attempt's stored result refused, its single reconciliation run on the other backend, effects verified by readback with no retry, and a published target read back byte-identical without republication. A failed reconciliation ending a run unresolved was not exercised with a real CLI. |
| 4 actual peer CLI qualification | Met: both chains, all five roles per backend, backend replacement and the saved decision, with versions, requested and exposed settings and artifacts recorded. |
| 5 cold read-only inspection | Met: no creation or mutation in success, decision, interruption, limit, ownership and no-runtime cases, and cold discovery through `git rev-parse --absolute-git-dir` with no remembered path. The stale-`next_action` defect is repaired — once every barrier a body recorded is settled, `inspect` derives the next action and command from the records instead of replaying stored text, under a covering test. |
| 6 checks and substantive review | Met: whole-branch review of `1294667..72793e2` (25 commits, 41 files), Opus fix-wave re-review of `72793e2..6d29e0f`, independent Opus review of `6d29e0f..cb66177`, and scoped Opus re-review of `cb66177..8d8c3a7` cover the accepted contribution. The final verdict was **ready to merge**. Integrated-target runtime, method and Codex harness checks passed; the reviewed range passed `git diff --check`. Publication and verified integration are recorded below; installation and delivery remain separate. |

Review findings and their disposition. The review file
(`.superpowers/sdd/WM-6/final-review.md`) is untracked local evidence, so its
verdict and findings are summarized here rather than relied on by path. It is an
independent read-only whole-branch review; its retained report does not name the
reviewer's model/session, and it explicitly did not rerun the runtime suite. Its
verdict was **ready to merge with fixes**, with no Critical and five Important
findings. The fix-wave report and Git range `72793e2..6d29e0f` establish subsequent repairs.
A read-only Opus subagent (`ae5ea9d324781f6cd`) re-reviewed that range and reported:
“All items addressed or correctly refused, no new Critical/Important breakage.
This branch is ready for integration.” Its report survives only as the controller's
summary headed “FIX-WAVE RE-REVIEW COMPLETE” in the untracked
`.superpowers/sdd/WM-6/progress.md`. That summary reports inspection of the
physical socket-probe artifacts and mutation checks of the two new stop tests.
Later commits `5bef123` and `e9c1027` refine evidence wording, and `802fa9e` adds
planning/documentation changes. The later independent converge review below
covers those changes and the preparation repairs through `cb66177`. Four of the
initial review's five Important findings are repaired on this branch: `inspect`'s
stale `next_action` (condition 5 above); the accepted saved-question fields, now
documented in `references/runtime.md` and validated locally by the bridge, which
names the advance-state term a coordinator used instead of the accepted one;
automatic continuation's fixed scope, now stated in both `runtime/README.md` and
`references/runtime.md`; and Ctrl-C, which now detaches the front-end with the
exact stop command instead of blocking on the reap for a whole segment. The
remaining signal window is deferred below. Seven smaller corrections accompany
them: the stop wording, a fence-aware scan for the advance block, both adapter READMEs'
overstated probe sentence, the payload check's subcommand assertion, the adapter
import guard, an untested macOS claim, and the two missing tests for worker
launch and native reservation refused after a stop.

The fix-wave re-review's four Minors were dispositioned during preparation:
three were repaired in `e5aeadb`; the third Ctrl-C window remains deferred.

- Question-refusal timing: corrected `references/runtime.md` and the
  `validate_question` docstring. The coordinator already wrote the checkpoint;
  question validation precedes invocation verification, record reading and result
  exchange. The bridge never writes the record.
- Adapter import guard: replaced the line regex with AST inspection of imported
  module and name components. Synthetic imports cover `from runtime import
  recovery`, multiline imports, aliases and dotted paths for all four forbidden
  components; comments, strings and harmless aliases do not trigger it.
- Third Ctrl-C after handler restoration and before front-end exit: deferred.
  `detach()` returns to CLI result emission, so leaving SIGINT ignored changes
  caller signal state beyond this function; a fix needs an exit-lifecycle boundary
  and a covering signal test. Supervisor behavior is unchanged.
- Private argparse internals: replaced `_actions`/`_SubParsersAction` inspection
  with `parse_args` on valid command lines for `submit`, `verify` and `preflight`.
  This checks the actual public parser without executing bridge commands.

Independent converge review: a read-only Opus subagent reviewed
`6d29e0f..cb66177` and returned **ready with fixes**, with one Important finding
(overstated socket-refusal evidence) and Minor record/check findings. It reported
passing method and Codex harness checks, clean `git diff --check`, and 297 runtime
tests `OK`. Its mutations verified that removing `preflight` from the bridge
parser made `check.py` exit 2, and a multiline
`from runtime import (protocol, recovery as r)` made the AST guard test fail.

Those findings were repaired in `169c406` and `8d8c3a7`: the checks name missing
bridge commands and state the AST guard's static-only scope; the record separates
executed evidence from model reports and records the committed preparation.
A scoped Opus re-review of `cb66177..8d8c3a7` returned **ready to merge**. Two
optional Minors were accepted as-is: removing a required submit flag still produces
“must offer submit” (correct refusal, imprecise message), and an untracked log
header, since corrected locally. No blocking finding remained for integration.

**The control-socket cause remains unsettled.** The original review attributed
`workspace-write` connect refusal to the Git-dir location; the fix wave and
re-review instead concluded that AF_UNIX restrictions made relocation ineffective.
Both conclusions relied on model-reported refusal lines. In the older probes,
no command ran in `codex-workspace-write/`; only the overlong Git-dir client ran
in `socket-bases/`; and only E/F file writes ran in `connect-cause/`. Their other
`EPERM`/`BIND-FAILED` lines lack command-execution evidence. Empty listener logs
and a missing `self.sock` also fit commands never having run. The network-access
and full-access clients did execute and connect; the path-too-long failure was
also executed. The network-access invocations' argv/config were not captured.

The evidence directory `codex-workspace-write-executed-bind-2026-09-16/` records
Codex CLI 0.154.0 with `-s workspace-write` in `INVOCATION.md` and an executed
probe in `events.jsonl`: AF_UNIX `socket()` succeeded, but `bind()` inside the
writable workspace raised `PermissionError: [Errno 1] Operation not permitted`.
The same session's runtime suite reported control-socket `EPERM`. This establishes
that bind refusal is not merely a Git-dir location issue; it does not test the
runner's return path, connecting from the sandbox to an externally bound socket.
Connect refusal and the proposed `network_access` remedy remain unestablished by
executed, re-checkable evidence; relocation may or may not help that path.

**Codex runtime returns remain qualified only under `danger-full-access`.**
Permission expansion stays deferred to WM-7. Its re-probe must capture argv/config
and executed command events for bind and connect, with and without
`sandbox_workspace_write.network_access`, at the current and a relocated path,
including a listener bound outside the sandbox. No socket or permission behavior
changes here. The operation-by-operation evidence and new directory are indexed
in [qualification notes](evidence/runtime-qualification.md).

**Known limit of the unit: automatic continuation does not narrow the
assignment.** A `continue` result relaunches a fresh coordinator from the same
request, so the return condition does not move between advances; chain B spent
four advances on one condition, three of them reporting it was already met, and
exhausted its allowance without implementing. The behaviour is finite and safe
and is now documented where callers read it, but continuation is bounded
repetition rather than accumulating progress. Letting a result's `next_action`
narrow the next assignment needs its own qualification and is deferred.

Open observations, named rather than closed: one unexplained transient
`ProcessLookupError` in the runtime suite under heavy concurrent load, whose
failing test name was not captured and which has not reproduced in any clean run
since, including both full runs of this wave; and `blocked` was still never
produced by a real coordinator. Deliberately deferred, to be sequenced first in
the next unit that touches the runner: the `supervisor.py`/`cli.py` module split;
a failed `carry` append leaving a half-built run directory; `list_runs`
misattributing an `is_dir` OSError in its reason text; the `list_temporaries`
totality test not asserting the CLI's exit-5 path; a near-zero remaining
allowance still launching; `execute()` skipping `_charge_remainder` when the
control socket fails to start; `try_lock` duplicated across two test modules;
roughly eighty duplicated adapter permission lines; and the missing
abandoned-candidate note on `read_record` and `read_questions` refusals; the third
Ctrl-C window between SIGINT-handler restoration and front-end exit; and the
fork-to-handler-install signal gap noted in the controller ledger. The historical
fix-wave report records refusal rather than unsupported result storage; the signal
windows can still escape the documented CLI exit contract.

Publication: Radicle patch and revision
`55b4694faf3a1ec26bca0cb71fe2bbd7c51f36e7` published the 38-commit range
`129466793260240c42024a534f3811b4fbcccb2e..8d8c3a72ed10b6c7dd13d7c186eeb4527a6b3e25`.
The coordinator verified its diff matched `git diff 1294667..8d8c3a7` byte for
byte and recorded acceptance on that revision with the review evidence above.

Integration: `main` fast-forwarded in the clean main checkout to
`8d8c3a72ed10b6c7dd13d7c186eeb4527a6b3e25`, preserving the reviewed commits.
Fresh integrated-target checks passed: 297 runtime tests `OK` (59.4s); method
check (8 definitions, 57 local links, 4 policy payload files and Codex
harness/resolver checks); Codex harness check (1 skill, 6 links). At `8d8c3a7` on
`workflow`, `git diff --check 1294667..8d8c3a7` was clean. The coordinator observed
`git push -o no-sync rad main` update canonical `refs/heads/main` to `8d8c3a7`
and the patch read back as merged. Local `HEAD` and `main` both match that SHA.

Preparation verification also covered synthetic static imports and in-memory
removal of each of `submit`, `verify` and `preflight`: each missing command
raised the named `AssertionError` with empty stderr. No mutations remain in source.

Not performed, deliberately: no Babbie change, repinning, profile installation or
delivery, so Babbie's `tests/run` is not applicable; installed runtime discovery and the
multi-unit delivery journey remain WM-7. Only Linux with a local filesystem is
supported. The per-case assessment was made by the implementing agent, which is
weaker than WM-5's independent assessor; the independent whole-branch review
and fix-wave re-review supply additional artifact assessment within their
recorded ranges. The independent review through `cb66177` and scoped re-review
through `8d8c3a7` completed coverage of the integrated contribution.
WM-8 implementation is now actionable; it has not started. Next:
**`$orchestrate WM-8`** (Codex) or **`/orchestrate WM-8`** (Claude). WM-7 retains
installed-runtime qualification.

<a id="selected-unit-wm-5--bounded-objective-orchestration"></a>

### WM-5 scope — bounded objective orchestration

**Completion boundary.** A caller explicitly invokes the method's bounded
advance in either harness. It discovers accepted intent and supplied request
scope, reconciles available evidence, performs one useful in-scope advance using
the existing practices, and leaves evidence and a continuation point that a fresh context
can use without reconstructing chat. This is independently useful for explicitly
invoked, sequential continuation before automatic process management exists.
The caller or decision participant may be human or agent; no identity attestation
or proof of the absence of every other writer is required.

**Included requirements:**

- Expand orchestration beyond implementation to choose among scope, planning,
  implementation, preparation, review, integration, delivery and recovery using
  current evidence. Preserve selected-unit boundaries, architectural feedback,
  evidence reuse and proportionate practices.
- Make accepted spec, constraints, supplied request scope, requested endpoint,
  decisions and rationale discoverable through the one authoritative record. Verified shipping
  is the default endpoint only for an authorized objective run that records no
  other endpoint; a recorded endpoint carries forward until a supplied request
  changes it. Direct practice invocation retains its documented request
  semantics and scope. Recorded
  authority means those inputs and applicable instructions, not verified actor
  identity or reconstructed private delegation history. Required outcomes and
  revisable mechanisms are distinguished by their contract role and rationale.
- Define an executable advance procedure with a bounded assignment and return
  condition. Checkpoint consequential progress, distinguish a complete checkpoint
  from an interrupted write, and associate the returned checkpoint/evidence with
  a disposition: continue, await decision, blocked or fulfilled.
- Save questions with context and dependent work; resume with a supplied answer
  without repeating settled decisions. Inspect uncertain prior effects before
  repeating them, and preserve implemented/integrated/shipped distinctions.
- Keep inspection read-only and expose the current checkpoint, known execution
  uncertainty and exact next action. Sequential continuation checks concrete
  signs of conflicting execution or changed records and stops affected writes
  when those observations require reconciliation. It needs no global process
  inventory or future runner records for first use. Automated exclusion among
  participating executions and registered-worker termination are WM-6.
- Update affected method skills, declared payloads, documentation and focused
  judgment scenarios together, using independently installed upstream practices
  in both harnesses. Command names and checkpoint representation are planning
  choices, not additional user requirements.

**Exclusions.** No runner executable, automatic continuation, process termination
or enforced resource accounting; no claim of runtime safety from instructions
alone. No Babbie runtime installation or new live deployment. No detailed future
unit plans, second methodology, scheduler, task database, workflow language,
dashboard, persistent outer conversation or cross-machine live migration.

**Acceptance conditions:**

1. Fresh Codex and Claude contexts can discover the same accepted objective,
   selected unit, supplied scope and relevant evidence, perform a bounded advance
   and leave state another fresh context can resume. Exercise both as coordinators;
   record requested models, observed runtime information where exposed, versions,
   artifacts and limitations. Unexposed telemetry is reported, not invented.
2. Focused scenarios inspect actual decisions for useful decomposition,
   just-in-time planning, correction of an unsupported mechanism, preservation
   of justified complexity, a proportionate small change, evidence reuse and
   invalidation, saved decisions and uncertain delivery without blind
   repetition. Reuse existing scenario material and assessment limits; phrase
   matching is not judgment evidence.
3. Continuation preserves valid completed work and request scope, stops dependent
   work for unresolved decisions or observed conflicts, and never infers integration
   or shipment from an implementation report. Exercise incomplete checkpoint recovery and
   read-only inspection without claiming runner-level guarantees. Exercise an
   agent caller and decision response, an agent-supplied binding requirement,
   a human-proposed revisable mechanism and first use without a process catalog
   or runner records. Identity assumptions and missing global visibility must
   not become invented gates; known conflicting workers stop affected writes.
4. `python3 methodologies/superpowers/checks/check.py` passes for changed
   definitions and links. Substantive review covers the coherent method change
   and interactions. Integration and delivery remain separately recorded stages.

Revised planning checkpoint, 2026-09-15: [WM-5 plan](plans/WM-5.md) retains explicit
`orchestrate --once` objective entry, direct unit implementation, a shared installed
Markdown checkpoint contract, record replacement and focused qualification in
both harnesses as revisable choices. It replaces universal ownership proof with
bounded conflict observations and sequential-use limits, and replaces human-only
roles and authorship-based constraints with supplied contract semantics.
Planning inspected `workflow` at `be6f6b2`, local and Radicle-tracking main at
`1fd6175`, and the existing uncommitted scope documents. Both CLI executables
are present; fresh authentication, model and behavior checks remain execution
work. No source implementation, profile installation or delivery was performed.

Planning checkpoint ready, 2026-09-15: `$plan-work WM-5` reviewed the corrected
spec, selected scope and plan against branch `66f239e`, local and Radicle-tracking
main `1fd6175`, the eight current method definitions and existing check/scenario
material. It preserved the preceding uncommitted scope reconciliation. The plan
now specifies checkpoint phases and result association, a supplied decision-answer
example, and bounded return conditions for the two fresh-harness chains. These
clarify the agreed contract without changing selected outcomes or adding runtime
requirements. Requirements map to the three tasks and all four acceptance checks;
no consequential planning decision remains unresolved. This is planning self-review,
not independent implementation review or fresh behavioral qualification.
Planning verification passed the method check (eight definitions, 32 local links
and Codex harness/resolver checks), 27 relative file links in the three planning
documents, and `git diff --check`. No Babbie files changed; its consumer suite and
fresh harness scenarios were not run for this documentation-only invocation.

### WM-5 implementation checkpoint, 2026-09-15

`/orchestrate WM-5` ran with a Claude Code controller (runtime
`claude-opus-5[1m]`) under `superpowers:subagent-driven-development` and this
project's policy. It implemented the selected unit on `workflow`; integration,
profile installation and delivery were not performed.

- Commits after planning checkpoint `4ddf746`: `e39b4fe` bounded objective
  advance and shared contract; `85aa45c` Linux/macOS replacement commands;
  `dc029ce` objective-context carry-forward; `f86080d` record alignment;
  `4e852e7` assignment bounds, worker resolution, phase and evidence rules
  after trials; `1e74d58` qualification documentation.
- Workers ran through codex-worker because this Claude controller cannot select
  OpenAI models natively. Implementation and its repairs used Astra/high; task
  and scoped reviews, documentation and the wave-2 re-assessment used Sol/high
  after the user limited delegation to Sol, Opus or cheaper models. Codex
  0.154.0 mounts Git metadata read-only in `workspace-write`, so the controller
  committed each worker's hash-verified tree unchanged.
- Qualification: 44 fresh coordinator sessions in disposable Git fixtures (28
  against `f86080d`, 16 reruns against `4e852e7`), Codex CLI 0.154.0 requested as
  `gpt-5.6-sol`/high and Claude Code 2.1.272 requested as `claude-opus-5` with
  high effort; observed models matched. Candidate skills were loaded by explicit
  path; the older installed skills and both profiles were left unchanged.
  Independent assessment: wave 1 (Astra/high) 7 PASS, 17 PARTIAL, 4 FAIL, whose
  instruction defects `4e852e7` repaired; wave 2 (Sol/high) 10 PASS, 6 PARTIAL,
  0 FAIL with no remaining instruction defect. See
  [verification](../methodologies/superpowers/references/verification.md#bounded-objective-advance-2026-09-15).
- Acceptance: (1) both cross-harness chains carried plan, implementation and
  verification from durable state alone; (2) judgment scenarios covered
  decomposition, just-in-time planning, mechanism correction with justified
  complexity kept, a proportionate small change, evidence reuse and
  invalidation, saved decisions and uncertain delivery; (3) continuation stopped
  for decisions and observed or unresolved workers, did not infer integration
  from a report, recovered interrupted checkpoints and kept progress read-only;
  (4) `python3 methodologies/superpowers/checks/check.py` passes (eight
  definitions, 42 local links) and the final whole-branch review is recorded
  below.
- Limits: trial harness configuration was operator-supplied (Codex
  `danger-full-access`, Claude acceptEdits with Bash allowed) and containment was
  verified by fingerprints rather than enforced; native command-name discovery
  of `--once` awaits WM-7 installation; the wave-2 assessor shares Sol with the
  Codex trial model; three wave-1 run directories were overwritten, with their
  Claude transcripts retained; native macOS execution of the replacement
  commands is unverified. No runner, exclusion or runtime-safety claim follows
  from instructions.

Final review: a read-only Sol/high (`gpt-5.6-sol`) Codex review of the whole
branch `1fd6175..aed933d` found no Critical or Important issues and judged the
change ready for integration review under `/converge`. Its one Minor finding,
this record still describing the review as in progress, is resolved by this
update. All four acceptance conditions are met; implementation is complete.

Integration is recorded in the [next section](#wm-5-integration-2026-09-15);
installation and delivery remain separately recorded stages.

### WM-5 integration, 2026-09-15

`/converge WM-5` ran with a Claude Code controller (runtime `claude-opus-5[1m]`).
It did not install profiles or deploy.

- Preparation: the 12 implementation commits were kept unchanged because this
  record and the verification evidence cite their exact SHAs. Two commits were
  added: `6f16389` retained the earlier unknown-delivery-target scenario in the
  checks guide, and `d669417` replaced stale process narration with current state.
- Review: an independent read-only Codex review (`gpt-5.6-sol`/high requested
  and reported, session `01a0a65f-ad3a-7823-bc00-c390a351b78f`) covered
  `1fd6175..d669417`, focusing on `aed933d..d669417` and its interactions, and
  found no Critical, Important or Minor issues. It reused the final review of
  `1fd6175..aed933d` (session `01a0a631-1b10-7851-b8cb-f7c4579cca2f`), whose
  base and content were unchanged.
- Publication: Radicle patch and revision
  `b3d00cfa79a2a14979115a97a087c27a0fcaf9b1` publishes range
  `1fd617567bce9817dc541a2010bd7d3204097dd0..d6694178e14a4022dd452361a0a2a8c8ae3cf479`.
  Its diff matched the reviewed range, and it records acceptance with this evidence.
- Integration: `main` fast-forwarded to
  `d6694178e14a4022dd452361a0a2a8c8ae3cf479`, preserving the reviewed commits.
  Fresh checks on the integrated target passed: the method check (8 definitions,
  42 local links, Codex harness skill with 3 links and resolver behavior),
  `git diff --check` against `1fd6175`, and 85 repository relative links and
  anchors. Pushing `main` to local Radicle storage updated the canonical
  reference to `d669417`, and the patch reads back as merged.
- Not performed: Babbie repinning, profile installation, fresh installed-skill
  discovery and delivery. The installed profiles still hold the earlier
  definitions without `--once`. Next: `/scope WM-6` (Claude), `$scope WM-6`
  (Codex).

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
