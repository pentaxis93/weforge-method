# 3. WeForge Method is a distribution of development methodologies

Date: 2026-09-25

## Status

Accepted

## Context

Established development methodologies such as Superpowers are maintained by
their own projects. WeForge projects need them usable in Claude Code and Codex,
invocable at the workflow's stages, connected to the WeForge forge and delivery
targets, and released as a coherent whole.

The README called this repository an adaptation layer. Its Superpowers
integration grew skills that restate upstream stages: scope and plan-work restate
brainstorming's decomposition and writing-plans, orchestrate sets its own stage
rules, and converge restates code review. Together they form a second
methodology over the first.

Open source has a name for taking software that others maintain and making it a
coherent whole for its users: a distribution. Linux distributions stay close to
upstream and send fixes there. Neovim distributions such as LazyVim install
plugins through the plugin manager and add configuration and commands around
them. The [design](../superpowers/specs/2026-09-25-foundational-adrs-design.md) gives the reasoning in full.

## Decision

WeForge Method is a distribution of development methodologies for the WeForge
ecosystem. It selects methodologies, integrates them with the ecosystem's
harnesses and forge, and releases them
([ADR 0002](0002-release-with-semantic-versioning.md)), without taking
ownership of them
([ADR 0004](0004-upstream-methodologies-are-unmodified-dependencies.md)).

Each methodology is supplied as an integration
([ADR 0005](0005-each-methodology-is-a-self-contained-integration.md)). An
integration adds only:

- entry points that invoke upstream workflow stages;
- harness adaptation;
- adapters at points upstream leaves open, such as forge integration, delivery
  and binding upstream's model guidance to concrete models
  ([ADR 0007](0007-capability-tiers-separate-work-from-models.md)).

Upstream describes the capability each role needs; each integration's capability
catalog binds that capability to concrete models. A selection rule that contradicts upstream's
guidance falls under ADR 0004.

An upstream skill that is already directly invocable needs no WeForge entry
point; Claude Code invokes `/superpowers:brainstorming` directly.

## Consequences

Scope, plan-work, orchestrate's stage rules and converge's review rules do not
fit this definition. The Superpowers integration is to be reduced to the
additions this ADR allows; that work decides which of its skills remain. Until
it lands, upstream governs where they conflict
([ADR 0004](0004-upstream-methodologies-are-unmodified-dependencies.md)).
