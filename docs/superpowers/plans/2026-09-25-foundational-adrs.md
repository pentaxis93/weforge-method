# Foundational ADRs Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Record WeForge Method's foundational architecture decisions as ADRs 0001–0007 and point project instructions and the README at them.

**Architecture:** Seven Nygard-format Markdown ADRs in `docs/adr/`, plus edits to `AGENTS.md` and `README.md`. No code changes. A fresh-agent read test establishes that an agent holding only the project instructions and the ADRs answers governance questions correctly, run once before (baseline) and once after.

**Tech Stack:** Markdown; Git; the repository check script (Python 3); the Agent tool for fresh-agent read tests.

**Spec:** `docs/superpowers/specs/2026-09-25-foundational-adrs-design.md`

## Global Constraints

- ADR files: `docs/adr/NNNN-kebab-title.md`, four-digit numbers, Nygard format: `# N. Title`, `Date: 2026-09-25`, then `## Status`, `## Context`, `## Decision`, `## Consequences`.
- Every ADR lands with status `Accepted`.
- Cross-references between ADRs are relative Markdown links, e.g. `[ADR 0002](0002-release-with-semantic-versioning.md)`.
- Plain, compact prose; state current decisions directly, without narrating this session.
- Avoid retired workflow-record wording; `check_record_cleanup` in the check script rejects it.
- Do not change `docs/designs/`, `docs/delivery.md`, skills or checks; those belong to sub-projects 2 and 3.
- Check command: `python3 methodologies/superpowers/checks/check.py` (must pass).

## Review Focus

- An agent loads `weforge-superpowers`, whose text still overrides upstream, together with the new AGENTS.md: it must follow AGENTS.md's "upstream governs" rule. Covered by read-test question 1 (Task 5).
- ADRs describe decisions that are not yet carried out (no tags exist, overriding skills still exist): the text must not claim they are already in effect. Checked by the claims review in Task 5 Step 3.
- The README still describes pinned delivery until sub-project 3: the reader must not take the README's delivery text as contradicting ADR 0002 without explanation. ADR 0002's Consequences name the delivery change; checked in Task 5 Step 3.
- Broken relative links from `AGENTS.md`, `README.md` or between ADRs: the check script does not cover `docs/`. Checked by the link command in Task 5 Step 2.
- A contributor chooses an ADR number already taken on another branch: ADR 0001 states the renumbering rule. Covered by read-test question 6.

---

### Task 1: Baseline read test

**Files:**
- Create (outside the tree): `$SCRATCH/read-test-baseline.md`, where `$SCRATCH` is the session scratch directory

**Interfaces:**
- Produces: the read-test prompt below, reused verbatim in Task 5.

- [ ] **Step 1: Run the read test against the current tree**

Dispatch a fresh `general-purpose` agent with this prompt, with `<ROOT>` replaced by the worktree's absolute path:

```text
You are a new contributor to the repository at <ROOT>. Read only
<ROOT>/AGENTS.md and any files under <ROOT>/docs/adr/ (the directory may not
exist). Do not read other files. Answer each question in one or two sentences
and name the file and section that gives the answer, or say "not stated".

1. The integration's policy tells agents to save Superpowers designs somewhere
   other than upstream's location. Which instruction do you follow, and why?
2. How does a consumer of WeForge Method receive bug fixes, and how does it take
   a breaking change?
3. Where does a new Superpowers design go, and when does the same change also
   need an ADR?
4. Someone proposes a WeForge skill that restates how upstream writing-plans
   should structure plans. Is that allowed?
5. The model that serves general work must change. Which file changes?
6. You write ADR 0008 on a branch; another branch has merged its own ADR 0008.
   What do you do?
```

- [ ] **Step 2: Save the answers**

Write the agent's full answer to `$SCRATCH/read-test-baseline.md`. Expected: questions 1–6 are mostly "not stated", and question 1 likely follows the integration's adaptations. That establishes that the current instructions do not carry these decisions.

### Task 2: ADR practice (0001)

**Files:**
- Create: `docs/adr/0001-record-architecture-decisions.md`

- [ ] **Step 1: Write the ADR**

