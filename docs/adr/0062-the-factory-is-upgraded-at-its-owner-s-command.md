# 62. The factory is upgraded at its owner's command

Date: 2026-12-23

## Status

Superseded 2026-12-27 by [ADR 71](0071-the-factory-has-no-installer-and-no-city-template.md).

Supersedes ADR [31](0031-the-city-s-pin-follows-the-pack-by-an-order-and-never-names-a-pack-whose-programs-are-not-installed.md)
for a city of an installed factory.

It carries out, for this repository, weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), its ADR 0025 on upgrades.

Amended 2026-12-23 by [ADR 0067](0067-a-move-of-the-pack-leads-the-new-routes-in-ahead-of-it.md): in a city of the policy's shape the switch leads the new routes in ahead of the profile and runs `policy apply` after it.

## Context

[ADR 0031](0031-the-city-s-pin-follows-the-pack-by-an-order-and-never-names-a-pack-whose-programs-are-not-installed.md)
had an order move a city's pin to the pack's head by itself. A city of an
installed factory has no pin
([ADR 0060](0060-the-weforge-pack-is-installed-with-the-factory-it-runs-on-and-a-city-imports-it-by-path.md)),
and a released factory that changed on a schedule would change without its
owner's act. The profile and the supervisor are also the account's and not a
city's, so one switch moves every city there.

Two forms that keep the schedule were weighed and declined: an order that follows
a branch named in a file, and a timer shipped with the product. Either leaves an
owner to find the schedule and turn it off. An order could not do the work in any
case, since Gas City ends an order's processes when its supervisor stops, and an
upgrade may have to restart it.

## Decision

One command upgrades a factory: `gc weforge-method upgrade <revision>`, with
`--rollback` and `--check`. No order runs it, no file names a target, and nothing
in the product looks for a newer version. An owner who wants a schedule runs the
command from a timer of their own.

A run takes one lock for the account. It builds the target and checks it in a
scratch copy of each of the account's factory cities, with the target's own
programs, the city's settings file among what they must read. It opens a route
audit where the target changes a route. It switches the profile only at a seam,
when no dispatched build is in flight in any of those cities, and reloads each
softly. It restarts the supervisor only where Gas City, its unit, or what is
handed to it at a start changed. It keeps the generation before the installed
one, under a root of its own, for the rollback.

What cannot be done now is recorded in a task, and running the command again
tries again. A revision that failed its check, or that was rolled back from, is
held while its task is open.

## Consequences

An upgrade changes no file in a city and is undone by one command.

In a busy city no seam may come by itself. Making one is the Mayor's, by starting
no new build while the upgrade waits.

An upgrade trusts the revision it is given. Verifying a release's signature
belongs to the first release, and none is cut without it.

A city still pinned through `packs.lock` keeps the rule of ADR 0031, with the
`pin` order, its check and the Mayor's passage in its own files, until it moves
to an installed factory. `weforge-pin` stays in the flake's package of programs,
and out of the installed factory, until no city is pinned.
