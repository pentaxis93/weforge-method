# 57. The machine module declares a machine's one city and writes in its account only what is absent

Date: 2026-12-23

## Status

Superseded 2026-12-28 by [ADR 73](0073-no-release-is-planned-for-others-so-the-definition-builds-no-environment-to-install.md).

Amended 2026-12-26: WeForge hosts no factory for anyone else (weforge-commons
`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, its ADR 0058, which supersedes its ADR
0045). One city to a machine stands. A hosted city here is one the module
declares, not a client's.

Amended 2026-12-27 by [ADR 71](0071-the-factory-has-no-installer-and-no-city-template.md): nothing here upgrades a factory, and an account
moves its profile with Nix.

## Context

A hosted city has a machine of its own, and one city runs to a machine
(weforge-commons `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, its ADR 0045). The
machine module gave the factory to accounts a machine already had, through
`weforge.factory.accounts`. A hosted city needs its account made too, and a
few values in it that the account may later change for itself: the port of its
supervisor, its git and Dolt identities and, through an upgrade, its profile. A
machine's configuration is applied again at every rebuild.

Managing those files from the configuration was rejected: each rebuild would
undo what the account had changed. So was writing them only when the account
is made, which leaves a value that was lost absent for good.

## Decision

The module takes the machine's one city as `weforge.factory.city`, one value
and not a list. It makes the city's account, gives it the factory as `accounts`
does, and refuses a configuration that sets both.

In the city's account the module writes, at every activation, only the values
that are absent. What it cannot read it leaves as it is and says so, and the
activation succeeds.

The city's account is in its own group alone, unless the declaration names
another in `allowedGroups`, as a service that shares a short-lived token with
the city needs. Letting the city into whatever group a service gives it was
rejected: a mistake would then give a right without anyone naming it. The
module refuses an administrator's right given to the account or to a named
group, as far as the configuration's structured settings show one. This is for
an owner's mistake and no defence against an owner who works around it; the
option's description says what it does not see.

The settings are written during activation, before the account's manager can
start the supervisor. A machine that makes its accounts later than that, with
userborn or systemd-sysusers, is refused.

## Consequences

A rebuild does not undo an upgrade or a setting the account changed. A new
value in the declaration, such as another port, therefore does not reach an
account that has one: whoever changes it changes it in the account too.

An account that leaves one of these files unreadable gets a line in every
rebuild's output until it is mended. Failing the activation was rejected: what
a city does to its own files could then hold back an upgrade of its machine.
