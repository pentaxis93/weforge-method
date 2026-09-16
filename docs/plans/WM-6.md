# WM-6: Finite local automatic continuation implementation plan

> **Historical implementation entry, 2026-09-15:** `$orchestrate WM-6` (Codex) or
> `/orchestrate WM-6` (Claude). Compose `superpowers:subagent-driven-development`
> or `superpowers:executing-plans` under the project-selected
> `weforge-superpowers` policy. Read this plan and its spec; preserve the
> requirements, exclusions and authorization below.
> WM-6 is integrated; next is `$orchestrate WM-8` (Codex) or
> `/orchestrate WM-8` (Claude).

**Goal:** Run finite automatic continuation locally with either harness, inspect
and stop it, and safely resume or reconcile interruption in the same checkout.

**Architecture:** A small Python runner executes prepared assignments and owns
process supervision, exclusion, limits and receipts. Peer harness modules supply
CLI launch and observation behavior. The Superpowers integration prepares the
advance and interprets evidence in its existing authoritative Markdown record;
a thin method bridge associates that checkpoint with the runner's wire result.

**Tech stack:** Python 3.11+ standard library, JSON, Linux local filesystem locks
and process observation, native Codex and Claude Code CLIs, Markdown skills,
`unittest` with disposable subprocess fixtures. No service or package dependency.

