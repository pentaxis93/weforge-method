# WeForge package

A methodology takes work as far as an open proposal, or a finished branch. The
WeForge package supplies the practices that follow from there in WeForge
projects, and one that any documentation work can use
([ADR 0008](../docs/adr/0008-weforge-practices-form-a-methodology-independent-package.md)).

| Skill | Invocation | Purpose |
|---|---|---|
| `weforge-method.loop` | found by its description | How a feature runs in a city: its records, who closes each, and how its work is found, claimed and filed |
| `weforge-method.ship` | `/weforge-method.ship <proposal or release>` | Carry an open proposal through reshape, review, merge, and delivery |
| `weforge-method.forge` | found by its description | Act on a project's forge through `weforge-forge`: propose, read back, review, merge and withdraw changes, push branches and tags, and take up and close issues |
| `weforge-method.reshape` | `/weforge-method.reshape [selected work]` | Bring selected work to coherent history and maintained explanation |
| `weforge-method.radicle` | found by its description | Inspect a Radicle repository beneath the forge program, read what outsiders wrote safely, and keep patches that commits depend on |
| `weforge-method.documentation` | `/weforge-method.documentation [assess\|improve] [target]` | Write, improve, or assess documentation |
| `weforge-method.notebook` | found by its description | The liaison's: its own notebook, when to read and write it, and how what it learns climbs into its instructions |
| `weforge-method.items` | found by its description | Keep the liaison's items and take each up from its record |
| `weforge-method.leave-note` | `/weforge-method.leave-note` | Make the liaison's conversation ready to be left by recording what matters and capturing what is still in motion |
| `weforge-method.fresh-start` | `/weforge-method.fresh-start` | Restart the liaison at an item boundary, by its choice or the operator's call |
| `weforge-method.handover` | found by its description | Write a feature's handover, whether as the liaison or the Mayor |
| `weforge-method.harnesses` | found by its description | Run a coding harness's CLI, agy, codex or claude, with the model and effort meant, and keep what is learned about it |
| `weforge-method.derivation` | found by its description | Derive a design whose principles are settled in one pass, review its spec by another family, and approve it; the method's one text, which whatever carries a design to its designer is to carry whole |
| `weforge-method.packet` | found by its description | Cut by hand a packet for a design or formulation outside the city's host |
| `weforge-method.design-desk` | found by its description | The brainstorm hand's: derive its feature's design, from the readiness test and the packet to the review, its triage, and the approval |

Ship reviews with whatever practice the project's instructions name. In a city
that imports Superpowers, that practice is Superpowers' `requesting-code-review`
and `receiving-code-review`.

## Install

Gas City installs the skills from the pack under the import name. The pack does
not serve the Codex harness. A city that imports `weforge-method` gives its
sessions `weforge-method.loop`, `weforge-method.ship`, `weforge-method.forge`,
`weforge-method.reshape`, `weforge-method.radicle`,
`weforge-method.documentation`, `weforge-method.notebook`,
`weforge-method.items`, `weforge-method.leave-note`,
`weforge-method.fresh-start`, `weforge-method.handover`,
`weforge-method.harnesses`, `weforge-method.derivation`,
`weforge-method.packet`, and `weforge-method.design-desk`.

## Documentation on its own

[Documentation](documentation/SKILL.md) stands alone: installed by itself,
it works in any repository. By default it improves documentation, judging
explanation, organization, and prose against what the reader needs and checking
consequential claims against technical sources, and returns a verified,
reviewable diff with any unresolved findings. Asked for an assessment, it leaves
the material unchanged and returns findings. Writing new documentation and
maintaining existing documentation use the same practice. Reshape uses it when
documentation matters to the work it prepares.

To install it alone, take a local checkout of WeForge Method and choose a
revision that contains `skills/documentation`; keep that commit's full
SHA with the installation. From Bash, replace the example paths and SHA, and
choose the target for the consuming repository:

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
  skills/documentation
tar -xf "$documentation_stage/source.tar" -C "$documentation_stage"
mkdir -p "$(dirname "$documentation_target")"
cp -R "$documentation_stage/skills/documentation" \
  "$documentation_target"
)
```

The script stops if the destination already exists, so an earlier installation
is replaced deliberately. Run it again with the other target to install for both
harnesses. It copies the whole skill directory, including the source attribution
and MIT notice inside `SKILL.md`; [provenance](PROVENANCE.md#documentation-skill)
records the skill's origins.

Then start a fresh session in the consuming repository and confirm that the
`documentation` skill loaded from the installed path. A copy installed this way
is named `documentation`, without the pack's prefix, in either harness:

| Codex | Claude Code | Behavior |
|---|---|---|
| `$documentation [target or request]` | `/documentation [target or request]` | Improve documentation |
| `$documentation improve [target or request]` | `/documentation improve [target or request]` | Improve, stated explicitly |
| `$documentation assess [target or request]` | `/documentation assess [target or request]` | Return findings and leave the material unchanged |

Leave out the brackets. Without a target, the skill works on the material already
in context, or else on the repository's authored documentation. Describe the
audience, scope, constraints, and desired outcome in ordinary language, for
example:

- `$documentation README.md for newcomers deciding whether to use this project`
- `/documentation improve docs/guide.md; explain the choices before the commands`
- `$documentation assess` (the material in context, or the repository's documentation)
- `/documentation README.md; findings only, no edits`

A request that asks only for findings, in words or with `assess`, gets an
assessment. Improvement edits documentation within the requested scope; changes
to code or to normative meaning, commits, and publication belong to the work that
surrounds it. Reshape passes its selected material, constraints, and what it needs
back, and asks for improvement or assessment accordingly.

## Checks

`cargo test --test skills --test links` checks the skill definitions and the
repository's local links; `nix flake check` runs them. The crate's tests that
need `bd` and Dolt run only under `nix flake check` or inside `nix develop`,
since the flake puts both on `PATH`, and a `cargo` outside them may run on a
host that has neither.
[Provenance](PROVENANCE.md) records the package's origins.
