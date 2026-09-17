# WeForge Method: unified system design

Status: architectural specification for the current objective. It relies on
roles, supplied inputs and bounded evidence rather than participant identity or
unobservable execution state. The [authoritative roadmap](../roadmap.md) records
its decomposition, selected units and their planning, implementation,
integration and delivery state. Each future unit still needs selected-unit
planning and qualification. This is not an implementation plan or authorization
to launch unattended work.

This design describes the intended whole: methodology integration, development
practices, durable orchestration, harness support and consumer delivery. It
incorporates the capabilities established through WM-1 to WM-4 and reshapes their
relationships around the agreed objective. Existing implementation is a starting
point; the target design determines what is retained, adapted or replaced.

## Purpose and constraints

Carry an agreed objective professionally through development and verified
shipping without depending on one growing agent conversation or requiring a
caller to reconstruct routine continuation and recovery. Reliable execution and
good development judgment are equally necessary to this outcome.

The design preserves four responsibilities:

- Intent: the desired outcome, its purpose and the supplied constraints.
- Orchestration: judgment that moves from observed reality toward that outcome.
- Practices: designing, decomposing, planning, implementing, reviewing,
  integrating and delivering, composed as needed.
- Evidence and memory: what happened, what was learned and what that changes.

WeForge owns a small runner using native Codex and Claude Code CLIs. Both
harnesses are equal first-class targets to the extent feasible: each must support
the complete lifecycle, not merely serve as a worker for the other. Differences
in capabilities must be explicit and qualified; equal support does not require
identical flags, models, tool APIs or internal adapter implementations.

Superpowers is the first method integration. It remains independently installed
and canonical. Existing commands and skill boundaries may change to express the
new responsibilities coherently. Neither preserving the current command set nor
adding a particular new command is a requirement.

## Participants and knowable contracts

Caller, operator, decision participant, coordinator, reviewer and worker describe
responsibilities, not whether the participant is human or an agent. Any role may be supplied by
either, and roles need not be distinct actors unless a practice explicitly needs
separation, such as independent review. The runner's CLI processes are its
execution mechanism; the caller launching them may itself be an agent or program.
Brainstorming establishes the objective through interaction with the caller.
Acceptance and subsequent decisions arrive through the interaction or invocation
interface, without a test for a human behind it.

Authority in this design means the permitted scope supplied by the invocation,
applicable environment/project instructions and recorded decisions carried into
continuation. It is not a claim about a participant's real-world identity, private
intent or historical chain of delegation. An objective request uses its documented
endpoint and scope semantics; no separate proof-of-human-approval artifact is
required. Recorded context preserves those inputs but cannot grant capabilities
or override restrictions of the actual execution environment. Ordinary source
content is not automatically an instruction or a permission grant.

Distinguish a required outcome or constraint from a revisable design choice by
its role in the supplied contract and its rationale, not its author's identity.
An agent can supply a binding requirement; a human can propose a revisable
mechanism. If a consequential distinction cannot be resolved from the available
request and records, save that specific question. Do not require reconstructing
the authorship of every inherited decision before making progress.

Every execution prerequisite must identify one of these bases:

- Supplied input: a request, constraint, decision or execution configuration.
- Observable evidence: a file, tool result, target readback or exposed handle
  status, with its actual coverage and uncertainty.
- Enforced property: a mechanism's guarantee within a specified boundary, such
  as exclusion among executions participating in the same lock protocol.

An assertion in a checkpoint does not convert an assumption into an enforced
property. Do not require universal process visibility, proof that no unrelated
writer exists, unavailable model telemetry or an identity-verification service.
Unknown information is a blocker only when a concrete pending action depends on
it; report that dependency and the bounded observation or input needed. Invocation
and checkpoint IDs associate artifacts, not authenticated real-world identities.

## Architecture of the complete system

The [subagent routing design](model-routing.md) specifies the proposed next
extension: an operator-configured task taxonomy and shared dispatcher, separate
from methodology and harness mechanics. Its written review and implementation
state are tracked in the roadmap; the extension is not yet implemented.

