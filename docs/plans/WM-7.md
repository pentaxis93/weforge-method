# WM-7: Installed objective lifecycle implementation plan

> **Implementation entry:** Codex `$orchestrate WM-7` or Claude
> `/orchestrate WM-7`. Compose the applicable Superpowers execution practice under
> `weforge-superpowers`; read this plan and its linked selection first. Planning
> does not authorize installation or turn unit implementation into shipping.

**Goal:** Deliver a pinned, usable WeForge runtime to Babbie/Orca and qualify
fresh Codex and Claude coordinators advancing a multi-unit objective to verified
shipping, including same-checkout model and harness replacement.

**Architecture:** Keep the version 1 runner request and result interfaces. A
reusable method entry selects one unfinished advance from the owning record on
each invocation under an unchanged objective assignment. Babbie installs the
relocatable Python distribution at its source revision alongside the existing
skill placement and exposes its executable through the existing profile PATH.

**Tech stack:** Python 3.11+ standard library, existing JSON protocol, Linux local
filesystem/process enforcement, native Codex/Claude CLIs, Markdown skills, existing
unittest/process fixtures and Babbie's contract suite.

**Spec:** [Unified design](../designs/weforge-method.md) and
[WM-7 selection](../roadmap.md#selected-unit-wm-7--installed-objective-lifecycle).
The [roadmap](../roadmap.md) owns cross-repository state and authority.

**Status, 2026-09-16:** Tasks 1–3 and Task 4's delivery/qualification method are
implemented and reviewed on `workflow` (`f03c25f..065e377`) and Babbie
`wm7-runtime` (`5fb057c..b1fc8cf`), unintegrated. Task 4's live placement,
installed discovery, fixture journey and installed gap trials remain. The
[roadmap checkpoint](../roadmap.md#wm-7-implementation-checkpoint-2026-09-16)
owns evidence, limits and the next action.

## Requirements, baseline and simpler choices

The selection's consumer, demonstration, five acceptance conditions and exclusions
apply in full. Required contracts are: method-owned judgment; unchanged supplied
endpoint, constraints and execution settings; finite advances; stop and bounded
recovery; participating-owner exclusion; durable decisions and evidence; both
backends' complete lifecycle; independently accepted source and consumer;
installed payload readback, preservation and idempotence. Linux-only enforcement,
unavailable Codex served-model telemetry and ambient-configuration qualifications
remain explicit. No scheduler, new workflow language, global ownership promise,
non-Linux matrix, token budget, upstream fork or unrelated Babbie operations.

Observed source is clean `workflow` at `2933fbb`; local main remains `ca4ed32`.
WM-6 `8d8c3a7` and WM-8 source `8de3df2` are ancestors. Babbie's clean
`/var/home/core/src/pentaxis93-babbie-ops` is `5fb057c`, with that WM-8 pin. The vendored checkout itself is clean at `8de3df2`;
`git submodule status` prefixes it with `-` because local submodule registration
is absent. Reconcile registration with the existing documented initialization
recipe before consumer placement; do not confuse it with missing source bytes.
WM-8 delivery receipts are retained, not freshly requalified here. No runtime
participation directory or unfinished advance exists in this worktree; no known
conflicting handle was supplied. Missing global visibility is not exclusion.

Source inspection establishes:

- `runtime/supervisor.py` prepares subsequent advances from the same request;
  `runtime/cli.py` already accepts execution-only changes on resume. Neither needs
  to parse `next_action`, the roadmap or a stage graph.
- `orchestrate` already selects one useful unfinished advance. Its runtime
  documentation currently recommends a new request per stage; that recommendation
  needs a qualified reusable objective entry, while fixed direct assignments retain
  their existing bounds.
- `bin/weforge-run` uses its real path to import adjacent `runtime/` and disables
  bytecode. The CLI imports both lifecycle modules; Codex resolves upstream through
  `harnesses/codex/skills/codex-worker/resolve_plugin_skill.py`.
- Babbie's `HostManager.place_skills()` in
  `recipes/orca/p93_orca/operations.py` verifies a clean, initialized, stage-0
  gitlink and tracked regular payloads before writing declared skill trees. Its
  `host skills` CLI and normal host installation both call it. The mounted
  controller profile and existing `.local/bin` PATH support runtime placement
  without activation, image rebuild or restart.

Selected mechanisms below are revisable, not additional binding requirements.
Prefer the existing method selection algorithm over new assignment fields;
a static runtime file manifest over a package manager; revision directories over
in-place replacement of modules used by running supervisors; existing checks over
a new qualification framework. Reassess the recorded refactor suggestions below
against concrete risk instead of treating backlog size as implementation scope.

## Task 1: Repair the runtime boundaries before extending its use

**Files:** `runtime/state.py`, `runtime/supervisor.py`, `runtime/cli.py`,
`bin/weforge-run`, policy `references/runtime_bridge.py`; existing
`runtime/checks/test_records.py`, `test_cold.py`, `test_supervisor.py`,
`test_runtime.py`, `test_method_boundary.py`, and the relevant process fixtures.
Paths to policy references are under
`methodologies/superpowers/skills/weforge-superpowers/` throughout this plan.

**Interface:** Preserve version 1 documents, command arguments, exit meanings,
body identity, recovery accounting and adapter `preflight/prepare/observe` methods.
Repair implementation defects without adding authority or recovery attempts.

- [ ] Reproduce each behavioral defect with the existing fixture most directly
  exercising it; confirm failures reach the defective operation, not an import
  or environmental setup failure. Apply the following dispositions first.

| Deferred finding | Required disposition and focused verification |
|---|---|
| Failed carry append leaves half-built run | Stage initial run files in an owned nonauthoritative sibling directory; publish only after request, status and carry are complete, then update the current pointer. Preserve the old current run on failure. Inject carry failure and interruption before publication; discovery must not offer an incomplete run as resumable or lose the old unresolved attempt. Retain failed staging material as diagnostic temporary state. |
| `list_runs` misattributes `is_dir` errors | Separate directory and request-file observations so the error names the path actually probed; inject each OSError and assert its path. |
| `list_temporaries` totality lacks CLI check | Extend the existing cold/CLI case to assert exit 5, machine-readable reason and no mutation when scanning is unreadable. |
| Near-zero allowance can launch | Include elapsed segment/setup time when assessing remaining allowance, recheck under launch serialization before reservation and before releasing the gate, and decline an exhausted launch. Do not invent a minimum useful model duration: a still-positive budget is allowed, but setup cannot create extra execution time. Test time consumed during adapter preparation and between reservation and gate release; preserve one charge/receipt and recovery accounting. |
| Socket-start failure skips remainder charge | Put server startup inside the accounting cleanup boundary; charge elapsed setup even when startup fails, close partial resources, launch nothing and preserve an inspectable failure. Inject server-start failure and inspect the journal. |
| Third Ctrl-C and fork-to-handler gap | Own interrupt handling across the CLI launch and result-emission lifetime, installed before fork. Protect fork/setup with signal masking where needed, restore embedding callers' previous state only after their operation completes, and let the executable exit boundary finish its documented detached result. Signal subprocess fixtures at pre-fork, post-fork and result emission, including repeated SIGINT; assert no traceback/escaped exit contract, exact stop command and surviving supervisor ownership. |
| Missing abandoned-candidate notes on record/question refusal | Add the existing diagnostic note to these bridge refusal paths without reading a candidate as authority or writing the owning record; preserve primary error and exit code even if listing candidates fails. Cover both paths in the existing boundary tests. |
| `supervisor.py` / `cli.py` broad split | Decline a wholesale split: installation and method progression do not require it. Extract only a narrow launch/signal-lifetime helper if needed for the signal repair, with ownership and accounting behavior covered above; do not move unrelated cold inspection or adapter code. |
| Duplicate `try_lock` in two tests | Leave local test helpers: no changed behavior or independent lifecycle risk warrants a new fixture library. |
| Duplicated adapter permission validation | Leave backend-local validation: exact backend flags differ, and consolidation is unnecessary for delivery. A concrete new permission setting stays in the affected backend. |
| Unattributed transient `ProcessLookupError` | Run existing runtime suite serially and retain any failing test and traceback. No speculative retry or swallowed exception; if reproduced, diagnose its operation and add a focused regression before qualification. Historical non-reproduction remains a limit. |

- [ ] Run focused tests after each repair, then the complete runtime and method
  suites. Inspect failure ordering, accounting, unchanged direct entry, cold
  discovery and unresolved-worker behavior together before the next task.
  Commit the coherent runtime repairs with their evidence.

## Task 2: Make a reusable method advance and qualify execution settings

**Files:** `methodologies/superpowers/skills/orchestrate/SKILL.md`, policy
`references/runtime.md` and `references/advance-state.md`, `runtime/README.md`,
`runtime/checks/qualification.md`, `methodologies/superpowers/checks/README.md`,
`methodologies/superpowers/references/verification.md`; only if probes warrant it,
`harnesses/codex/lifecycle.py`, its README and `runtime/checks/test_adapters.py`.

**Interface and changed flow:** Use the existing request `entry.text` to load the
installed policy and invoke `orchestrate --once`, with readable installed context
paths in `entry.files`. `assignment.work` means advance the accepted objective by
one useful unfinished step within supplied scope; `return_condition` means one
such bounded advance checkpointed, or an earlier decision/blocker/endpoint.
The immutable assignment is intentionally reusable. The method records the
concrete selected unit, practice and local return condition in each checkpoint;
this narrows work within the request, not its authority. The runner still repeats
request bytes and interprets only the returned disposition.

- [ ] Document one complete version 1 objective request example in the existing
  runtime reference, using fields verified against `protocol.validate_request`.
  Distinguish request-level reusable bounds from the concrete advance chosen on
  each fresh invocation. Always reconcile the latest owning record first.
- [ ] Define `continue` as a completed local advance with authorized unfinished
  objective work; `fulfilled` requires the supplied objective endpoint. An
  already-completed fixed direct assignment returns fulfillment of that assignment,
  not a repeated `continue`. Planning-only/direct entries keep their narrower
  endpoint; no generic entry may override `attempt_kind: reconcile` or repeat
  the failed assignment during recovery. Saved questions and blockers stop normally.
- [ ] Replace the blanket new-request-per-stage guidance with these two supported
  patterns. Preserve fixed-assignment runner semantics and the historical WM-6
  repeated-condition observation. Add no schema field, roadmap parser, hidden
  `next_action` channel or recursive coordinator. Retain manual sequential use
  when no runtime records exist.
- [ ] Perform the required executed Codex permission re-probe in disposable
  checkouts: workspace-write with network access explicitly false and true,
  both current Git-dir and short relocated workspace socket paths. For each,
  execute and capture socket creation, bind and connect separately, including
  connecting to an externally bound listener with a known response. Capture
  literal argv/config, CLI version, command events, stderr and listener readback;
  distinguish path-length, bind, connect and invocation-file access failures.
  A reported refusal without an executed command is inconclusive.
- [ ] Supported baseline is explicitly supplied Codex `danger-full-access` with
  approval `never`, and Claude's previously qualified explicit settings. Reprobe
  those settings against current CLIs and record exact values and ambient effects.
  Workspace-write is not an acceptance prerequisite: qualify its observed limits.
  If the executed network-access setting enables the complete bridge preflight
  and return, add a strict optional boolean `network_access` permission to the
  Codex adapter, passed as `sandbox_workspace_write.network_access` unchanged;
  cover true, false, omitted and invalid values. Otherwise retain explicit
  unsupported status with evidence. Do not relocate operational state, add a
  transport or broaden any supplied permissions as an inferred remedy.
- [ ] Run the existing adapter/method tests for changed surfaces and validate the
  documented request against the actual parser. Qualification remains behavior
  evidence, not a parser test. Commit method changes and probe findings together.

## Task 3: Install the complete pinned distribution through Babbie

**Method files:** new `runtime/distribution.json` (explicit list of regular
runtime payload paths); `runtime/README.md`; extend existing
`runtime/checks/test_runtime.py` for relocated installed execution and
`methodologies/superpowers/checks/check.py` for manifest integrity if appropriate.

**Babbie files:** `recipes/orca/p93_orca/operations.py`,
`recipes/orca/p93_orca/cli.py`, `tests/test_orca_contract.py`,
`recipes/orca/README.md`, `CHANGELOG.md`, `vendor/weforge-method` gitlink.
Use Babbie's instructions and isolated checkout at implementation time.

**Payload:** List `bin/weforge-run`, all production `runtime/*.py`, both
`harnesses/{codex,claude}/lifecycle.py`, Codex's resolver at its existing relative
path, the runtime README and manifest. Retain any package initialization files
actually required by these imports. Tests and qualification artifacts stay in
source. Install declared skill payloads by the existing manifests; also retain
those same skill trees and manifests inside the revision distribution so runtime
entry/bridge paths can be pinned for an active run. Upstream remains independently
installed and resolved, never copied into this payload.

**Placement:** `<controller-profile>/.local/share/weforge-method/<source-sha>/`
mirrors these source-relative paths. Expose `.local/bin/weforge-run` with an owned
relative symlink to the revision's `bin/weforge-run`. The script already resolves
its real distribution root. The existing container PATH exposes this command to
both harnesses. Retain old revision directories so active runs and prepared
context paths remain valid; automatic garbage collection is excluded.

- [ ] Add `HostManager.place_method()` and `host method --json` as the complete
  runtime-plus-skills operation. Reuse the existing pin and skill-source validation
  in small private helpers, preserving `host skills` as skills-only. Change normal
  host installation to call the complete operation. Validate every source and
  destination before mutation; reject unsafe/duplicate manifest paths, symlinks,
  untracked/missing payloads, dirty/mismatched pins and unexpected command ownership.
- [ ] Stage a complete revision tree in a sibling temporary, preserving Git file
  executable modes and private directory modes; verify before rename. Reusing an
  existing revision requires exact bytes/modes, otherwise fail with its path and
  recovery action instead of rewriting a distribution active processes may use.
  After payload placement, place compatible profile skills, then atomically switch
  the owned executable symlink. Do not claim a cross-file transaction: on partial
  failure report installed revision, command target and skill state for readback.
  A symlink belonging to another program or a preexisting unowned executable is
  a conflict, not authorization to overwrite it.
- [ ] JSON returns source revision, distribution path, command path, skills and
  aggregate `changed`. Repeating complete placement must return `changed: false`.
  Use a placement lock shared with skill placement for this consumer operation;
  it does not replace runtime body ownership or exclude arbitrary external writers.
- [ ] Extend Babbie's existing contract fixtures for success, repeat placement,
  pin/manifest refusals, executable and regular modes, command conflicts, partial
  placement readback/retry, unchanged unrelated skills/plugins and retained old
  revisions. Run installed `--help` and read-only `inspect` from an unrelated
  working directory without source/global PYTHONPATH, checking both adapters and
  the resolver import from the copied distribution. Do not launch live models
  from Babbie's source suite.
- [ ] Run Babbie's `tests/run -q`, relevant method/runtime tests and diff checks.
  Record the source/consumer ranges together in the owning roadmap. Source
  acceptance and integration precede the final consumer pin; candidate-pin tests
  during implementation do not claim an accepted release.

## Task 4: Qualify the installed lifecycle and deliver with separate receipts

**Files:** `docs/delivery.md`, `runtime/checks/qualification.md`,
`methodologies/superpowers/references/verification.md`, `docs/roadmap.md` and
Babbie's `recipes/orca/README.md`. Reuse their evidence indexing and artifact
format; no standing test runner, score system or model/platform matrix.

- [ ] Extend delivery instructions to run `host method --json` through Babbie's
  documented host access, after independent source and consumer acceptance and
  integration. Verify the selected source on both integrated targets. Read back
  installed bytes/modes, executable real path, compatible skills and repeat
  placement; fingerprint unrelated/upstream files and controller identity before
  and after. Do not activate or rebuild the controller.
- [ ] Start fresh sessions to discover installed skills and executable, load the
  policy and upstream skill in each harness using the supported native/explicit
  resolver path, and exercise installed execution independent of a source checkout.
  Record requested models as supplied; only report served models when exposed.
- [ ] Use one disposable Git checkout containing a tiny text-report utility and
  two independently useful units: U1 emits a report from a supplied text fixture;
  U2 adds an optional summary count. Each unit has its own demonstrable output,
  focused check and plan. The concrete shipping target is a separate local
  directory receiving the reviewed release artifact with hash readback. Fixture
  instructions explicitly authorize local commits, review, integration to its
  main branch and that target only; no actual project deployment is delegated.
- [ ] Begin one reusable objective request through the installed runner. Codex
  coordinates U1 planning, implementation, verification/review and local integration.
  At the recorded inter-unit decision pause, resume the same run and checkout
  with Claude via existing `resume --execution`, supplying the saved answer by
  ID. Claude coordinates U2 planning, implementation, verification/review and
  integration. Both must demonstrate cold resume: pause Codex once at a meaningful
  saved fixture decision before finishing U1, then continue; after the harness
  switch, Claude resumes again at the delivery decision with a different explicitly
  supplied available Claude model and completes shipping. These intentional
  decision pauses test real preserved decisions, not manual rewriting of stages.
  Every ordinary `continue` uses the same objective assignment and advances
  unfinished work. Use finite limits sized for this small journey; any new run
  after exhaustion preserves the endpoint and reports consumed allowance honestly.
- [ ] Record each invocation's concrete advance, request hash, context/decision
  carry-forward, output demonstration, check and independent review evidence,
  integration commit and target hash. Verify neither U1 effects nor completed
  delivery are repeated after model/harness replacement. Both backends must have
  planning, execution, verification and resume evidence; one successful backend
  cannot substitute for the other. Independent review of the fixture contributions
  and substantive assessment of the lifecycle trace are required, with provenance.
- [ ] Close the three WM-6 real-coordinator gaps with focused installed trials:
  an observable missing prerequisite produces `blocked` without another launch;
  kill only a waiting front-end during a harmless coordinator advance and verify
  the supervisor retains ownership and later inspectable return; force one failed
  advance and then one unsuccessful reconciliation and verify exit 5/no recursive
  recovery. Reuse existing mechanical tests for stop and workers. Include an
  externally completed fixture delivery with a lost return receipt: reconciliation
  inspects target bytes and records the effect, never blindly copies again.
  Use disposable bodies and bounded processes, and save exact handles before
  signals. If a required behavior fails, repair and requalify affected coverage;
  unresolved environmental limits are explicit and cannot count as a pass.
- [ ] After settled implementation and substantive independent review, integrate
  source and consumer under the applicable converge authority, and execute live
  placement/qualification only within supplied delivery authority. Save separate
  source acceptance, consumer pin/integration, installed distribution and fixture
  shipping receipts. Re-run changed-contribution checks on integrated targets.
  A failed host readback or lifecycle demonstration leaves WM-7 incomplete even
  when source is integrated. Inspect uncertain target effects before any retry.

## Acceptance and handoff

Selection acceptance 1 maps to Tasks 3–4; acceptance 2 to Tasks 2 and 4;
acceptance 3 to Tasks 1 and 4; acceptance 4 to Tasks 2 and 4; acceptance 5 spans
all tasks and final review. No selection change or consequential intent decision
is needed. Supported permission claims depend on executed qualification, not
planning assumptions. Source-local success cannot satisfy installed acceptance.

Implementation order is runtime repairs → reusable entry and permission evidence
→ distribution/consumer → installed lifecycle and delivery. Tasks describe the
complete unit, but each invocation honors its own return condition. In particular,
`$orchestrate WM-7` implements and verifies the unit contribution; integration and
live delivery remain distinct stages governed by their supplied authority.

Planning self-review checked the required outcome/constraint mapping, failure
paths, concrete files and interfaces, retained evidence and simpler alternatives.
No implementation or new tests were drafted or run during planning. Fresh baseline
check results and qualification limits are recorded in the owning roadmap.

**Next action:** Claude `/converge WM-7` or Codex `$converge WM-7`.
