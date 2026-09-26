# 5. Each methodology is a self-contained integration

Date: 2026-09-25

## Status

Accepted

## Context

The repository has held since its founding on 2026-09-15 that each integration
owns its policy, skills, references, documentation and checks. Recording the
decision lets further methodologies be added without restructuring existing ones.

## Decision

An integration lives under `methodologies/<name>/` and owns its skills,
references, documentation, checks, capability catalog
([ADR 0007](0007-capability-tiers-separate-work-from-models.md)) and declared
installation set (`skills.json`).
Integrations may differ in internal structure. A project selects an integration
by naming it in its project instructions, such as `AGENTS.md`.

## Consequences

Adding a methodology adds a directory with its own checks; removing one removes
its directory. Material shared between integrations lives outside
`methodologies/`, as the WeForge package
([ADR 0008](0008-weforge-practices-form-a-methodology-independent-package.md))
and the harness packages
([ADR 0006](0006-harness-packages-are-separate-from-methodologies.md)) do.
