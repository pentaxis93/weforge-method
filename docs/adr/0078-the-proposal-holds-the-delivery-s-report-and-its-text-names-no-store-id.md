# 78. The proposal holds the delivery's report, and its text names no store ID

Date: 2026-12-30

## Status

Proposed

Amends [ADR 0025](0025-the-mayor-reads-three-layers-and-a-part-s-beads-and-build-inputs-are-derived-from-the-approved-plan.md).

## Context

Each delivery committed a report under `docs/evidence/` that hardly anyone
opened, and the reports were among the largest things the repositories held.
What a reader needs of a delivery is short: the result, how it was checked and
by whom, what may still go wrong and how to go back. Its readers are the
reviewer, whoever merges, and whoever later asks why a commit stands, and all
of them have the proposal.

A proposal is public wherever its repository is, and cannot be taken back once
sent. The committed report passed a check for store IDs before it was proposed;
the proposal's own title and description passed none. The check of
[ADR 0059](0059-what-a-city-writes-to-github-passes-the-project-s-own-check-in-an-account-the-sessions-are-not.md)
is a project's own, holds what only that project knows, and stands only before
GitHub on a machine with a sender.

## Decision

The proposal's description is the delivery's report, and publish commits no
file. The review's record stays tied to the head it read.

`weforge-forge` refuses, as `store-id`, a proposal's title or description or a
review's record that names an ID of any scope of the city, on either forge,
before it opens the forge. A text it cannot judge is not sent: the city unknown,
its scopes unreadable or the body not text. The writer names what the ID stands
for and sends again. The check is the factory's and needs no setting; a
project's own check still stands behind it where there is one.

The record for every WeForge repository is weforge-commons ADR 0062, in
`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`.

## Consequences

A fact a build would have written only in its report is written in the proposal
or nowhere. `propose` and `review` need the city, from `GC_CITY` or `--city`.

The check is against mistakes, not against a session that means to get round it:
a session holds the node's key and can push without `weforge-forge`, and an
encoded or split ID passes. It reads no commit message and no issue's text, and
it knows no private matter but the IDs.

A build begun under the older formula keeps its instructions, which commit the
report and run `weforge-evidence-check`. That program stays installed until no
such build is open.