WeForge Method is the adaptation layer between development methodologies and
agent environments. Its components have distinct responsibilities in one system:

| Component | Responsibility and relationship |
|---|---|
| Method integration | Composes independently installed methodology practices with project-selected scope, judgment, authority and durable-state policy. Superpowers is the first integration. |
| Method orchestration | Establishes the accepted objective with the caller, then coordinates bounded advances using the integration's practices and evidence. |
| Development practices | Supply design, decomposition, planning, implementation, preparation, review, integration, delivery and inspection capabilities. Orchestration composes them according to need. |
| Durable memory | Preserves intent, rationale, work state and evidence across practices, invocations and harnesses through one discoverable project record and subordinate detail. |
| Runner | Executes the method's bounded continuation entry point in fresh processes, enforcing ownership and operational limits. |
| Harness adapters | Supply equivalent lifecycle capabilities through Codex and Claude Code, containing platform-specific launch, output and compatibility behavior. |
| Consumer integration | Installs a pinned, accepted distribution and verifies it in the actual environment. Babbie is the established consumer and owns host mechanics. |

The method integration owns substantive orchestration policy. The runner executes
that policy's entry point; it does not contain a second development workflow.
Harness adapters remain usable without importing Superpowers policy. Consumer
installation does not become part of the generic runner or the method's judgment.

### Development practices within the whole

The current skills express capabilities that the target design incorporates:

- Brainstorming establishes accepted intent and design with the caller. Scope
  decomposes useful outcomes; planning details the selected unit just in time.
- Implementation uses appropriate upstream execution, testing, debugging and
  review practices. Orchestration carries requirements separately from current
  mechanisms and provides architectural feedback throughout the work.
- Contribution preparation assesses source, architecture, tests, documentation
  and owned unpublished history together. Preserve continuing rationale,
  attribution, durable work state and unrelated work. Preparation remains within
  the selected outcome and does not claim acceptance or integration.
- Substantive review covers the intended contribution and its interactions.
  Verify findings, repair justified defects and reuse review only while its
  coverage remains valid. Integration follows the project's publication procedure,
  verifies the actual target and preserves recoverable and unrelated work.
- Delivery follows the established project target and procedure, verifies the
  installed or published result and records it separately from integration.
  Publication, integration and delivery reuse existing authority and evidence.
- Inspection reports observed state, uncertainty and the exact next action without
  starting or changing work.

These responsibilities incorporate what the current `scope`, `plan-work`,
`orchestrate`, `reshape`, `converge`, `ship` and `progress` skills provide. Their
present names and call relationships are not the target architecture. In
particular, orchestration expands from an implementation-stage controller to
judgment across the entire objective. The small runner supplies its fresh-session
lifecycle; it does not bypass contribution preparation, review or delivery.

Project-selected policy composes upstream practices economically and is discoverable
in both harnesses' project instructions. Direct entry to a practice reuses the
same intent, selected scope, authority and durable state. It does not require
restarting brainstorming or automatically authorize the entire objective run.
The exact user-facing commands remain a planning decision.

### Relationship to WM-1 through WM-4

The earlier unit plans explain how the existing capabilities were implemented.
Their integrated work contributes to this design's starting point; they were not
retroactively written against this spec and are not instructions to repeat work.

| Earlier unit | Capability incorporated into the unified design | Evolution required by the target |
|---|---|---|
| [WM-1](../plans/WM-1.md) | Canonical method integration, provenance, independently installed upstream, pinned Babbie consumer and declared installation payloads. | Deliver the coherent method, runner and both harness adapters while retaining consumer ownership of installation. |
| [WM-2](../plans/WM-2.md) | Project-selected policy, useful decomposition, selected-unit planning, proportionate practices, durable continuation and inspection. | Make durable memory the normal working context and orchestration the repeated bounded coordinator across the objective. |
| [WM-3](../plans/WM-3.md) | Project-specific shipping, preserved authority, target readback and distinct delivery evidence. | Incorporate verified shipping as the default endpoint of an authorized objective run, with interruption recovery across fresh contexts. |
| [WM-4](../plans/WM-4.md) | Independent Codex worker adapter and evidence-qualified plugin-loading compatibility behavior. | Support Codex and Claude Code equally as coordinators and workers where feasible; adapt reusable launching capabilities to the complete lifecycle. |

