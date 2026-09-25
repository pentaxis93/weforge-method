# 8. WeForge practices form a methodology-independent package

Date: 2026-09-25

## Status

Accepted

## Context

[ADR 0003](0003-weforge-method-is-a-methodology-distribution.md) limits an
integration to entry points, harness adaptation and adapters at points upstream
leaves open. WeForge work also needs practices no methodology supplies: carrying
an open patch through reshape, review, merge and delivery, operating the Radicle
forge, and writing documentation. Superpowers ends at merging a branch or opening
a pull request.

These practices lived inside the Superpowers integration, bound to its policy, and
each future integration would have had to copy them. A `methodologies/weforge/`
directory would mislabel them, because a methodology is maintained upstream. The
[design](../superpowers/specs/2026-09-25-upstream-conformance-design.md) gives the
reasoning in full.

## Decision

`weforge/` is a methodology-independent package. Like an integration
([ADR 0005](0005-each-methodology-is-a-self-contained-integration.md)), it owns
its skills, references, documentation, checks and declared installation set
(`skills.json`). Its practices carry a methodology's work past the point where the
methodology stops, or need no methodology, and never restate one of its stages.
Where a practice needs the methodology, as ship needs review, the project's
instructions name the methodology's own practice.

## Consequences

Integrations stay within ADR 0003 and hand work to the package; a new integration
reuses it unchanged. Consumers install the package's manifest. The package's skill
names are public API ([ADR 0002](0002-release-with-semantic-versioning.md)).
