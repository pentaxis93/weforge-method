# 6. Harness packages are separate from methodologies

Date: 2026-09-25

## Status

Proposed

Amended 2026-11-03 by [ADR 0019](0019-the-weforge-pack-is-the-method-in-the-city.md): the harness packages are retired, not ported.

## Context

WeForge work runs in Claude Code and Codex. How an agent is launched, which flags
it needs and what its output exposes differ by harness and change with harness
releases, independently of any methodology. Harness packages have lived under
`harnesses/` since the Codex worker adapter was added on 2026-09-15.

A session delegating work needs launch details wherever it runs, including in a
project that holds none of WeForge Method's source.

## Decision

A package under `harnesses/<harness>/` owns how an agent is launched and
observed in that harness: its invocation, flags, telemetry and compatibility
workarounds. Its worker skill carries these in installable form, so any session
that delegates to the harness can use them. Claude Code and Codex are both
first-class harnesses, and their packages serve any methodology or consumer.

## Consequences

A change in a harness's flags, telemetry or workarounds touches only its package.
A selection policy chooses a tier from its methodology's catalog
([ADR 0007](0007-capability-tiers-separate-work-from-models.md)) and passes the
tier's model and effort to a worker skill; the worker launches what it is given
and reads no catalog. Both worker skills are installed in both harness
profiles, so a session can delegate to either harness.