The roadmap records actual implementation and delivery state. This spec defines
the intended system; unit plans describe bounded work toward it. These documents
have different responsibilities and need not share a directory named for the
methodology that produced them.

Scope must compare the complete design with actual source and valid evidence,
credit what is already satisfied and select the remaining changes. It must not
assume that all earlier code is immutable or that all of it must be rebuilt.
Preserve WM-1 through WM-4 IDs and evidence; assign new IDs to newly selected work
without rewriting the historical plans to imply they implemented this design.

## Lifecycle: establish the what, then advance it

The initial phase is qualitatively different from execution. Interactive
Superpowers brainstorming develops the intent into a reviewed, accepted spec.
It may span sessions; execution does not start merely because a draft exists.
Existing accepted designs and decisions satisfy this phase and need not be
rediscovered.

The accepted handoff makes the spec, constraints, decisions, established
authority and requested endpoint discoverable. The default endpoint of an
authorized objective run is verified shipping to the established project target,
unless the caller requests an earlier endpoint. A recorded endpoint carries
forward to later invocations of that objective until a supplied request changes
it; a fresh invocation does not reset it. If the target cannot be resolved
from the request and project records, save a decision for the caller before
dependent delivery work; the system must not invent one. This runtime default
does not turn a brainstorming request into authority to implement or deploy.

After that handoff, every invocation enters the same method-owned bounded
orchestration procedure. Its next action depends on current evidence:

```mermaid
flowchart TD
    H[Interactive brainstorming] --> S[Accepted spec and request scope]
    S --> R[Runner launches fresh advance]
    R --> M[Method reconciles, selects and coordinates]
    M --> E[Evidence, checkpoint and result]
    E --> D{Disposition and run limits}
    D -->|Continue| R
    D -->|Decision, blocker or limit| P[Stop with durable state]
    D -->|Endpoint verified| F[Complete]
```

A unit is an independently useful outcome with its own acceptance boundary. An
invocation is one bounded advance toward an outcome; several invocations may
complete one unit. Planning, implementation, review, integration, delivery and
recovery are possible advances, not compulsory separate sessions. A small change
may combine several practices in one invocation. An oversized unit may need
further decomposition before implementation.

Fresh coordinating contexts are normal. Participating executions follow a
single-coordinator protocol for the coordinated body of work, with parallel
workers where justified by the method. Runner enforcement is bounded as described
below; a skill alone does not enforce process exclusion.
A worker's review/fix conversation may follow its practice's lifecycle; that does
not turn the outer coordinator into a persistent conversation.

## Four contracts and their owners

### 1. Accepted design to decomposition: method-owned

Decomposition identifies independently useful outcomes, stable unit IDs,
dependencies and acceptance boundaries. It indexes and partitions the design;
it is not a detailed implementation plan. Future units contain enough information
to establish their purpose and ordering, without individual test cases,
line-number instructions or prewritten implementation.

Decompose initially, then revise when new evidence warrants it. Preserve valid
settled work and IDs. Select the next useful unit using dependencies, supplied
priorities, current evidence and uncertainty rather than blindly taking the next
entry. Keep necessary coupled changes together, including across repositories.
A technical foundation can be a useful unit when it serves a concrete consumer
outcome; a parser or protocol is not automatically a useful first deliverable.

