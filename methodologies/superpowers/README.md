# Superpowers integration

WeForge composes independently installed upstream Superpowers skills through
local adapters. Install upstream through the actual harness's supported plugin
mechanism. Consult its installed instructions; this repository neither vendors
upstream nor changes its files.

The declared installation set is [skills.json](skills.json). Consumers place
each declared directory under `skills/` in both harnesses from a pinned revision.
Babbie Ops uses its `vendor/weforge-method` Git submodule and `host skills`.
Installation paths, host access and toolchains belong to Babbie's recipe docs.

## Select the integration for a project

Put the following in the project's `AGENTS.md` and `CLAUDE.md`, or in shared
project instructions demonstrably loaded by both harnesses:

```text
This project selects the WeForge Superpowers integration. Before methodology
work, including direct superpowers:brainstorming, load weforge-superpowers and
follow its workflow, scope, proportionality and durable-state adaptations when
upstream prescriptions differ. The authoritative work record is <existing path>.
```

Replace `<existing path>` with suitable Git-tracked project-native material.
Scope uses `docs/roadmap.md` only if none exists. Installation makes skills
available; project instructions make this methodology selection effective.
No dispatcher intercepts the upstream command. Check in a fresh session that
the project instructions and policy are loaded before direct brainstorming.

## Developer journey

| Stage | Claude Code | Codex |
|---|---|---|
| Brainstorm | `/superpowers:brainstorming` | `$superpowers:brainstorming` |
| Scope | `/scope` | `$scope` |
| Plan work | `/plan-work` | `$plan-work` |
| Implement | `/orchestrate` | `$orchestrate` |
| Integrate | `/converge` | `$converge` |
| Ship | `/ship <release or target>` | `$ship <release or target>` |

Brainstorm remains upstream and hands its broad approved design into scope.
Select one useful implementation, detail its technical work, implement and
converge it, then repeat. Ship when a useful integrated release is ready.
Existing approved stages and authorization carry forward. These are handoffs,
not requirements to re-prompt the user at each transition.

`/progress` / `$progress` reports current state, blockers and the exact next
command without starting work. `/reshape` / `$reshape` remains independently
available and is included in converge. See the
[policy](skills/weforge-superpowers/SKILL.md) and each stage's owning skill.

The invoking model coordinates. Native workers are preferred where available.
Astra/high is the default for demanding creative work and broad review,
Sol/high for ordinary implementation and scoped judgment, Terra/medium for
fully specified mechanical transformations. User or project instructions can
override these defaults. Check the runner's allowlist; never silently substitute
an unavailable model. Host access and runtime limitations belong to the consumer.

## State and proportionality

Each coordinated body of work has one authoritative Git-tracked record, named
in project instructions. It owns the objective, stable unit IDs, outcomes,
dependencies, stages, blockers, supporting links and next action. Unit plans and
execution ledgers are subordinate; cross-repository work names one owning record.
Planning, implementation, integration and delivery remain separate checkpoints.

Use upstream `writing-plans` for actionable planning with these local exceptions:
resolve consequential decisions and use code examples where they clarify them,
without prewriting or repeating the entire implementation. Detail future units
only enough to understand outcomes and dependencies. Validate changed behavior
and concrete risks, reuse coverage and justify additional harnesses or release
matrices. A reversible edit may use focused inspection/manual checks. Existing
coverage must not be relabeled as a newly demonstrated regression failure.

These adaptations deliberately narrow earlier full-code planning and mandatory
testing prescriptions. Fresh evidence, meaningful behavioral coverage and
substantive review still matter. Keep deferred product work outside reshape and
finishing; revise agent-derived architecture when implementation evidence
challenges its justification.

See [worked examples](references/workflow-examples.md) and
[focused verification](checks/README.md) for scope, continuation and evidence.

## Why adapt

Upstream supplies framing, planning, task execution, review and verification.
The integration supplies coherent stage handoffs, scope and durable state while
keeping procedure in the skills that own each stage. Prompt composition is not
a typed policy API: reassess changed upstream entry points, platform tools and
review/finishing semantics on upgrades. Actual tool schemas are authoritative.

Architectural feedback matters: in a seed deployment, an agent-proposed account
split prompted permission repairs, a status bridge and an ownership catalogue.
Passing task reviews did not establish that the split served the user outcome.
Trace constraints to their source; revise unsupported agent-derived choices,
while preserving separation or retry mechanisms justified by real requirements.
Orchestrate owns this feedback; reshape applies it to the complete contribution.

[Import provenance](PROVENANCE.md) and [dated assessments](references/assessment.md)
preserve useful evidence and its limits. Earlier samples sometimes lost
operational rationale despite passing behavioral tests; substantive review
remains necessary. They establish neither arbitrary-repository correctness nor
performance savings.
