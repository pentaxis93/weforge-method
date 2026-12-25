# 70. A model line takes its newest release and keeps its proof

Date: 2026-12-25

## Status

Proposed

Amends [ADR 0027](0027-a-route-s-proof-belongs-to-a-pair-and-is-kept-standing.md)
and
[ADR 0052](0052-which-model-does-a-kind-of-work-is-a-city-s-table-resolved-by-one-program-and-refused-at-the-harness-s-doors.md)
on what a route's proof belongs to, and ADR 0052 on who changes the table: the
Mayor changes a model line's ID there to take its newer release.

## Context

The rule is to run each family's newest model, and a release took long to reach
a city. A proof named one versioned model ID, so a newer release in a proven
line was a new, unproven pair, and each kind had to be proved on it, a run at a
time, before `route assign` would choose it. Nothing looked for releases either:
`models-current` reported them only when someone ran `gc doctor`.

Rejected: a second file or an overlay that can name a model, which is one more
place to disagree with `capacity.toml`; new keys in the table for a model's line
or window, which its ID already carries; and an order that runs `policy apply`
itself, which would change what the city runs on with no one having read the
release's name.

## Decision

A route's proof belongs to a kind of work on a model line, at its tier's effort.
A line is a provider and the family a model's ID names. An ID no family is read
from is a line of its own. The long-window suffix `[1m]` does not make another
line. A change of effort, or of the harness's command or version, still makes a
pair due a smoke test.

`wake-doctor` compares the lines `capacity.toml` names with the providers' model
lists and tells the Mayor of a newer release, by the record
[ADR 0068](0068-the-watch-tells-what-became-true-in-one-letter-and-names-what-stands-every-six-hours.md)
gives the watch: when it is first found, and every six hours while the table
does not name it.

The Mayor takes a release by putting its ID in place of the old one in
`capacity.toml` and running `policy apply`. Git is the way back. A kind's tier,
the kinds, and `[policy]` stay the operator's to change.

## Consequences

A release reaches the city by one edit and one command. No proving run comes
before it carries work, so a release that does worse is found by the gates of
real builds and by their record of parks and failures, and is undone in Git.

Only the Claude and Codex lines are read from an ID and watched. A release of
any other provider's model is a new, unproven pair, and nothing tells of it.

Codex's list is the copy Codex keeps on disk, so its release is noticed once
Codex has refreshed that copy. A list that cannot be read fails each run of the
doctor's order until it can, and what was told of it stays told.
