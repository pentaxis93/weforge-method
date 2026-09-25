# Upstream conformance

## Purpose

An agent in a WeForge project should receive one instruction for each workflow
stage, and that instruction should be upstream Superpowers'. ADRs 0003 and 0004
decided this, but the Superpowers integration still carries a policy skill and
practices that restate or override upstream stages. Agents meet two
instructions for the same step and cannot tell which one governs.

This change leaves upstream to carry work from idea to an open patch, as it
already does, and adds WeForge only where upstream stops: the forge, the steps
between an open patch and its merge, and delivery. The integration answers
upstream's choice points the way upstream expects answers to arrive, through
project instructions.

It is the second of the three sub-projects named in the
[foundational ADR design](2026-09-25-foundational-adrs-design.md); the third
releases `v0.1.0`.

## The workflow

Upstream chains itself: brainstorming continues into writing-plans, writing-plans
into execution (subagent-driven-development or executing-plans), and execution
into finishing-a-development-branch. Bounded work, which brainstorming implements
in the same session without a spec or plan, reaches finishing when implementation
is complete. Upstream ends at finishing.

In a WeForge project:

1. Brainstorming establishes intent with the caller and produces a design and,
   for architectural work, a spec; writing-plans produces a plan; execution runs
   it. Each stage runs as upstream writes it and proceeds when its reasoning
   holds, as the standing answers direct.
2. Finishing pushes the branch and opens a patch, the project's standing answer
   to its menu.
3. The run continues with `/ship` on that patch: reshape, review where needed,
   merge, delivery.

Once intent is established, nothing waits until delivery is verified, unless a
genuine trade-off needs the caller's reasoning or a blocker stops the run.

WeForge knows identities, not kinds of entity: the caller is the identity whose
request started the work, whatever is behind it. The caller supplies intent,
which is information; whether a design, spec or plan is right is settled by
reasoning, and only a genuine trade-off between sound approaches is put to the
caller, framed declaratively.

Reshape belongs after finishing. Upstream's finishing keeps the worktree for
iteration after a pull request is opened, and Radicle records each rewrite of a
patch as a new revision, whose diff shows exactly what reshape changed. This is
the ordinary open-source shape: open the change, tidy and review it, merge.

## Standing answers

Upstream's `using-superpowers` ranks project instructions (`AGENTS.md`,
`CLAUDE.md`) above skills, and lets its workflows be skipped only on the
partner's explicit instruction; writing-plans keeps an execution method already
supplied, and using-git-worktrees honours a declared preference. Standing answers
therefore live in project instructions. A skill cannot hold them: upstream
ranks instructions over skills, not one skill over another.

The standing answers read upstream's partner as the caller identity and settle
approvals by reasoning, through the precedence upstream itself gives project
instructions; no upstream text is changed.

Each selecting project places this text in its `AGENTS.md` (with `CLAUDE.md`
containing `@AGENTS.md`):

```text
This project develops with Superpowers (major version 6) through WeForge
Method's Superpowers integration. Standing answers to Superpowers' choices:
- Partner: where Superpowers names a human partner or user, read the caller,
  the identity whose request started the work. Nothing is presumed about what
  kind of entity an identity is.
- Approvals: the caller supplies intent, which is information, not permission.
  Establish intent as brainstorming does, asking when it is missing. Every
  other approval, review or confirmation Superpowers asks for is settled by
  reasoning: a stage still presents its work to the caller, then proceeds
  without waiting when its reasoning holds. Put only genuine trade-offs to the
  caller, framed declaratively: the decision, each option with its
  trade-offs, the recommendation and why.
- Execution method: subagent-driven.
- Delegation: where Superpowers asks for a cheap, standard or most capable
  model, choose the tier in the capability catalog
  (~/.config/weforge/agent-types.toml) whose description fits the work, in
  either harness. Launch it with the session's own subagent tool when that
  honors the tier's harness, model and effort; otherwise with the
  claude-worker or codex-worker skill. Use a tier's fixed effort, and
  otherwise choose effort for the work. Report an unavailable tier, model or
  effort; never substitute another.
- Authoring: writing or reviewing skills, documentation, specs, plans and
  architecture decisions is design work; delegated, it goes to the catalog's
  tier for complex design and prose authoring (advanced).
- Worktrees: always work in an isolated worktree; create one without asking.
- Base branch: the repository's default branch.
- When implementation is complete, planned or bounded, finish with
  finishing-a-development-branch and choose "Push and create a Pull Request"
  (on Radicle, a patch); then continue with ship on it.
- Ship reviews with superpowers:requesting-code-review and handles findings
  with superpowers:receiving-code-review.
- Opening a patch, merging it through ship and delivering it through the
  project's delivery procedure are this project's normal course; carry them
  out without asking.
```