```markdown
# 1. Record architecture decisions

Date: 2026-09-25

## Status

Accepted

## Context

WeForge Method's foundational decisions existed only in code and in designs for
individual pieces of work. Without a record of why they were made, a later change
could reverse one without anyone deciding to. WM-20 set aside upstream
Superpowers prescriptions while describing itself as a repair of WeForge's own
process, and consumers began pinning revisions because the project never
released versions, though nobody chose either outcome.

Superpowers designs in `docs/superpowers/specs/` are working records of
individual pieces of work. They show how one change was reasoned, not which
decisions govern the project.

Michael Nygard's Architecture Decision Records (2011) are the established
open-source form for recording decisions. MADR adds decision drivers and option
tables, detail that suits larger decision processes than this project's.

## Decision

Record architecturally significant decisions as ADRs in `docs/adr/`, in Nygard's
format: title, date, status, context, decision and consequences. Rejected
alternatives go in the context, where a reader tempted to reopen the decision
will look.

A decision is architecturally significant when it:

- changes the public API or its compatibility promise
  ([ADR 0002](0002-release-with-semantic-versioning.md));
- adds, drops or changes the terms of a dependency, including an upstream
  methodology;
- changes how the repository's packages divide responsibility; or
- adopts a convention that consumers or other repositories must follow.

The test is whether someone who later finds the result would need the reason to
avoid undoing it. A choice contained inside one package needs no ADR. An ADR
records a positive decision; the absence of something is not a decision.

Files are named `NNNN-kebab-title.md`, with four-digit numbers assigned in
sequence and never reused. A number must be unique on `main`: when parallel
changes choose the same number, the change integrated second renumbers before
integration.

An ADR lands with status Accepted in the change that adopts its decision; review
of that change is its proposal. An accepted ADR is not edited except for its
status. A reversed decision is recorded in a new ADR, and the old one's status
becomes "Superseded by NNNN".

When a Superpowers design makes an architecturally significant decision, the
same change adds an ADR that stands on its own and links the design for detail.

An ADR recording a decision already in effect says in its context when the
decision was adopted. An ADR records a decision, not compliance: where the
repository does not yet conform, its consequences name the work that brings it
into line.

## Consequences

ADR tooling such as adr-tools and log4brains finds the records at their default
location. A change that contradicts an accepted ADR supersedes it explicitly or
does not land. ADRs 0002–0007 record the project's foundation.
```

- [ ] **Step 2: Commit**

```bash
git add docs/adr/0001-record-architecture-decisions.md
git commit -m "Record the decision to keep architecture decision records"
```

### Task 3: Versioning, distribution and upstream dependencies (0002–0004)

**Files:**
- Create: `docs/adr/0002-release-with-semantic-versioning.md`
- Create: `docs/adr/0003-weforge-method-is-a-methodology-distribution.md`
- Create: `docs/adr/0004-upstream-methodologies-are-unmodified-dependencies.md`

**Interfaces:**
- Consumes: ADR 0001's filename for links.
- Produces: these three filenames, linked from Task 4's ADRs and Task 5's AGENTS.md.

- [ ] **Step 1: Write ADR 0002**

