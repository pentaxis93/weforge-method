# 1. Record architecture decisions

Date: 2026-09-25

## Status

Accepted

## Context

WeForge Method's foundational decisions existed only in code and in designs for
individual pieces of work. Without a record of why they were made, a later change
could reverse one without anyone deciding to. WM-20 (2026-09-22) set aside
upstream Superpowers prescriptions while describing itself as a repair of
WeForge's own process, and consumers pinned revisions because the project
released no versions. Neither was weighed as a decision about the project's
architecture.

Superpowers designs in `docs/superpowers/specs/` are working records of
individual pieces of work. They show how one change was reasoned, not which
decisions govern the project.

Michael Nygard's Architecture Decision Records (2011) are the established
open-source form for recording decisions. MADR adds decision drivers and option
tables, detail that suits larger decision processes than this project's. The
[design](../superpowers/specs/2026-09-25-foundational-adrs-design.md) gives the reasoning for this series in full.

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
avoid undoing it. A choice contained inside one package needs no ADR. An ADR
records a positive decision; the absence of something is not a decision.

Files are named `NNNN-kebab-title.md`, with four-digit numbers assigned in
sequence and never reused. A number must be unique on `main`: when parallel
changes choose the same number, the change integrated second renumbers before
integration.

An ADR lands with status Accepted in the change that adopts its decision; review
of that change is its proposal. Until a release contains it, an ADR is revised in
place, so each release publishes one coherent set. A released ADR is not edited
except for its status: reversing its decision takes a new ADR, and the released
one's status becomes "Superseded by NNNN".

When a Superpowers design makes an architecturally significant decision, the
same change adds an ADR that stands on its own and links the design for detail.

An ADR recording a decision already in effect says in its context when the
decision was adopted. An ADR records a decision, not compliance: where the
repository does not yet conform, its consequences name the work that brings it
into line.

## Consequences

log4brains finds the records at its default location. A change that contradicts a released ADR supersedes it explicitly or
does not land; one that contradicts an unreleased ADR revises it. ADRs 0002–0007 record the project's foundation.
