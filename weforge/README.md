# WeForge package

Practices that carry a methodology's work past the point where the methodology
stops, and practices that need no methodology. They never restate a methodology's
stages ([ADR 0008](../docs/adr/0008-weforge-practices-form-a-methodology-independent-package.md)).

| Skill | Claude Code | Codex | Purpose |
|---|---|---|---|
| `ship` | `/ship <patch or release>` | `$ship <patch or release>` | Carry an open patch through reshape, review, merge and delivery |
| `reshape` | `/reshape [selected work]` | `$reshape [selected work]` | Bring selected work to coherent history and maintained explanation |
| `radicle` | discovered by description | discovered by description | Open, update, read back and merge Radicle patches |
| `documentation` | `/documentation [assess\|improve] [target]` | `$documentation [assess\|improve] [target]` | Write, improve or assess documentation |

Ship names no methodology: the project's instructions name the review practices
it uses. The [Superpowers integration](../methodologies/superpowers/README.md)'s
standing answers name them for Superpowers projects.

## Install

Place each directory declared in [skills.json](skills.json) under `skills/`
recursively in both harnesses' skill directories. Babbie's placement is described
in [delivery](../docs/delivery.md).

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
  weforge/skills/documentation
tar -xf "$documentation_stage/source.tar" -C "$documentation_stage"
mkdir -p "$(dirname "$documentation_target")"
cp -R "$documentation_stage/weforge/skills/documentation" \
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

## Checks

`python3 weforge/checks/check.py` checks the manifest, skill definitions and local
links. [Provenance](PROVENANCE.md) records the package's origins.
