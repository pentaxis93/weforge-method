# 61. A city's integrations and its autonomy are set in its own settings file, and the program that performs an act holds its cautious default

Date: 2026-12-23

## Status

Proposed

Amends ADRs [20](0020-the-bridge-mirrors-a-scope-s-hub-to-its-forge.md) and
[21](0021-the-mayor-s-interface-is-an-mcp-server-in-the-pack-and-healthchecks-is-its-first-carrier.md).

It carries out, for this repository, weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), its ADR 0031.

Amended 2026-12-28 by [ADR 73](0073-no-release-is-planned-for-others-so-the-definition-builds-no-environment-to-install.md):
no factory is released to others. The settings, their defaults and the programs
that hold them stand for WeForge's own city, and the example of the file is
this repository's `factory/weforge.example.toml`, reached through no link.

## Context

The factory did what its first owner had chosen, in every city. A build merged
its own proposal, a proposal passed at its owner's silence, and the bridge
published whatever scopes a variable or an argument named. A released factory
runs with its owner's keys, so it should change nothing outside its own
workspace without that owner's act, and take no decision from their silence.

The integrations were set as overrides of the orders in `city.toml`. Gas City
replaces that table as a whole, so while a city set it the factory could not
supply its orders. A city with nothing configured was also taken for a broken
one: `escalate` recorded no proposal without a ping file, the watchdog reported
an unset ping as a fault, and a channel declaration that named a variable kept
such a city from starting.

Three other ways to hold a cautious default were weighed. An instruction to the
Mayor describes a rule and cannot enforce it. A variable or an argument is a way
round the line for any session that can set one. A switch in each program's own
configuration would spread the owner's choices over files nobody reads together.

## Decision

A city's settings are in `weforge.toml` at its root, which the programs read.
The file holds the integrations, each off without it, and the autonomy settings,
in the table `[autonomy]`. The factory's example is reached through the city's
`factory` link and is never read by a program. It holds paths and never a secret.

An integration's environment variable still overrides the file, for tests and for
a city that sets its orders' overrides. An autonomy setting is read from the file
alone:

- `merge = "factory"`: without it, `weforge-forge merge` refuses, and a build
  stops at its reviewed proposal until its owner merges.
- `proposal_deadline`: without it, every proposal waits for its owner's answer.
- `publish_stores`: without it, the bridge publishes no scope to a forge.

The program that performs the act reads the line and holds the default, and every
path of the pack to the act goes through that program. A table or a key the
factory does not know is an error, under which no autonomy setting is on. A
setting a later release adds arrives off, and a released line keeps its meaning.
The table is the owner's to write, and no session of the city edits it.

A part that is not configured is not a fault: a proposal is recorded and nothing
is pinged, the watchdog passes over a check whose file is unset, and the Mayor's
channel is declared in the pack with no variable to expand.

## Consequences

For ADR 20: the bridge publishes the scopes `publish_stores` names and no others.
Its `--push` argument and `WEFORGE_BRIDGE_PUSH` are gone. Every scope still syncs
to its own hub on the machine.

For ADR 21: silence is consent only where the city sets a deadline, and the
proposal's text says which it is. The channel is declared once, in the pack, and
reads its ping file from the settings.

The lines hold every path the product has to an act. They do not hold a session
that runs a forge's own tools, since the factory works with its owner's keys: an
owner who wants a branch unwritable protects it on the forge.

A city that wants the earlier behaviour sets all three lines, and sets them
before the programs that read them are installed, or its builds stop at their
merges and its bridge stops publishing.
