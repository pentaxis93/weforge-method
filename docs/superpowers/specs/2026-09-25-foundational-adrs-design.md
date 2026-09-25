# Foundational architecture decisions

## Purpose

WeForge Method's founding decisions were never recorded. That gap let WM-20
override upstream Superpowers without anyone deciding to fork it: the
integration's policy set aside upstream's brainstorming gates, spec and plan
locations, execution and review rules. Unrequested practices entered the same
way, such as consumers pinning a revision because WeForge Method never released
versions. Agents now receive two conflicting sets of instructions for the same
stage, and designs sprawl across `docs/`.

This work records what WeForge Method is and the rules every change must respect,
as a numbered series of Architecture Decision Records. Contributors and agents
can then see why the project is built this way, and the conformance and release
work that follows has a stated basis.

## Scope

This is the first of three sub-projects, each with its own spec, plan and
implementation:

1. **Foundational ADRs** (this spec): write ADRs 0001–0007 and point project
   instructions and the README at them.
2. **Upstream conformance:** reduce the Superpowers integration to additions that
   ADR 0004 allows, restore upstream's artifact conventions, move this
   repository's `docs/designs/` into `docs/superpowers/specs/`, and retire checks
   that enforce the old overrides. The skill rework (which WeForge skills remain)
   is decided in that session.
3. **First release, v0.1.0:** apply ADR 0002 by declaring the public API, adding
   `CHANGELOG.md`, adding the Radicle canonical-tag rule, tagging `v0.1.0` and
   rewriting delivery guidance so consumers follow `0.MINOR` instead of a pinned
   revision.

Outside all three: Babbie's own pins and consumer change, artifact migration in
other repositories, and production deployment practice.

## ADR practice (ADR 0001)

An ADR lets a future contributor see why something is the way it is, and whether
that reason still holds.

- **Format:** Michael Nygard's: Title, Status, Context, Decision, Consequences.
  Rejected alternatives go in Context, where a reader tempted to reopen the
  decision will look.
- **Location and naming:** `docs/adr/NNNN-kebab-title.md`, four digits, never
  reused. This is the adr-tools and log4brains default, so existing ADR tooling
  works without configuration.
- **Numbering:** a number is an identity and must be unique on `main`. When
  parallel branches choose the same number, the change integrated second
  renumbers before integration.
- **Lifecycle:** an ADR lands as Accepted in the same change that adopts the
  decision; review of that change is its proposal. An accepted ADR is not edited
  apart from its Status line. A reversal is a new ADR that supersedes it
  ("Superseded by 0012"), keeping the history of reasoning intact.
- **When one is required:** a decision needs an ADR when it changes the public
  API or its compatibility promise (ADR 0002), adds, drops or changes the terms
  of a dependency, including an upstream methodology, changes how the
  repository's packages divide responsibility, or adopts a convention that
  consumers or other repositories must follow. The test: would someone finding
  the result later need the reason to avoid undoing it? Choices contained inside
  one package need no ADR. ADRs record positive decisions; the absence of
  something is not a decision.
- **Relation to Superpowers designs:** a design in `docs/superpowers/specs/` is
  the working record of one piece of work. When it makes a significant decision,
  the same change adds an ADR that stands alone and links the design for detail.
- **Retroactive records:** ADRs 0003–0007 record decisions already in effect.
  Their Context states when each was actually adopted. An ADR records a decision,
  not current compliance: where the repository does not yet conform, the
  Consequences name the work that brings it into line.

## The series

**0002 Release with Semantic Versioning.** Versions follow SemVer 2.0.0 and are
annotated Git tags `vMAJOR.MINOR.PATCH`. On Radicle, an `xyz.radicle.crefs` rule
for `refs/tags/*` makes a tag canonical once the delegate threshold agrees. The
public API that SemVer requires a project to declare is: installed skill names
and invocations, configuration file formats (including the catalog's
`format_version`), required installation placement, capability tier names, and
behavioral contracts projects rely on. Releases are deliberate, made when there
is something worth delivering, and described in `CHANGELOG.md` following Keep a
Changelog. The first release is `v0.1.0`. While the major version is 0, a minor
bump signals a breaking change and a patch is compatible, as Cargo and npm treat
`^0.MINOR`; consumers follow `0.MINOR` and move to a new minor deliberately. From
1.0.0, consumers follow a major version. Consequence: consumers stop pinning
revisions; sub-project 3 carries this out.

