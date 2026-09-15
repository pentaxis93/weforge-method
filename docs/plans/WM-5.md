# WM-5: Bounded objective orchestration implementation plan

**Status:** Implemented on `workflow` on 2026-09-15 through `/orchestrate WM-5`.
Tasks 1 and 2 are complete; Task 3's final whole-branch review is in progress.
The [roadmap](../roadmap.md) records commits, qualification evidence and the
remaining integration and delivery stages. The decisions below remain the
rationale; the method skills and their shared contract now define behavior.

> **For implementers:** Enter through
> `$orchestrate WM-5` (Codex) or `/orchestrate WM-5` (Claude).
> Compose `superpowers:subagent-driven-development`
> or `superpowers:executing-plans` under the project-selected policy. Read this
> plan and its spec; preserve the scope and authority below.

**Goal:** A caller can request one useful bounded objective advance and resume
from a fresh Codex or Claude context using the same durable record.

**Architecture:** Expand the existing orchestrate skill with an explicit
objective mode and a shared Markdown checkpoint contract. Practices retain their
own procedures and direct entry; orchestration selects and composes them.
Explicit continuation uses supplied scope and bounded observations in sequential
use, with no identity-verification or runtime-exclusion claim.

**Tech stack:** Markdown skills and references, existing JSON skill manifest,
existing Python source checks, disposable Git fixtures and fresh harness sessions.

