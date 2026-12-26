# 59. What a city writes to GitHub passes the project's own check, in an account the sessions are not

Date: 2026-12-23

## Status

Proposed

It amends [ADR 0054](0054-every-forge-operation-goes-through-the-forge-contract-to-the-forge-a-project-names.md).
The design is
[its spec](../superpowers/specs/2026-12-23-outbound-check-design.md).

## Context

A public project's branch, commit message and pull request text are public once
sent, and a deleted one may already be copied. A project may need a private
check of its own before everything its city writes to its GitHub repository.
The check is worth something only where it is the one way out: every session of
a city runs as one account, and whatever that account can read or edit, any
session can.

Turned down:

- the check named in the city's or the project's configuration, which a
  session can edit, or in the machine's declaration, whose store every account
  reads;
- the check run by the account that holds the App's key, which would parse a
  session's bytes beside the key;
- `sudo`, which gains nothing for a session that may get no new privileges;
- a pack taken by the sender's own code into a quarantine of its own, which was
  built first and does again, in more code, what git's `receive-pack` does;
- a relay of any call, since GitHub's API writes files from encoded text.

## Decision

Where a machine has a sender, the city's account holds a token whose
permissions are all to read, and every write of the factory's programs goes to
`weforge-github-send`, which runs as an account of its own, runs the project's check on exactly what it was handed, and sends
that itself or nothing.

A session pushes with git to a mirror the sender keeps of the repository, and
the check is asked in that mirror's `pre-receive` hook, where git holds the
push in quarantine. The hook then pushes to GitHub, and git takes the push into
the mirror only once GitHub has. The mirror's refs are fetched anew before each
push and decide nothing: the push to GitHub is leased on the commit the session
said the ref holds, so GitHub's own ref decides, and a push whose ref moved, or
that named it falsely, is not sent. The refs are kept in a namespace, so that
none of their names, `refs/replace` among them, changes what a git in the
mirror reads.

A push writes one ref. No tag is pushed or deleted, the design naming none: the
sender refuses `refs/tags` and every ref under it. Git would take a branch's
full name for a tag of that name; that none is there rests on GitHub, which
lets no tag name begin with `refs/`. The calls are a closed table, and a verb
that writes adds its row. What the check prints is never read. A machine
without a sender behaves as before.

[The runbook](../delivery.md#a-machine-with-a-sender) holds what such a machine
has, the contract between the pack and its module, and what a check is asked.

## Consequences

It holds against any session of the city's account. It does not hold against an
issue on a public repository, so that a session calling `gh` itself can publish
a text no check has read (GitHub let the city's token, whose permissions are
all to read, open one on a public repository the App is not installed on, and
one it is installed on was not tried); root or the deploy's admin login;
another credential in the city's account, whose absence is a standing condition
of the machine; content the check does not recognize, encoded or split;
GitHub's automation, which fetches and publishes by its own ways; a repository
renamed, or its name given to another, in the instant of a write; what GitHub
held when a push was checked and lost a moment later, which was public;
probing, since a refusal answers whether a text is on the list; and the network
elsewhere, a `GET`'s path included.

A repository without a check gets nothing sent. One its owner wants unchecked
gets a check that passes. `create-repository` waits for a later decision.
