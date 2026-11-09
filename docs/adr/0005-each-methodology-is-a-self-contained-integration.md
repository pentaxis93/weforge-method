# 5. Each methodology is a self-contained integration

Date: 2026-09-25

## Status

Proposed

Amended 2026-11-03 by [ADR 0019](0019-the-weforge-pack-is-the-method-in-the-city.md): the plugin and the loader it names are retired; the integration's files stay as material for adoption.

Amended 2026-11-09 by [ADR 0022](0022-the-weforge-pack-names-no-methodology-and-a-methodology-s-integration-is-a-pack-beside-it.md): a methodology's integration is a Gas City pack beside the WeForge pack, not a directory of material.

## Context

Methodologies differ in structure and change at their own pace. Since the
repository's founding on 2026-09-15, each integration has kept everything
specific to its methodology in one place, so that one can be added, upgraded or
removed without disturbing the others.

## Decision

An integration lives under `methodologies/<name>/` and owns everything specific
to its methodology: its files or skills, its routing, references,
documentation, checks and capability catalog
([ADR 0007](0007-capability-tiers-separate-work-from-models.md)). When it
supplies skills, the plugin manifests list their directory
([ADR 0013](0013-weforge-method-installs-as-a-plugin-attached-through-managed-configuration.md)).
Integrations may differ in internal structure.

A project connects through two committed things: `.weforge/method.toml`, which
selects an integration and turns WeForge Method on with `enabled = true`, and a
pointer in its `AGENTS.md` to the `weforge:method` skill. The switch is the one
every WeForge service file carries, under ADR 0010 in weforge-commons
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`): `enabled = false` turns the Method off
and keeps the selection. When the Method is on, the skill's route reads the
selected integration's routing, `routes.toml`, and its files from the installed
plugin, and tells the session which file to read at once and which to read as
it uses each skill.

## Consequences

Adding a methodology adds a directory, and removing one removes its directory.
Material that serves more than one integration lives outside `methodologies/`,
as the WeForge package
([ADR 0008](0008-weforge-practices-form-a-methodology-independent-package.md)),
the harness packages
([ADR 0006](0006-harness-packages-are-separate-from-methodologies.md)) and the
loader, which holds `weforge:method`, do.

Installing WeForge Method updates what every connected project's sessions read,
and a project's own instructions hold only what the project owns.

The route reads a selection without `enabled` as on until every WeForge
member's selection carries the key, and as off from then on.
