# 3. WeForge Method is a distribution of development methodologies

Date: 2026-09-25

## Status

Proposed

Amended 2026-11-03 by [ADR 0019](0019-the-weforge-pack-is-the-method-in-the-city.md): the distribution is the WeForge pack; the plugin and the harness packages it names are retired.

Amended 2026-12-28 by [ADR 74](0074-no-release-is-planned-for-others-so-the-definition-builds-no-environment-to-install.md):
no release is planned for others to install, so the distribution is not
released to them.

## Context

Established development methodologies such as Superpowers are maintained by
their own projects. WeForge projects need them working in Claude Code and Codex,
connected to the Radicle forge and to each project's delivery target, and
released as a coherent whole.

Open source has a name for taking software that others maintain and making it a
coherent whole for its users: a distribution. Linux distributions stay close to
upstream and send fixes there. Neovim distributions such as LazyVim install
plugins through the plugin manager and add configuration and commands around
them.

The alternative was an adaptation layer that reshapes each methodology to
WeForge's needs. Its skills restate the methodology's stages with WeForge's own
rules, and together they become a second methodology over the first, which
WeForge then has to maintain against every upstream change.

## Decision

WeForge Method is a distribution of development methodologies for the WeForge
ecosystem. It selects methodologies, integrates them with the ecosystem's
harnesses, forge and delivery, and releases them
([ADR 0002](0002-release-with-semantic-versioning.md)); the methodologies remain
their maintainers'
([ADR 0004](0004-upstream-methodologies-are-dependencies.md)).

Each methodology is supplied as an integration
([ADR 0005](0005-each-methodology-is-a-self-contained-integration.md)). An
integration supplies what connects the methodology to WeForge:

- entry points where the methodology offers none;
- harness adaptation;
- adapters at points the methodology leaves open, such as its choice points, the
  forge, delivery and the binding of its model guidance to concrete models
  ([ADR 0007](0007-capability-tiers-separate-work-from-models.md)).

A skill the methodology already makes invocable is used as it ships; Claude Code
invokes `/superpowers:brainstorming` directly.

## Consequences

Each methodology's workflow runs as its maintainers wrote it, and WeForge's
additions sit around it. Practices WeForge needs beyond the point where a
methodology stops live in their own package
([ADR 0008](0008-weforge-practices-form-a-methodology-independent-package.md)).
