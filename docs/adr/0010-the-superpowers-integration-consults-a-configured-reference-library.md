# 10. The Superpowers integration consults a configured reference library

Date: 2026-09-26

## Status

Proposed

## Context

Design work benefits from published books. Search alone cannot say what a book
is about or find where it treats a question phrased in other words. A consulting
practice belongs to Superpowers' design stages, brainstorming and planning, so
it lives in this integration rather than the methodology-independent WeForge
package ([ADR 0008](0008-weforge-practices-form-a-methodology-independent-package.md)).

A library service, database, MCP server and custom reader were rejected as
unnecessary machinery. Keeping the skill in the library's own repository would
tie it to one collection; configuring each project would put an environment's
library in the wrong place. The design is
`docs/superpowers/specs/2026-09-26-lightweight-catalogue-design.md` in
pentaxis93-library (`rad:z3CKpnsm2h5Vp9QC15NMWMfdTUVTS`).

## Decision

The Superpowers integration declares its own skills in
`methodologies/superpowers/skills.json`. Its `library` skill reads
`~/.config/weforge/superpowers/library.toml`, format version 1, with
`format_version` and `catalogue`. The latter names the catalogue's entry point
as an absolute path or a path beginning `~/`. The environment writes this file;
the skill knows no collection of its own.

The instructions' Design research answer applies when the file exists. With no
file, work continues without a library.

## Consequences

The skill name, configuration path and format are public API
([ADR 0002](0002-release-with-semantic-versioning.md)). Installers place this
manifest's skills as they place the others', and an environment with a library
writes the configuration. Delegated reading names a tier, never a model
([ADR 0007](0007-capability-tiers-separate-work-from-models.md)).