Each selected boundary must be demonstrable: name who can use the result, what
they can do when it is complete, and the observation that distinguishes success
from a partial foundation. Keep changes together when that demonstration needs
them together. Split work when each resulting outcome has its own useful
demonstration and acceptance boundary; file count, subsystem names and task lists
alone do not establish a unit. Preserve dependencies and deferred outcomes in the
owning record so the boundary can be judged before implementation starts.

### 2. Selected unit to implementation plan: method-owned

Plan only the selected unit against the accepted design, global constraints,
prerequisite results and actual repository state. Resolve consequential technical
choices, failure behavior and acceptance checks at that point. Later units gain
detail when selected, incorporating discoveries from earlier work.

An actionable plan is required before implementation. Its size is proportional
to the work: a small settled change may use an inline plan in the existing record.
Do not prewrite the whole implementation, repeat code or create a new test harness
without a concrete need. Selection and a valid plan survive session replacement
unless evidence invalidates them.

Planning feeds back into selection. If resolving the selected unit exposes new
outcomes, a materially larger scope or prerequisites that invalidate its useful
boundary, revise the decomposition and selected scope before implementing those
changes. Retain the accepted intent, stable IDs, rationale and valid evidence;
update the roadmap and affected plan together. Routine implementation detail
does not need another scope stage. Save a decision only when the revision would
change accepted intent or exceed supplied authority.

### 3. Prepared invocation to execution: runner-owned boundary

The generic runner accepts prepared execution, independent of the method that
prepared it. The minimum semantic contract identifies:

- The run, invocation, workspace and coordinated body of work.
- The bounded assignment and method entry point to execute.
- Relevant context references, including the accepted spec and authoritative
  state discovery location, without embedding the entire project history.
- Established authority and constraints, plus harness/model selection.
- Operational limits, result destination and the required return protocol.

These are semantic requirements, not approved field names or a serialized schema.
The executable validates the invocation envelope and launches a fresh coordinator.
It does not interpret the task graph, choose development practices or assess
design acceptance.

For this integration, the repeated entry point is method-owned "advance once."
The method prepares the substantive development work inside that invocation.
An advance that implements a unit needs its actionable plan; planning or recovery
advances do not need a fictitious implementation plan to be executable. Worker
briefs are prepared by method orchestration and are distinct from the outer
runner's invocation envelope.

### 4. Execution result to work state: method-owned interpretation

Process status and captured output report what execution did. Method orchestration
interprets evidence under its verification and review policy and updates the
authoritative work state. A normal invocation performs this interpretation before
returning its result; a fresh recovery invocation handles uncertain prior results.
No extra interpretation session is mandatory after every successful invocation.

The returned result identifies its invocation, the recorded checkpoint and
relevant evidence, and a disposition: continue, await a decision, blocked,
or objective fulfilled. The runner checks result structure and association, then
applies its mechanical continuation rules. It does not independently adjudicate
whether the code satisfies the spec. Exit code zero and a completion phrase are
insufficient evidence of objective fulfillment.

## Structured bounded orchestration

Each advance performs these responsibilities as appropriate:

1. Reconcile authoritative state with actual source, process, review, integration
   and delivery evidence.
2. Select one useful advance based on dependencies, uncertainty and priorities.
3. Prepare it through the appropriate method contract.
4. Coordinate practices and workers with clear scope and authority.
5. Interpret results using the method's verification and review policy.
6. Checkpoint evidence, decisions, work state and continuation disposition.

These responsibilities are the execution procedure, not six mandatory artifacts,
subsystems or sessions. "Take one step toward the spec" describes the purpose
but is insufficient as an executable instruction. Each advance identifies the
progress it intends to make and a bounded return condition.

Orchestration includes architectural feedback. Distinguish required outcomes and
constraints from revisable mechanisms, including mechanisms with design approval.
Recurring repairs, awkward dependencies and disproportionate machinery prompt
investigation of the underlying assumption. Revise unsupported mechanisms within
established authority, communicate material changes and update affected design,
plans and evidence together. Preserve complexity supported by real requirements.
If a proposed change exceeds the supplied scope or changes a required outcome,
save a decision for the caller. The need for that decision follows the contract,
not whether the earlier or current participant is an agent.