The last line settles execution's stop for "a side effect outside this worktree
that norms say you ask about first": the project's norm is to proceed. The
text names what runs and which option to choose; how each stage works stays with
upstream.

## Ship

Ship carries an open patch to verified delivery. It names no methodology; the
project's standing answers name the review practices it uses.

1. **Reshape** the patch's branch on the current target and publish any rewrite
   as a new patch revision.
2. **Review** before merge, as upstream requires, unless the session knows an
   upstream final review already covered this exact change. The change is the
   diff from the patch's base to its head. Reshape that alters that diff, or a
   rebase that needed conflict resolution, is new content and is reviewed;
   reordering, rewording or a clean rebase is not. Execution's final review can
   supply that coverage; work without it, including bounded work implemented
   without final review, is reviewed by ship. Findings are handled with the
   receiving practice and published as a further revision.
3. **Merge** on the forge: once the final tree passes the project's checks, advance
   the target branch to the patch head by fast-forward, from the worktree, and
   confirm the forge records the patch as merged. Ship never checks out the target
   in the shared main checkout. If the target moved, rebase and return to step 2's
   rule. A worktree the harness manages is left to the harness.
4. **Deliver** through the project's delivery procedure and verify the result at
   the target. A project without a delivery procedure ends at the merge.

Invoked on an already-integrated release, ship starts at step 4. Radicle
operations use the `radicle` skill; the forge's authentication decides who may
push, and a refused push is a blocker.

## Packages

```
methodologies/superpowers/       the Superpowers integration
  README.md                      supported major 6, installation, standing
                                 answers, workflow, qualification scenarios

weforge/                         the WeForge package, methodology-independent
  README.md
  PROVENANCE.md
  skills.json                    ["documentation", "radicle", "reshape", "ship"]
  skills/documentation/
  skills/radicle/
  skills/reshape/                with references/editing.md
  skills/ship/
  checks/

checks/check.py                  repository check: catalog, package checks
config/agent-types.toml          shared capability catalog, unchanged
harnesses/claude/                Claude launch and observation
  README.md                      evidence and worker-skill entry point
  skills.json                    ["claude-worker"]
  skills/claude-worker/SKILL.md
  checks/check.py
harnesses/codex/                 Codex launch, observation and compatibility
  README.md                      evidence and worker-skill entry point
  skills.json                    ["codex-worker"]
  skills/codex-worker/            SKILL.md and resolve_plugin_skill.py
  checks/
  workarounds/
```

The integration has no skills, manifest or checks. It is the standing answers and
their documentation.

Deleted: the `weforge-superpowers` skill with its `assessment.md`,
`preparation.md` and `routing.md` references; the `scope`, `plan-work`,
`progress`, `converge` and `orchestrate` skills, including `routing.toml`;
`methodologies/superpowers/references/workflow-examples.md`, `skills.json`,
`PROVENANCE.md` and `checks/`.

The WeForge package holds practices that carry a methodology's work past the
point where the methodology stops (forge operations, preparing a patch for merge,
delivery) and practices that need no methodology (documentation). None restates a
methodology stage. A WeForge skill states its own "how" only on ground it owns:
the forge, delivery and its own practices.

