# 1. Record architecture decisions

Date: 2026-09-25

## Status

Proposed

## Context

Decisions about WeForge Method's structure, dependencies and interfaces shape
every later change. When the reason for a decision is written down nowhere, a
later change can undo it without anyone deciding to. A methodology's spec
records how one piece of work is reasoned while the work is under way, and it
does not reach the default branch
([ADR 0014](0014-specs-and-plans-are-working-files-and-docs-holds-documentation.md)),
so the decisions that govern the project need a record of their own.

Michael Nygard's Architecture Decision Records (2011) are the established
open-source form for such decisions. MADR adds decision drivers and option
tables, detail that suits larger decision processes than this project's.

## Decision

Record architecturally significant decisions as ADRs in `docs/adr/`, in Nygard's
format: title, date, status, context, decision and consequences. Rejected
alternatives go in the context, where a reader tempted to reopen the decision
will look.

A decision is architecturally significant when it:

- changes the public API or its compatibility promise
  ([ADR 0002](0002-release-with-semantic-versioning.md));
- adds, drops or changes the terms of a dependency, including an upstream
  methodology;
- changes how the repository's packages divide responsibility; or
- adopts a convention that consumers or other repositories must follow.

The test is whether someone who later finds the result would need the reason to
avoid undoing it. A choice contained inside one package needs no ADR.

Files are named `NNNN-kebab-title.md`, with four-digit numbers assigned in
sequence and never reused. Numbers are unique on `main`: when parallel changes
choose the same number, the one integrated second renumbers.

An ADR is Proposed until a release
([ADR 0002](0002-release-with-semantic-versioning.md)) contains it, and until
then it is revised in place, so each release publishes one coherent set of
decisions. The release that contains an ADR accepts it. A released ADR keeps its
text; a later change of decision is recorded in a new ADR, and the released
one's status becomes "Superseded by NNNN".

An ADR's reasons hold whatever the date, so it names no model, version or other
detail that routine change makes stale; it names the mechanism that holds such
details instead. A released ADR is corrected in place when its text is wrong in
this way and the correction leaves the decision and its reasoning as they were.

When a design makes an architecturally significant decision, the same change
adds an ADR that stands on its own and carries the decision's reasoning, since
the design does not reach the default branch.
An ADR for a decision already in effect says in its context when the decision
was adopted. Where the repository does not yet follow a decision, the ADR's
consequences name the work that brings it into line.

## Consequences

log4brains finds the records at its default location. A change that departs
from a released ADR supersedes it explicitly; one that departs from an unreleased
ADR revises it. ADRs 0002–0009 set out the project's foundation.
