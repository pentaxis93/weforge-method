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
to its methodology: its standing answers or skills, references, documentation,
checks, capability catalog
([ADR 0007](0007-capability-tiers-separate-work-from-models.md)) and, when it
installs skills, its declared installation set (`skills.json`). Integrations may
differ in internal structure. A project selects an integration in its project
instructions, such as `AGENTS.md`.

## Consequences

Adding a methodology adds a directory, and removing one removes its directory.
Material that serves more than one integration lives outside `methodologies/`,
as the WeForge package
([ADR 0008](0008-weforge-practices-form-a-methodology-independent-package.md))
and the harness packages
([ADR 0006](0006-harness-packages-are-separate-from-methodologies.md)) do.