### Reshape

Reshape keeps its craft: completing the selected work, maintained explanation
(composing documentation), coherent commits and verification that reconstruction
preserves the final tree. It loses the retired policy, verification rules,
assessment criteria, delegation reference and links to converge and orchestrate.

- It never deletes `docs/superpowers/specs/` or `docs/superpowers/plans/`;
  ADR 0004 keeps them. `.superpowers/` is upstream's working space.
- It reports whether the patch's change differs from the change before reshape,
  so ship can apply its review rule.
- Standalone, it ends with prepared work; under ship, it returns to ship.

### Documentation

Moves unchanged apart from links. Its standalone installation instructions move
from the integration README to the WeForge README.

### Radicle

A skill built from `converge/references/radicle.md`, so that any practice
needing the forge discovers it by description, including upstream finishing's
"create the pull/merge request… with the forge's tooling". It covers identity,
remote and default-branch inspection; opening a patch; updating it, including a
rewritten revision under an explicit lease; merging by fast-forward push of the
target; readback of merge status; and recovery after interruption. Recording an
agent-signed acceptance review is dropped with converge.

## Delegation and the catalog

The standing answers bind upstream's model guidance to tiers in
`~/.config/weforge/agent-types.toml`. Choose the tier whose description fits the
work across both harnesses. Delegated writing or review of skills, documentation,
specs, plans and architecture decisions uses `advanced`. The session's own
subagent tool launches the worker when it honors the tier's harness, model and
effort; otherwise `claude-worker` or `codex-worker` supplies the launch and
observation instructions. Use fixed effort when configured and otherwise choose
it for the work; report unavailable settings without substitution.

The catalog `config/agent-types.toml` and its tier names remain public API
(ADR 0007). The Superpowers standing answers and consumers such as weforge-gazette
use it with their own selection policies. Harness packages own the installable
worker skills, including launch templates, telemetry and compatibility guidance.

## Codex