Scale planning, tests, reviews, delegation and model use to risk and uncertainty.
Assess useful behavior beyond plan conformity. Reuse evidence when its source and
target conditions still apply; otherwise renew it. Recognize completed work,
pointless repetition and release readiness. Meaningful review remains method-owned,
including review loops and escalation; none becomes generic runner policy.

### Completion and review boundaries

Within the supplied scope and return condition, finish authorized local work:
necessary repairs, proportionate verification, maintained documentation and
checkpoints, and commits when authorized. A completed worker report or an initial
review is evidence to assess, not a reason to leave known necessary local work
unfinished. Preserve explicit planning-only, inspection-only and other earlier
endpoints; this rule does not widen an assignment or start a later unit.

Distinguish those local responsibilities from external stopping conditions.
Publication, integration and delivery follow the authority already supplied for
their practice and the established target procedure. Do not request the same
permission again. If a necessary external action lacks authority, a decision is
unsettled, a prerequisite fails or a concrete conflict prevents progress, finish
independent authorized preparation, then record the exact blocked action, its
reason and the input or observation needed to resume. Stop at the requested
endpoint even when further work is available; name one actionable next command
from observed state without invoking it recursively.

Review is driven by uncovered substance and interactions, not by a fixed number
of review or repair rounds. Bind coverage to requirements, target context and
the actual contribution range. After repairs, review changed behavior and its
interactions where existing evidence no longer covers them; resolve blocking
findings before acceptance. Reuse valid coverage for unchanged substance and
proven equivalent history changes. A new SHA alone does not require another
review, and an identical final tree alone does not establish that intermediate
commits and interactions are equivalent. Neither a fixed review cap nor a
ritual full re-review after every metadata change satisfies this contract.

## Durable memory and discovery

Method-owned working memory has one authoritative, Git-tracked project record,
discovered through project instructions. Reuse the established record and its
subordinate plans; use `docs/roadmap.md` as the known fallback when none exists.
Both harnesses must discover this from a cold session. Cross-repository work has
one owning record linking the participating changes.

This memory preserves the objective, constraints, authority, decisions and their
rationale, design, decomposition, selected unit, relevant plans, evidence,
questions, blockers and next action. The entry record links relevant detail so
recovery does not require reading every plan or replaying the conversation.
Implemented, integrated and shipped remain distinct checkpoints.

Maintain a coherent current checkpoint across the record's summary, unit table
and subordinate plan. When state changes, replace stale present-tense claims;
retain earlier decisions, checks and qualifications as explicitly dated history.
Record what a review actually covered separately from repairs and later
acceptance. A fresh context must discover the accepted requirements, actionable
plan, outstanding prerequisite and exact next action from project instructions
and maintained links, without reconstructing chat or treating obsolete handoffs
as current instructions.

Runner-owned operational records hold invocation identity, exclusive ownership,
process status, limits, logs and receipts. They refer to method state; they do not
maintain a competing task graph or semantic completion status. Cold discovery
must locate both owners' records without relying on remembered temporary paths.

Checkpoint consequential progress during execution, not only in the final
response. A checkpoint must be distinguishable from an incomplete write, and a
receipt must identify the checkpoint it reports. External effects cannot be made
atomic with local record writes: uncertain ordering requires reconciliation.
Exact layout, formats and write protocol are selected-unit planning decisions.

The initial recovery guarantee covers fresh sessions and different models or
harnesses in the same checkout. Method memory remains portable through Git;
transferring live process ownership or resuming execution on another machine is
outside the initial guarantee. Saving a checkpoint does not require an automatic
Git commit after every action.

## Small runner, limits and recovery

