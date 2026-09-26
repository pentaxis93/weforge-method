# 6. Harness packages are separate from methodologies

Date: 2026-09-25

## Status

Accepted

## Context

WeForge work runs in Claude Code and Codex. How an agent is launched, which flags
it needs and what its output exposes differ by harness and change with harness
releases, independently of any methodology. Harness packages have lived under
`harnesses/` since the Codex worker adapter was added on 2026-09-15.

## Decision

A package under `harnesses/<harness>/` owns how an agent is launched and
observed in that harness: its documented invocation, flags, telemetry and
compatibility workarounds.
Methodologies own roles, workflow and review. Claude Code and Codex are both
first-class harnesses. Harness packages are usable without any methodology.

## Consequences

A change in a harness's flags, telemetry or workarounds touches only its package.
Launch templates live in each harness package's worker skill, where consumers can
install them. A worker launches the model and effort its caller supplies and
reads no methodology's catalog; the caller's selection policy chooses them
([ADR 0007](0007-capability-tiers-separate-work-from-models.md)).
