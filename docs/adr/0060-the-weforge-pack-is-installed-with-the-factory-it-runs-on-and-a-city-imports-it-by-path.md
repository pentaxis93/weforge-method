# 60. The WeForge pack is installed with the factory it runs on, and a city imports it by path

Date: 2026-12-23

## Status

Superseded 2026-12-28 by [ADR 73](0073-no-release-is-planned-for-others-so-the-definition-builds-no-environment-to-install.md).

Amends ADR [19](0019-the-weforge-pack-is-the-method-in-the-city.md).

It carries out, for this repository, weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), its ADR 0025.

Amended 2026-12-27 by [ADR 71](0071-the-factory-has-no-installer-and-no-city-template.md): the factory holds no city template and no defaults,
and nothing switches its profile at a command of the factory's.

## Context

[ADR 0019](0019-the-weforge-pack-is-the-method-in-the-city.md) delivered the
Method in two pieces: the programs as the flake's package, installed by the
machine's own configuration, and the pack as a commit pinned in the city's
`packs.lock`. The pack's orders, commands and gates call the programs by name, so
the two have to agree on each program's contract, and nothing but the order of
two deliveries made them. Keeping them level needed a program and an order of its
own ([ADR 0031](0031-the-city-s-pin-follows-the-pack-by-an-order-and-never-names-a-pack-whose-programs-are-not-installed.md)).
Gas City, `bd`, Dolt and the harnesses were pinned outside this repository, so no
revision said what a factory was made of, and nobody but the first city's owner
could install one.

The city also held what WeForge decides: the imports' sources and versions, the
sessions, the orders and the intervals. Each move of the pin rewrote a file of
the city's.

Three other forms were weighed. Keeping the pin and adding the other tools to
the flake would leave the two deliveries that can disagree. Copying the packs
into the city would have an upgrade rewrite the owner's files. Importing the
packs from a `file://` source needs a git repository and a lock entry, so it
cannot name a directory of the Nix store. One import that re-exports the four a
rig takes was tried in a scratch city: Gas City names every role by that one
binding, so every patch, route and formula target would move.

## Decision

The flake builds one environment, the factory, that holds Gas City, `bd`, Dolt,
the harnesses, their tools, the pack's programs, the packs, the city template and
WeForge's defaults at one revision. An account installs it as a profile of its
own.

A city reaches it through one link at its root, `factory`, which points at the
profile and never at one generation of it, and which git ignores. Through the
link the city imports every pack by a relative path with no version, and includes
WeForge's defaults as a fragment. Each rig keeps the four imports it had, by path.
The city has no entry in `packs.lock`.

A city made from the template holds only its owner's choices: its name, its
provider, its rigs, its overrides, its settings file and its own facts for the
Mayor. What Gas City cannot layer is copied into the city, and a doctor check
names each copied line that differs from the installed template.

## Consequences

A pack and its programs cannot disagree, since one switch installs both.

A path import is read live at every load, through the link, so a switch moves
every city of the account at once, under any build that is running. The switch is
therefore made only when no build is in flight
([ADR 0062](0062-the-factory-is-upgraded-at-its-owner-s-command.md)). A session
reads the new text of the files it has at once, and keeps its prompt until it
starts again.

No upgrade rewrites a file of the city's. A line that the template holds and a
later factory changes stays as the owner has it, and the doctor says so.

A city that has not moved to an installed factory imports the pack pinned, as
ADR 0019 has it, and takes the programs from the flake's package.