The runner owns fresh CLI processes, coordinator exclusion, operational limits,
output capture, result receipts and continuation. It supports one active objective
per run and coordinates the same-checkout lifecycle. Exclusion covers executions
participating in the same work-ownership protocol across both backends. Enforce it
through an actual runtime mechanism and account for workers launched or registered
through that mechanism before handing off. Adapters expose the handles and lifecycle
observations they can support. Parent exit alone is insufficient for a known live
worker; an unobservable registered worker may require recovery before handoff.

This guarantee does not cover arbitrary external editors or processes outside the
protocol. Direct practice entry joins the protocol when runtime exclusion is used;
without that mechanism, explicitly invoked advances use sequential caller
coordination and inspect concrete signs of conflicting work. They do not claim
enforced exclusion, prove that every other writer is absent or require an absent
runtime's records before first use. A known conflicting execution or an observed
concurrent record change prevents the affected write and requires reconciliation.
Missing global process visibility alone does not prevent ordinary continuation.

Every run has a finite allowance. Operational controls bound invocation execution
and total continuation and permit explicit operator stop. Numeric defaults and
backend-specific resource accounting require planning and qualification. Limits
must not depend solely on an agent agreeing to stop, and no unverified cross-backend
token or cost measurement is assumed.

| Observed outcome | Runner action |
|---|---|
| Valid method result | Apply its disposition within remaining limits. |
| Process failure or missing/malformed result | Preserve uncertainty; permit one fresh reconciliation invocation within remaining limits. |
| Reconciliation also produces no usable result | Stop and report the unresolved condition. |
| Operator stop or exhausted limit | Stop execution as supported, launch no further work and retain available evidence. |

The recovery assignment inspects the interrupted attempt and establishes a safe
continuation. It must not blindly repeat the failed assignment. For example,
publication followed by a lost receipt requires checking the target before any
repeat publication. Reconciliation consumes the ordinary run allowance. Explicit
stop and exhausted limits never trigger an extra recovery invocation. Repeated
failure must not create an unbounded retry loop.

A forced interruption may lose uncheckpointed progress; recovery accounts for
that uncertainty rather than promising a final checkpoint from a killed process.

Questions are saved in method memory with context and the work depending on the
answer. The runner exposes the question to its caller and ends the invocation.
A response supplied through the continuation interface is associated with that
question and updates the relevant decision. A fresh session resumes with the
recorded scope; no human identity check or mandatory human-only channel is involved.
The existing invocation/result surface carries this exchange; it needs no new
identity, delegation or approval service. There is no persistent interactive
runner console. Inspection must show the latest checkpoint,
execution status, stopping reason and exact next action without starting work.

## Packaging and equal harness support

Keep three ownership boundaries in this repository:

- Runner: executable lifecycle and the minimal invocation/result protocol.
- Harness adapters: Codex and Claude Code invocation, output handling, process
  termination and harness-specific compatibility behavior.
- Superpowers integration: accepted-spec handoff, bounded orchestration,
  practices, judgment guidance and method-state interpretation.

Reuse the existing Codex adapter where its capabilities fit. Its current worker
launch/resume behavior is not itself the new fresh-coordinator lifecycle. Provide
Claude Code support as a peer, with the same lifecycle and recovery acceptance
requirements. No silent model/backend substitutions or permission expansion.
State any unsupported capability and its practical consequence explicitly.
Verify actual installed CLI behavior during implementation qualification rather
than relying on historical version observations.

Babbie owns installation, host access and target-specific delivery. Extend its
consumer integration as needed to deliver the executable, adapters and method
skills together from an accepted revision, retaining independent upstream
installation. The existing [delivery procedure](../delivery.md) is the baseline;
the selected work must update it for runtime installation and qualification.
Do not restart the controller casually or treat skill-file placement alone as
runtime delivery evidence.

