# 5. Each methodology is a self-contained integration

Date: 2026-09-25

## Status

Proposed

## Context

Methodologies differ in structure and change at their own pace. Since the
repository's founding on 2026-09-15, each integration has kept everything
specific to its methodology in one place, so that one can be added, upgraded or
removed without disturbing the others.

## Decision

An integration lives under `methodologies/<name>/` and owns everything specific
to its methodology: its instructions or skills, references, documentation,
checks and capability catalog
([ADR 0007](0007-capability-tiers-separate-work-from-models.md)). When it
supplies skills, the plugin manifests list their directory
([ADR 0013](0013-weforge-method-installs-as-a-plugin-attached-through-managed-configuration.md)).
Integrations may differ in internal structure. A project selects an integration
in `.weforge/method.toml`, and WeForge Method's loader brings that integration's
instructions into each session.

## Consequences

Adding a methodology adds a directory, and removing one removes its directory.
Material that serves more than one integration lives outside `methodologies/`,
as the WeForge package
([ADR 0008](0008-weforge-practices-form-a-methodology-independent-package.md)),
the harness packages
([ADR 0006](0006-harness-packages-are-separate-from-methodologies.md)) and the
instructions loader do.

Installing WeForge Method updates the instructions of every project that selects
an integration, and a project's own instructions hold only what the project owns.
