# 28. A person's own pack is served at named templates and strategy hooks, and the factory interprets none of it

Date: 2026-11-14

## Status

Proposed

Amended 2026-11-15 by [ADR 0029](0029-the-operator-talks-with-a-liaison-which-brings-the-mayor-the-what-and-takes-a-proposal-first.md): a third template, liaison-charter, and the strategy tool's entry rendered in the liaison's prompt.

Amended 2026-12-03 by [ADR 0040](0040-the-hand-s-prompt-renders-a-template-of-a-person-s-own-pack-at-the-end-of-its-charge.md): a fourth template, hand-design-research, rendered at the end of the hand's charge.

Amended 2026-12-28 by [ADR 74](0074-no-release-is-planned-for-others-so-the-definition-builds-no-environment-to-install.md):
the template names and strategy hooks keep their meaning because a person's
pack is written against them; no version number speaks of them.

## Context

A person who runs a factory brings two things of their own to it: who they
want their Mayor to be, and where they keep what they make of the work, which
is their intent before it becomes a change, the decisions they have taken and
what they have learned. Neither belongs in the factory, and both have to meet
it.

WeForge's own city had both and no place for either. Its Mayor's charter was
rendered by a line the city wrote into its own copy of the Mayor's prompt,
which is lost when the prompt arrives from the pack. Its operator's own
record was kept level with the city by hand, by whoever remembered, and the
procedure for doing so was written into the city's public files in terms of
one person's tool.

The operator decided on 2026-11-14, in the brainstorm of the change
`personal-pack`, that the factory treats a person's own pack as a feature of
its own. The spec is
`docs/superpowers/specs/2026-11-14-personal-pack-design.md` at `f91be196`. It is recorded
here because it adds to the factory's public interface: names a pack outside
this repository defines and is addressed by.

Gas City loads the template fragments of every pack a city imports into each
prompt, under flat names, and its `templateFirst` renders a named template
when one is defined and nothing otherwise. The definition already offers a
city two names in the Mayor's prompt by that means, for the city's own facts
and for its methodology's line.

For each decision the other course was weighed and declined:

- *The session at the moment uses the pack,* by a sentence in each prompt
  and formula. A worker with no access to a person's tool cannot, a burst of
  closes becomes many small edits by many writers, and a record of what is
  owed is needed anyway.
- *An order runs a program the pack ships* when an event fires. Every pack
  would need a program, and an order's command cannot reach a tool that only
  a harness's connector reaches.
- *A template for each time the factory turns to the pack.* A pack could
  answer some and not others visibly, at the price of a name and a place for
  each and every instruction in the Mayor's context from its first token.
- *The city's settings file names the pack's entry.* A prompt cannot read
  that file, and the charter would stay a second mechanism.
- *The Mayor notes each thing as it happens,* to be served later. A note the
  Mayor forgets is a thing lost.

## Decision

A person's own pack is any Gas City pack a city's owner imports beside the
factory's. The factory offers it two things, each by a named template that
the Mayor's prompt renders when a pack defines it and passes over when none
does:

- the **charter**, `mayor-charter`, the owner's own instructions to the Mayor,
  rendered first in the Mayor's prompt;
- the **strategy tool**, `strategy-tool`, the pack's own account of where
  the owner keeps what they make of the work, how it is reached and where
  its instructions are, rendered inside one section of the Mayor's fragment.

The factory turns to the strategy tool at named times, the **strategy
hooks**. Each is something the city's stores already record. The Mayor's
fragment holds their list, with what happened in the city at each, and the
section that holds it is rendered only when a pack defines the strategy tool.
A city with no such pack has a Mayor's prompt with no trace of any of this.

The factory names the time and what happened. How the pack is used is the
pack's, in its own words, and the factory interprets none of it. It names no
tool, reads nothing of a pack but the two templates, and where a tool's
instructions say nothing of a strategy hook there is nothing to do.

The Mayor serves the strategy tool, at its seams, from the record. A command
of the pack reports the strategy hooks the stores hold that have not been
served, and records the ones the Mayor served or passed over, on one
standing bead in the city's scope. A change's opening is served as it is
made, since the change's source is read from the tool. The city never waits
for a tool: one that cannot be reached leaves its strategy hooks owed.

The stores stay the record of what happened, and the strategy tool holds
what the owner makes of it. Nothing a tool holds is copied into the city's
scope.

The two template names, the place each is rendered and the strategy hooks'
names and meanings are public interface under
[ADR 0002](0002-release-with-semantic-versioning.md). A name, once released,
keeps its meaning. A new strategy hook is a minor version. Renaming or
removing a name is a major version. Where a pack needs the factory's text to
behave differently, the factory grows a named template or a strategy hook; a
pack does not edit the factory's prompts or skills.

## Consequences

A city's owner enables their pack with one import line in the city's own
`pack.toml`, which weforge-commons' ADR 0025 already leaves to them, and
nothing of the factory's rewrites it.

The Mayor's prompt in the pack opens with the charter's line, and the
fragment gains the section. The pack gains the `strategy` command and its
program, an example of a person's own pack that is also the checks' fixture,
and a section of the README that states the names.

A template of a person's pack that does not parse is passed over by Gas
City, so the charter or the tool is dropped without a sign, and one that
fails when rendered fails the render of the Mayor's whole prompt. The pack
gains a doctor check that renders the prompt as a start would and fails on
either. It does not look for a pack that defines a template name of the
factory's.

An import whose directory is absent stops the city's configuration from
loading before the pack's check can run; Gas City's own check of the
configuration reports it, and the README tells an owner to remove the import
before moving or removing their pack. The program is `weforge-own-pack` and the
doctor check `mayor-prompt`.

A strategy tool lags the city until the Mayor's next seam, and a change to a
pack's charter or entry reaches the Mayor at its next start.

The Mayor is the one session that needs to reach a person's tool. Where its
own session cannot, the strategy hooks wait for one that can, its own next
start or a hand it charges, and such a hand writes nothing of the tool into
the city's scope.

The claim that a pack may be of any form rests on two forms, the example's
and WeForge's own city's, until others are tried.

The cost taken is a list of names that the factory must keep meaning what
they meant, and a command whose reading of the stores must follow the
stores' forms as they change.
