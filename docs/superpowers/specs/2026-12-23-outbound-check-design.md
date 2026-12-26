# The GitHub adapter's outbound check: design

Date: 2026-12-23

Slug: `github-adapter` (its parts 11 and 12)

Home: weforge-method, with one task in weforge-infra

Status: derived alone on 2026-12-23 from the Mayor's charge and the finding it
names, against weforge-method at 9d07cf25. It amends
`2026-11-11-github-adapter-design.md` and is built by parts 11 and 12 of
`docs/superpowers/plans/2026-11-12-github-adapter.md`, whose "The review's
round" records its reviews by a model of another family. On 2026-12-24 the push
was given to git's own `receive-pack`, before any machine had a sender;
Decisions 2, 3, 4 and 6 say what stands since, and
[ADR 0059](../../adr/0059-what-a-city-writes-to-github-passes-the-project-s-own-check-in-an-account-the-sessions-are-not.md)
why.

## Intent

A public project's branch, commit message and pull request text are public once
sent, and a deleted one may already be copied. So a project may place a private
check of its own before everything its city writes to its GitHub repository,
and the check is the only way out that the factory's programs take. One way
round it is known (What it holds against). It fails closed, and what it matched
is never printed or logged. A machine without one behaves as today.

## The form

Three accounts on the city's machine, where there were two:

- the **minter**, as today, alone reads the App's key;
- the **sender**, new, `weforge-github-send`, alone reads a token that can
  write, the checks and their lists;
- the **city's account**, where every session runs, reads a token whose
  permissions are all to read.

A session's `weforge-forge` hands each write (a push, a leased deletion, a
REST call that is not a `GET`) to the sender over a socket; the sender runs the
project's check on exactly what it was handed, and then sends that itself.

## Decisions

**1. The check is named by its place:** the executable `checks/<id>/check`
under the sender's home, `/var/lib/weforge-github-send`, mode 0700, `<id>`
the number GitHub gives the repository, the project's list beside it. Git
finds a hook the same way, by a path the pusher cannot write. The hand that
deploys the machine places it, through the deploy's own admin login; no
session of a city can. For each request the sender asks GitHub for the
repository by the request's name and takes the answer's `id`, which a rename
or a name used again does not carry to another repository's check; it asks
again just before it sends. Without an executable there, nothing is sent.
Turned down: the city's `weforge.toml` and the project's
`.weforge/config.toml`, which a session can edit; the machine's Nix
declaration, whose store every account reads.

**2. The calling contract is git's `pre-receive`, with one mode added.**

- `check push`: standard input is `<old> SP <new> SP <ref> LF`, forty zeros
  for a ref created or deleted, in a git repository (`GIT_DIR` and, for a push
  that brings objects, the object variables set) where `<new>`, a commit, is
  readable and whose refs are what GitHub held when the push began. What is new
  is `git rev-list --objects <new> --not --all`: commits, with
  their messages; trees, whose entries are every file's name; and files, of
  every commit on the way and not the tip's alone. The path beside an object
  is a hint only.
- `check text <field>`: standard input is the value's bytes, for every field
  of a call (Decision 5).
- Exit 0 sends. Exit 1 refuses. Any other exit, a signal, a program that
  cannot be started and one still running after
  `WEFORGE_OUTBOUND_CHECK_TIMEOUT` seconds (120 unset) are a failure. Neither
  sends anything.

Departure: a hook's output reaches the pusher. The check's goes to
`/dev/null`, since a match printed would land in a session's transcript. The
sender's answer names the part refused (`the push`, `title`), and its journal
the time, the repository's number, the kind and the verdict. A check keeps
its list out of its children's arguments, which every account reads in
`/proc`.

**3. The sender is an account beside the minter, reached by a socket.**
`weforge-github-send.socket` listens on `/run/weforge-github-send/socket`
with `Accept=yes`, open to the group the minter and the city's account share;
systemd starts the program once per connection, so no daemon of the
factory's stands. Turned down: *the minter's own account*, which would parse
a session's bytes beside the App's key; *`sudo`*, the usual way to run one
program as another account, which gains nothing under `no_new_privs` and is
left off the sessions' path on purpose.

**4. The request** is one JSON line of at most 1 MiB, no key twice, holding
one of two:

```json
{"push": {"repository": "<owner>/<name>"}}
{"call": {"repository": "<owner>/<name>", "method": "POST", "path": "repos/…", "fields": [["title", "…"]]}}
```

After a push's line the session's git and the sender's `git receive-pack` speak
git's own protocol over the socket, a deletion among it; a sender that cannot
begin answers with that protocol's error, and what the hook says of a refusal
or a failure comes among git's own words, from which the adapter takes it. The
answer to a call is one JSON line: `{"status", "stdout", "stderr"}` of the
child that sent, the token taken out, which the adapter turns back into what
`gh` would have given it; or `{"refused": "outbound-check", "message"}`; or
`{"error"}`.

**5. The calls are a closed table,** not a relay, since GitHub's API writes
files from encoded text: `POST repos/<o>/<r>/pulls` (`title`, `head`, `base`,
`body`), `PATCH …/pulls/<n>` (`title` and `body`, or `state` `closed`), `PUT
…/pulls/<n>/merge` (`merge_method`, `sha`). A call has exactly its row's
fields, once each, `<n>` a plain number, `head` and `base` a branch's plain
name, and every value is sent as a literal string. Every value goes to `check
text`, so no call is made without the check's word. A verb built later adds
its row with its task.