**Spec:** [Unified design](../designs/weforge-method.md), bounded by
[WM-6 selection](../roadmap.md#selected-unit-wm-6--finite-local-automatic-continuation).
The [roadmap](../roadmap.md) owns stage and acceptance state.

**Status, 2026-09-16:** Integrated into `main` at `8d8c3a7` through Radicle patch
`55b4694`. Review covers the contribution through the scoped Opus re-review of
`cb66177..8d8c3a7` (**ready to merge**); integrated-target checks passed.
Installation and delivery remain unperformed. The 2026-09-15 planning scope below
is historical. See the [implementation record](#implementation-record-2026-09-16)
and [integration checkpoint](../roadmap.md#wm-6-implementation-checkpoint-2026-09-16).

## Requirements and existing evidence

### Supplied constraints

- WM-5 is the dependency: retain its bounded advance, objective context, decision
  IDs, four dispositions and explicit sequential path without runtime records.
- Both Codex and Claude must coordinate the complete local lifecycle. A protocol
  or single-backend launcher does not complete WM-6.
- Enforce exclusion among participating executions of one body in one checkout,
  including direct practices and registered workers; do not claim global control.
- Fresh coordinators, finite invocation/run limits, explicit stop, at most one
  reconciliation after an unsuccessful attempt, and no extra launch after stop
  or exhaustion are required. Exit zero and prose do not establish fulfillment.
- Preserve supplied scope, endpoint, decisions, model and permission settings.
  Callers and decision participants may be agents. Unavailable observations stay
  explicit; source text does not supply authority.
- Operational records are separate from the single method-owned work record.
  Both are discoverable after interruption and backend replacement.
- No Babbie change, profile installation or live delivery. WM-7 owns the coupled
  distribution and installed multi-unit shipping qualification; the 2026-09-16
  sequence inserts WM-8 skills delivery before WM-7 without changing WM-6 scope.
  No scheduler, task database, workflow language, dashboard, generic plugin
  framework, second methodology, identity service or cross-machine live ownership
  transfer.

### Reconciled baseline (2026-09-15)

`workflow`, local `main` and `rad/main` point to `1294667`, following integrated
WM-5 target `d669417`. The pre-existing uncommitted roadmap change selected WM-6;
preserve it. There is no executable runtime or Claude lifecycle adapter.
`methodologies/superpowers/skills/weforge-superpowers/references/advance-state.md`
is a sequential Markdown contract, explicitly not a wire schema. The eight-skill
manifest and Codex resolver checks are existing reusable coverage.

Local help reports Codex CLI 0.154.0 and Claude Code 2.1.272. Codex exposes fresh
`exec`, JSON events, `--output-last-message`, model/effort configuration and sandbox
selection. Claude exposes print mode, stream JSON, model/effort, permission mode,
noninteractive permission denial and session IDs. These observations establish
available syntax, not authentication, model access, descendant termination or
instruction following. WM-5's 44 sessions remain evidence only for unchanged
method behavior within their recorded limits.

Babbie's clean checkout at `/var/home/core/src/pentaxis93-babbie-ops` is `51777a8`,
pinning `8b425b6`. No remote refresh or installed-profile readback was performed.

## Selected implementation choices

These are agent-derived, revisable mechanisms. Change them when evidence warrants
it and update this plan and affected interfaces together. They are not new user
requirements. No unresolved intent question currently prevents implementation.

### 1. Source layout and execution surface

Use `bin/weforge-run` as a relocatable Python entry script. Resolve modules from
its own distribution root, never the caller's current directory or a global
installation. Keep generic code in `runtime/` and the two concrete adapters at
`harnesses/codex/lifecycle.py` and `harnesses/claude/lifecycle.py`; use a fixed
adapter mapping, not a discovery/plugin framework. No dependency on Superpowers
from the runner or either adapter.

Initial executable enforcement targets Linux on a local filesystem with `flock`
and readable `/proc`. This is a platform implementation choice justified by the
current environment and the need for process birth identities. Unsupported
platforms/filesystems fail preflight without launching; sequential WM-5 use stays
available. Do not imply macOS runtime qualification from WM-5's portable record
replacement instructions. Document this limit for WM-7 without building a matrix.

Commands (all paths accept spaces; construct argv lists, never shell strings):

```text
weforge-run start --request REQUEST.json
weforge-run resume --workspace PATH --body BODY --run RUN [--answers ANSWERS.json]
                   [--execution EXECUTION.json]
weforge-run inspect --workspace PATH --body BODY [--run RUN] --json
weforge-run stop --workspace PATH --body BODY --run RUN
weforge-run worker launch --invocation INVOCATION.json --request WORKER.json
weforge-run worker register --invocation INVOCATION.json --handle HANDLE.json
weforge-run worker settle --invocation INVOCATION.json --worker ID --evidence FILE
```

`start` is foreground, with a separately supervised execution lifetime so killing
the front-end does not release a live invocation's ownership. `resume` starts fresh
coordinators, never a harness conversation resume. It retains consumed allowances,
recovery state and objective context. An explicit new `start` gives new finite
allowance; it must still reconcile unfinished prior work and cannot clear ownership
barriers. `--execution` can explicitly change backend/model/settings; it cannot
change assignment authority or reset limits. Endpoint/scope changes require a new
explicit supplied request, linked to the prior run and reconciled by the method.

A stopped run requires explicit `resume` to clear its stop request. An exhausted
run cannot resume on exhausted allowance; inspection gives the exact new-start
command and context required. A blocked or decision run does not poll or loop.
Exit codes: 0 for a usable returned method disposition (inspect distinguishes all
four), 2 for invalid input/preflight, 3 for ownership blocked, 4 for stop/limit,
5 for unresolved execution failure. Machine output includes the reason and next
action; do not infer method success from these codes.

### 2. Validated JSON boundary and context preservation

Version 1 request fields:

| Field | Contract |
|---|---|
| `schema_version` | Integer 1; reject unknown versions and unknown fields |
| `workspace`, `body`, `record` | Canonical existing checkout path; nonempty stable body ID; owning record path within checkout |
| `entry` | Method entry text plus explicit readable entry/context file paths; no shell command interpolation |
| `assignment` | Bounded work description, return condition, optional selected unit and exclusions |
| `context` | Accepted spec and maintained reference paths; preserve original supplied text |
| `authority` | Supplied request, constraints, endpoint/target and decisions or maintained references; no identity attestation |
| `execution` | Backend, exact model, effort, explicit backend permission configuration and optional required plugin skills |
| `limits` | Invocation seconds, total execution seconds, maximum invocations, termination grace seconds |

Generate fresh UUID run/invocation IDs, canonical workspace/body identity, attempt
kind (`advance` or `reconcile`), absolute result destination and protocol version
in each immutable prepared invocation. Include prior receipt/checkpoint references,
remaining allowance, inherited context and pending answers. Callers cannot choose
an output path outside this invocation's operational directory. Validation rejects
NaN/infinite/nonpositive limits, malformed paths/IDs, duplicate JSON keys, missing
required inputs and incompatible execution settings before process launch.

Defaults: 900 seconds per invocation, 3600 seconds total execution, eight
invocations, five seconds termination grace. Positive finite overrides are allowed
and recorded; model and permission configuration have no inferred defaults. Count
launch reservations durably before spawn, including reconciliation. A failed or
interrupted spawn consumes its reservation. Charge supervisor execution time and
worker draining to the total allowance; paused time between explicit commands is
not execution. Use monotonic deadlines within a supervisor lifetime. If a crash
leaves elapsed time unknowable, conservatively charge that attempt's reserved
maximum, capped by remaining allowance; never recover budget by clock rollback.
Termination grace permits cleanup only, not another model invocation. No portable
token/cost budget claim; optional native cost limits remain backend observations.

A result has exactly one disposition and these required fields:

```json
{
  "schema_version": 1,
  "run_id": "<runner-issued UUID>",
  "invocation_id": "<runner-issued UUID>",
  "workspace": "<canonical checkout>",
  "body": "HELP",
  "checkpoint": {
    "id": "<checkpoint ID>",
    "phase": "returned",
    "record": "public/docs/work.md",
    "sha256": "<hash of exact authoritative bytes>"
  },
  "disposition": "continue",
  "reason": "Plan recorded",
  "next_action": "Implement HELP-1 within the carried endpoint",
  "evidence": ["public/docs/plans/HELP-1.md"],
  "questions": []
}
```

For `await-decision`, questions include stable ID, text, context/options and
blocked work. `ANSWERS.json` contains question ID, answer, supplied source and
optional rationale. Reject unknown or duplicate IDs before launch against the
saved question set; the method resolves semantic ambiguity/conflict and records
answers, never the runner. Preserve answers until a valid associated checkpoint
acknowledges them; a failed process must not lose or silently consume an answer.
The JSON is an artifact association contract, not authentication or a task graph.

The method emits the result through a bridge only after a complete checkpoint
readback. The generic runner verifies schema, all identities, expected record path
and SHA-256 of current record bytes, then stores an immutable receipt and checkpoint
snapshot. No Markdown parsing in the generic runner. A zero exit without this
result fails; a nonzero exit with a valid-looking result still requires recovery.
An old result, a matching marker in another block, a changed record after return
or mismatched checkpoint association is not usable success.

### 3. Ownership and operational discovery

Store untracked operational data under the checkout-specific Git directory:
`git rev-parse --absolute-git-dir`, then `weforge/runs/<body-key>/`. Derive body-key
from canonical owning-record path plus body ID; register a single body ID for that
record and reject alternate aliases so callers cannot bypass exclusion by renaming
it. Serialize initial registration with a checkout-level registry lock; register
runtime participation durably before launching the first child. Symlink aliases
resolve to the same identity. Reject nonlocal Git directories
or unsupported lock semantics in preflight (including a two-process contention
probe before first execution); do not share live state across
worktrees/machines. Project guidance documents discovery by this command; no
absolute temporary path must be remembered. Prepared invocation explicitly carries
the resolved operational path even if the harness sanitizes environment variables.

Keep one permanent lock inode, immutable request/invocation files, append-only
attempt receipts, output logs, worker registry and atomically replaced operational
status. Private directories (0700) and files (0600) avoid unnecessary exposure of
supplied context. Do not copy credentials/config secrets into receipts. Do not
remove/recreate the lock file or treat its existence as a held lock. Use fsync of
files and containing directory for authoritative operational replacements; retain
incomplete temporaries for diagnosis, never read them as committed state.

A supervisor holds an exclusive `flock` for the whole active run segment. It
serializes launch, stop, registration and settlement through a local control
socket. A durable stop flag, written under a separate short control lock, is
checked in the same serialized launch reservation path; define launch as gate
release, so no gate is released after an acknowledged stop. Stop can be recorded
even if the supervisor is unreachable. Inspection opens existing files read-only
and never creates directories, locks, sockets, bytecode or repair state.

Before launch, persist a pending ownership barrier; start the child behind a pipe
gate; persist boot ID, PID, process start time and process group/session identity;
only then release it to exec. EOF before gate release exits without assignment
effects. Every launch remains supervised for its deadline even if the front-end
exits. Journal gaps, supervisor death or a lost registry never authorize another
coordinator merely because the kernel lock is now free: the next writer must
resolve the durable ownership barrier first. Unexpected observation errors are
`unknown`, not `exited`.

Use process groups for launched coordinators/workers, observe remaining members
and terminate with TERM then KILL within the grace. PID reuse must not target an
unrelated process; compare boot/start identity before signaling. Parent exit is
insufficient while a recorded group member survives. Register independently
launched workers before dispatch; reserve a pending worker ID before a native
launch, then attach its harness handle. A crash in this gap leaves unresolved
ownership. Managed external workers use `worker launch`, inherit remaining limits
and have their own supervised group. They may use harness conversation resume
for a fix round; outer coordinators always start fresh.

For native/remote handles whose lifecycle cannot be queried after parent exit,
retain an unresolved barrier. `worker settle` requires handle-specific terminal
status/evidence and records its provenance and observation limits. Parent exit,
no matching local PID, elapsed time, clean Git or a caller's bare "done" do not
settle that handle. No force-unlock command. Native work that cannot be terminated
by the adapter is not covered by process-group termination; document that limit,
retain the barrier and launch no affected work. Prefer managed workers when finite
termination is required. Unregistered escaped children and arbitrary external
writers are outside this participating protocol, not evidence of global safety.

Before any fresh coordinator (including reconciliation), finish or terminate
known managed workers and settle all affected registered handles. Pure local
ownership observation/cleanup does not invoke a model or repeat task effects.
An unresolved native handle blocks reconciliation that would write the same body;
inspection supplies its exact required terminal observation. Supervisor failure
cannot promise a final checkpoint or kill-proof watchdog; surviving handles and
uncertainty remain barriers until bounded observation resolves them.

Direct practice entry in a runtime-enabled checkout uses the same start surface
with one invocation and the requested practice as `entry`. An existing interactive
coordinator without the active invocation joins by handing off to that managed
entry before writes; it does not acquire a lock with a short-lived helper and
then continue unlocked. A managed coordinator verifies its live invocation via
the control socket and composes practices under that ownership. Read-only progress
does not take ownership. Explicit sequential mode remains available in checkouts
without runtime participation and retains WM-5's observation limits; it cannot
bypass a live or unresolved runtime owner in an enabled checkout.

### 4. Stop, continuation and recovery transitions

| Observation | Mechanical action |
|---|---|
| Valid `continue`, settled workers, remaining allowance | Fresh advance with unchanged scope/context |
| Valid `await-decision` | Stop; expose saved questions; accept answers only by ID on explicit resume |
| Valid `blocked` | Stop with exact prerequisite and next action |
| Valid `fulfilled` | Stop; preserve method verdict and evidence without independently claiming shipment |
| Failed process / invalid or absent associated result | Preserve outputs and prior checkpoint; settle ownership; allow one reconciliation within ordinary allowance |
| Reconciliation returns valid result | Apply disposition; another advance may follow within limits |
| Reconciliation has no usable result | Stop unresolved; never recursively reconcile |
| Stop, invocation timeout, total or count exhaustion | Terminate supported handles; no new advance or reconciliation |
| Live/unresolved worker or uncertain owner | No handoff; inspect/settle bounded ownership before affected work |

Persist a recovery-used flag on the failed attempt before launching reconciliation;
it survives runner restart. A later independently successful advance followed by a
new failure may receive its own single reconciliation, still bounded by total
allowance. Resume after failed reconciliation does not reset that flag or blindly
retry the original work. An explicit new run carries the unresolved facts into a
reconciliation-only assignment under newly supplied finite allowance.

A reconciliation assignment is generated from a fixed generic template: inspect
previous invocation, logs, checkpoint and effect evidence; repair/record observed
state through the method; return without retrying the original assignment or
performing new development/publication. The method decides whether another advance
is safe. If an external effect has no observable receipt/readback, return blocked
with the needed observation; never assume failure and repeat it. This template
carries all original exclusions and authority, and cannot expand the endpoint.

### 5. Method bridge and harness behavior

Add installed `references/runtime.md` and `runtime_bridge.py` beside the policy's
existing advance-state reference. The bridge validates the runtime-specific
current-advance block (explicit run/invocation/checkpoint IDs, phase and matching
completion marker), record readback and active invocation before submitting the result over the control
socket for supervisor-owned atomic persistence as `result.json`. The child does
not need write access to Git metadata. Preflight must probe the configured
harness permissions for reading context and reaching this socket; an inaccessible
protocol is an explicit unsupported configuration, never a reason to broaden it. It hashes exact bytes and includes evidence/questions.
Runtime mode adopts runner-issued invocation IDs; sequential mode keeps WM-5 IDs
and prose returns. Prepared and in-progress checkpoints remain required before
assignment effects and at consequential progress. An abandoned candidate, failed
rename/readback or incomplete block cannot produce a valid result. Retain necessary
review/check evidence in method memory before replacing a checkpoint; operational
logs are not the sole durable work record.

Both adapters implement the same small interface:
`preflight(execution) -> capabilities`,
`prepare(invocation) -> LaunchSpec(argv, stdin_bytes, cwd, env)`, and
`observe(events, returncode) -> HarnessObservation(session_id, reported_model,
errors, supported_worker_observations)`.
The runner owns process supervision; adapters describe native handle observation
and termination support. No method selection or development judgment in adapters.

Codex uses fresh `exec`, stdin prompt, JSON events and last-message capture, exact
model/effort and supplied sandbox/approval settings. Reuse
`resolve_plugin_skill.py` for required upstream skills and record explicit loading
while WM-4's workaround remains active; never edit/copy upstream into the package.
Claude uses fresh print mode with stream JSON/verbose output, stdin prompt, an
explicit fresh session ID, model/effort and supplied permission/tool settings.
Do not use outer `--resume`, `--continue`, fallback models or implicit permission
bypass. Reject runner-controlled flag conflicts and unsupported supplied settings.
Capture stdout and stderr incrementally without pipe deadlock; reserve separate
model-output files from the authoritative wire result. Limit overflow (10 MiB per
stream by default, finite configurable override) stops that invocation as an
operational limit, retaining captured bytes and uncertainty instead of exhausting
disk or launching recovery. Record exposed model/version info without fabricating
telemetry; a reported model mismatch stops continuation for caller resolution.

Permission denial, authentication/model failure or incompatible CLI capability
is a visible preflight/execution failure. Never fix it by expanding access or
substituting a backend. Local help is the initial reference; implementation must
probe real sessions before claiming support. Native structured-output options may
assist the model, but cannot replace bridge readback and runner association checks.

## Implementation tasks

Each task is a reviewable deliverable, not a separately releasable WM unit. Keep
interfaces above consistent and integrate all tasks before claiming WM-6 complete.

**Task state reconciled, 2026-09-16:** Tasks 1–3 are implemented. Their lists below
retain the original 2026-09-15 planning steps as historical instructions, not
outstanding actions; the unmaintained empty checkboxes have been removed. The
implementation record below preserves evidence and deviations. Task 4's checklist
records qualification and completed convergence.

### Task 1: Operational protocol, supervision and deterministic recovery

**Create:** `bin/weforge-run`, `runtime/__init__.py`, `runtime/cli.py`,
`runtime/protocol.py`, `runtime/state.py`, `runtime/ownership.py`,
`runtime/supervisor.py`, `runtime/README.md`, `runtime/checks/test_runtime.py`,
`runtime/checks/fixtures/child.py`.

**Interfaces:** Protocol validates requests/results; state persists identities,
allowances and receipts; ownership owns locks/handles; supervisor consumes a
`LaunchSpec` and returns exit/status observations. CLI composes these components.
Use a test adapter explicitly injected by tests, never a production arbitrary
plugin loader.

- Implement request/result validation and read-only inspection with focused
  unit tests for the actual malformed inputs and association failures above.
- Implement gated launch, lock/barrier ownership, stop serialization, worker
  launch/register/settle, durable limits and process-group cleanup. Test real
  subprocess behavior rather than mocking away the ownership mechanism.
- Implement the four dispositions and persisted one-reconciliation transition;
  use a fixture child that writes an observable append-only effect then exits
  before returning a receipt. Recovery reads that effect and returns without
  appending it again. Assert exactly one effect and exact launch counts.
- Exercise competing processes, aliases, parent/supervisor death, surviving
  workers, unknown native handles, stop/launch races, PID identity mismatch,
  journal/write fault injection and cold restart. A pending child must not execute
  before durable registration. Fault tests fail on unsafe behavior, not import errors.
- Run `python3 -m unittest discover -s runtime/checks -p 'test_*.py'`.
  Document guarantees and unsupported observations. Review/commit this deliverable.

### Task 2: Peer Codex and Claude lifecycle adapters

**Create:** `harnesses/codex/lifecycle.py`, `harnesses/claude/lifecycle.py`,
`harnesses/claude/README.md`, `runtime/checks/test_adapters.py`.
**Modify:** `harnesses/codex/README.md`, `runtime/cli.py`, `runtime/README.md`.
**Reuse:** Codex worker resolver and its existing check suite.

**Interfaces:** Both adapters implement `preflight`, `prepare`, `observe` above;
CLI uses their fixed mapping. Neither imports the method bridge.

- Build argv/stdin/output handling for both actual CLI help surfaces; test
  paths with spaces, invalid settings, exact model/permission preservation,
  fresh session identity, event errors and missing runtime telemetry.
- Connect adapter processes to Task 1 supervision and handle registration.
  State which native workers have supported status/termination and which remain
  unresolved. Qualify no lifecycle capability based solely on process exit.
- Run deterministic adapter/runtime tests and existing Codex resolver checks.
  Perform one bounded disposable source-local coordinator probe per CLI using
  explicitly supplied execution settings; retain failures without changing them.
- Record versions, argv without secrets, requested/exposed settings and
  limitations in adapter documentation. Review/commit both adapters together.

### Task 3: Connect method checkpoints, decisions and direct entry

**Create:**
`methodologies/superpowers/skills/weforge-superpowers/references/runtime.md`,
`methodologies/superpowers/skills/weforge-superpowers/references/runtime_bridge.py`,
`runtime/checks/test_method_boundary.py`.
**Modify:** policy `SKILL.md` and `references/advance-state.md`,
`methodologies/superpowers/skills/orchestrate/SKILL.md`,
`methodologies/superpowers/skills/progress/SKILL.md`,
`harnesses/codex/skills/codex-worker/SKILL.md`,
`methodologies/superpowers/README.md`, `README.md`,
`methodologies/superpowers/checks/check.py`,
`methodologies/superpowers/checks/README.md`.

**Interfaces:** Shared runtime reference explains discovery and entry for every
acting practice through the policy. Bridge consumes prepared invocation plus the
read-back method checkpoint and submits the version 1 result to the supervisor. Worker guidance
registers before launch when runtime-managed; standalone behavior stays valid.

- Implement bridge validation and result emission; exercise wrong block/marker,
  interrupted replacement, record changes, stale IDs, returned phase, questions
  and acknowledgement of supplied answers. Preserve last complete checkpoint and
  method evidence when a return cannot be emitted.
- Adapt advance/orchestrate to runner-issued IDs, bounded recovery and return
  to the runner. Keep explicit `--once` without runtime as one manual invocation.
  Adapt common policy entry so direct acting practices join the same ownership;
  composed practices reuse active ownership without spawning recursive coordinators.
- Extend progress to read-only operational discovery and exact commands after
  decision, stop, limit or unresolved handles. Ensure inspection does not import
  modules in a way that creates bytecode; entry uses `sys.dont_write_bytecode`.
- Update source usage and declared payload checks together. The eight skill
  names stay unchanged unless an actual new skill proves necessary; new supporting
  files belong to the existing policy payload and are checked for source discovery.
  Do not change Babbie's installer or call that payload installed.
- Run method checks plus runtime/boundary tests; inspect guidance through every
  direct practice's shared policy link and verify sequential first use still works.
  Review/commit the coupled boundary change.

### Task 4: Qualify complete source-local lifecycle and record acceptance

**Modify:** `runtime/README.md`, `methodologies/superpowers/checks/README.md`,
`methodologies/superpowers/references/verification.md`, `docs/roadmap.md`, this plan.
**Create:** `runtime/checks/qualification.md` (qualification method and artifact index;
live-model trials are not strictly reproducible).

- [x] Reuse WM-5 disposable TALLY fixtures and candidate payload snapshot recipe.
  Store content hashes, neutral requests, fixture source, complete outputs and
  assessment artifacts in a durable indexed evidence location. Keep assessment
  expectations out of coordinator prompts. Do not overwrite earlier run artifacts.
- [x] Run both Codex→Claude→Codex and Claude→Codex→Claude chains in independent
  checkouts via the runner. Across these chains each backend coordinates planning,
  implementation, verification and resume. Force bounded returns to make those
  advances inspectable; include same-checkout backend replacement through ordinary
  `resume --execution`, preserving endpoint and decisions.
- [x] Exercise a saved decision returned to an agent caller and answered by ID,
  actual CLI stop mid-invocation then fresh recovery, interrupted checkpoint return,
  direct-entry contention, a worker surviving parent exit and an unresolved native
  handle. Run lost-effect-receipt reconciliation in a disposable local target;
  verify actual effect readback, no blind repetition and no recovery after limits.
- [x] Fingerprint method records, Git index/refs and operational files before/after
  inspect/progress in success, decision, interruption, limit and ownership cases.
  Verify no creation or content mutation; ignore filesystem access-time changes.
- [x] Assess actual decisions/artifacts against the six acceptance conditions
  below. Reuse unchanged WM-5 judgment evidence with its limits; rerun changed
  runtime-boundary behavior. Record CLI versions, requested and exposed model /
  permission information, output paths, review provenance and unavailable checks.
- [x] Run both required check commands, `git diff --check`, and relative-link
  checks; obtain independent review of `1294667..72793e2` and record its findings
  and subsequent repairs. The 2026-09-16 record below preserves the evidence and
  qualifications; these are historical check runs, not fresh checks by planning.
- [x] Converge reviewed repairs and interactions through `8d8c3a7`, preserving
  applicable prior coverage and Codex qualification limits. Radicle patch
  `55b4694` is merged; integration at `8d8c3a7` is verified with 297 runtime tests,
  method and Codex harness checks, and a clean range whitespace check. Installation
  and delivery remain unperformed.

## Acceptance mapping and test rationale

| Selected acceptance | Evidence required |
|---|---|
| 1: state/process correctness | Task 1 real-process tests: fresh IDs, four dispositions, rejected envelope/association, interrupted writes, durable counts/deadlines, stop race and zero extra launch after exhaustion |
| 2: ownership including workers | Tasks 1–3 contention across adapters/direct entry; parent and supervisor death, surviving group, pending registration, unknown native handle, no unsafe handoff |
| 3: uncertain effects and bounded recovery | Task 1 deterministic observable-effect fixture, recovery success/failure/count assertions; Task 4 actual coordinator observes effect before any continuation |
| 4: actual peer CLI qualification | Task 4 reciprocal chains, stop/resume and saved decision; both backends coordinate every named lifecycle role with candidate payloads |
| 5: cold read-only inspection | Tasks 1/3/4 discovery and mutation fingerprints, accurate next action for every stopping reason; sequential first use without operational records |
| 6: checks and substantive review | Method and focused runtime suites, independent whole-change review, evidence in owning roadmap; implementation distinct from integration/delivery |

A small standard-library subprocess fixture is necessary because Markdown/link
checks cannot establish process exclusion, races, worker survival or timeout
behavior. Use pipes/events for synchronization and bounded test deadlines, not
sleep-based success assumptions. Inject clock/storage failures where deterministic;
retain real OS-process tests for enforced properties. No broad benchmark, release
matrix or extra framework is justified. Fake adapters establish mechanics only;
real CLIs and inspected decisions are required for behavioral qualification.

Required execution commands:

```sh
python3 -m unittest discover -s runtime/checks -p 'test_*.py'
python3 methodologies/superpowers/checks/check.py
git diff --check
```

Babbie's `tests/run` is not applicable without consumer changes. Authentication,
model access or lifecycle capability failures leave the affected acceptance
condition incomplete, with the exact missing input/observation recorded; they
must not be described as passed. Installed runtime discovery and full multi-unit
lifecycle delivery remain WM-7; installed skill discovery and skills delivery are
WM-8 under the 2026-09-16 sequence.

## Historical planning self-review and handoff, 2026-09-15

The six acceptance conditions map to concrete tasks/checks. Required outcomes are
separate from language/layout/defaults and Linux mechanism choices. Runner,
adapter and method ownership remain distinct; direct entry and uncertain workers
share the same exclusion boundary. Stop/exhaustion outrank recovery, and recovery
cannot retry unknown effects. No task implements WM-7. Interfaces and failure
transitions are specified without prewriting the implementation.

At that planning checkpoint no model trials, runner implementation, installation
or runtime qualification had occurred. The then-next action was
`$orchestrate WM-6` (Codex) or `/orchestrate WM-6` (Claude). Implementation and
review subsequently superseded that handoff as recorded below; retain the valid
WM-5 evidence and authorization.

## Implementation record, 2026-09-16

All four tasks are integrated into `main` at `8d8c3a7`. Reconciliation began at
`e9c1027`, then 33 commits above local and Radicle-tracking `main:1294667`.
Task 4 recorded 20 coordinator invocations through `weforge-run`
across seven disposable checkouts with Codex 0.154.0 and Claude Code 2.1.273.
Both backends coordinated planning, implementation, verification, resume and
reconciliation across manually segmented chains, with backend replacement through
`resume --execution` and saved questions answered in each direction. The method
and artifact index are in [qualification notes](../../runtime/checks/qualification.md),
and the trial record is in
[verification evidence](../../methodologies/superpowers/references/verification.md).
These are prior qualification observations, not newly executed trials.

The initial implementation checkpoint at `72793e2` recorded acceptance conditions
1–5 as met and whole-branch review as outstanding. That statement is historical.
An independent read-only review of `1294667..72793e2` (25 commits, 41 files) then
returned **ready to merge with fixes**, with no Critical and five Important
findings. The local report `.superpowers/sdd/WM-6/final-review.md` identifies its
range but does not record the reviewer's model/session provenance. The durable
[roadmap summary](../roadmap.md#wm-6-implementation-checkpoint-2026-09-16)
preserves the verdict, findings, dispositions and limits without requiring that
ignored local file.

The fix wave through `6d29e0f` added question validation and fence-aware scanning,
corrected stale inspection after handle settlement, repaired front-end SIGINT
handling, clarified fixed-assignment continuation and corrected evidence/guard
claims. Its report records 297 passing runtime tests (289 before the wave),
method/harness checks and `git diff --check`. Source and covering tests are
present. Later documentation commits `5bef123` and `e9c1027` qualified the socket
remedy evidence and described the live-trial method; the socket account is
further corrected below. A read-only Opus subagent (`ae5ea9d324781f6cd`) re-reviewed
`72793e2..6d29e0f`: “All items addressed
or correctly refused, no new Critical/Important breakage. This branch is ready
for integration.” Only the controller's summary in the untracked `progress.md`
survives; the roadmap preserves that provenance and its four Minor findings.
Preparation repairs above `802fa9e` are committed as `e5aeadb` (code/tests) and
`cb66177` (record). A read-only Opus subagent reviewed `6d29e0f..cb66177` and
returned **ready with fixes**: one Important finding on socket evidence and Minor
record/check findings. The roadmap preserves its passing checks (including 297
runtime tests) and guard/parser mutation evidence. The resulting repairs correct
the evidence and status, name missing bridge commands in assertions, and document
the AST guard's static-only coverage in `169c406` and `8d8c3a7`. Scoped Opus
re-review of `cb66177..8d8c3a7` returned **ready to merge**; two optional Minors
were accepted, as recorded in the roadmap. Radicle patch `55b4694` published the
38-commit contribution and reads back as merged at `8d8c3a7`. Fresh checks on the
integrated target passed (297 runtime tests, 59.4s; method and Codex harness
checks), and the integrated range's `git diff --check` was clean. Installation
and delivery remain unperformed. The third Ctrl-C window remains deferred.

Preserved qualifications and dispositions:

- Codex runtime returns remain qualified only under `danger-full-access`.
  Older workspace-write `EPERM`/`BIND-FAILED` lines were model-reported only;
  executed commands covered file writes and a path-too-long failure. The initial
  review, fix wave and re-review drew broader conclusions from those reports;
  empty listener logs and an absent socket do not corroborate execution. The new
  indexed probe captures argv and an executed AF_UNIX bind refusal inside the
  writable workspace, establishing that bind refusal is not merely a Git-dir
  location issue. It does not test connect to an externally bound socket.
  Network-access and full-access clients executed and connected, but the proposed
  `network_access` remedy lacks captured invoking argv/config. Connect refusal,
  its cause and whether relocation helps remain unsettled. WM-7 must capture
  argv/config and executed bind/connect events with and without `network_access`,
  including a relocated path and an external listener. No permission capability
  or socket relocation is added in WM-6.
- Accepted question fields are now documented and locally validated; stale
  `inspect` next-action handling is repaired under a covering test. These are
  no longer outstanding implementation findings.
- Automatic continuation retains the same assignment and return condition.
  Qualification used explicit segmented requests, not automatic multi-stage
  progress. Guidance now states the limit; redesign is deferred.
- A real coordinator did not return `blocked`; live front-end death with a
  surviving supervisor and failed reconciliation were not isolated. The
  transient `ProcessLookupError` remains unexplained, and the deferred runtime
  findings remain enumerated in the roadmap. No new platform qualification,
  Babbie check, pin update or installation is claimed here.

Subsequent state, 2026-09-16: [WM-8's revised skills](WM-8.md) are delivered.
The subsequent `$scope WM-7` request selected the remaining installed lifecycle
in the [owning roadmap](../roadmap.md#selected-unit-wm-7--installed-objective-lifecycle).
Next: **`$plan-work WM-7`** (Codex) or **`/plan-work WM-7`** (Claude).
WM-6's qualification limits and deferred findings above remain planning inputs.
