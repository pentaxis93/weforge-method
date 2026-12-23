# The GitHub adapter's outbound check: design

Date: 2026-12-23

Slug: `github-adapter` (its part 11)

Home: weforge-method, with one task in weforge-infra

Status: derived alone on 2026-12-23 from the Mayor's charge of that day and the
finding it names, against weforge-method at 9d07cf25 and weforge-infra's
minter module. It amends `2026-11-11-github-adapter-design.md` and is built by
part 11 of `docs/superpowers/plans/2026-11-12-github-adapter.md`. Its review
is recorded under The outside review.

## Intent

A public project's branch, commit message and pull request text are public
once sent, and a deleted one may already be copied. So a project may place a
private check of its own before everything its city sends to GitHub, and the
check is the only way out: no session that builds can write to the repository
except through it.

## Settled before this design

The check is the project's own program; its list never leaves the host, is
not in the repository, and is not printed or logged when it matches. A missing
program, an error, a time-out or a refusal sends nothing. It sees files, commit
messages, ref names and every text. A machine without one behaves as today.

## The form

Three accounts on the city's machine, where there were two:

- the **minter**, as today, alone reads the App's key;
- the **sender**, new, `weforge-github-send`, alone reads a token that can
  write, the checks and their lists;
- the **city's account**, where every session runs, reads a token that can
  only read.

A session's `weforge-forge` does everything it does today except the writes.
Each write (a push, a leased deletion, a call that is not a `GET`) it hands to
the sender over a socket; the sender runs the project's check on exactly what
it was handed, and then sends that itself.

## Decisions

**1. The check is named by its place.** It is the executable
`checks/<owner>/<name>/check` under the sender's home,
`/var/lib/weforge-github-send`, mode 0700, owner and name in lower case; the
project keeps its list beside it. A repository with no executable there is
sent nothing. This is how git finds a hook: by a path the pusher cannot write.
Turned down: the city's `weforge.toml` and the project's
`.weforge/config.toml`, which a session can edit, the second being public as
well; the machine's Nix declaration, which would put the program in the
world-readable store.

**2. The calling contract is git's `pre-receive`, with one mode added.**

- `check push`: standard input is one line per ref, `<old> SP <new> SP <ref>
  LF`, forty zeros for a ref created or deleted. It runs in a git repository
  (`GIT_DIR` and the object variables set) where `<new>` and its history are
  readable and everything GitHub already holds is under `refs/github/`. What
  would be sent is `git rev-list --objects <new> --not
  --glob='refs/github/*'`: every new commit, tree and file, of every commit
  on the way, not the tip's alone.
- `check text <field>`: standard input is the text's bytes, and `<field>` the
  call's field (`title`, `body`, `head`).
- Exit 0 sends. Exit 1 is a refusal. Any other exit, a signal, a program that
  cannot be started and one still running after
  `WEFORGE_OUTBOUND_CHECK_TIMEOUT` seconds (120 where unset) are a failure.
  Neither sends anything.
- `WEFORGE_REPOSITORY` is `<owner>/<name>`. The environment is the sender's
  list, as Decision 3 of the plan is the adapter's.

Departure from the convention: a hook's output reaches the pusher. The
check's output goes to `/dev/null`, since a match printed would land in a
session's transcript. The sender's answer names the part refused (`the push`,
`the title`) and never its content, and its journal holds the time, the
repository, the kind and the verdict alone, a ref's name being content.

**3. The sender is an account beside the minter, reached by a socket.**
`weforge-github-send.socket` listens on `/run/weforge-github-send/socket`
with `Accept=yes`, open to the group the minter and the city's account share;
systemd starts `weforge-github-send` once per connection as the sender, and it
ends with its answer. No daemon of the factory's stands. Turned down:

- *the minter's own account*, which would parse a session's bytes beside the
  App's key;
- *`sudo`*, the usual way to run one program as another account: it gains
  nothing under `no_new_privs`, which a harness's sandbox sets, it is left
  off the sessions' path by the factory's package on purpose, and it carries
  the caller's directory, terminal and limits into the sender;
- *a gate repository with the check as its real `pre-receive` hook*, the
  convention for a server-side check: its refs would be a second state to
  hold equal to GitHub's, and a lease must be GitHub's own.

**4. The request.** One JSON line, then for a push the pack until the end of
the stream:

```json
{"repository": "<owner>/<name>", "push": {"ref": "refs/…", "new": "<sha>", "lease": null | "" | "<sha>"}}
{"repository": "<owner>/<name>", "delete": {"ref": "refs/…", "lease": "<sha>"}}
{"repository": "<owner>/<name>", "call": {"method": "POST", "path": "repos/…", "fields": [["title", "…"]]}}
```