**6. What is checked is what is sent.** Under a lock the sender fetches
GitHub's refs into a mirror of its own, in the namespace `github`, and runs
`git receive-pack` on it, which takes the push into quarantine and finds it
whole. The mirror's `pre-receive` hook, which is the sender's program, takes
one ref a push, requires `<new>` to be a commit whose history is there, runs
the check, and pushes `<new>:<ref>` from that quarantine under a lease on
`<old>`, following no redirect. Only then does git take the push into the
mirror. The name is the content's hash, the objects are where no session can
write, and no checkout of a session's is opened: git's manual calls most
commands unsafe in an untrusted `.git` and advises taking untrusted objects by
a push into quarantine (tried with git 2.54). A text stays in memory between
the check and `gh`. The mirror is a cache of what GitHub holds. Every program
of a run holds the mirror's lock, and each start removes git's temporary files
from the mirrors whose lock is free, and a push from the one it takes, so that
no killed run's quarantine stays.
A push over 2 GB, the most GitHub takes, is refused by git.

**7. Two tokens.** GitHub's call for an installation token takes
`permissions`; its page says the token cannot exceed the App's and may hold
fewer. The machine's module writes `/etc/weforge/github-send`, one line
naming the sender's directory. Where that file exists, the minter and the
registration first ask a token with `contents`, `pull_requests`, `issues`,
`actions`, `statuses`, `checks` and `metadata` at `read`, and write it to
the sessions' file only where the answer's own `permissions` name nothing
above `read`; a run that cannot removes that file. Then they write today's
token to `token` in the sender's directory, 0440, of the sender's group,
where its answer grants nothing that was not asked, and leave a mark in the
minter's home. With the mark and without the file
they refuse to mint, so that a declaration rolled back stops the factory and
does not open it. With neither they do what they do today. The adapter,
where the file exists, hands every write to the socket and makes none
itself. Turned down: the directory's own existence, which a failed boot step
would turn into no sender; a flag on the minter's unit, which the
registration, run by hand, would not get.

**8. The sender stands before the App.** On a machine whose first
generation with a minter also holds the sender, the sender is on, and shown
to send nothing, before the App is registered, so no session there ever
holds a token that writes. The first installation names the scratch
repository; a repository gets nothing sent until its check stands, and a
project's own follows the drill's proofs, its rig suspended until then
(amended 2026-12-25, weforge-commons ADR 0057). A machine whose sessions
have held a token that writes goes the longer way: the sender on, one later run of the minter writing both
tokens, an hour from its end (that token's life), no other credential in the
city's account, and only then a protected repository added.

## What it holds against, and what it does not

It holds against **any session of the city's account**, the Mayor's too. All
share one uid, which reads no token that writes, no key, check or list, and
writes none of the sender's files. What a session can edit (its environment,
the settings' link, the city's and the project's files) decides only whether
its own writes go to the sender or to GitHub, which refused its token a push
and an issue on a private repository and let it open an issue on a public one
outside the installation. Asking the socket directly passes the same check and
skips the adapter's other rules, as calling `gh` does today.

It does not hold against:

- **an issue on a public repository**: GitHub let the sessions' token, whose
  permissions are all to read, open one on a public repository the App is not
  installed on (2026-12-26), so a session that calls `gh` itself can publish a
  text there that no check has read. The factory's own programs open none;
- **root and the deploy's admin login**, which read everything, may hold a
  credential of their own, and can activate a generation of the machine from
  before the sender; on a machine of Decision 8's first kind no generation
  has a minter without it;
- **another credential in the city's account**, whose absence is a standing
  condition of the machine;
- **content the check does not recognize**: a session that sets out to encode
  or split a text defeats any list;
- **GitHub's automation**: what a workflow fetches or publishes is either
  content the check passed or content that had already left the host another
  way, so it opens no first way out; a pushed workflow is checked and
  reviewed like any other file. Two settings of a protected repository are
  conditions beside it: Actions' own token set to read, no secret in a
  workflow;
- **a repository renamed, or its name given to another, in the instant of a
  write**: by rule the sender's socket is stopped, and its running instances
  ended, before either is done;
- **what GitHub held when the push was checked**, a closed pull request's
  commits and a ref deleted a moment later among it: it was public;
- **probing**: refusals answer whether a text is on the list, and the
  journal's count of them is the trace;
- **the network elsewhere**, and what a `GET` carries in its path or a GraphQL
  query in its text, which GitHub receives and does not publish.

## Without a check

A machine whose module declares no sender has no file, one token and no
socket, and the present tests pass unchanged. With one, every write a
session makes through `weforge-forge` goes through it; a repository an owner
wants unchecked gets a check that passes.

## What the drill shows

With a check whose list is one made-up word (the plan's Task 12.2): pushes
and texts refused for each kind of content, a session's own write refused by
GitHub, the sender's files out of the city's account's reach, a check that
cannot run sending nothing, the word in no answer and no journal.

## Non-goals

A check for Radicle or of what a session reads. Pushing a tag.
`create-repository` with a sender, refused until a later design. Revoking
tokens. Limits on probing.
