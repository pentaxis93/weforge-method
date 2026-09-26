# The Superpowers integration owns its capability catalog

## Outcome

Superpowers asks for a model at each delegation point in its own terms: a cheap,
standard or most capable model. A project developing with Superpowers gets
exactly that model, and nothing else in the standing answers chooses one. The
catalog is the Superpowers integration's own, with one tier per Superpowers
model level and no WeForge rule layered over them.

The shared catalog tried to serve every methodology and consumer at once, so its
tiers described work in WeForge's terms and each consumer translated its own
vocabulary into them. The translation was the Superpowers integration's
"description fits" rule and its "Authoring" rule, which sent writing that
upstream does in the session to a subagent tier. Each consumer's vocabulary is
its own: a catalog works best when its tier names are the methodology's.

## Decisions

### An installed catalog per methodology

Model bindings stay in one installed file per methodology rather than in each
project's standing answers. A model change is then one edit on the host for
every project that selects the integration, instead of an edit to every
project's `AGENTS.md`.

- Source: `methodologies/superpowers/agent-types.toml`. `config/` is removed.
- Installed: `~/.config/weforge/superpowers/agent-types.toml`. The path names
  its owner, and another methodology's catalog installs beside it.
- Format: unchanged, `format_version = 1`.

### Superpowers' tiers are its model levels

| Tier | Superpowers asks for | Harness | Model | Effort |
|---|---|---|---|---|
| `cheap` | a fast, cheap model | codex | `gpt-5.6-luna` | high |
| `standard` | a standard model | codex | `gpt-6-sol` | high |
| `most_capable` | the most capable available model | claude | `claude-opus-5-5` | high |

Each description names the Superpowers level the tier serves; which work gets
which level stays upstream's to say. `advanced`, `long_running` and the proposed
`skill_authoring` are not carried over: no selection policy chooses them.
Writing a skill with a particular model means running the session that invokes
writing-skills on that model, since upstream writes skills in the session.

### Standing answers

The Delegation answer names the tiers: where Superpowers asks for a cheap,
standard or most capable model, use the tier of that name in
`~/.config/weforge/superpowers/agent-types.toml`: `cheap`, `standard` or
`most_capable`. The Authoring answer is removed. Launch, effort and
no-substitution rules are unchanged.

### Workers launch a model and effort

Once catalogs belong to methodologies, a harness worker cannot know which one
to read, and ADR 0006 makes harness packages usable without any methodology.
The caller resolves its tier and reports an unavailable tier; it chooses the
worker by the tier's harness and passes the model and effort. `claude-worker`
and `codex-worker` launch exactly the model and effort they receive and report
what the harness refuses, never substituting.

### Checks

Catalog validation moves from `checks/check.py` into a new
`methodologies/superpowers/checks/check.py`, listed among the root check's
package checks. Beyond the existing format rules and negative fixtures, it
requires the tier names to be exactly `cheap`, `standard` and `most_capable`,
and requires the standing answers in the integration README to name the
installed path and each tier.

### Architecture decision

No ADR has been released, so the set is revised in place into one coherent
version. ADR 0007 records that each methodology owns its catalog, with
Superpowers' tiers as its model levels, and keeps its principle that methodology
text names tiers, not models. ADRs 0005, 0006 and 0009 are revised to match, with
no amendment chains between them. ADR 0001 states the rule this follows: an ADR
is revised in place until a release contains it, and only a released ADR is
immutable.

## Consumers

- **Projects selecting the integration** replace their Delegation answer and
  delete their Authoring answer. This repository's `AGENTS.md` is one.
- **Babbie** places the catalog from the new source to the new destination and
  deletes `.config/weforge/agent-types.toml`. This joins Babbie's open issue
  4fb9daf, which already gates delivery of the current Method revision.
- **Gazette** reads `~/.config/weforge/agent-types.toml` and selects `advanced`
  and `general`. It stops resolving its roles when this change is delivered.
  Gazette's own tiers and skills are separate work.

Tier names and installed placement are public API under ADR 0002. No version has
been released, so the break reaches consumers through their pinned revisions.

## Verification

- `python3 checks/check.py` passes, including the new integration check, and
  fails when a tier is renamed or the README's answers name a different path.
- No maintained document outside `docs/superpowers/` and `docs/adr/` names
  `config/agent-types.toml`, the old installed path, or the removed tiers.
- In a fresh Claude Code session on a fixture selecting the integration, a
  subagent-driven run launches implementers and reviewers on the tier matching
  the level Superpowers asked for, with that tier's model, through the
  appropriate worker.