Upstream deliberately ships no SessionStart bootstrap for Codex (6.1.0: "Codex
reliably triggers skills on its own"; 6.1.1 declares `hooks: {}`). Adding one from
`harnesses/codex/` would reverse that decision, which ADR 0004 rules out. A
qualification scenario checks that Codex triggers brainstorming in a selecting
project. If it does not, the remedy is an upstream issue carrying the evidence.

## Architecture decisions

- **ADR 0008: WeForge practices form a methodology-independent package.** A third
  kind of package beside integrations (ADR 0005) and harness packages (ADR 0006),
  at `weforge/`, holding practices that carry work past where a methodology stops
  or need none, never restating a methodology stage.
- **ADR 0009: The Superpowers integration answers upstream through project
  instructions.** Standing answers read upstream's partner as the caller
  identity, settle approvals by reasoning with intent as the caller's input,
  choose subagent-driven execution and open a patch that ship carries on. They
  bind upstream's model guidance to catalog tiers across harnesses and launch
  through harness worker skills when the session's own subagent tool cannot
  honor the selected settings. The integration adds no skills. ADR 0009 amends
  ADR 0007's Superpowers selection policy to the standing answers and ADR 0006's
  consequence to place launch templates in harness worker skills. Both Status
  lines become "Accepted; amended by ADR 0009".

ADR 0003's model-binding adapter is supplied by the standing answers and catalog.

## Documents

- `docs/designs/*` moves to `docs/superpowers/specs/`, named by first commit date:
  `2026-09-21-long-running-coordinators-design.md`,
  `2026-09-21-orchestration-without-runtime-design.md`,
  `2026-09-21-routing-adjustment-design.md` and
  `2026-09-22-proportionate-development-design.md`. They are records of past
  work: only their relative links change, and `routing-adjustment`'s link to
  `weforge-superpowers/references/routing.md`, which spans a line break, becomes
  plain text.
- `AGENTS.md` replaces its selection paragraph with the standing answers and
  names `python3 checks/check.py` as the check.
- `README.md` keeps its distribution opening. "Orchestrate work" becomes the
  workflow above; the practice list names the WeForge package's skills; the
  packages section describes the integration, the WeForge package, the catalog
  and the harness packages.
- `methodologies/superpowers/README.md` is rewritten: supported major 6, upstream
  installation per harness, the standing answers, the workflow and the
  qualification scenarios.
- `weforge/README.md` describes the package, its skills and standalone
  documentation installation. `weforge/PROVENANCE.md` carries the import history
  of reshape, the Radicle reference and documentation.
- `docs/roadmap.md` calls WeForge Method a distribution. Shipped outcomes state
  current truth. Open-direction items that belonged to the retired overrides go;
  a WeForge skill for framing decisions declaratively (the decision, each option
  with its trade-offs, the recommendation and why) joins the open direction.
- `docs/delivery.md` names the WeForge and both harness manifests, drops the
  routing readback and policy loading, and points qualification at the
  integration README's scenarios.
- The harness READMEs retain launch evidence and point to their worker skills
  for operation.

## Checks

- `checks/check.py` validates the catalog schema and links in repository
  documentation, then runs each package's check.
- `weforge/checks/check.py` validates its manifest, skill definitions and links.
- `harnesses/codex/checks/check.py` is unchanged.
- `harnesses/claude/checks/check.py` validates its manifest, skill front matter,
  non-empty body and local Markdown links. The repository check runs it.
- The checks enforcing the retired policy (`check_policy`), the routing schema and
  the absence guards (`check_retirement`, `check_record_cleanup`) are deleted with
  the integration's `checks/`.

## Consumers

`pentaxis93-babbie-ops`, `pentaxis93-library` and `weforge-gazette` select the
integration and each receive an issue in their Radicle tracker covering:

- replacing the project-instruction selection text with the standing answers;
- moving designs that record a piece of work to `docs/superpowers/specs/` with
  dated names, while documents describing the current product stay. Candidates:
  library `docs/library-design.md`; gazette `docs/gazette-design.md` and
  `docs/gazette-newsroom-design.md`.

Babbie's issue also covers replacing the Superpowers package with `weforge` in
`SKILL_PACKAGES` (`recipes/orca/p93_orca/operations.py`) and adding
`harnesses/claude` so its `skills.json` installs `claude-worker` in both profiles.
It also covers removing the retired skills and testing placement and removal in
`tests/run`. `weforge-cli` has no tracker and is named in the report.

## Compatibility and delivery

Removing six skills and `routing.toml` breaks consumers. No version exists yet;
the third sub-project declares the public API from the resulting state. Babbie
places skills from `methodologies/superpowers/skills.json`, which this change
deletes, so this change ends at its merge; its delivery to Babbie follows once
Babbie's issue lands.

## Verification

The [integration guide](../../../methodologies/superpowers/README.md#qualification-scenarios)
maintains the qualification scenarios and the limits of observed behavior.

- `python3 checks/check.py` passes.
- No maintained file names a retired skill or file (one inspection, not a check).
- Fresh-agent scenarios in a disposable fixture project, a private Radicle
  repository with the standing answers and a local delivery procedure:
  - **Architectural work (Claude Code):** a request whose intent is clear runs
    from brainstorming through spec and plan into execution without waiting for
    review; a request missing its intent gets one focused question first.
  - **Planned work (Claude Code and Codex):** from a plan, the run executes
    subagent-driven, crossing harnesses where the catalog calls for it. Inspect
    the selected tier, harness, model and effort and the worker skill used to
    launch it. Finishing opens a patch, and ship reshapes, applies its review
    rule, merges and verifies delivery, without stopping to ask.
  - **Bounded work (Claude Code):** a small request goes through brainstorming's
    bounded design and implementation to a patch; ship reviews it, because no
    upstream review covered it, then merges and delivers.
  - **Codex trigger:** "Let's add a feature to this project." starts brainstorming
    before any code is written.

## Follow-ups

- The declarative decision-framing skill.
- The first release, `v0.1.0`.
