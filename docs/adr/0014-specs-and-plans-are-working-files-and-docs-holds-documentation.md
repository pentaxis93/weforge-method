# 14. Specs and plans are working files, and `docs/` holds documentation

Date: 2026-10-04

## Status

Proposed

## Context

Superpowers commits a spec and a plan for each piece of architectural work, to
`docs/superpowers/specs/` and `docs/superpowers/plans/`. Its brainstorming and
writing-plans skills give these locations as defaults that a project's
preference overrides, and say nothing about how long a spec or plan is kept.
Two weeks after this repository began keeping them, its `docs/` held 15
documents a reader might look for (13 decision records, the delivery procedure
and the roadmap) and 18 specs and plans. Each described its work as intended on
the day it was designed. Nothing updated them, and they sat where a reader
expects current documentation; an agent reading one has no cue to doubt it.

Established projects keep design proposals as dated, frozen records, usually
outside the code repository, as Rust keeps its RFCs, Kubernetes its enhancement
proposals and Go its design documents; Rust and Go track a proposal's
implementation in an issue. Spec Kit and OpenSpec, both tooling for AI agents,
commit task lists beside their specs, and both keep maintained specifications as
the source of truth, apart from the files of a single change. IronPLC measured
the plans its agents committed: 239 files, about 13% of its tracked text, with
228 of 237 never revised after their first commit. Google's documentation guide
prefers a small set of fresh and accurate documents to a large one in
disrepair, and treats a design document, once the code exists, as an archive of
decisions rather than as documentation.

Three alternatives were considered. Keeping specs and plans on the default
branch leaves readers with the stale documents described above. An archive
directory, as OpenSpec and CockroachDB keep, holds the same documents under
another name, and [ADR 0011](0011-discarded-work-is-deleted-not-archived.md)
deletes what a project has decided not to keep rather than archiving it.
Committing them on the branch under top-level `specs/` and `plans/` keeps them
out of `docs/` while work is under way, but adds configuration to Superpowers
for a difference nobody sees after the merge.

WeForge projects also had no written convention for where documentation goes or
how to keep it current, so each project and each agent decided again.

## Decision

A change's own design and execution files are working files: they design or
execute one change and have no use once it is delivered. Each methodology
integration names its methodology's working files; for Superpowers they are the
spec and the plan. A maintained specification, such as a protocol
specification, an API contract or a schema, describes the system as it is and
is reference documentation.

Working files are committed on the work's branch, at the methodology's own
locations, where each stage session reads them, and the delivered tree does not
hold them. Reshape, which ship runs on the open patch before review and merge,
inspects each working file the patch adds and carries what lasts to where a
reader looks for it:

- a decision that meets [ADR 0001](0001-record-architecture-decisions.md)'s
  test goes into an ADR, with its reasoning;
- a contract or exact behavior in effect goes into reference documentation;
- a procedure someone will follow goes into a guide;
- rationale a reader of the finished work needs goes into the documentation, or
  into the ADR whose decision it supports.

Reshape preserves scope decisions and does not make them. A requirement within
the agreed scope that the patch does not meet blocks the merge until it is
implemented or the caller removes it from scope. Work the files defer, or that
the caller agrees to defer, becomes an issue, reusing one that already asks for
it. Work rejected or superseded during the change becomes nothing. The patch
description records each removed file's disposition: where its lasting content
went, that it was already covered and where, or that it is obsolete.

The forge keeps every revision of a patch. Before anything is rewritten, ship
records in the patch description a revision whose blob IDs match the working
files as reshape assesses them, publishing the head first when they differ,
with how to retrieve them. An interruption therefore loses nothing, and a
reviewer or a resuming session reads the files there. Reshape then rewrites the
patch's commits so that none of them adds or modifies a working file. Before
the merge, ship checks every commit the patch introduces, merge commits
included, and the resulting tree. The requirement covers the patch's own
commits; a working file already on the default branch is removed by a later
commit, and its old history stays. A correction made after reshape never takes
the working files back, and a change of scope approved in review is recorded in
the patch description.

By default, the repository root holds what a visitor meets first: the README,
guidance for agents and, when the project takes outside contributions,
contributor guidance. `docs/` holds documentation a reader would look for,
maintained specifications among it, with decision records in `docs/adr/`. A
component's README documents that component, and source carries docstrings and
comments. Other maintained material sits where its own convention places it,
such as a changelog at the root. A project keeps the smallest set of documents
that serves its readers and changes documentation in the same patch as what it
describes. It corrects a document that still serves a reader and deletes one
whose purpose has ended or that another document covers. Decision records are
kept as history; a superseded one is marked and links its replacement. When a
reader can no longer pick their document from the file names in a flat
`docs/`, the project sorts `docs/` by the reader's need, following Diátaxis.

The [documentation skill](../../weforge/skills/documentation/SKILL.md) states
the layout and when it grows, [reshape](../../weforge/skills/reshape/SKILL.md)
and [ship](../../weforge/skills/ship/SKILL.md) carry working files off the
patch, and the Superpowers integration's
[instructions](../../methodologies/superpowers/instructions.md) commit them on
the branch.

## Consequences

A WeForge project's default branch holds no working file. Its ADRs carry their
own reasoning and its documentation carries the explanation; the working files
stay retrievable from the patch's earlier revision. Removing them changes the
patch's added lines, so ship leaves them out when it compares the change with a
recorded review. A link to a working file from any other file would break at
merge, so the repository check rejects one. Other WeForge repositories that
hold specs and plans on their default branches remove them, each in its own
patch.