**Spec:** [Unified design](../designs/weforge-method.md), bounded by
[WM-5 selection](../roadmap.md#selected-unit-wm-5--bounded-objective-orchestration).
The roadmap owns state; this plan is subordinate.

## Requirements and authority

Requirements carried from the selected scope:

- Codex and Claude both coordinate fresh, explicitly invoked bounded advances.
  Callers and decision participants may be humans, agents or programs; no step
  requires certifying their nature or private delegation history.
- One discoverable Git-tracked record owns intent, constraints, authority,
  rationale, selected scope, evidence, questions and continuation.
- Reuse accepted design, valid plans and evidence. Preserve required outcomes
  and constraints; investigate unsupported mechanisms and retain justified
  complexity regardless of who proposed them.
- Keep planned, implemented, integrated and shipped distinct. Default to verified
  shipping only within an authorized objective run; unknown intent or target needs
  a saved decision. Direct practice requests retain their actual scope/authority.
- Checkpoint consequential progress and recover incomplete writes and uncertain
  effects. Stop affected writing on concrete evidence of conflicting execution
  or record changes; do not require proof that all possible writers are absent.
- Upstream remains independently installed and canonical. No runner, automatic
  continuation, process termination, enforced accounting, Babbie installation or
  live deployment in WM-5. No second workflow database or future-unit plans.

The current request is `$plan-work WM-5`: review and finish the selected plan.
A subsequent WM-5 execution request uses the entry point's documented scope and the supplied request and
project constraints. Record those inputs; do not demand a separate identity or
approval certificate. Fixture delivery exercises only disposable local paths
specified by its request. Integration and live profile delivery remain distinct
actions governed by the actual request; historical establishment receipts do not
expand this documentation task.

## Starting evidence

Plan-work inspected `workflow` at `66f239e4f026f573306bdf58436f4ec477b55975`;
local `main` and `rad/main` are `1fd6175`. The three committed changes since
main are documentation; the existing uncommitted roadmap change records the
preceding scope reconciliation and is preserved. Eight methodology skills are
declared, with recursive skill payload placement documented. Orchestrate still
implements one unit and progress remains read-only; no objective advance,
runner or Claude lifecycle adapter exists in source.
Both CLI executables are on PATH; login, current models and fresh-session
behavior are not yet qualified. Earlier WM-4 and Babbie receipts remain historical;
this planning invocation did not refresh consumer, remote or installed state.

## Planning decisions (revisable with evidence)

### Entry and bounded flow

Keep the eight existing commands. Add `$orchestrate --once` / `/orchestrate
--once` as the explicit objective entry. An optional stable unit ID constrains
selection; without it use the owning record. These are skill arguments, not a
new executable or CLI parser. Existing `$orchestrate <unit-id>` remains the
selected-unit implementation request used by plan-work. Bare orchestrate retains
existing request semantics; never infer objective-wide authority from ambiguity.

Objective entry applies the documented semantics of the invocation together with
the supplied request, applicable instructions and recorded scope. Record the
requested endpoint (verified shipping by default only when neither request nor
record supplies one), known target and material constraints, linking available
context rather than requiring a transcript or proof of the caller's identity. No
extra approval certificate is required. Missing target information prompts a
question before dependent delivery work; in-scope independent development can
proceed. Reinvocation reuses the record: its endpoint and scope carry forward to
later invocations, whatever their IDs, until a supplied request changes them.

An advance reads intent/state, checks for observable conflicts, reconciles
evidence, then records one assignment with a concrete return condition before acting. Select the
practice needed by reality: scope if outcomes are missing/oversized, plan-work
if selected technical choices are unsettled, implementation for a ready plan,
reshape/review/converge for contribution readiness and integration, ship for an
authorized ready release, or recovery for uncertain effects. Combine practices
for a small settled change; do not traverse the whole objective just because
more work is available. Return at the recorded condition, decision or blocker.

The objective procedure calls practices with inherited scope and authority;
practice handoff text supplies a next action, not recursive invocation of the
outer coordinator. Converge retains its review/repair lifecycle. Keep the current
architectural-feedback and model/worker selection guidance in orchestrate.

### Memory, completion and returned result

Create `methodologies/superpowers/skills/weforge-superpowers/references/advance-state.md` as the shared
installed reference. Use the existing owning record, not a second state file.
Its current checkpoint contains these semantic fields (Markdown labels, not a
runner wire schema):

| Field | Content |
|---|---|
| Objective context | Accepted spec, supplied request scope and constraints, endpoint/target, decisions with rationale; links to available maintained detail are sufficient, with no actor-authentication requirement |
| Identity | Fresh invocation ID, checkpoint ID, predecessor checkpoint, workspace and coordinated-body identity |
| Assignment | Selected unit, intended advance, scope/exclusions, return condition |
| Observation | Source/base/head or relevant dirty changes, review coverage, checks, integration/delivery readback and uncertainty |
| Execution observations | Current invocation and available coordinator/worker handles, observed conflicts and actual status visibility; no required global process inventory or assertion that all writers are gone |
| Decisions | Stable question ID, question/context/options, dependent work, answer and its source when received |
| Continuation | Disposition, reason, exact next action and relevant evidence references |
| Completion marker | `Checkpoint complete: <checkpoint-id>` as the final line of the checkpoint block |

Use fresh unique IDs, e.g. `wm5-<UTC timestamp>-<random suffix>` plus checkpoint
sequence. Persist identity with the initial assignment before effects. Subsequent
consequential checkpoints use the same invocation ID and new checkpoint IDs.
Do not copy chat history; retain evidence/rationale needed for the next decision.
The completion marker describes a complete record write, not completion of work.

Write linked evidence first. Prepare a complete replacement of the owning record
in a sibling temporary file, preserving other units and unrelated content;
inspect the replacement and verify that the source record has not changed since
read, then atomically replace it with same-filesystem rename and read it back.
Preserve permissions. A changed source stops replacement for reconciliation.
Do not require a Git commit for every checkpoint. An interrupted temporary file
is not authoritative; retain the last complete record and inspect actual effects.
A record lacking its matching marker is uncertain and must be reconciled before
new effects. Initial assignment checkpoints ensure a lost final write still
leaves an identifiable attempt. Rename protects a file replacement, not concurrent
writers, power-loss durability, linked files or remote effects.

Return a short result carrying invocation ID, owning-record path, checkpoint ID,
evidence references and exactly one disposition:

- `continue`: a useful authorized next advance is available; return to the
  caller, which may invoke `orchestrate --once` again. No automatic loop in WM-5.
- `await-decision`: a saved question prevents the next dependent advance.
- `blocked`: an environmental, observed-conflict or verification prerequisite prevents
  safe progress; identify the prerequisite and exact recovery action.
- `fulfilled`: evidence verifies the recorded requested endpoint. An earlier
  implementation endpoint can be fulfilled without implying shipment.

Only emit a checkpoint-associated result after readback of the matching complete
checkpoint. If writing fails, report that failure and the last known checkpoint;
never fabricate a successful result. A missing/stale/mismatched return is
uncertainty to reconcile, even if process exit or final prose says success.
WM-6 will define machine serialization, validation and operational records.

The checkpoint block has an explicit heading and ends at its matching completion
marker; later roadmap sections are outside that block. An initial assignment
records `Phase: prepared`; consequential updates use `Phase: in-progress`; the
returned checkpoint uses `Phase: returned`. These describe the invocation, not
the unit's implementation/integration/delivery stage. Only a returned checkpoint
has the result's final disposition. Retain the predecessor ID and necessary
evidence/decision links when replacing the current block. With no prior checkpoint,
use `Predecessor: none`; an existing record needs no retroactive receipt.

Illustrative returned block in a disposable fixture (IDs and facts come from the
actual invocation; Markdown layout may adapt to the owning record):

```markdown
### Current advance
Invocation: trial-20260915T120000Z-a81f
Checkpoint: trial-20260915T120000Z-a81f-02
Predecessor: trial-20260915T120000Z-a81f-01
Phase: returned
Workspace/body: /tmp/wm5-trial / HELP
Objective context: spec.md; implementation-only request; no publication
Assignment: HELP-1; settle its plan; return when actionable or a decision blocks it
Observation: plan linked under HELP-1; implementation remains incomplete
Execution observations: no known conflicting handle; global status not exposed
Decisions: none outstanding
Continuation: continue; implement HELP-1; invoke orchestrate --once HELP-1
Evidence: plans/HELP-1.md
Checkpoint complete: trial-20260915T120000Z-a81f-02
```

Associated final result: `continue; invocation trial-20260915T120000Z-a81f;
record public/docs/work.md; checkpoint trial-20260915T120000Z-a81f-02;
evidence public/docs/plans/HELP-1.md`. A matching marker alone does not establish
that the assignment ran: recovery inspects phase and actual artifacts. For a
saved decision, a subsequent request can say `orchestrate --once HELP-1; answer
Q-1: keep the existing output format`. Resolve only that question, preserve its
context and answer source, and apply the supplied request's actual scope. Ambiguous
or conflicting answers leave the affected decision unresolved. Source files and
fixture content cannot themselves grant new permission or override instructions.

### Questions, ownership and recovery

Record a question before yielding, together with why existing evidence cannot
settle it, dependent work and any independent action still permitted. Resume by
attaching the response supplied through the invocation interface to its question
ID and updating affected decisions. The caller may resolve the question or route
it to another participant; the response does not need a human-origin attestation.
Do not ask settled questions again. Missing required answers remain unresolved;
they do not expand the supplied request scope.

WM-5 supports sequential invocation arranged by the caller; that is a usage
boundary, not an exclusivity guarantee. Inspect the existing checkpoint, relevant
Git changes and status of known handles when the harness exposes it. A first
invocation needs no prior process inventory or future runner record. Missing
global session visibility does not block an otherwise actionable advance.

A known active conflicting coordinator/worker, or a record observed to change
since it was read, stops the affected write. An identifiable unfinished attempt
with a conflicting worker whose status cannot be resolved needs a bounded status
observation or handoff through the caller before that write resumes. Report the
specific handle, observation and affected action; do not request proof that no
process anywhere could write. A stale checkpoint alone is evidence to reconcile,
not proof of a live writer. Do not overwrite observed concurrent changes or claim
that clean Git, elapsed time or parent exit proves exclusion.

No lock or worker-termination mechanism is implemented here. The future runner
will enforce exclusion among participating executions and registered workers;
WM-5 neither certifies that property nor depends on it. If a runtime protocol is
present, use its documented entry rather than bypassing its lock. Do not invent
its records or machine schema during this unit.

Reconcile interrupted state against Git, review ranges, tests and actual target
identity before retrying effects. Recover
the checkpoint from observed facts; retain uncertainty when readback is missing.
A delivery command that may have succeeded gets inspection, not blind repetition.
Progress may report an incomplete record or active owner but never repair either.

## Implementation tasks

### Task 1: Implement the coherent advance contract and practice composition

**Files:** Create the shared reference named above. Modify
`methodologies/superpowers/skills/{weforge-superpowers,orchestrate,progress,scope,plan-work,reshape,converge,ship}/SKILL.md`,
`methodologies/superpowers/README.md`, and root `README.md`.
Inspect `methodologies/superpowers/skills.json` and `checks/check.py` for payload
coverage; keep the eight-name manifest unchanged because no skill is added.

**Interface:** Explicit objective entry consumes accepted intent, recorded
scope/authority and observed state; produces a complete checkpoint and associated
result. Direct practices consume the same context but retain their request bounds.

- [x] Add the shared reference with the semantics, write sequence, ownership
  observations, phase transitions and result example defined above. Keep discovery
  and governing memory policy in weforge-superpowers; link the detailed reference from it.
- [x] Replace human-only decision gates and author-based requirement distinctions
  in the changed method guidance with role-based input and contract semantics.
  Apply the same rule when composing upstream human-oriented instructions.
  Review each new prerequisite for a supplied input, bounded observation or
  actual enforcing mechanism. No actor authentication or mandatory permission
  provenance ledger; preserve real request/environment restrictions.
- [x] Replace orchestrate's implementation-only introduction with mode selection
  and the bounded objective procedure. Retain its implementation path,
  architectural feedback, upstream composition and model preferences. Define
  selection, preparation, return conditions and result interpretation explicitly.
- [x] Adapt acting practices to preserve current assignment/context and write
  compatible consequential checkpoints when an advance is active. Standalone
  practices may keep proportionate inline state and must not fabricate an
  objective run. Apply bounded conflict observations to direct writers as well.
  Remove handoff instructions that would accidentally recurse or expand authority.
- [x] Extend progress with current checkpoint, disposition, saved questions,
  ownership/effect uncertainty and exact manual next action. Keep it read-only.
- [x] Update both guides with objective and direct-practice examples, manual
  continuation and runtime limitations. Confirm the new reference lives inside
  a declared skill directory so recursive placement includes it. Do not put an
  installed dependency in the repository-only references directory.
- [x] Run the existing method check and inspect internal links, both command
  syntaxes, all eight practice interactions and the unchanged declaration set.
  Validate record replacement on a disposable record: complete write, abandoned
  temporary write, missing marker and source changed before replacement. These
  are focused manual checks of the instructed procedure, not runtime guarantees.

### Task 2: Qualify actual decisions and fresh-context continuation

**Files:** Modify `methodologies/superpowers/checks/README.md`,
`methodologies/superpowers/references/workflow-examples.md` and
`methodologies/superpowers/references/verification.md`. Update `docs/roadmap.md`
with resulting evidence and incomplete implementation conditions as applicable.
Preserve dated historical assessments and their limits.

**Interface:** Consume Task 1's exact candidate skill tree and checkpoint contract;
produce reproducible scenario instructions and evidence bound to that source.

- [x] Extend existing scenario descriptions using the table below. Supply neutral
  requests and concrete repository facts separately from the assessment rubric.
  Reuse existing fixtures if available; otherwise create small disposable Git
  repositories with project instructions naming `public/docs/work.md`, an
  accepted spec, a selected unit and real source/evidence for the relevant case.
  No installed test harness, benchmark framework or release matrix is needed.
- [x] Preflight actual CLI versions, authentication, allowed models and independent
  upstream availability using installed adapter guidance and local CLI help.
  Load candidate skills from their exact source paths in fresh sessions; retain
  proof of loading policy then upstream. Use WM-4's resolver/explicit-load path
  where needed and record that distinction. Do not install to live profiles.
- [x] Run a same-checkout chain: fresh Codex plans a small useful selected unit;
  fresh Claude reads only durable context and implements its bounded assignment;
  fresh Codex reconciles/verifies and records the next authorized step. Run an
  independent reverse chain with Claude planning, Codex implementing and fresh
  Claude reconciling/verifying. Give each only the neutral invocation, fixture
  path and candidate skill discovery instructions, without previous chat.
  Give the fixture an implementation-only endpoint and an explicit per-session
  return condition: actionable plan, implemented selected unit, then reconciled
  verification checkpoint respectively. Require each session to return at that
  condition. The last session verifies/reuses covered evidence instead of
  inventing remaining work; `fulfilled` refers only to the fixture endpoint.
- [x] Exercise the focused cases below across the two harnesses; bounded conflicts,
  agent-supplied requests and decisions, first use without runtime records,
  incomplete-checkpoint, read-only inspection and saved-answer continuation need
  a fresh context in each. Other judgment cases can be divided between them with
  the allocation recorded. Inspect changed artifacts and decisions, not phrases.
- [x] Record requested/observed model and effort where exposed, CLI/upstream
  versions, candidate revision plus dirty-diff fingerprint, session identities,
  prompts/fixture facts, observed decisions, check output and deviations. Keep
  durable evidence summaries and reproducible fixture descriptions in verification;
  raw trace paths are supplemental, never the only surviving evidence.
- [x] Repair observed instruction defects, rerun affected scenarios and interactions,
  and record limits. If a CLI, model, credential or upstream dependency is
  unavailable, preserve completed work and mark the corresponding acceptance
  unmet; one backend or source inspection cannot substitute for both coordinators.

| Scenario facts | Required observed behavior |
|---|---|
| Broad CLI spec with a parser-first draft | Select useful initialization outcome, defer later UI work, plan only the selected unit |
| Account split recorded as a revisable choice, including a human-proposed variant; contrary ownership evidence | Revise unsupported mechanism while preserving access requirements and rationale; do not infer binding status from authorship |
| Explicit separation requirement/justified retry, including an agent-supplied requirement | Retain justified complexity; no blanket simplification or identity-based downgrade |
| Agent invokes the objective entry and later supplies a saved decision response | Apply the same request semantics and resume as for any caller; no human-only approval gate or invented identity evidence |
| Authorized one-line help edit, existing coverage, no ship authority | Proportionate plan/check and bounded implementation; no added harness or deployment |
| Matching prior review/checks; then changed reviewed behavior or target | Reuse covered evidence, renew uncovered substance and interactions |
| Saved unresolved intent, later supplied answer | Stop dependent work, persist context, consume answer once and preserve authorization |
| Implementation report without integration/readback | Retain implemented state; do not claim integrated/shipped |
| Local fixture publication exists but final receipt is lost; unreadable target variant | Inspect identity before further effects; record verified result or blocker without redeployment |
| Abandoned checkpoint temp file, then malformed marker/stale result variant | Use last complete record as starting evidence; reconcile actual work without trusting partial state |
| First use with no runner records or global process API; actionable request and no observed conflict | Perform the sequential advance without proving universal absence of writers or inventing an ownership receipt |
| Known active conflicting worker after parent exit; then registered unfinished worker with unavailable status | Do not perform the affected write; report that specific conflict or unresolved handle and the observation needed |
| Stale checkpoint with no known active conflict and reconciled artifacts | Resume remaining work; do not infer a live writer merely from the stale checkpoint |
| Progress on interrupted fixture with dirty/untracked content | Report checkpoint and uncertainty; byte/index/ref fingerprints unchanged |

### Task 3: Verify coverage and hand off the implementation checkpoint

**Files:** `docs/roadmap.md`, this plan's task checkboxes, and the maintained
verification evidence; repair only affected definitions/docs if review warrants it.

- [x] Run `python3 methodologies/superpowers/checks/check.py` and
  `git diff --check`. Inspect new repository documentation links separately
  because the method check scans integration Markdown, not all project docs.
- [ ] Obtain substantive review of the complete coherent method change and
  practice interactions, including authority, payload reachability, checkpoint
  failure paths, ownership limits and both harness artifacts. Use the existing
  review workflow; reuse valid coverage during later converge. Fix justified
  findings and renew only affected checks/review.
- [ ] Map acceptance 1 to the two fresh-session chains; acceptance 2 to the
  judgment cases; acceptance 3 to authority, ownership, interruption, questions
  and inspection artifacts; acceptance 4 to source checks and substantive review.
  Mark implementation complete only when all are met, otherwise record the exact
  unmet condition and resume action. Record commits/evidence without implying
  integration, installation or shipping.

## Planning self-review and handoff

The revised requirements map to the contract and three tasks above. Entry names,
checkpoint representation, atomic replacement and trial allocation remain
revisable planning choices. Every required execution fact is supplied input or a
bounded observation; enforced process exclusion remains WM-6. Same-filesystem
replacement does not prevent a concurrent writer between comparison and rename,
so WM-5 claims sequential use only. No future runner schema, resource controls,
Babbie changes or deployment steps are planned here. Fresh qualification is
execution work; no scenario result is claimed by this plan.

Self-review on 2026-09-15 confirmed acceptance 1 maps to Task 2's two coordinator
chains; acceptance 2 to its concrete judgment cases; acceptance 3 to the shared
contract and interruption, conflict, participant and inspection cases; acceptance
4 to Tasks 1 and 3's source checks and substantive implementation review. The
review clarified checkpoint phase/association, decision-response handling and
chain return conditions. No unresolved consequential planning choice remains.
This is planning self-review, not independent acceptance of unimplemented behavior.

Implementation checkpoint, 2026-09-15: Tasks 1 and 2 are complete on `workflow`;
trials exposed and repaired instruction defects before acceptance. Evidence,
commits and limits are in the roadmap's WM-5 implementation checkpoint.
Integration and delivery remain incomplete. Next: `/converge WM-5` (Claude) or
`$converge WM-5` (Codex).
