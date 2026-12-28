# 2. Release with Semantic Versioning

Date: 2026-09-25

## Status

Proposed

Amended 2026-12-28 by [ADR 74](0074-no-release-is-planned-for-others-so-the-definition-builds-no-environment-to-install.md):
no release is planned for others to install, so no public API is declared for
one, no changelog is kept for one and no consumer follows a version line.

## Context

A consumer needs to know which revisions it can take without re-examining
compatibility. WeForge Method has revisions but no versions: Babbie takes each
merge to `main`, and nothing tells it whether a merge is compatible with what it
installed before.

Semantic Versioning is the open-source convention for stating compatibility, and
it requires a project to declare its public API. Radicle can make tags canonical
through canonical-reference rules in the repository identity.

Starting at 0.0.1 was considered. Tools resolve `^0.0.1` to exactly that
version, so consumers would have to upgrade explicitly at every release.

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
- capability tier names
  ([ADR 0007](0007-capability-tiers-separate-work-from-models.md));
- the behavioral contracts that projects rely on.

A release is made when there is something worth delivering, and `CHANGELOG.md`
describes each one following Keep a Changelog.

The first release is `v0.1.0`. While the major version is 0, a minor bump
signals a breaking change and a patch is compatible, as Cargo and npm resolve
`^0.MINOR`. Consumers follow `0.MINOR`, taking any patch within it and moving to
a new minor deliberately. From 1.0.0, consumers follow a major version.

## Consequences

Consumers follow a version line rather than individual revisions. Before
`v0.1.0` the public API receives an enumerated declaration, `CHANGELOG.md` and
the canonical-tag rule are added, and the delivery procedure moves to following
`0.MINOR`; until then, Babbie takes each merge to `main`. A change to the public
API states its compatibility in the changelog.
