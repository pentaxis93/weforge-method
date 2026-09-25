# 2. Release with Semantic Versioning

Date: 2026-09-25

## Status

Proposed

## Context

A consumer needs to know which revisions it can take without re-examining
compatibility. WeForge Method has revisions but no versions: Babbie consumes the
repository as a Git submodule, so each change reaches Babbie as a new pinned
revision followed by full delivery verification.

Semantic Versioning is the open-source convention for stating compatibility, and
it requires a project to declare its public API. Radicle can make tags canonical
through canonical-reference rules in the repository identity.

Starting at 0.0.1 was considered. Tools resolve `^0.0.1` to exactly that version,
so consumers would have to upgrade explicitly at every release. The
[design](../superpowers/specs/2026-09-25-foundational-adrs-design.md) gives the
reasoning in full.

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

A release is made when there is something worth delivering, and `CHANGELOG.md`
describes each one following Keep a Changelog.

The first release is `v0.1.0`. While the major version is 0, a minor bump signals
a breaking change and a patch is compatible, as Cargo and npm resolve
`^0.MINOR`. Consumers follow `0.MINOR`, taking any patch within it and moving to a
new minor deliberately. From 1.0.0, consumers follow a major version.

## Consequences

Consumers follow a version line rather than individual revisions. Before
`v0.1.0` the public API receives an enumerated declaration, `CHANGELOG.md` and
the canonical-tag rule are added, and the delivery procedure moves to following
`0.MINOR`; until then, delivery pins a revision. A change to the public API
states its compatibility in the changelog.
