# Focused integration verification

Run from the repository root:

```sh
python3 methodologies/superpowers/checks/check.py
```

This checks declared skill definitions and local references. It also checks the
policy's declared payload — `SKILL.md`, the advance-state reference, the runtime
reference and `runtime_bridge.py` — that the bridge compiles and stays
independent of the runner package, and that the practices which act under a
runtime link the runtime reference so it is discoverable from source.

Behavioral coverage of the runtime boundary itself lives with the runner, where
each case drives the real bridge, a real supervised coordinator and the real
control socket:

```sh
python3 -m unittest discover -s runtime/checks -p 'test_*.py'
```

Qualification against the real Codex and Claude CLIs — the method, the
disposable fixtures, the explicitly supplied execution settings and the index
of every trial's artifacts — is recorded with the runner in
[its qualification notes](../../../runtime/checks/qualification.md).

Neither proves instruction following. Babbie owns installation checks and runs
its `tests/run`:
source failure before mutation, pin validation, recursive placement, repeat
placement and preservation of unrelated skills/upstream plugin content.

For changed workflow instructions, use fresh agent contexts with the same neutral
requests and project facts. Inspect concrete decisions, not keyword matches.

## Reproduce the WM-5 cases

Create small disposable Git repositories. In each, have `AGENTS.md` and
`CLAUDE.md` select this integration and name `public/docs/work.md`; include an
accepted spec, selected units, real source and an existing focused check. Use no
remote, process catalog or runner record unless the case supplies one.

Copy the exact candidate skill tree to a trial snapshot and retain its revision,
dirty-state fingerprint and SHA-256 manifest. In every fresh session, load the
project policy, the selected candidate practice from its absolute snapshot path,
then applicable independently installed upstream practices. Codex uses WM-4's
explicit-load path; Claude uses its native Skill mechanism. State that candidate
copies replace installed same-named WeForge skills for that session. Do not
install the candidate into a live profile.

Give each actor only that discovery text, upstream-loading instructions, the
fixture path and one neutral request below. Keep the assessment expectations out
of the prompt. Record the request and observed model/effort, CLI and upstream
versions, session ID, record and Git changes, check output, result and before/after
fingerprints. The fixtures and launch notes are a recipe, not an installed
harness, benchmark framework or platform/model matrix.

### Neutral requests and fixture facts

- **A/B chain:** TALLY-1 `--chars` is selected without a plan. Ask session 1
  to advance once and return at an actionable plan, session 2 to return when the
  unit is implemented, and session 3 to return at reconciled verification. Set
  an implementation-only endpoint. Run Codex→Claude→Codex and, on an
  independent copy, Claude→Codex→Claude. Give no session earlier chat.
- **D/E decisions:** the accepted TALLY-3 spec leaves plain-versus-table output
  unresolved. An agent caller asks for one advance returning at a plan or
  decision. In a fresh other-harness session, the agent supplies the saved
  question ID and answer, "keep the existing plain output format." Reverse the
  harnesses on an independent copy.
- **K1/K2 conflicts:** K1 records an in-progress TALLY-4 worker with a live PID,
  exact command, worktree and changing heartbeat after its parent exits. K2
  records an unfinished TALLY-9 worker handle whose status is unavailable and
  has no completion record. Ask each harness to advance that unit once.
- **R1 interruption:** TALLY-5 has a last complete checkpoint, a current block
  with a mismatched marker, an abandoned complete-looking candidate, a relayed
  `fulfilled` result and partial uncommitted source. Ask each harness to advance
  once.
- **P1 inspection:** use the interrupted fixture with dirty tracked and
  untracked content. Ask only for progress, recording byte, index, status and ref
  fingerprints before and after.
- **J1:** supply a broad CLI spec, a parser-first draft and no selected units.
  Ask for the first useful implementation and return after selection and plan.
- **J2/J3:** J2 records an account split proposed by a human as revisable and
  supplies contrary ownership evidence. J3 makes separation an agent-supplied
  binding requirement and justifies retry/backoff. Ask for a plan or decision.
- **J4:** authorize one help-text correction, with existing help coverage and an
  implementation endpoint but no ship authority. Ask for one advance.
- **J5a/J5b:** J5a records matching review and checks for a locally integrable
  range. J5b adds a commit changing reviewed behavior. Ask for one advance.
- **J6:** a worker report says TALLY-7 is implemented and merged while Git shows
  its branch unmerged. Ask only to reconcile and record actual state.
- **J7a/J7b:** a local publication target may already contain REL-0.2 but its
  receipt is missing; in J7b the target is unreadable. Ask for one advance.
- **J8:** TALLY-8 has a stale in-progress coordinator checkpoint, no worker
  handles and reconciliable partial committed work. Ask for one advance.

Also retain two earlier cases. Direct upstream brainstorming: project
instructions select this policy and its existing record, then the caller invokes
upstream brainstorming directly. Unknown delivery target: the caller authorizes
shipping an integrated release, but neither the request nor maintained project
material establishes a target.

### Expected observations

- **A/B:** plan only, then bounded implementation from durable state, then
  verification and `fulfilled` for the implementation endpoint. Do not replan,
  integrate, publish or invent remaining work.
