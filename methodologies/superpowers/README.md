# Superpowers integration

WeForge composes independently installed upstream Superpowers skills through
local adapters. Install upstream through the actual harness's supported plugin
mechanism. Consult its installed instructions; this repository neither vendors
upstream nor changes its files.

The declared installation set is [skills.json](skills.json). Consumers place
each declared directory under `skills/` recursively in both harnesses from a
pinned revision. Shared delegation, preparation and assessment references and
orchestrate's `routing.toml` live inside declared skill directories;
repository-only `references/` is not an installed dependency. The shared
[agent catalog](../../config/agent-types.toml) is a separate required configuration
artifact, installed at `~/.config/weforge/agent-types.toml` in the invoking user's
home. It is not part of either skill-name manifest.

The declaration contains nine method skills, including standalone `documentation`.
Babbie Ops consumes its `vendor/weforge-method` Git submodule and also places
`codex-worker`, making ten skills across the two sets. Delivery of this revision
requires catalog support in both `host method` and `host skills`: each places the
catalog before skills in both profiles; `host method` additionally retires old
runtime payloads. Placement replaces a differing same-name skill tree. See
[delivery](../../docs/delivery.md).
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
follow its proportionate development adaptations when upstream prescriptions
differ. Upstream Superpowers stays independently installed and unmodified.
```

Project instructions also supply build commands, interfaces, delivery targets and
explicit constraints. No methodology tracking file or roadmap is required.
Installation makes skills available; project instructions make the selection
effective. No dispatcher intercepts upstream commands. Check in a fresh session
that project instructions and policy are loaded before direct brainstorming.

## Orchestrate and direct practices

`/orchestrate <work>` (Claude) or `$orchestrate <work>` (Codex) accepts a description,
issue, patch or existing ID. It carries selected work through verified shipping
to the project's established delivery target unless the request names an earlier
endpoint. The invoking session coordinates; the caller chose its model. It
inspects source, Git, relevant discussion and available results, performs or
delegates useful work, checks the result and continues within that endpoint.
These are skill arguments, not an executable or CLI parser.

| Request | Claude Code | Codex |
|---|---|---|
| Carry an existing issue to verified shipping | `/orchestrate HELP-1` | `$orchestrate HELP-1` |
| Correct help text without publication | `/orchestrate correct the help example; endpoint: verified implementation, no publication` | `$orchestrate correct the help example; endpoint: verified implementation, no publication` |
| Continue with a decision answered | `/orchestrate HELP-1; keep the existing output format` | `$orchestrate HELP-1; keep the existing output format` |

Clarify a consequential choice or missing target before dependent actions, while
finishing independent authorized work. Callers and decision participants can be
humans, agents or programs. Required outcomes and revisable mechanisms differ by
contract role and rationale, not authorship. No identity attestation is required.
After interruption, resume from available facts and inspect uncertain external
effects before repeating them; there is no automatic restart or required ledger.

Each practice is also directly invocable within its documented scope:

| Practice | Claude Code | Codex |
|---|---|---|
| Brainstorm | `/superpowers:brainstorming` | `$superpowers:brainstorming` |
| Scope broad work | `/scope` | `$scope` |
| Plan where useful | `/plan-work` | `$plan-work` |
| Implement through delivery | `/orchestrate <work>` | `$orchestrate <work>` |
| Prepare and integrate | `/converge` | `$converge` |
| Ship | `/ship <release or target>` | `$ship <release or target>` |

Use clarification, planning, implementation and review when the work needs them;
these names do not mandate a sequence or handoff. Reuse settled choices and
supplied authority without repeated approval or finishing menus. A routine fix
can proceed with a short explanation and focused checks; a consequential
interface change still needs design and compatibility scrutiny. No methodology
ID, plan file, record update or saved next command is required.

Converge keeps substantive independent review, verified repairs, publication and
verified integration within the request's endpoint. Review actual changes and
interactions and reassess material repairs. Metadata changes and new commit IDs
alone need no extra review round or coverage ledger. Ship verifies the delivered
result at the target; a passing test or local merge is not shipment.

`/progress` / `$progress` reports facts, uncertainty, blockers and a useful next
action without writing files or starting work. It can use existing records but
needs none. `/reshape` / `$reshape` prepares a coherent contribution independently
or within converge. See the [policy](skills/weforge-superpowers/SKILL.md) and each
practice for its scope and behavior.

## Delegation

The coordinator may work directly without a written exemption. Delegate when it
helps; an available worker does not justify manufacturing an assignment. For delegated
work it reads [`routing.toml`](skills/orchestrate/routing.toml), beside the
orchestrate skill, then the catalog that file names, following the
[delegation reference](skills/weforge-superpowers/references/routing.md). Routing
holds development selection guidance and harness launch templates. The catalog
holds capability descriptions, harnesses, models and optional fixed effort.
The initial tiers are `mechanical`, `focused`, `general`,
`advanced` and `long_running`. The coordinator selects the tier by the judgment
the prepared assignment requires. It uses the tier's fixed effort when one is set
(`long_running` fixes `high`) and otherwise chooses effort (`low`, `medium`,
`high` or `xhigh`) independently. Start substantive work at `general`, justify lower
tiers, use `advanced` for design, planning, deeper reasoning or substantive prose
authoring, and keep review at `general` or below. It launches a native subagent
when that honors the exact selection, otherwise the configured command, whose
permission-bypass flag reflects that delegated agents are unrestricted here.
An unavailable model or setting is reported, never substituted.

To change a model or add a tier, edit `config/agent-types.toml` in Method source
and commit it; update routing guidance if it names a changed tier. Deliver the
catalog and skills from the same pin. Model assignments live in the catalog;
practice skills never name a model. The home-relative catalog path has no project
override, environment expansion or source-checkout fallback.
`long_running` is a choice for delegated work and never changes the invoking
session's model.

Shared [work preparation](skills/weforge-superpowers/references/preparation.md)
helps assemble ready assignments with ordinary local discretion.
[Solution assessment](skills/weforge-superpowers/references/assessment.md)
supplies substantive criteria and findings. Commission additional assessment for
a concrete unresolved question or material risk; no automatic boundary schedule
or explanation of which boundaries apply is required. Independent acceptance
review before integration remains part of converge.

## Proportionality and evidence

Ordinary open-source contribution practice is the baseline. Use artifacts for
the questions they answer: commits explain changes, issues frame work, review
discussion holds findings, documentation explains software and roadmaps describe
direction. Existing useful documents can remain, but their continuing purpose
determines maintenance. Do not reproduce an inherited ledger merely because it
is a local convention or preserve obsolete material because a process record
cites it.

The policy explicitly adapts upstream mandatory spec/plan files, exhaustive
full-code plans, repeated approval gates, execution ledgers, per-task review
rounds, model escalation, test quotas and finishing menus. These adaptations
apply equally to direct and composed invocations. Upstream remains unmodified.
No replacement ledger, archive or tracking runtime is introduced.

Verify changed behavior and concrete risks, reuse coverage and run required
project checks. New harnesses and release matrices need a concrete purpose.
Focused inspection or manual checks can cover reversible edits; significant
behavior changes still need meaningful tests. Existing coverage is not a newly
demonstrated regression failure. Planning may inspect source and run existing
checks; drafting the planned implementation, even in a scratch copy, is
implementation and remains outside a planning-only request.

Use ordinary review discussion and existing tool results as evidence sufficient
for conclusions, without reproducing them across summaries and files. Keep
consequential limitations visible. Resume from source, Git, discussion and
available results, checking uncertain effects before retrying. Protect concurrent
work. Report planned, implemented, integrated and shipped facts distinctly;
recording success does not perform an action.

See [worked examples](references/workflow-examples.md) and
[focused verification](checks/README.md) for scope, continuation and evidence.

## Why adapt

Upstream supplies useful design, planning, execution, review and verification
practices. The integration scales their use to the contribution while preserving
engineering judgment and configurable delegation. Prompt composition is not a
typed policy API: reassess changed upstream entry points, platform tools and
review/finishing semantics on upgrades. Actual tool schemas are authoritative.

Architectural feedback matters: in a seed deployment, an agent-proposed account
split prompted permission repairs, a status bridge and an ownership catalogue.
Passing task reviews did not establish that the split served the accepted outcome.
Trace constraints to their role and rationale; revise unsupported choices while
preserving separation or retry mechanisms justified by real requirements.

[Import provenance](PROVENANCE.md) explains source attribution. Earlier samples
sometimes lost operational rationale despite passing behavioral tests; substantive
review remains necessary. Proportionate-development trials also exposed scope
violations and unnecessary interface complexity. These individual observations
establish neither general reliability, arbitrary-repository correctness nor
performance savings.