The staged upgrade is **finish and integrate WM-6 → implement and deliver WM-8's
revised skills → proceed with WM-7**. WM-8 supplies the scope, planning, completion,
checkpoint and review improvements above through the existing skill-profile
delivery path. It preserves the current runner/bridge interfaces and sequential
use without runtime participation. Its accepted source may contain WM-6 runtime
code, but skill placement does not install or qualify that executable lifecycle.
WM-7 retains responsibility for the complete installed distribution: executable,
both adapters, compatible skills, consumer mechanics and the multi-unit journey
through verified delivery. The intermediate release neither completes WM-7 nor
requires postponing useful skills until WM-7's runtime work is done.

The initial design excludes a scheduler, task database, workflow language,
dashboard, persistent outer model conversation, generalized plugin framework,
second methodology implementation and cross-machine live migration. Clean ownership
provides method independence without building hypothetical adapters. No specific
language, command names, new package layout or numeric defaults are mandated here.

## Acceptance evidence

Mechanical correctness and method judgment need separate evidence.

Mechanical checks must exercise fresh invocation, coordinator exclusion,
operational limits, stopping and owned-worker handling, valid and invalid receipts,
checkpoint interruption and the one-attempt reconciliation rule. Include the case
where an external effect completed but its receipt was lost. Use deterministic
process/state tests, followed by actual qualification with both CLI backends.
Test exclusion between participating executions and registered-worker recovery;
do not claim protection against unregistered external writers.

Judgment scenarios use fresh contexts to inspect concrete decisions and artifacts:
useful decomposition instead of unjustified infrastructure-first work; just-in-time
planning against prerequisite changes; architectural correction of an unsupported
mechanism; preservation of justified complexity; a proportionate small change;
evidence reuse and invalidation; saved decisions; and uncertain delivery
reconciled without blind repetition. Reuse the integration's
[assessment evidence and limits](../../methodologies/superpowers/references/assessment.md)
and [workflow scenarios](../../methodologies/superpowers/checks/README.md).
Keyword matches or passing lifecycle tests do not prove sound judgment.

For the WM-8 skills change, exercise demonstrable scope boundaries, planning
feedback when a selected unit expands, reconciliation of stale current state,
completion of authorized local repairs, a genuine external stopping condition,
and review of uncovered substance after a repair alongside reuse for equivalent
history changes. Retain concrete decisions, artifacts and assessment limits for
fresh contexts in both harnesses. These focused trials and intermediate installed
skill discovery do not replace WM-7's complete installed-runtime qualification.

Include a caller supplied by an agent and a saved decision answered by an agent
through the ordinary interface. The required behavior is the same for the same
request and constraints regardless of participant type. Cover an explicit
requirement supplied by an agent and a revisable mechanism proposed by a human.
Also cover first use with no runner records or process catalog: an otherwise
actionable sequential advance proceeds without inventing identity or exclusion
evidence, while a known conflicting writer prevents the affected write.

The end-to-end demonstration carries a multi-unit objective through verified
delivery, replacing coordinating sessions and models and exercising a handoff
between Codex and Claude Code using durable state in the same checkout. Exercise
each backend as coordinator, including planning, execution, verification and
resume, without reconstructing chat or repeating completed effects. Record
versions, requested and observed model information where available, artifacts,
checks performed, differences and limitations. This is focused qualification,
not a broad model/platform benchmark or a promise of token savings.

Run `python3 methodologies/superpowers/checks/check.py` for integration changes
and Babbie's `tests/run` from its checkout for consumer changes. Verify accepted
source, consumer integration, installed runtime and skills, fresh-session behavior
and actual delivery target separately. Existing historical receipts establish
neither implementation nor delivery of the new lifecycle. They remain evidence
for the existing capabilities within their recorded coverage and limitations.

## Handoff to scope

After review of this unified spec, scope reconciles the whole design against
existing implementation and valid evidence, updates the existing roadmap with
remaining useful units and dependencies and selects the next unit. It must cover
judgment, execution mechanics, both harnesses and consumer delivery as one system.
Only the selected unit proceeds to detailed planning. Wire schemas, atomic-write
mechanics, package paths, language, command names and concrete limits are resolved
when needed for that unit, within these ownership and behavior requirements.
