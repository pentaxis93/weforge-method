# The GitHub adapter's outbound check: design

Date: 2026-12-23

Slug: `github-adapter` (its parts 11 and 12)

Home: weforge-method, with one task in weforge-infra

Status: derived alone on 2026-12-23 from the Mayor's charge and the finding it
names, against weforge-method at 9d07cf25. It amends
`2026-11-11-github-adapter-design.md` and is built by parts 11 and 12 of
`docs/superpowers/plans/2026-11-12-github-adapter.md`, whose "The review's
round" records its reviews by a model of another family.

## Intent

A public project's branch, commit message and pull request text are public
once sent, and a deleted one may already be copied. So a project may place a
private check of its own before everything its city writes to its GitHub
repository, and the check is the only way out: no session that builds can
write there except through it. The check fails closed, and what it matched
is never printed or logged. A machine without one behaves as today.

## The form

Three accounts on the city's machine, where there were two:

- the **minter**, as today, alone reads the App's key;
- the **sender**, new, `weforge-github-send`, alone reads a token that can
  write, the checks and their lists;
- the **city's account**, where every session runs, reads a token that can
  only read.

A session's `weforge-forge` hands each write (a push, a leased deletion, a
call that is not a `GET`) to the sender over a socket; the sender runs the
project's check on exactly what it was handed, and then sends that itself.

## Decisions

**1. The check is named by its place:** the executable `checks/<id>/check`
under the sender's home, `/var/lib/weforge-github-send`, mode 0700, `<id>`
the number GitHub gives the repository, the project's list beside it. Git
finds a hook the same way, by a path the pusher cannot write. For each
request the sender asks GitHub for the repository by the request's name and
takes the answer's `id`, which a rename or a name used again does not carry
to another repository's check; it asks again just before it sends, and a
name that then answers another number sends nothing. Without an executable
there, nothing is sent. Turned down: the city's `weforge.toml` and the project's
`.weforge/config.toml`, which a session can edit; the machine's Nix
declaration, whose store every account reads; the repository's name.

**2. The calling contract is git's `pre-receive`, with one mode added.**

- `check push`: standard input is `<old> SP <new> SP <ref> LF`, forty zeros
  for a ref created or deleted, in a git repository (`GIT_DIR` and the object
  variables set) where `<new>`, a commit, is readable and everything GitHub
  held when the sender last asked is under `refs/github/`. What is new is
  `git rev-list --objects <new> --not --glob='refs/github/*'`: commits, with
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
`/dev/null` and is never captured, since a match printed would land in a
session's transcript. The sender's answer names the part refused (`the push`,
`title`), and its journal the time, the repository's number, the kind and the
verdict; a ref's name is content. A check keeps its list out of its
children's arguments, which every account reads in `/proc`.

**3. The sender is an account beside the minter, reached by a socket.**
`weforge-github-send.socket` listens on `/run/weforge-github-send/socket`
with `Accept=yes`, open to the group the minter and the city's account share;
systemd starts the program once per connection, and it ends with its answer.
No daemon of the factory's stands. Turned down: *the minter's own account*,
which would parse a session's bytes beside the App's key; *`sudo`*, the usual
way to run one program as another account, which gains nothing under
`no_new_privs` and is left off the sessions' path on purpose; *a gate
repository with the check as its real hook*, the convention, whose refs
would be a second state to hold equal to GitHub's.

**4. The request** is one JSON line of at most 1 MiB, no key twice, holding
the repository and exactly one of three; after a push comes the pack, to the
end of the stream:

```json
{"repository": "<owner>/<name>", "push": {"ref": "refs/…", "new": "<sha>", "lease": null | "" | "<sha>"}}
{"repository": "<owner>/<name>", "delete": {"ref": "refs/…", "lease": "<sha>"}}
{"repository": "<owner>/<name>", "call": {"method": "POST", "path": "repos/…", "fields": [["title", "…"]]}}
```

The answer is one JSON line: `{"status", "stdout", "stderr"}` of the child
that sent, the token taken out, which the adapter turns back into what git or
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

