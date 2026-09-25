# 2. Release with Semantic Versioning

Date: 2026-09-25

## Status

Accepted

## Context

WeForge Method has had revisions but no versions. Consumers could only follow a
commit: Babbie consumes the repository as a Git submodule, so every change
reached it by moving a pinned revision and repeating delivery verification.
Pinning was never weighed as a project decision; it followed from the absence
of releases.

Semantic Versioning is the open-source convention for stating compatibility. It
requires a project to declare its public API. Radicle can make tags canonical
through canonical-reference rules in the repository identity.

Starting at 0.0.1 was rejected: tools resolve `^0.0.1` to exactly that version,
so every release would need a deliberate upgrade, which is pinning under another
name. The [design](../superpowers/specs/2026-09-25-foundational-adrs-design.md) gives the reasoning in full.

## Decision

Versions follow Semantic Versioning 2.0.0 and are annotated Git tags
`vMAJOR.MINOR.PATCH`. The repository identity carries an `xyz.radicle.crefs`
rule for `refs/tags/*`, so a tag becomes canonical when the delegate threshold
agrees.

The public API is:

- the names and invocations of installed skills;
- configuration file formats, including the capability catalog's
  `format_version`;
- required installation placement;
- capability tier names ([ADR 0007](0007-capability-tiers-separate-work-from-models.md));
- the behavioral contracts that projects rely on.

Releases are deliberate, made when there is something worth delivering.
`CHANGELOG.md` describes each release following Keep a Changelog.

The first release is `v0.1.0`. While the major version is 0, a minor bump signals
a breaking change and a patch is compatible, as Cargo and npm resolve
`^0.MINOR`. Consumers follow `0.MINOR`: they may take any patch within it without a
compatibility decision, and move to a new minor deliberately. From 1.0.0, consumers follow a major version.

## Consequences

Consumers stop pinning revisions. Before `v0.1.0`, the public API receives an
enumerated declaration, `CHANGELOG.md` and the canonical-tag rule are added, and
delivery guidance changes so consumers follow `0.MINOR`. Until then the README
and delivery procedure still describe pinned delivery. A change to the public API
states its compatibility in the changelog.
