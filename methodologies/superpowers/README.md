# Superpowers integration

WeForge composes independently installed upstream Superpowers skills through
local adapters. Install upstream through the actual harness's supported plugin
mechanism. Consult its installed instructions; this repository neither vendors
upstream nor changes its files.

The declared installation set is [skills.json](skills.json). Consumers place
each declared directory under `skills/` recursively in both harnesses from a
pinned revision. Installed dependencies, including the shared durable-state,
delegation, preparation and assessment references and the orchestrate skill's
`routing.toml`, live inside declared skill directories; repository-only
`references/` is not an installed dependency. The declaration contains nine
method skills, including standalone `documentation`. Babbie Ops uses its
`vendor/weforge-method` Git submodule and `host method`, which places these
skills (`host skills` places skills only). Babbie also places the Codex harness's
`codex-worker`, making ten skills across those sets. Placement replaces a
differing same-name skill tree. See [delivery](../../docs/delivery.md).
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

## Orchestrate and direct practices

With accepted intent, `/orchestrate <unit-id>` (Claude) or `$orchestrate <unit-id>`
(Codex) carries the unit through verified shipping to the project's established
delivery target. The session receiving the instruction coordinates; the caller
chose its model. It reconciles the record with actual source and Git state,
selects the next useful practice, performs or delegates it, assesses the result
and continues. It stops when the endpoint is verified, a decision is needed, a
concrete blocker prevents dependent work, or the caller says stop. These are skill
arguments, not an executable or CLI parser.

State an earlier endpoint in prose, and answer a saved question by its ID:

| Request | Claude Code | Codex |
|---|---|---|
| Carry a unit to verified shipping | `/orchestrate HELP-1` | `$orchestrate HELP-1` |
| Stop at verified implementation | `/orchestrate HELP-1; endpoint: verified implementation, no publication` | `$orchestrate HELP-1; endpoint: verified implementation, no publication` |
| Continue with a saved decision answered | `/orchestrate HELP-1; answer Q-1: keep the existing output format` | `$orchestrate HELP-1; answer Q-1: keep the existing output format` |

Unknown intent or target needs a saved decision before dependent work; independent
authorized development can proceed. Callers and decision participants can be
humans, agents or programs. Requirements and revisable mechanisms differ by
contract role and rationale, not authorship; no identity attestation is required.
There is no background runner or automatic restart: after an interruption, a
fresh session orchestrating the same unit recovers from the record, source,
commits and logs.

Each practice is also directly invocable with its documented scope:

| Stage | Claude Code | Codex |
|---|---|---|
| Brainstorm | `/superpowers:brainstorming` | `$superpowers:brainstorming` |
| Scope | `/scope` | `$scope` |
| Plan work | `/plan-work` | `$plan-work` |
| Implement through delivery | `/orchestrate <unit-id>` | `$orchestrate <unit-id>` |
| Integrate | `/converge` | `$converge` |
| Ship | `/ship <release or target>` | `$ship <release or target>` |

Brainstorm remains upstream and hands its broad approved design into scope.
Scope selects one unit with a named consumer, usable result and demonstration;
plan-work owns feedback that revises selection before added work is implemented.
Implement and converge the unit, then ship a useful integrated release.
Existing approved stages and authorization carry forward without re-prompting.
Finish necessary authorized local repairs, checks, documentation, record updates
and commits within the endpoint, honoring earlier endpoints such as
planning-only; name the exact missing authority, decision, failed check or
conflict that stops an external action. A practice composed under orchestrate
works within its assignment and returns its evidence and next action to the
coordinator. Converge keeps its preparation, review/repair and verified
integration lifecycle. A bare direct invocation sets that endpoint; composed or
narrower requests keep their earlier endpoint. It classifies each delta against
existing review before reviewing uncovered substance and interactions; neither
round counts nor new commit IDs decide review.

`/progress` / `$progress` reports current state, stale or conflicting claims,
saved questions, uncertainty and the exact next command with its prerequisite,
without writing files or starting work. `/reshape` / `$reshape` remains
independently available and is included in converge. See the
[policy](skills/weforge-superpowers/SKILL.md) and each stage's owning skill.

## Delegation

The coordinator may work directly when delegation is not needed. For delegated
work it reads [`routing.toml`](skills/orchestrate/routing.toml), beside the
orchestrate skill, and follows the
[delegation reference](skills/weforge-superpowers/references/routing.md). The file
holds shared selection guidance and any number of described tiers, each naming a
harness, a model and an optional fixed effort, plus each harness's command
launch prefix. The initial tiers are `mechanical`, `focused`, `general`,
`advanced` and `long_running`. The coordinator selects the tier by the judgment
the prepared assignment requires. It uses the tier's fixed effort when one is set
(`long_running` fixes `high`) and otherwise chooses effort (`low`, `medium`,
`high` or `xhigh`) independently. Start substantive work at `general`, justify lower
tiers, use `advanced` for design, planning, deeper reasoning or substantive prose
authoring, and keep review at `general` or below. It launches a native subagent
when that honors the exact selection, otherwise the configured command, whose
permission-bypass flag reflects that delegated agents are unrestricted here.
An unavailable model or setting is reported, never substituted.

To change a model or add a tier, edit `routing.toml` and commit it; the file is
placed with the skill, so every installation carries the same configuration.
Model assignments live only in that file; practice skills never name a model.
`long_running` is a choice for delegated work and never changes the invoking
session's model.

Shared [work preparation](skills/weforge-superpowers/references/preparation.md)
lets a coordinator delegate ready assignments with ordinary local discretion,
and shared [solution assessment](skills/weforge-superpowers/references/assessment.md)
supplies the criteria and boundaries at which independent judgment is commissioned.
Plan-work, orchestrate, reshape and converge use both without new commands.

## State and proportionality

Each coordinated body of work has one authoritative Git-tracked record, named
in project instructions. It owns accepted spec, objective, supplied scope and
constraints, endpoint/target, decisions and rationale, stable unit IDs, outcomes,
dependencies, stages, evidence, questions, blockers and next action. Unit plans
and worker output are subordinate; cross-repository work names one owning record.
Planning, implementation, integration and delivery remain distinct. The installed
[durable state](skills/weforge-superpowers/references/durable-state.md) reference
defines how practices read before writing, keep entries current in place with
ordinary edits and commits, save questions and recover after interruption.
Concurrent work uses separate worktrees; a writer never overwrites a change it
did not read.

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