The answer is one JSON line: the child's `status`, `stdout` and `stderr`, the
token taken out, which the adapter classifies as it does today; or
`{"refused": "outbound-check", "message"}`; or `{"error"}`; or, for a pack
that lacks objects, `{"incomplete": true}`, at which the adapter sends the
whole history once.

**5. The calls are a closed table,** not a relay, since GitHub's API can
write a file from encoded text (`contents`, `git/blobs`): `POST
repos/<o>/<r>/pulls` (`title`, `head`, `base`, `body`), `PATCH
…/pulls/<n>` (`title` and `body`, or `state` `closed`), `PUT
…/pulls/<n>/merge` (`merge_method` of the three, `sha` of forty hex digits).
`head` and `base` are a branch's plain name. Every string not held to such a
fixed form goes to `check text`. A verb built later adds its row with its
task.

**6. What is checked is what is sent.** A push: the sender fetches GitHub's
refs into a mirror of its own (`+refs/*:refs/github/*`), takes the pack with
`git index-pack --stdin --strict` into a quarantine directory, as
`receive-pack` does, gives the check `<new>`, and pushes `<new>:<ref>` from
that same quarantine, under a lock; then removes it. The name is the
content's hash, the objects are in a place no session can write, and nothing
of a session's checkout is opened: git's manual says most commands are unsafe
in an untrusted `.git`, and that untrusted objects are safest taken by a push
into quarantine. A text: the bytes read from the socket are held in memory,
given to the check and then to `gh`. The mirror is a cache and holds only
what GitHub holds; deleting it costs one fetch.

**7. Two tokens.** GitHub's call that makes an installation token takes
`permissions`, and its page says a token cannot exceed the App's and may hold
fewer. Where the directory `/run/weforge-github-send` exists, the minter and
the registration write to the sessions' file a token asked for with
`contents`, `pull_requests`, `issues`, `actions`, `statuses`, `checks` and
`metadata` at `read`, and to `token` in that directory the token of today,
0440, of the sender's group. Where it does not exist they do exactly what
they do today. The adapter hands its writes to the sender where the socket
exists. Turned down: a flag on the minter's unit, which the registration, run
by hand, would not get; a field in the settings, which the registration would
have to be told of the same way. `WEFORGE_GITHUB_SEND` names another
directory, and `WEFORGE_GITHUB_SEND_HOME` another home, for tests alone.

## What it holds against, and what it does not

It holds against **any session of the city's account**, the Mayor's too. All
share one uid, and that uid reads neither token that writes, key, check nor
list, and writes none of the sender's files. What a session can edit (its
environment, the settings' link in its home, the city's and the project's
files) decides only whether its own writes go to the sender or straight to
GitHub, where its token is refused. Asking the socket directly passes the
same check; it skips the adapter's other rules (whose a branch is, who
merges), as a session calling `gh` does today.

It does not hold against:

- **root and the owner's own login on the host**, which read everything and
  may hold a GitHub credential of their own;
- **another credential placed in the city's account** (a stored login, an SSH
  key): the drill looks for none;
- **a token copied before the sender was switched on**, for up to an hour;
- **content the check does not recognize**: a session that sets out to
  encode or split a text defeats a list, also by a pushed workflow that
  builds text on GitHub;
- **probing**: refusals tell a session what is on the list, one question at a
  time; the journal's count of them is the trace;
- **the network elsewhere**, and what a `GET` carries in its path.

## Without a check

A machine whose module does not declare the sender has no directory, one
token and no socket, and every program runs the code it runs today; the
existing tests pass unchanged. On a machine with the sender, every write of
every repository goes through it, and a repository without a check is sent
nothing. An owner who wants one repository there unchecked places a check
that always passes, which the host then shows.

## What the drill shows

On the scratch repository, with a check whose list is one made-up word: a
push refused for a file, for a commit message and for a branch's name, and no
ref at GitHub after each; a pull request refused for its title and for its
body, and none opened; a session's own `git push` and `gh api` write refused
by GitHub; the sender's token, the check and the list unreadable from the
city's account; the check removed, and one that sleeps past the time-out,
each sending nothing; the made-up word absent from the sender's journal and
from every answer; and the drill's own plan and part delivered through the
sender.

## Non-goals

A check for Radicle. A check of what a session reads. Checking a repository's
creation: `create-repository` is refused on a machine with a sender until a
later design. Revoking tokens.

## The outside review

To be recorded.