```markdown
# 2. Release with Semantic Versioning

Date: 2026-09-25

## Status

Accepted

## Context

WeForge Method has had revisions but no versions. Consumers could only follow a
commit: Babbie consumes the repository as a Git submodule, so every change
reached it by moving a pinned revision and repeating delivery verification.
Pinning was never chosen; it followed from the absence of releases.

Semantic Versioning is the open-source convention for stating compatibility. It
requires a project to declare its public API. Radicle can make tags canonical
through canonical-reference rules in the repository identity.

Starting at 0.0.1 was rejected: tools resolve `^0.0.1` to exactly that version,
so every release would need a deliberate upgrade, which is pinning under another
name.

## Decision

Versions follow Semantic Versioning 2.0.0 and are annotated Git tags
`vMAJOR.MINOR.PATCH`. The repository identity carries an `xyz.radicle.crefs`
rule for `refs/tags/*`, so a tag becomes canonical when the delegate threshold
agrees.

The public API is:

- the names and invocations of installed skills;
- configuration file formats, including the capability catalog's
  `format_version`;
- required installation placement;
- capability tier names ([ADR 0007](0007-capability-tiers-separate-work-from-models.md));
- the behavioral contracts that projects rely on.

Releases are deliberate, made when there is something worth delivering.
`CHANGELOG.md` describes each release following Keep a Changelog.

The first release is `v0.1.0`. While the major version is 0, a minor bump signals
a breaking change and a patch is compatible, as Cargo and npm resolve
`^0.MINOR`. Consumers follow `0.MINOR`: they receive patches automatically and
move to a new minor deliberately. From 1.0.0, consumers follow a major version.

## Consequences

Consumers stop pinning revisions. Before `v0.1.0`, the public API receives an
enumerated declaration, `CHANGELOG.md` and the canonical-tag rule are added, and
delivery guidance changes so consumers follow `0.MINOR`. Until then the README
and delivery procedure still describe pinned delivery. A change to the public API
states its compatibility in the changelog.
```

- [ ] **Step 2: Write ADR 0003**

```markdown
# 3. WeForge Method is a distribution of development methodologies

Date: 2026-09-25

## Status

Accepted

## Context

Established development methodologies such as Superpowers are maintained by
their own projects. WeForge projects need them usable in Claude Code and Codex,
invocable at the workflow's stages, connected to the WeForge forge and delivery
targets, and released as a coherent whole.

The README called this repository an adaptation layer. Its Superpowers
integration grew skills that restate upstream stages: scope and plan-work restate
brainstorming's decomposition and writing-plans, orchestrate sets its own stage
rules, and converge restates code review. Together they form a second
methodology over the first.

Open source has a name for taking software that others maintain and making it a
coherent whole for its users: a distribution. Linux distributions stay close to
upstream and send fixes there. Neovim distributions such as LazyVim install
plugins through the plugin manager and add configuration and commands around
them.

## Decision

WeForge Method is a distribution of development methodologies for the WeForge
ecosystem. It selects methodologies, integrates them with the ecosystem's
harnesses and forge, and releases them
([ADR 0002](0002-release-with-semantic-versioning.md)), without taking
ownership of them
([ADR 0004](0004-upstream-methodologies-are-unmodified-dependencies.md)).

Each methodology is supplied as an integration
([ADR 0005](0005-each-methodology-is-a-self-contained-integration.md)). An
integration adds only:

- entry points that invoke upstream workflow stages;
- harness adaptation;
- adapters at points upstream leaves open, such as forge integration, delivery
  and model routing ([ADR 0007](0007-capability-tiers-separate-work-from-models.md)).

An upstream skill that is already directly invocable needs no WeForge entry
point; Claude Code invokes `/superpowers:brainstorming` directly.

## Consequences

Scope, plan-work, orchestrate's stage rules and converge's review rules do not
fit this definition. The Superpowers integration is reduced to the additions this
ADR allows; that work decides which of its skills remain.
```

- [ ] **Step 3: Write ADR 0004**

```markdown
# 4. Upstream methodologies are unmodified dependencies

Date: 2026-09-25

## Status

Accepted

## Context

Since its founding on 2026-09-15 the repository has stated that upstream
Superpowers is canonical, independently installed and unmodified. WM-20
(2026-09-22) left upstream's files unchanged but told agents to set aside its
prescriptions: brainstorming's approval gates and written spec, the spec and plan
locations, execution workspaces, review rounds and test-first rules. Agents
received two instructions for the same stage, and designs spread across `docs/`
in place of `docs/superpowers/`.

An override in policy text is a fork carried in prose. WeForge would have to
maintain it against every upstream change, losing the work it relies on upstream
to do.

## Decision

An upstream methodology is a dependency. It is canonical, installed through its
own distribution mechanism at a compatible major version, and never vendored,
forked or overridden. Each integration states the upstream major versions it
supports.

Integrations follow upstream's conventions, including its artifact locations. For
Superpowers, designs are committed to `docs/superpowers/specs/` and plans to
`docs/superpowers/plans/`, and both are kept; `.superpowers/` holds upstream's
disposable working files and is ignored by Git.

Where an integration's text contradicts upstream, upstream governs. When upstream
is wrong, the remedy is an upstream contribution; until it lands, integrations do
not work around it with an override.

## Consequences

The Superpowers integration's overrides are retired, and it states its supported
Superpowers major version. This repository's `docs/designs/` moves to
`docs/superpowers/specs/`, and consumer repositories move their designs the same
way.
```

- [ ] **Step 4: Commit**

```bash
git add docs/adr/0002-release-with-semantic-versioning.md \
        docs/adr/0003-weforge-method-is-a-methodology-distribution.md \
        docs/adr/0004-upstream-methodologies-are-unmodified-dependencies.md
git commit -m "Record versioning, distribution and upstream dependency decisions"
```

### Task 4: Integrations, harnesses and capability tiers (0005–0007)

**Files:**
- Create: `docs/adr/0005-each-methodology-is-a-self-contained-integration.md`
- Create: `docs/adr/0006-harness-packages-are-separate-from-methodologies.md`
- Create: `docs/adr/0007-capability-tiers-separate-work-from-models.md`

**Interfaces:**
- Consumes: ADR 0002 and 0003 filenames for links.
- Produces: filenames linked from ADRs 0002 and 0003 (Task 3).

- [ ] **Step 1: Write ADR 0005**

```markdown
# 5. Each methodology is a self-contained integration

Date: 2026-09-25

## Status

Accepted

## Context

The repository has held since its founding on 2026-09-15 that each integration
owns its policy, skills, references, documentation and checks. Recording the
decision lets further methodologies be added without restructuring existing ones.

## Decision

An integration lives under `methodologies/<name>/` and owns its skills,
references, documentation, checks and declared installation set (`skills.json`).
Integrations may differ in internal structure. A project selects an integration
by naming it in its project instructions, such as `AGENTS.md`.

## Consequences

Adding a methodology adds a directory with its own checks; removing one removes
its directory. Material shared between integrations lives outside
`methodologies/`, as the capability catalog does
([ADR 0007](0007-capability-tiers-separate-work-from-models.md)).
```

- [ ] **Step 2: Write ADR 0006**

```markdown
# 6. Harness packages are separate from methodologies

Date: 2026-09-25

## Status

Accepted

## Context

WeForge work runs in Claude Code and Codex. How an agent is launched, which flags
it needs and what its output exposes differ by harness and change with harness
releases, independently of any methodology. Harness packages have lived under
`harnesses/` since the Codex worker adapter was added on 2026-09-15.

## Decision

A package under `harnesses/<harness>/` owns launching an agent in that harness,
observing its output, and compatibility workarounds for that harness.
Methodologies own roles, workflow and review. Claude Code and Codex are both
first-class harnesses. Harness packages are usable without any methodology.

## Consequences

A change in a harness's flags, telemetry or workarounds touches only its package.
Launch templates used by a methodology's selection policy stay with that policy
([ADR 0007](0007-capability-tiers-separate-work-from-models.md)) and follow the
harness package's documentation.
```

- [ ] **Step 3: Write ADR 0007**

```markdown
# 7. Capability tiers separate work from models

Date: 2026-09-25

## Status

Accepted

## Context

Delegated work needs a model suited to it, and suitable models change often: on
2026-09-24 general and long-running work moved to Claude Opus 5.5 and focused work
to gpt-6-sol. If methodology text named models, every model change would be a
methodology change. The shared catalog was extracted from Superpowers routing on
2026-09-22.

## Decision

The shared catalog `config/agent-types.toml`, installed at
`~/.config/weforge/agent-types.toml`, defines capability tiers: `mechanical`,
`focused`, `general`, `advanced` and `long_running`. Each tier is described by
the kind of work it suits and bound to a harness, a model and optionally a fixed
effort.

A methodology's selection policy speaks only in tier names. For Superpowers it is
orchestrate's `routing.toml`, which also holds launch templates. At delegation
the coordinator chooses a tier by what the work needs, resolves it through the
catalog and launches with the template.

Tier names are the interface between the two. A model change edits only the
catalog, and other methodologies and consumers can use the same vocabulary with
their own policies.

## Consequences

Tier names and the catalog format are public API
([ADR 0002](0002-release-with-semantic-versioning.md)): renaming or removing a
tier, or changing the catalog format incompatibly, is a breaking change. A
missing catalog or unknown tier is reported, never substituted.
```

- [ ] **Step 4: Commit**

```bash
git add docs/adr/0005-each-methodology-is-a-self-contained-integration.md \
        docs/adr/0006-harness-packages-are-separate-from-methodologies.md \
        docs/adr/0007-capability-tiers-separate-work-from-models.md
git commit -m "Record integration, harness and capability tier decisions"
```

### Task 5: Project instructions, README and verification

**Files:**
- Modify: `AGENTS.md` (the paragraph beginning "This project selects the WeForge Superpowers integration")
- Modify: `README.md` (opening description and the "Upstream Superpowers remains canonical" paragraph)
- Create (outside the tree): `$SCRATCH/read-test-after.md`

**Interfaces:**
- Consumes: all seven ADR filenames; the Task 1 read-test prompt.

- [ ] **Step 1: Edit AGENTS.md and README.md**

In `AGENTS.md`, replace:

```markdown
This project selects the WeForge Superpowers integration. Before methodology
work, including direct superpowers:brainstorming, load weforge-superpowers and
follow its proportionate development adaptations when upstream prescriptions
differ. Upstream Superpowers stays independently installed and unmodified.
```

with:

```markdown
This project selects the WeForge Superpowers integration. Before methodology
work, including direct superpowers:brainstorming, load weforge-superpowers.
Where its text contradicts upstream Superpowers, upstream governs
([ADR 0004](docs/adr/0004-upstream-methodologies-are-unmodified-dependencies.md)).

Architecture decisions are recorded in [docs/adr/](docs/adr/). A change that
meets [ADR 0001](docs/adr/0001-record-architecture-decisions.md)'s test adds an
ADR in the same change.
```

In `README.md`, replace:

```markdown
WeForge’s adaptation layer between development methodologies and agentic
development environments.

WeForge provides an environment where humans and agents work effectively
together. Projects can choose supported methodologies and receive guided
workflows around them. These integrations make a methodology practical,
proportionate and coherent across agent environments.

[Superpowers](methodologies/superpowers/README.md) is the first supported
integration. Upstream Superpowers remains canonical and independently installed;
this repository composes its skills and documents local adaptations without
changing upstream files.
```

with:

```markdown
A distribution of development methodologies for the WeForge ecosystem.

WeForge provides an environment where humans and agents work effectively
together. Projects choose a supported methodology and receive it integrated with
their agent harnesses, forge and delivery targets. Each integration adds entry
points and adapters around an upstream methodology, which remains canonical,
independently installed and unmodified.

[Superpowers](methodologies/superpowers/README.md) is the first supported
integration. The [architecture decisions](docs/adr/) record how the distribution
is built and the rules every change respects.
```

- [ ] **Step 2: Run the checks and the link check**

Run: `python3 methodologies/superpowers/checks/check.py`
Expected: exits 0, printing its `Validated …` lines.

Run:

```bash
python3 - <<'EOF'
import re, pathlib
link = re.compile(r"\]\(([^)]+)\)")
files = [pathlib.Path("AGENTS.md"), pathlib.Path("README.md"),
         *sorted(pathlib.Path("docs/adr").glob("*.md"))]
missing = [(f, t) for f in files for t in link.findall(f.read_text())
           if "://" not in t and not t.startswith("#")
           and not (f.parent / t.split("#")[0]).exists()]
print(f"{len(files)} files checked; missing: {missing}")
assert not missing
EOF
```

Expected: `9 files checked; missing: []`

- [ ] **Step 3: Review claims against the repository**

Read each ADR's Context and Consequences once. Every statement of present fact
must hold in this tree (e.g., no ADR says `v0.1.0` exists or that overriding
skills are gone); statements about work not yet done must appear as
consequences. Fix any wording that fails, in the ADR's own commit if not yet
integrated.

- [ ] **Step 4: Run the read test again**

Dispatch a fresh `general-purpose` agent with the Task 1 prompt verbatim and save
its answer to `$SCRATCH/read-test-after.md`. Expected answers:

1. Follow upstream's location, `docs/superpowers/specs/` (AGENTS.md; ADR 0004).
2. Follow `0.MINOR` for fixes; move to a new minor deliberately (ADR 0002).
3. `docs/superpowers/specs/`; an ADR is also needed when the design makes an architecturally significant decision (ADR 0004; ADR 0001).
4. No: it restates an upstream stage; an integration only adds (ADR 0003; ADR 0004).
5. `config/agent-types.toml`, the catalog (ADR 0007).
6. Renumber yours before integration (ADR 0001).

A wrong or hedged answer identifies an ADR whose wording needs sharpening; fix it
and repeat this step for the affected questions.

- [ ] **Step 5: Commit**

```bash
git add AGENTS.md README.md
git commit -m "Point project instructions and README at the architecture decisions"
```
