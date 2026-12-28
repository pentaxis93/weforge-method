# 71. The factory has no installer and no city template

Date: 2026-12-27

## Status

Proposed

Supersedes ADR [62](0062-the-factory-is-upgraded-at-its-owner-s-command.md).

Amends ADRs [31](0031-the-city-s-pin-follows-the-pack-by-an-order-and-never-names-a-pack-whose-programs-are-not-installed.md),
[57](0057-the-machine-module-declares-a-machine-s-one-city-and-writes-in-its-account-only-what-is-absent.md),
[60](0060-the-weforge-pack-is-installed-with-the-factory-it-runs-on-and-a-city-imports-it-by-path.md)
and [67](0067-a-move-of-the-pack-leads-the-new-routes-in-ahead-of-it.md).

It carries out, for this repository, weforge-commons
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), its ADR 0058.

Amended 2026-12-28 by [ADR 74](0074-no-release-is-planned-for-others-so-the-definition-builds-no-environment-to-install.md):
the factory's package and the machine module do not stay.

## Context

[ADR 60](0060-the-weforge-pack-is-installed-with-the-factory-it-runs-on-and-a-city-imports-it-by-path.md)
gave the factory a template from which a city is made, and
[ADR 62](0062-the-factory-is-upgraded-at-its-owner-s-command.md) a command that
moves an installed factory and each of its cities to another revision. Both
served someone other than the operator who installs the factory.

weforge-commons' ADR 0058 then made WeForge the operator's one private city,
which hosts no factory for anyone else. On 2026-12-27 the operator decided to
take the upgrade and the template out, since no one is left for them to serve.

WeForge's city uses neither. It follows the pack by its pin
([ADR 31](0031-the-city-s-pin-follows-the-pack-by-an-order-and-never-names-a-pack-whose-programs-are-not-installed.md)),
takes the programs from its machine's configuration, and after a loss is
restored with that machine from its own files, as weforge-infra's recovery
procedure says, not made anew from a template.

Keeping both against a later use was rejected: every change to the pack and its
programs carried them, their tests and their texts, and the repository's history
keeps the code for whoever wants it.

## Decision

The definition holds no city template, no defaults for one, and no command or
program that moves an installed factory. Of the doctor's checks that compared a
city with an installed factory, none stays; the check that no bead is typed
`feature` does.

The factory's package and the machine module stay as
[ADR 57](0057-the-machine-module-declares-a-machine-s-one-city-and-writes-in-its-account-only-what-is-absent.md)
and ADR 60 give them.

## Consequences

A machine that declares a city gets its account and the factory's profile, and
this repository says no way to make the city in that account. The account moves
its profile with Nix.

No check of `nix flake check` lints a city made from all the packs at once. The
pin lints them in a scratch copy of WeForge's city before it moves that city.

Making or upgrading cities for others again starts from a decision that reverses
weforge-commons' ADR 0058, and brings its own record.
