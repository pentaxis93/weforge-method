# Superpowers integration

WeForge composes independently installed upstream Superpowers skills through
local adapters. Install upstream through the actual harness's supported plugin
mechanism. Consult its installed instructions; this repository neither vendors
upstream nor changes its files.

The declared installation set is [skills.json](skills.json). Consumers place
each declared directory under `skills/` recursively in both harnesses from a
pinned revision. Installed dependencies, including the shared advance reference,
the configured routing reference, the runtime reference and its bridge, live
inside declared skill directories; repository-only `references/` is not an
installed dependency. The
declaration contains ten method skills, including standalone `documentation`.
Babbie Ops uses its `vendor/weforge-method` Git submodule and `host method`,
which places these skills with the runtime distribution (`host skills` places
skills only). Babbie also places the Codex harness's `codex-worker`, making eleven
skills across those sets. A repin containing `documentation` adds it to both
profiles; placement replaces a differing same-name skill tree. See
[delivery](../../docs/delivery.md#staged-upgrade) for current state.
Installation paths, host access and toolchains belong to Babbie's recipe docs.

## Standalone documentation assessment and improvement

[Documentation](skills/documentation/SKILL.md) requires no other skill,
upstream Superpowers installation or project integration. It improves documentation
by default, judging explanation, organization and prose against the reader’s needs
and checking consequential claims against technical sources. Assessment leaves
the assessed material unchanged and returns findings;
improvement assesses, edits within scope and returns a verified, reviewable diff
with unresolved findings. New documentation uses improvement mode; maintenance
is repeated use. Reshape composes it when documentation matters to selected work
and remains accountable for its findings.

To install it alone, obtain a local Git checkout of WeForge Method containing the
desired committed revision. Set `documentation_revision` to its full commit SHA
containing the skill, and retain that SHA with the installation. A base revision
from before the skill was added cannot supply it. From Bash, replace the example
paths and SHA below; choose the target for the consuming repository:

```bash
(
set -euo pipefail
documentation_source=/absolute/path/to/weforge-method
documentation_revision=FULL_COMMIT_SHA_CONTAINING_THE_SKILL
documentation_target=/absolute/path/to/consumer/.agents/skills/documentation
# For Claude Code instead: /absolute/path/to/consumer/.claude/skills/documentation
if [[ -e "$documentation_target" || -L "$documentation_target" ]]; then
  printf 'Destination already exists: %s\n' "$documentation_target" >&2
  exit 1
fi
documentation_stage=$(mktemp -d)
trap 'rm -rf -- "$documentation_stage"' EXIT
git -C "$documentation_source" archive --format=tar \
  --output="$documentation_stage/source.tar" "$documentation_revision" \
  methodologies/superpowers/skills/documentation
tar -xf "$documentation_stage/source.tar" -C "$documentation_stage"
mkdir -p "$(dirname "$documentation_target")"
cp -R "$documentation_stage/methodologies/superpowers/skills/documentation" \
  "$documentation_target"
)
```

The destination must be absent; reconcile an existing installation deliberately.
Repeat with the other target to install for both harnesses. Copy the complete
directory, including any `references/` directory present at the selected revision.
The current skill is one `SKILL.md`, including its source attribution and MIT
notice. See [provenance](PROVENANCE.md#documentation-skill) for origin and reuse.

Start a fresh session in the consuming repository. Confirm the discovered
`documentation` skill and the path actually loaded, then use either harness:

| Codex | Claude Code | Behavior |
|---|---|---|
| `$documentation [target or request]` | `/documentation [target or request]` | Improve documentation |
| `$documentation improve [target or request]` | `/documentation improve [target or request]` | Explicit improvement |
| `$documentation assess [target or request]` | `/documentation assess [target or request]` | Findings without editing assessed material |

Omit the brackets themselves. With no target, the skill uses material already
selected in context, or otherwise authored documentation in the current repository.
Describe audience, scope, constraints and desired outcome in ordinary language;
there is no mandatory assignment form or executable parser. For example:

- `$documentation README.md for newcomers deciding whether to use this project`
- `/documentation improve docs/guide.md; explain the choices before the commands`
- `$documentation assess` (uses the contextual selection or repository default)
- `/documentation README.md in assessment mode; return findings without edits`

Explicit read-only instructions override the improvement default, including
existing callers that request assessment mode in prose. Improvement authorizes
documentation changes within scope, not executable behavior changes, normative
amendments, commits or publication by itself. Reshape passes its selected material,
constraints and return condition; it uses improvement for authorized repairs and
`assess` or read-only prose when it needs findings alone.

File placement alone does not demonstrate discovery or successful use; retain
fresh-session loading and task evidence when qualifying an installation.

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

The invoking model coordinates and may work directly when delegation is not
needed. For delegated work, read the operator's menu (schema 4 or 5), then select the
judgment the prepared mission requires (`mechanical`, `focused`, `general` or
`advanced`) and independently the reasoning depth it needs (`low`, `medium`,
`high` or `xhigh`). Start substantive work at `general`, justify lower tiers,
use `advanced` for design/planning/deeper reasoning or substantive prose
authoring, and keep review at `general` or below. Dispatch both through the
shared interface with the brief and the rationale for each; do not choose a
native/vendor launcher or supply a separate model. The installed
[configured-routing reference](skills/weforge-superpowers/references/routing.md)
documents configuration, examples, request/result JSON, required skills,
standalone and managed usage, and recovery. Both vocabularies are fixed by the
method, so a skill never names a model; what the operator owns and edits is
which harness and model each tier resolves to and the permission profile each
harness runs under. Supplied permissions and authority
remain controlling, and no unavailable route is silently substituted. Host
access and runtime limitations belong to the consumer.

The caller chooses the invoking session's model at launch. For the Run stages it
commissions, schema 5 adds one separate `long_running_coordinator` assignment:
explicit `practice: orchestrate` and `practice: converge` select that assignment
and its fixed effort through route schema 4. Other stages and every delegated
worker, including independent reviewers, keep ordinary judgment and effort
selection. This does not add a tier or change direct practices outside Run.
The [routing reference](skills/weforge-superpowers/references/routing.md) supplies
the exact configuration and stage shapes. Placement never edits the operator's
configuration; migration and installed qualification are separate delivery work.

Shared
[work preparation](skills/weforge-superpowers/references/preparation.md) lets an
economical coordinator dispatch ready assignments with ordinary local discretion,
and shared [solution assessment](skills/weforge-superpowers/references/assessment.md)
supplies the criteria and boundaries at which stronger judgment is commissioned.
Plan-work, orchestrate, reshape and converge use both without new commands.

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
existing runtime. The invoking session remains the coordinator: it selects one
practice, constructs the stage instruction from the record, plan, assignment,
exclusions and return condition, and assesses the returned receipt before any
new selection. A stage does the supplied practice only; workers report to that
stage and cannot control the run. The objective and direct-practice interfaces
above remain available alongside this managed coordinator entry point.

New named runs default to verified shipping unless the caller states a narrower
endpoint. For example, `$weforge-run HELP-1; endpoint: verified implementation;
no publication` (or the Claude equivalent) leaves integration and delivery for a
later selection. A fresh session in the same workspace may continue a returned
`continue` result by naming the unit again. A stopped run never implies resume:
the caller must explicitly request it. Supply saved answers by their recorded ID;
running, unsettled or ownership-barred state calls for inspection/waiting, a
failed receipt calls for effect inspection and a concrete recovery, and a
fulfilled endpoint has no next stage. Optional `--progress` gives stderr-only
observations; a checkpoint, log or recorded activity is not evidence that a
process is live. See the agent-facing [Run skill](skills/weforge-run/SKILL.md)
and the [runtime JSON reference](skills/weforge-superpowers/references/runtime.md)
for the implementation boundary; users do not author those JSON payloads.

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
