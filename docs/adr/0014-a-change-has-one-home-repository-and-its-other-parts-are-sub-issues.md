# 14. A change has one home repository and its other parts are sub-issues

Date: 2026-10-27

## Status

Proposed

## Context

A WeForge project often spans several repositories, and one change can need
work in more than one of them. Without a single centre, such a change keeps its
design, plan and evidence wherever each piece of work happened to start, and no
one place says which parts the change has, in what order they land, or when the
whole is finished.

The request issue a change opens in another repository looked like any other
issue there. A session or an unattended loop working that repository's issues
could start the part on its own, out of order, and judge it finished without
the change's own completion condition. Having the loop read the change's centre
before deciding was rejected: the centre may be a repository the loop cannot
read, as when a public repository's part belongs to a change whose centre is
private.

WeForge records decisions that bind more than one of its repositories in
weforge-ecosystem (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a private repository.
Its ADR 0003, "One home repository per change", and ADR 0004, "A sub-issue is
worked from its home", make this decision for every WeForge repository. This
record adopts it in WeForge Method, whose instructions and skills are where
anyone filing or taking issues in a WeForge project meets it.

## Decision

Every change has one home repository, which holds its spec, plan, evidence and
home issue, and the order of its parts. The Superpowers integration's Routing
answer has a session confirm or move the home before writing the design and
record it where the project's planning lives. The Method names no planning tool.

Each other repository a change involves gets a request issue marked as a
sub-issue: the Radicle label `sub-issue` and the first description line
`Part of <home repository name> (<home RID>) issue <full home issue ID>.`, with
the rest of the description stating the local change and its completion in
full. A sub-issue is never started on its own: a session reads the home issue
first and works the part as the home directs, and an unattended loop skips it,
deciding from the label alone. The home releases a part to the repository by
removing the label; the "Part of" line stays. Whoever closes the last part
checks the home's listed parts and completion condition before closing the
home. The `weforge:radicle` skill states the convention and its commands.

## Consequences

A loop decides whether it may take an issue from the issue itself, wherever the
home is, and a reader of a part who cannot read the home can still work it and
judge it. The label and the first line's form are a convention other
repositories and their loops depend on, so a change to them is a change to the
shared decision, made in weforge-ecosystem first and then here.
