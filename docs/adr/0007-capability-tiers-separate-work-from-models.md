# 7. Capability tiers separate work from models

Date: 2026-09-25

## Status

Accepted; amended by [ADR 0009](0009-the-superpowers-integration-answers-upstream-through-project-instructions.md)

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