**0003 WeForge Method is a distribution of development methodologies.** Like a
Linux or Neovim distribution, it selects methodologies other projects maintain,
integrates them with the WeForge ecosystem's harnesses and forge, and releases
them, without taking ownership of them. Each methodology is supplied as an
integration. An integration adds only entry points that invoke upstream workflow
stages, harness adaptation, and adapters at the points upstream leaves open,
such as forge, delivery and model routing. Consequence: skills that re-prescribe
an upstream stage (currently scope, plan-work, orchestrate's stage rules and
converge's review rules) do not fit this definition; sub-project 2 decides their
future.

**0004 Upstream methodologies are unmodified dependencies.** An upstream
methodology is canonical and installed through its own distribution mechanism at
a compatible major version; each integration states the upstream major versions
it supports. It is never vendored, forked or overridden. A behavioral override
in policy text is a fork by another name, because we would have to maintain it.
Integrations follow upstream's own conventions, including its artifact locations
(for Superpowers, designs and plans in `docs/superpowers/specs/` and
`docs/superpowers/plans/`, committed and kept). When upstream is wrong, the
remedy is an upstream contribution. Context records that WM-20 broke this rule
unnoticed. Consequence: the Superpowers integration's overrides are retired in
sub-project 2.

**0005 Each methodology is a self-contained integration.** An integration lives
under `methodologies/<name>/` and owns its skills, references, documentation,
checks and declared installation set (`skills.json`). A project selects an
integration by naming it in its project instructions. Integrations may differ in
internal structure. Adopted with the repository's founding on 2026-09-15.

**0006 Harness packages are separate from methodologies.** A package under
`harnesses/<harness>/` owns how an agent is launched in that harness and what
its output exposes; methodologies own roles, workflow and review. Claude Code
and Codex are both first-class. Harness packages are usable without any
methodology, as the Codex plugin-skill workaround is.

**0007 Capability tiers separate work from models.** The shared catalog
(`config/agent-types.toml`, installed at `~/.config/weforge/agent-types.toml`)
defines a vocabulary of tiers (`mechanical`, `focused`, `general`, `advanced`,
`long_running`), each described by the work it suits and bound to a harness,
model and optional fixed effort. A methodology's selection policy (for
Superpowers, orchestrate's `routing.toml`) speaks only in tier names and holds
launch templates. At delegation the coordinator chooses a tier by what the work
needs, resolves it through the catalog, and launches. Tier names are the
interface between the two: changing which model serves a tier edits only the
catalog, and other methodologies and consumers can share the vocabulary with
their own policies. Tier names and the catalog format are public API.

## Project instructions and README

- `AGENTS.md` names `docs/adr/` and says a change meeting ADR 0001's test adds an
  ADR. It replaces the instruction to "follow its proportionate development
  adaptations when upstream prescriptions differ" with ADR 0004's rule: where
  the integration's policy contradicts upstream, upstream governs. This stops
  the conflict in this repository immediately; sub-project 2 removes the
  conflicting text itself.
- The README describes WeForge Method as a distribution (ADR 0003) and links the
  ADRs. Its delivery description stays until sub-project 3 changes delivery.

## Verification

- `python3 methodologies/superpowers/checks/check.py` passes.
- Every relative link in `docs/adr/`, `AGENTS.md` and `README.md` resolves; the
  check script covers only the integration tree, so inspect these directly.
- Each ADR stands alone: a fresh agent given only `AGENTS.md` and `docs/adr/`
  answers, with the right ADR as its reason: may the integration change where
  brainstorming saves designs? (no, 0004); how does a consumer receive fixes?
  (follow `0.MINOR`, 0002); where does a new design go, and when does it also
  need an ADR? (0004, 0001); what makes a WeForge skill legitimate? (0003); where
  does a model change go? (the catalog, 0007). A wrong or hedged answer points to
  an ADR that needs sharper wording.
