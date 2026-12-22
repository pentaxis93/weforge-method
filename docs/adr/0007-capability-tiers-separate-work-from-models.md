# 7. Capability tiers separate work from models

Date: 2026-09-26

## Status

Proposed

Amended 2026-11-09 by [ADR 0022](0022-the-weforge-pack-names-no-methodology-and-a-methodology-s-integration-is-a-pack-beside-it.md): the capability catalog retires with the integration's material, and the city's agent patches bind roles to models.

Amended 2026-12-22 by [ADR 0050](0050-which-model-does-a-kind-of-work-is-a-city-s-table-resolved-by-one-program-refused-at-the-harness-s-doors-and-reported.md): the city's capacity classes are the tiers, and a tier includes its effort.

## Context

Delegated work needs a model suited to it, and suitable models change often. If
methodology text named models, every model change would be a methodology
change.

One catalog shared by every methodology and consumer was rejected. Its tiers
would describe work in WeForge's terms, and each consumer would translate its
own vocabulary into them. For Superpowers, whose delegation points ask for
a cheap, standard or most capable model, that translation took rules of
WeForge's own, including one sending delegated writing to a prose tier where
upstream writes in the session. Tiers that no policy selects would remain
public API, and weforge-gazette's newsroom roles need a vocabulary unlike any
methodology's.

Writing models into the integration's instructions was also rejected: one
catalog lets a model change reach every project on a host with one edit.

## Decision

Each methodology owns a capability catalog at
`methodologies/<name>/agent-types.toml`, which sessions read from the
environment's checkout of this repository
([ADR 0013](0013-weforge-method-installs-as-a-plugin-attached-through-managed-configuration.md)).
Its tiers are the methodology's own names for the models it asks for. Each tier
is bound to a harness, a model and optionally a fixed effort. Methodology text
names tiers, never models; a model change edits only the catalog.

The Superpowers integration's tiers are its model levels: `cheap`, `standard`
and `most_capable`. Its instructions select the tier named for the level
Superpowers asks for
([ADR 0009](0009-the-superpowers-integration-answers-upstream-through-project-instructions.md)).

A methodology's selection policy resolves its tiers and launches each tier's
model and effort on its harness, through the session's own subagent tool when
that tool runs the tier's harness and can set its model and effort, and
otherwise through the harness worker skills
([ADR 0006](0006-harness-packages-are-separate-from-methodologies.md)).

## Consequences

Tier names, the catalog format and its place in the integration's directory are
public API ([ADR 0002](0002-release-with-semantic-versioning.md)): renaming or
removing a tier, moving the catalog or changing its format incompatibly is a
breaking change. Adding a methodology adds its catalog. Consumers outside
Method, such as weforge-gazette, keep their own catalog and selection policy. A
missing catalog or unknown tier is reported, never substituted.
