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
- a repository that stands between, with the check as its hook, whose refs
  would be a second state to hold equal to GitHub's;
- a relay of any call, since GitHub's API writes files from encoded text.

## Decision

Where a machine has a sender, the city's account holds a token that can only
read, and every write goes to `weforge-github-send`, which runs as an account
of its own, runs the project's check on exactly what it was handed, and sends
that itself or nothing. A push is taken as a pack into quarantine, checked
there and pushed from there. No tag is pushed or deleted, the design naming
none: the sender refuses `refs/tags` and every ref under it, and a ref `<r>`
for which GitHub advertised `refs/tags/<r>`, which git would take `<r>` for,
when the sender fetched. A tag of that shape appearing between the fetch and
the push would not be seen: that rests on GitHub, which lets no tag name begin
with `refs/`. The calls are a closed table, and a verb that writes adds its
row. What the check prints is never read. A machine without a sender behaves
as before.

The contract between the pack and a machine's module:

| What | Where |
| --- | --- |
| the machine has a sender | the file `/etc/weforge/github-send`, one line naming the sender's directory, which is not the sessions' token directory |
| the token that writes | `token` in that directory, written by the minter, read by the sender |
| the socket | `socket` in that directory, one program started per connection, the socket its standard input and output |
| the minter's account | `weforge-github` |
| the sender's account | `weforge-github-send`, home `/var/lib/weforge-github-send`, mode 0700 |
| a repository's check | the executable `checks/<id>/check` under that home, `<id>` the number GitHub gives the repository |
| the check's time | `WEFORGE_OUTBOUND_CHECK_TIMEOUT` in seconds, 120 where unset |
| the mark | `key/sender-required` in the minter's home, with which and without the file nothing is minted |

The check is called as git calls a `pre-receive` hook, with one mode added:
`check push` with `<old> <new> <ref>` on its standard input, and `check text
<field>` with a value's bytes. Exit 0 sends, exit 1 refuses, and anything else
is a failure, which sends nothing.

## Consequences

It holds against any session of the city's account. It does not hold against
root or the deploy's admin login; another credential in the city's account,
whose absence is a standing condition of the machine; content the check does
not recognize, encoded or split; GitHub's automation, which fetches and
publishes by its own ways; a repository renamed, or its name given to another,
in the instant of a write; what GitHub held when a push was checked and lost a
moment later, which was public; probing, since a refusal answers whether a text
is on the list; and the network elsewhere, a `GET`'s path included.

A repository without a check gets nothing sent. One its owner wants unchecked
gets a check that passes. `create-repository` waits for a later decision.
