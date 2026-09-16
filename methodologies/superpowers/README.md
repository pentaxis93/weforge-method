# Superpowers integration

WeForge composes independently installed upstream Superpowers skills through
local adapters. Install upstream through the actual harness's supported plugin
mechanism. Consult its installed instructions; this repository neither vendors
upstream nor changes its files.

The declared installation set is [skills.json](skills.json). Consumers place
each declared directory under `skills/` recursively in both harnesses from a
pinned revision. Installed dependencies, including the shared advance
reference, the runtime reference and its bridge, live inside declared skill
directories; repository-only `references/` is not an installed dependency. The
declaration contains nine skills.
Babbie Ops uses its `vendor/weforge-method` Git submodule and `host method`,
which places these skills with the runtime distribution (`host skills` places
skills only). See [delivery](../../docs/delivery.md#staged-upgrade) for
current state.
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

## Objective advances and direct practices

With accepted intent, use `/orchestrate --once [unit-id]` (Claude) or
`$orchestrate --once [unit-id]` (Codex) for one bounded objective advance.
The optional stable unit ID constrains selection; otherwise use the authoritative
record. These are skill arguments, not an executable or CLI parser. The advance
reconciles evidence, selects useful work, records an assignment and return
condition, composes practices and returns a complete checkpoint and disposition.
Scope, planning, implementation, preparation, review, integration, delivery and
recovery are available according to need; a small settled change can combine
practices within its return condition.

Apply the [objective context rule](skills/weforge-superpowers/references/advance-state.md#objective-context)
for endpoint carry-forward, changes and the shipping default. For example:

| Request | Claude Code | Codex |
|---|---|---|
| One implementation-only objective advance | `/orchestrate --once HELP-1; endpoint: verified implementation; no publication` | `$orchestrate --once HELP-1; endpoint: verified implementation; no publication` |
| Continue that objective in a fresh context | `/orchestrate --once HELP-1` | `$orchestrate --once HELP-1` |
| Supply a saved decision answer | `/orchestrate --once HELP-1; answer Q-1: keep the existing output format` | `$orchestrate --once HELP-1; answer Q-1: keep the existing output format` |

Unknown intent or target needs a saved decision before dependent work; independent
authorized development can proceed. Callers and decision participants can be
humans, agents or programs. Requirements and revisable mechanisms differ by
contract role and rationale, not authorship; no identity attestation is required.

Direct practices retain their documented scope. `/plan-work HELP-1` /
`$plan-work HELP-1` plans the selected unit; `/orchestrate HELP-1` /
`$orchestrate HELP-1` implements it. Bare orchestrate retains the actual request's
development scope and never infers objective-wide authority from ambiguity.

| Stage | Claude Code | Codex |
|---|---|---|
| Brainstorm | `/superpowers:brainstorming` | `$superpowers:brainstorming` |
| Scope | `/scope` | `$scope` |
| Plan work | `/plan-work` | `$plan-work` |
| Implement | `/orchestrate <unit-id>` | `$orchestrate <unit-id>` |
| Integrate | `/converge` | `$converge` |
| Ship | `/ship <release or target>` | `$ship <release or target>` |

Brainstorm remains upstream and hands its broad approved design into scope.
Scope selects one unit with a named consumer, usable result and demonstration;
plan-work owns feedback that revises selection before added work is implemented.
Implement and converge the unit, then repeat. Ship a useful integrated release.
Existing approved stages and authorization carry forward without re-prompting.
Finish necessary authorized local repairs, checks, documentation, checkpoints and
commits within the return condition, honoring earlier endpoints such as
planning-only; name the exact missing authority, decision, failed check or
conflict that stops an external action. A composed practice preserves the
advance's assignment and returns its evidence and next action; handoffs do not
recursively invoke the outer coordinator or expand authority.
Converge keeps its preparation, review/repair and verified integration lifecycle.
A bare direct invocation sets that endpoint; composed or narrower requests keep
their earlier endpoint. It classifies each delta against existing
review before reviewing uncovered substance and interactions; neither round counts
nor new commit IDs decide review.

`/progress` / `$progress` reports current state, checkpoint, stale or conflicting
claims, saved questions, execution/effect uncertainty and the exact next command
with its prerequisite, without writing files or starting work. `/reshape` /
`$reshape` remains independently available and is included in converge. See the
[policy](skills/weforge-superpowers/SKILL.md) and each stage's owning skill.

The invoking model coordinates. Native workers are preferred where available.
Astra/high is the default for demanding creative work and broad review,
Sol/high for ordinary implementation and scoped judgment, Terra/medium for
fully specified mechanical transformations. Caller or project instructions can
override these defaults. Check the runner's allowlist; never silently substitute
an unavailable model. Host access and runtime limitations belong to the consumer.

## State and proportionality

Each coordinated body of work has one authoritative Git-tracked record, named
in project instructions. It owns accepted spec, objective, supplied scope and
constraints, endpoint/target, decisions and rationale, stable unit IDs, outcomes,
dependencies, stages, evidence, questions, blockers and next action. Unit plans and
execution ledgers are subordinate; cross-repository work names one owning record.
Planning, implementation, integration and delivery remain separate checkpoints.
Checkpoints reconcile summary, unit table and plan with observed evidence,
replacing obsolete present-tense status while keeping dated history and limits.

The installed [advance state contract](skills/weforge-superpowers/references/advance-state.md)
defines assignment preparation, consequential checkpoints, complete replacement
and readback, saved answers and recovery. Its completion marker means a complete
record write, not completed work. Returned results name invocation, record,
checkpoint and evidence, with exactly one disposition: `continue`,
`await-decision`, `blocked` or `fulfilled`. Only matching readback supports an
associated result; a failed write reports uncertainty and the last known checkpoint.

`continue` returns to the caller, which may explicitly invoke `orchestrate --once`
again in a fresh Codex or Claude context in the same checkout. Resolve saved
questions by ID; inspect uncertain effects before retrying. A missing or mismatched
result, incomplete block or abandoned temporary file needs reconciliation against
actual evidence. Existing valid decisions and completed work survive continuation.

Where the installed runtime participates, use `/weforge-run` in Claude Code or
`$weforge-run` in Codex to prepare, start, inspect, answer, resume or stop a run.
A bare invocation discovers the checkout's recorded context, reports its current
state and gives one available next action. This caller interface composes the
existing runtime; it does not perform methodology work or grant coordinator
authority. The objective and direct-practice interfaces above remain the managed
coordinator entry points.

Sequential use is arranged by the caller. Inspect the record, relevant Git changes
and available status of known handles; observed conflicts stop affected writes.
No global process inventory, proof of every writer's absence or future runner
records are required. The method supplies no runner, automatic loop, lock, worker
termination or enforced resource accounting. Comparison plus same-filesystem
rename does not enforce exclusion or make linked files and remote effects atomic.
Use an environment's documented runtime protocol when one exists: this
integration documents
[runtime coordination](skills/weforge-superpowers/references/runtime.md) for
checkouts that supply `weforge-run`, covering discovery, direct-practice entry,
the bridge that submits a read-back returned checkpoint, and the harness
observation limits that remain. Source checks
and manual replacement exercises do not establish fresh-harness behavior; see the
roadmap for qualification, integration and delivery evidence and their limits.

Use upstream `writing-plans` for actionable planning with these local exceptions:
resolve consequential decisions and use code examples where they clarify them,
without prewriting or repeating the entire implementation. Detail future units
only enough to understand outcomes and dependencies. Planning validates claims by
inspecting source and running existing checks; drafting or running the planned
implementation, even in a scratch copy, is implementation. Validate changed
behavior and concrete risks, reuse coverage and justify additional harnesses or
release matrices. A reversible edit may use focused inspection/manual checks. Existing
coverage must not be relabeled as a newly demonstrated regression failure.

These adaptations deliberately narrow earlier full-code planning and mandatory
testing prescriptions. Fresh evidence, meaningful behavioral coverage and
substantive review still matter. Keep deferred product work outside reshape and
finishing; revise unsupported architecture when implementation evidence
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
Passing task reviews did not establish that the split served the accepted outcome.
Trace constraints to their role and rationale; revise unsupported choices,
while preserving separation or retry mechanisms justified by real requirements.
Orchestrate owns this feedback; reshape applies it to the complete contribution.

[Import provenance](PROVENANCE.md) and [dated assessments](references/assessment.md)
preserve useful evidence and its limits. Earlier samples sometimes lost
operational rationale despite passing behavioral tests; substantive review
remains necessary. They establish neither arbitrary-repository correctness nor
performance savings.