**6. What is checked is what is sent.** A push carries the whole history of
`<new>`. Under a lock the sender fetches GitHub's refs into a mirror of its
own (`+refs/*:refs/github/*`), takes the pack with `git index-pack --stdin
--strict` into a quarantine directory as `receive-pack` does, requires
`<new>` to be a commit, runs the check, and pushes `<new>:<ref>` from that
quarantine, following no redirect; then removes it. The name is the
content's hash, the objects are where no session can write, and no checkout
of a session's is opened: git's manual calls most commands unsafe in an
untrusted `.git` and advises taking untrusted objects by a push into
quarantine (tried with git 2.54). A text is held in memory between the check
and `gh`. The mirror tells the sender what GitHub holds without fetching it
whole at every push; it is a cache. Sending only what GitHub lacks is left
for later.

**7. Two tokens.** GitHub's call for an installation token takes
`permissions`; its page says the token cannot exceed the App's and may hold
fewer. The machine's module writes `/etc/weforge/github-send`, one line
naming the sender's directory. Where that file exists, the minter and the
registration first ask a token with `contents`, `pull_requests`, `issues`,
`actions`, `statuses`, `checks` and `metadata` at `read`, and write it to
the sessions' file only where the answer's own `permissions` name nothing
above `read`; a run that cannot do so removes that file. Then they write
the token of today to `token` in the sender's directory, 0440, of the
sender's group, and leave a mark in the minter's home. With the mark and
without the file they refuse to mint, so that a declaration rolled back
stops the factory and does not open it; root removes the mark to remove the
sender. With neither they do what they do today. The adapter, where the file
exists, hands every write to the socket and never makes one itself. Turned
down: the directory's own existence, which a failed boot step would turn
into no sender; a flag on the minter's unit, which the registration, run by
hand, would not get.

**8. The App reaches a protected repository only behind the sender.** It is
installed there after the sender is on, one run of the minter has written
both tokens, an hour has passed since, the life of the last token a session
could write with, and the city's account is found to hold no other
credential for GitHub.

## What it holds against, and what it does not

It holds against **any session of the city's account**, the Mayor's too. All
share one uid, which reads no token that writes, no key, check or list, and
writes none of the sender's files. What a session can edit (its environment,
the settings' link, the city's and the project's files) decides only whether
its own writes go to the sender or to GitHub, which refuses its token. Asking
the socket directly passes the same check and skips the adapter's other
rules, as calling `gh` does today.

It does not hold against:

- **root and the owner's login on the host**, which read everything, may
  hold a credential of their own, and can activate a generation of the
  machine from before the sender;
- **the owner's own acts on GitHub**: a repository renamed in the instant of
  a write, and an Actions token or a workflow's secret that writes;
- **another credential in the city's account** (a stored login, an SSH key),
  whose absence is a standing condition of the machine;
- **content the check does not recognize**: a session that sets out to encode
  or split a text defeats a list, also through a pushed workflow, a checked
  file, that rebuilds or fetches the text when GitHub runs it;
- **what GitHub held when the push was checked**, a closed pull request's
  commits and a ref deleted a moment later among it: it was public, and is
  not checked again;
- **probing**: refusals answer whether a text is on the list, and the
  journal's count of them is the trace;
- **the network elsewhere**, and what a `GET` carries in its path, a branch's
  name among it, which GitHub receives and does not publish.

## Without a check

A machine whose module declares no sender has no file, one token and no
socket, and the present tests pass unchanged. With one, every write goes
through it; a repository an owner wants unchecked gets a check that passes.

## What the drill shows

With a check whose list is one made-up word (the plan's Task 12.2): a push
refused for a file, a file's name, a commit message and a branch's name; a
pull request refused for its title and its body; a session's own write
refused by GitHub; the sender's token, check and list out of the city's
account's reach; a check that cannot run sending nothing; the word in no
answer and no journal.

## Non-goals

A check for Radicle or of what a session reads. Pushing a tag.
`create-repository` with a sender, refused until a later design. Revoking
tokens. Limits on probing.
