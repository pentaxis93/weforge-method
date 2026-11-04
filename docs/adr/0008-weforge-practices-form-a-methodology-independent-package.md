# 8. WeForge practices form a methodology-independent package

Date: 2026-09-25

## Status

Proposed

Amended 2026-11-03 by [ADR 0019](0019-the-weforge-pack-is-the-method-in-the-city.md): the package's skills ship in the pack, named `weforge-method.<skill>`, not in a plugin.

## Context

[ADR 0003](0003-weforge-method-is-a-methodology-distribution.md) scopes an
integration to what connects a methodology to WeForge. WeForge work also needs
practices that begin where a methodology stops, or that need no methodology at
all: carrying an open patch through reshape, review, merge and delivery,
operating the Radicle forge, and writing documentation. Superpowers stops at
merging a branch or opening a pull request.

Kept inside an integration, these practices would be tied to one methodology,
and each new integration would need its own copy. A `methodologies/weforge/`
directory would present them as a methodology maintained upstream, which they
are not.

## Decision

`weforge/` is a methodology-independent package. Like an integration
([ADR 0005](0005-each-methodology-is-a-self-contained-integration.md)), it owns
its skills, references, documentation and checks, and the plugin manifests list
its skill directory
([ADR 0013](0013-weforge-method-installs-as-a-plugin-attached-through-managed-configuration.md)).
Its practices begin where a methodology's workflow ends, or stand on their own.
Where a practice needs the methodology, as ship needs review, the project's
instructions name the methodology's own practice.

## Consequences

Integrations hand finished work to the package, and a new integration reuses it
as it is. Consumers get the package's skills by installing the plugin. The
package's skill names are public API
([ADR 0002](0002-release-with-semantic-versioning.md)).
