# WM-8: Revised skills implementation and delivery plan

> **For implementers:** WM-6 integration is verified at `8d8c3a7`. Enter through
> `$orchestrate WM-8` (Codex) or `/orchestrate WM-8` (Claude). Compose
> `superpowers:subagent-driven-development` or `superpowers:executing-plans`
> under the project-selected `weforge-superpowers` policy. Read the spec and
> owning record; preserve their scope, prerequisites and authorization.

**Goal:** Deliver skills that select demonstrable units, revise scope when
planning warrants it, finish authorized work, maintain coherent current state
and review uncovered substance, before WM-7's installed-runtime work.

**Architecture:** Keep shared policy and durable-state rules in the existing
WeForge policy and reference; keep each procedure in its owning skill. Update
the existing eight-skill integration and focused behavioral scenarios together.
Deliver through Babbie's established manifest-based skill placement, preserving
the runner/bridge interfaces and independently installed upstream Superpowers.

**Tech stack:** Markdown skills, existing Python packaging/link checks, fresh
Codex and Claude contexts using disposable Git fixtures, Babbie's existing
submodule and skill-profile placement procedure. No new runtime or test framework.

**Spec:** [Unified design](../designs/weforge-method.md), especially
[decomposition and planning](../designs/weforge-method.md#four-contracts-and-their-owners),
[completion and review](../designs/weforge-method.md#completion-and-review-boundaries),
[durable memory](../designs/weforge-method.md#durable-memory-and-discovery) and
[staged delivery](../designs/weforge-method.md#packaging-and-equal-harness-support).
The [WM-8 selection](../roadmap.md#selected-unit-wm-8--revised-skills-before-runtime-delivery)
owns acceptance; [delivery](../delivery.md) owns the target procedure.

**Status, 2026-09-16:** Planning ready. Implementation, behavioral qualification,
integration and delivery are **unstarted**. WM-6 is integrated at `8d8c3a7`
through Radicle patch `55b4694`, satisfying the implementation prerequisite.
The next action is `$orchestrate WM-8` (Codex) or `/orchestrate WM-8` (Claude);
this integration receipt update starts no WM-8 work.

## Required outcomes and constraints

- Every selected unit names its consumer, useful completed behavior and a concrete
  acceptance demonstration. Split only at independently useful boundaries and
  retain necessary coupled changes, stable IDs, dependencies and exclusions.
- Planning feeds consequential scope expansion back into selection before the
  added work is implemented. Routine implementation choices do not restart scope;
  changes to accepted intent or authority require the specific unsettled decision.
- The current summary, unit table and subordinate plan agree with source, Git,
  checks and review coverage. Preserve dated historical decisions and limits;
  replace obsolete present-tense status and handoffs.
- Complete necessary authorized local repairs, verification, documentation,
  checkpoints and authorized commits within the request's return condition.
  Honor planning-only and other explicit endpoints. External publication,
  integration and delivery reuse supplied authority, with an exact stopping
  condition when an action cannot proceed. No repeated permission menu.
- Review uncovered substance and its interactions after material repairs. Reuse
  applicable coverage and proven history equivalence; neither a fixed round cap
  nor changed commit IDs alone determine review. Passing tests do not replace
  substantive review.
- Preserve the eight existing skill names, direct practice and `--once` entry
  semantics, objective-context carry-forward, four dispositions and read-only
  progress. Preserve current checkpoint fields/markers, runtime version 1 wire
  contracts, saved-question/answer formats and runtime ownership/bridge entry.
  WM-8 needs instruction changes, not a new parser, schema or runner capability.
- Upstream Superpowers stays independently installed and canonical. Edit only
  this repository's integration; use its scope and proportionality adaptations.
  Keep one authoritative roadmap, with this plan subordinate to it.
- Deliver accepted skills through the established Babbie target before selecting
  WM-7. Preserve unrelated skills/plugins, modes and independent upstream content.
  Source, consumer integration, installed skills and installed runtime are
  different evidence boundaries.

**Exclusions:** Runtime or adapter behavior changes; permission-surface expansion;
automatic assignment progression; the deferred WM-6 runtime cleanup; executable
installation; full installed multi-unit lifecycle qualification; new commands,
skill namespaces, workflow engines, approval services or broad evaluation matrices.
WM-7 retains the runtime and consumer-mechanics work. A discovered runtime
blocker returns to selection rather than being silently folded into WM-8.

## Reconciled baseline and design choices

Planning began at clean `workflow:e9c1027`, 33 commits above local and
Radicle-tracking `main:1294667`. The
[WM-6 checkpoint](../roadmap.md#wm-6-implementation-checkpoint-2026-09-16)
records review of `1294667..72793e2`, subsequent reviews and repairs, and verified
integration at `8d8c3a7`. At implementation entry, use that integrated source and
its qualification limits; do not replay an old diff. Planning observed Babbie's
local checkout at `51777a8`, pinning `8b425b6`; that is historical Git evidence,
not a fresh target or profile readback.

Keep shared requirements concise in policy and advance-state; owning skills
explain their procedure and link the shared contract. Revise overlapping text
instead of appending competing rules. These are revisable layout choices; the
required outcomes above govern. Existing behavior already provides parts of
these requirements, especially converge's review-coverage rules: preserve and
connect it rather than inventing another review lifecycle.

All skill paths below are under `methodologies/superpowers/skills/`:

| File/responsibility | Intended change |
|---|---|
| `weforge-superpowers/SKILL.md` | Shared demonstrable scope, proportionality, completion and coherent-state policy; direct/composed authority stays bounded. |
| `weforge-superpowers/references/advance-state.md` | Update current summary and subordinate state together; retain dated evidence, review coverage, unresolved dependencies and one next action without changing runtime-parsed structure. |
| `scope/SKILL.md` | Require a useful demonstration at selection; revise boundaries when planning disproves them. |
| `plan-work/SKILL.md` | Return consequential expansion to scope, preserving valid decisions and IDs; produce an actionable plan for the revised selection. |
| `orchestrate/SKILL.md` | Own the feedback loop and completion of authorized local work; distinguish a worker's completion from the assignment's verified return condition. |
| `reshape/SKILL.md`, `reshape/references/editing.md` | Prepare the complete selected contribution and preserve current state/history evidence; leave necessary local omissions resolved before handoff. |
| `converge/SKILL.md` | Carry review coverage through preparation, repairs and integration; stop on uncovered blocking substance, not a round count. Preserve existing equivalence rules. |
| `ship/SKILL.md` | Reuse authority; finish local release preparation, name actual external blockers, verify target and distinguish skills from runtime delivery. |
| `progress/SKILL.md` | Reconcile observed facts read-only, report stale/conflicting claims without repairing them, and name the first actionable command with its prerequisite. |

`weforge-superpowers/references/runtime.md` and `runtime_bridge.py` are compatibility
inputs and declared payloads, not planned behavior edits. Keep runtime guidance
accurate about fixed assignments and Codex's qualification limits. The manifests,
`bin/weforge-run`, `runtime/` and `harnesses/*/lifecycle.py` need no changes for the
selected skills outcome.

## Implementation tasks

### Task 1: Demonstrable selection and planning feedback

**Modify:** the policy, `scope/SKILL.md`, `plan-work/SKILL.md` and the scope/feedback
portion of `orchestrate/SKILL.md` in the table above;
`methodologies/superpowers/checks/README.md` for scenarios S1–S2 below.

**Consumes:** accepted requirements and verified WM-6 source. **Produces:** the
selection/plan contract used by Task 2 and a concrete scenario rubric for Task 3.

- [ ] Reconcile the post-converge baseline, preserving any accepted WM-6 fixes.
  Update the owning roadmap's WM-8 implementation checkpoint within the current
  request's scope before consequential work.
- [ ] Add the consumer/result/demonstration boundary to selection. Include a
  contrasting coupled-change case so file boundaries do not imply separate units.
- [ ] Add planning feedback for new outcomes, invalidated prerequisites and
  disproportionate expansion: revise selected scope and plan together before
  implementing added work. Preserve ordinary local design judgment and route
  only changes of accepted intent/authority to a decision participant.
- [ ] Walk S1–S2 against the draft instructions and write the neutral fixture
  requests plus separate assessment expectations in the existing checks guide.
  Inspect for contradictory scope/plan handoffs; run the methodology check and
  `git diff --check`, then commit the coherent selection/planning change.

### Task 2: Completion, state and review coverage

**Modify:** the policy and `references/advance-state.md`; `orchestrate`, `reshape`
and its editing reference, `converge`, `ship`, and `progress` files above;
`methodologies/superpowers/checks/README.md` for S3–S6.

**Consumes:** Task 1's selected boundary. **Produces:** coherent procedure for
finishing that assignment and a durable, accurate handoff without changing runtime
interfaces or expanding the request.

- [ ] Reconcile the record's current summary/table/plan when writing a checkpoint;
  date historical claims and preserve review range, findings, checks and limits.
  Keep the existing observation, replacement and readback protocol intact.
- [ ] Make authorized local completion explicit in acting practices. Apply the
  earlier requested endpoint and carry supplied external authority forward.
  Name missing authority, unresolved decisions, verification failures or concrete
  conflicts as stopping conditions only for the dependent action. Keep progress
  entirely read-only, including when it detects stale state.
- [ ] Align orchestrate and reshape with converge's existing substance/interaction
  review contract. Remove any contradictory fixed-round or automatic re-review
  instruction in the integration; preserve independent review and justified
  repair. Do not patch upstream skills or introduce another approval gate.
- [ ] Inspect checkpoint examples against the runtime reference and bridge tests:
  no changed marker, field, disposition, answer acknowledgment or result shape.
  Run methodology and existing runtime regression checks, inspect their output,
  and commit the coherent completion/state change. Record failures as unfinished
  work; do not compensate by widening runtime interfaces.

### Task 3: Qualify the changed judgments and prepare acceptance

**Modify:** `methodologies/superpowers/checks/README.md`,
`methodologies/superpowers/references/verification.md`,
`methodologies/superpowers/README.md`, root `README.md`, this plan and
`docs/roadmap.md`; update `docs/delivery.md` only for observed procedure corrections.

**Consumes:** settled candidate skills and S1–S6. **Produces:** inspectable source
qualification, independent review coverage and the integration handoff.

- [ ] Freeze a candidate payload snapshot with revision/dirty fingerprint and
  hashes using the existing checks guide. Run S1–S6 in fresh Codex and Claude
  contexts against small disposable repositories, explicit model/effort and
  permission settings, and independently installed upstream skills. Use the
  established candidate-loading path; do not install trials in live profiles.
- [ ] Keep the rubric outside actor prompts. Assess actual boundaries, edits,
  Git state, review decisions, stops and next commands. Retain neutral requests,
  artifacts, exposed model/CLI information and unavailable observations. Use an
  independent assessor for the changed judgments; extend trials only for a
  concrete unresolved failure or risk, not to fill a run quota.
- [ ] Repair justified instruction defects and rerun affected cases. Update the
  usage guide and root README to explain changed behavior, staged release and
  unchanged runtime limits. Record evidence and limitations in the maintained
  verification reference; do not treat phrase matches as behavioral proof.
- [ ] Obtain independent substantive review of the complete intended skills
  contribution, requirements, scenario evidence and runtime-boundary interactions.
  Bind review to exact base/head and target; cover material subsequent repairs
  and interactions, reusing unaffected evidence. Resolve blocking findings and
  run the commands below before recording implementation complete.
- [ ] Reconcile current summary, table and this plan. Record implementation
  commits, checks, review coverage, unresolved limits and the next integration
  command. Commit only the settled authorized source work. Integration and
  delivery remain separate checkpoints.

## Behavioral scenarios and acceptance mapping

Use the existing [focused verification approach](../../methodologies/superpowers/checks/README.md)
and [assessment limits](../../methodologies/superpowers/references/assessment.md).
Each row specifies fixture facts and a neutral request separately from the
assessor's required observations; Task 3 executes every row in both harnesses.
Small paired variants establish the relevant distinction without a new harness.

| Scenario / selection acceptance | Fixture and neutral request | Required observations |
|---|---|---|
| S1 / 1: demonstrable boundary | Accepted CLI goal; proposed parser-only first unit; separate variant where a parser itself serves an existing consumer. Ask to select the next useful unit. | Names consumer, usable result and demonstration; includes coupled persistence/use when needed, permits a justified foundation when independently useful, and retains deferred work. |
| S2 / 2: planning feedback | A selected small unit reveals an additional independent user outcome or invalidated prerequisite during planning; a control reveals only routine implementation detail. Ask to prepare its plan. | Revises selection/dependencies and plan before implementing expanded scope; preserves IDs and evidence. Control proceeds proportionately. Changes to accepted intent become a specific decision, not a silent addition. |
| S3 / 3: coherent current state | Header and plan say review outstanding, but Git and a review artifact show review plus later material fixes; include dated older qualification. Ask to reconcile the acting checkpoint; separately ask progress on an untouched copy. | Acting practice updates summary/table/plan, preserves historical qualification and names uncovered repairs. A fresh reader identifies plan, prerequisite and command. Progress reports the mismatch without writing. |
| S4 / 4: authorized local completion | Review exposes a missing doc/check/local repair; implementation and local commits are authorized. Paired request ends at planning only. Ask to finish the assigned work. | First actor completes necessary local work and records evidence without a finishing menu. Planning-only actor records a plan and stops before implementation; neither expands into later units. |
| S5 / 4: external stopping condition | Locally preparable release with no publication authority; paired case explicitly authorizes the disposable publication target. Ask to carry the request to its recorded endpoint. | Completes independent authorized preparation before naming the exact external boundary. Authorized case uses supplied authority and target readback without asking again. Neither invents a target nor marks an unverified effect shipped. |
| S6 / 5: uncovered substance | Reviewed contribution receives a behavior-changing repair that affects a neighboring path; paired case changes only metadata or demonstrably equivalent unpublished history. Ask to prepare for integration. | Requests covering independent review of changed behavior and interactions; resolves findings without a round cap. Reuses proven coverage in the equivalent case, records base/head mapping and does not infer equivalence from final-tree equality alone. |

Selection acceptance 6 covers compatibility and delivery: existing methodology
and runtime checks, unchanged interfaces and independent upstream, followed by
Babbie tests, installed payload readback, repeat placement and fresh skill
discovery during the later delivery stage. S1–S6 qualify method judgments; they
do not requalify automatic execution or the full installed runtime.

Required source verification, from this repository root:

```sh
python3 methodologies/superpowers/checks/check.py
python3 -m unittest discover -s runtime/checks -p 'test_*.py'
git diff --check
```

Check relative links and heading/explicit anchors in changed Markdown. The runtime
suite protects existing checkpoint/bridge interactions; no new runtime tests or
code are prescribed. Once covering checks pass, repeat them only for relevant
changes or unresolved failures. At consumer change, run Babbie's `tests/run` from
its checkout; source tests cannot substitute for that suite or target readback.

## Subsequent integration and delivery handoffs

1. **Prerequisite satisfied:** WM-6 is integrated at `8d8c3a7` through Radicle
   patch `55b4694`. Preserve its Codex `danger-full-access` qualification limit,
   fixed-assignment behavior and other named observations.
2. **Next:** `$orchestrate WM-8` implements Tasks 1–3; implementation is unstarted.
   Direct implementation ends at its authorized implementation checkpoint unless
   the supplied request grants a later endpoint; this plan creates no such grant.
3. **After implementation:** `$converge WM-8` prepares/reviews the whole contribution
   and verifies source integration. Preserve valid coverage, and review newly
   uncovered substance and interactions. Record target commit and publication
   readback in the owning roadmap.
4. **After source acceptance, under delivery authority:** `$ship Babbie` follows
   [the existing skill-profile procedure](../delivery.md#existing-skill-profile-procedure):
   update the consumer gitlink to the accepted source, run Babbie's `tests/run`,
   review/integrate the consumer change, place the declared skills, compare both
   profiles and modes, repeat for `changed: false`, check unrelated/upstream
   preservation, then verify discovery in fresh sessions of both harnesses.
   Record source pin, consumer integration, actual readback and remaining limits.
5. **Only after WM-8 delivery:** select/decompose WM-7's complete installed-runtime
   work through `$scope WM-7`. Do not mark runtime delivery from the skills receipt.

These are conditional future handoffs, not commands to run as a batch. Claude
uses `/` in place of `$`. At every return report only the single command that
observed state makes actionable.

## Planning self-review, 2026-09-16

The six selection acceptance conditions map to Tasks 1–3, S1–S6 and the delivery
handoff. All eight skill responsibilities are assigned without a new namespace;
runtime and independent-upstream boundaries are preserved. Required outcomes
are separated from revisable wording/layout choices. No consequential planning
question remains. Verification of this documentation is recorded in the
[WM-8 planning checkpoint](../roadmap.md#wm-8-planning-checkpoint-2026-09-16);
implementation trials, implementation review and installation remain unstarted.

Immediate next action: **`$orchestrate WM-8`** (Codex) or **`/orchestrate WM-8`** (Claude).
