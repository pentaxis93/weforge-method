# Superpowers integration

WeForge Method helps agents build products that are good at their purpose. Its
Superpowers integration puts that judgment into design, briefs, implementation,
review and delivery, in the terms of each product's own craft and tradition.
Correctness, simplicity and verification support the product outcome.

The integration composes independently installed upstream Superpowers skills
through local adapters. Install upstream through the actual harness's supported
plugin mechanism and consult its installed instructions. Upstream stays
independently installed and unmodified.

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
`codex-worker`, making ten skills across the two sets. Both `host method` and
`host skills` place the catalog before skills in both profiles. Placement
reconciles managed payloads with the pinned source. See [delivery](../../docs/delivery.md).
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

Project instructions state what the product is and whom it serves, its tradition
and standard, what a win looks like for a change, the working culture contributors
carry, and commands, interfaces, delivery targets and constraints. Contributors
design, brief and review in that culture's terms. When a purpose statement is
absent, agents infer it from maintained product material, state the inference,
suggest adding it to project instructions and continue the work.

Both harnesses can share one text by keeping the instructions in `AGENTS.md`
and placing exactly `@AGENTS.md` in `CLAUDE.md`. Installation makes skills available;
project instructions select the integration. Check in a fresh session that project
instructions and policy are loaded before direct brainstorming.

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

Converge obtains independent review of whether the contribution makes the product
better at its purpose, then of the engineering that supports it. Purpose defects
block acceptance just as correctness defects do. Review actual changes and
interactions, reassess material repairs and record the purpose verdict beside the
check results. Ship verifies delivery at the target and separately names any
product-level evidence still owed.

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
begins briefs with the product's purpose and tradition, addressing authors of its
substance as practitioners. The coordinator checks that each brief's proportions
match where product value lies. [Solution assessment](skills/weforge-superpowers/references/assessment.md)
judges that value first, then engineering quality. Commission additional assessment
for a concrete unresolved question or material risk; converge supplies independent
acceptance review before integration.

## Proportionality and evidence

Ordinary open-source contribution practice is the baseline. Use artifacts for
the questions they answer: commits explain changes, issues frame work, review
discussion holds verdicts, documentation explains the product and roadmaps describe
direction. Planning, delegation and review scale to the judgment the work needs.
The policy's upstream adaptations apply to direct and composed invocations alike.

The policy's [verification rules](skills/weforge-superpowers/SKILL.md#verification)
bind results to Git trees and relevant environments. Practices share applicable
results, including through fast-forward integration, and choose checks by the
question and its cost. Complete output stays with open work outside the tracked
tree; review discussion carries the verdict. Reviewers receive existing results
and investigate their own questions. The policy distinguishes an isolated failure
from a blocking one and requires claims to rest on applicable results.

Reshape carries lasting explanation into maintained homes and deletes working
material before delivery. Authors regenerate affected prose sections as wholes,
stating the current design directly for readers who know nothing of its history.
Examples, fixtures, test data and documentation express the product's culture.

Planning may inspect source and existing results; drafting the intended
implementation belongs to implementation authority. Resume from source, Git,
discussion and available results, checking uncertain effects before retrying.
Protect concurrent work and report planned, implemented, integrated and shipped
facts distinctly.

See [worked examples](references/workflow-examples.md) and
[focused verification](checks/README.md) for scope, continuation and evidence.

## Why adapt

Upstream supplies design, planning, execution, review and verification practices.
The integration directs their judgment toward the product and scales their use
to the contribution. Skill qualification judges whether agents make the product
behave better through their choices, actions and artifacts. Packaging checks and
individual scenarios each have limits; neither establishes general reliability
or performance savings.

Reassess upstream entry points, platform tools and review/finishing semantics
on upgrades. Actual tool schemas are authoritative.
[Import provenance](PROVENANCE.md) explains source attribution.
