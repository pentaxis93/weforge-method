# 14. A sub-issue is worked from its home

Date: 2026-10-27

## Status

Proposed

Superseded in its sub-issue rule by [ADR 0017](0017-the-superpowers-integration-runs-a-change-s-loop-from-the-planning-store.md) on 2026-10-31; its pointer to weforge-commons stands.

## Context

A WeForge project often spans several repositories, and one change can need
work in more than one of them. WeForge records decisions that bind more than
one of its repositories in weforge-ecosystem
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a private repository. Its ADR 0003, "One
home repository per change", gives such a change one home repository, which
holds its spec, plan, evidence and home issue and the order of its parts, and
gives each other repository involved a request issue for its part.

Unmarked, that request issue looks like any other issue in its repository. A
session or an unattended loop working that repository's issues could start the
part on its own, out of order, and judge it finished without the change's own
completion condition. Having the loop read the home issue before deciding was
rejected: the home may be a repository the loop cannot read, as when a public
repository's part belongs to a change whose home is private. weforge-
ecosystem's ADR 0004, "A sub-issue is worked from its home", settles how such a
part is marked and worked. This record adopts it in WeForge Method, whose
instructions and skills are where anyone filing or taking issues in a WeForge
project meets it.

A Routing answer in the Superpowers integration's brainstorming, having every
session confirm or move a change's home before writing its design, was
considered and rejected. An integration answer binds every project that selects
the integration, while where a WeForge change is designed is a matter for the
WeForge ecosystem: the home is part of a change's design, and
weforge-ecosystem's instructions say where that design is made.

## Decision

Each other repository a change involves gets a request issue marked as a
sub-issue: the Radicle label `sub-issue` and the first description line
`Part of <home repository name> (<home RID>) issue <full home issue ID>.`, with
the rest of the description stating the local change and its completion in
full. A sub-issue is worked from its home: a session reads the home issue first
and works the part as the home directs. An unattended loop skips it, deciding
from the label alone. The home releases a part to the repository by removing
the label; the "Part of" line stays. Whoever closes the last part checks the
home's listed parts and completion condition before closing the home. The
`weforge:radicle` skill states the convention and its commands.

This repository's `AGENTS.md` carries the sentence pointing at
weforge-ecosystem that weforge-ecosystem's ADR 0001, "Ecosystem decisions live
in weforge-ecosystem", asks of every member, and the loader and
integration READMEs give the sentence to every repository WeForge's delegates
own.

## Consequences

A loop decides whether it may take an issue from the issue itself, wherever the
home is, and a reader of a part who cannot read the home can still work it and
judge it. A session in a repository WeForge's delegates own finds the decisions
that bind it through the pointer; an outside contributor to a public repository
cannot follow it, so the `weforge:radicle` skill states the sub-issue rule
itself. The label and the first line's form are a convention other
repositories and their loops depend on, so a change to them is a change to the
shared decision, made in weforge-ecosystem first and then here.
