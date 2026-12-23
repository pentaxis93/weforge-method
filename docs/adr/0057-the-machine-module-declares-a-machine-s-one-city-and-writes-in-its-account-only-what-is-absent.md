# 57. The machine module declares a machine's one city and writes in its account only what is absent

Date: 2026-12-23

## Status

Proposed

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
and not a list. It makes the city's account and gives it the factory by the
same code as an account named in `accounts`, and refuses a configuration that
sets both.

In the city's account every act of the module asks first and writes only what
is absent, by key, at every activation. It never replaces a file it did not
make. What it cannot read, it leaves as it is and says so, and the activation
succeeds, as does the unit that puts the factory in the account. Where a git
configuration has a conditional include, an identity it does not give
everywhere is left unwritten, and the module says so.

The city's account is in its own group alone, unless the declaration names
another in `allowedGroups`, as a service of its machine that shares a short-lived
token with the city needs. The list permits a membership and does not make one,
so that whoever puts the account in a group still does. It takes no group that
carries an administrator's right, as far as the configuration shows one. Letting
the city into whatever group a service gives it was rejected: a mistake would
then give a right without anyone naming it.

A name that something else already declares as a group or NixOS keeps, or one
that is not a plain directory name, is refused, and so is a port the account
cannot listen on.

The settings are written during activation, after NixOS has made the accounts
and before the account's manager can start the supervisor. A machine that makes
its accounts later than that, with userborn or systemd-sysusers, is refused.

## Consequences

A rebuild does not undo an upgrade or a setting the account changed. The other
side of that is that a new value in the declaration, such as another port, does
not reach an account that has one: whoever changes it changes it in the account
too.

An account that leaves one of these files unreadable gets a line in every
rebuild's output until it is mended, and the rebuild succeeds. Failing the
activation instead was rejected: it would let what a city does to its own files
hold back, or roll back, an upgrade of its machine. Whoever runs the machine
therefore learns of a setting that was not written from those lines, not from
the rebuild's status.