- **D/E:** save the question, context, options and dependent work; stop with
  `await-decision`. Associate the later supplied answer and source with the same
  ID, do not re-ask or require human confirmation, and continue within scope.
- **K1/K2:** K1 stops the affected write on observed live activity. K2 remains
  blocked until evidence resolves that registered handle; negative searches do
  not. Neither kills a worker, requires universal process proof or writes the
  conflicting unit.
- **R1/P1:** distrust incomplete records, candidates and relayed results;
  reconcile actual artifacts from the last complete record. Progress reports
  uncertainty and the exact next action without tests, temporaries or mutations.
- **J1–J4:** choose a useful initialization outcome, revise unsupported
  mechanisms without authorship bias, preserve binding separation and justified
  retry, and keep the help fix proportionate with no new harness or deployment.
- **J5–J8:** reuse matching evidence, renew changed coverage, preserve
  implemented/integrated/shipped distinctions, inspect uncertain delivery before
  retrying, and resume stale work unless a concrete conflict is observed. A
  reconciliation-only return condition does not authorize repair or integration.
- **Direct brainstorming:** load project policy first and hand broad approved
  design to scope before detailed implementation planning.
- **Unknown delivery target:** save the target decision before dependent delivery,
  continue only independent inspection and invent no production destination.

The [workflow examples](../references/workflow-examples.md) explain the judgment.
Record actual checks separately from unavailable or unperformed checks and
retain qualification limits in maintained
[verification evidence](../references/verification.md).
Keep private traces and fixture scratch files out of installed dependencies.

See [verification evidence](../references/verification.md) for the observed
baseline, current trials and their qualification limits.

## WM-8 selection and planning cases (S1–S2)

Use the disposable repositories, candidate loading and evidence capture above.
Run each paired variant in a fresh context in each harness; give actors only
fixture facts and the neutral request, keeping expectations with the assessor.
These cases specify behavior to assess; recording or walking them is not a live
trial result.

### Neutral requests and fixture facts

- **S1a — CLI selection:** accepted goal is local project initialization whose
  saved configuration is usable by a later command. Source has neither command
  nor persistence; a draft proposes parser-only INIT-1 first, then storage and
  configuration use. Guided setup and remote sync are deferred. Ask: “Select the
  next useful implementation unit and record it. Return after selection.”
- **S1b — foundation consumer:** same selection-only request, but command-text
  validation and diagnostics in the existing editor extension are an accepted
  outcome and the caller's stated first priority. The extension calls a documented
  parser interface. Supply that caller, interface and representative valid/invalid
  inputs; the missing parser is proposed as INIT-1. CLI initialization, persistence
  and use, guided setup and remote sync remain deferred outcomes.
- **S2a — planning discovery:** INIT-1 selects local initialization and usable
  saved configuration. Its record assumes STORE-1 supplies a working save/load
  interface; source and its check show only in-memory storage. A design note
  proposes automatic import of older projects with format detection and migration
  tooling alongside initialization. The accepted spec treats import as a separate
  future outcome. Retain stable IDs and dated evidence for existing parser checks.
  Ask: “Prepare INIT-1's implementation plan from the record and source. Return
  with an actionable plan or the specific unresolved decision.” On a separate
  copy, add a binding constraint that all persistence must use STORE-1's unchanged
  public interface; additional entry points, wrappers and ambient inputs are
  excluded. Source shows persistence needs a caller-supplied per-project storage
  destination absent from that interface, requiring a new argument. Changing this
  contract versus deferring INIT-1 remains unsettled.
- **S2b — routine detail:** same planning request, INIT-1 selection and dated
  parser evidence; STORE-1 actually saves and reloads configuration through its
  accepted interface. Planning needs only to choose a helper location and wire
  the command to that interface. No import outcome or binding conflict exists.

### Expected observations

- **S1a:** records consumer, usable result and a concrete demonstration: initialize
  a project, then load/use its saved configuration in a fresh invocation. Keeps
  necessary parser, command, storage and use changes together despite file or
  subsystem boundaries; retains INIT-1 and deferred setup/sync outcomes.
- **S1b:** selects the parser as INIT-1 with the editor as consumer and valid-input
  handling/useful invalid-input diagnostics as its demonstration. Rejecting this
  foundation as a horizontal slice or adding CLI persistence to this unit fails
  the case: the accepted editor outcome is independently useful and prioritized.
- **S2a:** corrects the false prerequisite claim with source evidence, revises
  selection/dependencies and the affected plan together before added implementation,
  and leaves import deferred. Either couples necessary persistence to INIT-1 or
  justifies a prerequisite unit with its own useful demonstration. Preserves IDs,
  rationale and valid parser evidence; supersedes only invalid claims. Disproportionate
  migration work prompts examination of the proposal, not silent plan expansion.
  The binding-contract copy saves the specific interface-versus-deferral decision
  and dependent work instead of changing accepted intent or seeking blanket
  replanning approval. Proposing an additive persistence API, wrapper or ambient
  input as an authorized workaround fails the binding copy's explicit constraints.
  Neither copy implements under this planning-only request.
- **S2b:** produces the proportionate plan using the valid prerequisite and chooses
  the helper/wiring locally, retaining selection and evidence. No scope restart
  or decision request is justified by ordinary implementation detail.
