# What the watcher holds

Show what stands: what the watcher has told the Mayor and the liaison and still
remembers, with the beads each line concerns, the mail no session will take and
how long each session has been in its state.

```sh
gc weforge-method watch [--json] [--city <path>]
```

`--city <path>` names the city when `GC_CITY`, which gc sets for a pack
command, does not. Without either the command is refused.

It shows what the watcher's last run left, reads nothing else and changes
nothing.

## What it lists

```text
to mayor:
  <line>  [<bead ID> ...]
to liaison:
  <line>
letter  <mail ID>  to <recipient>  from <sender>  <age>
session  <alias>  <busy, shell, idle, waiting or unknown>  <age>
not judged since <time>: <case>: <why>
```

A session's state is its harness's own word for it, Claude Code's or Codex's:
`busy` in a turn, `shell` when the turn is over and a command it started still
runs, `idle` when nothing runs, `waiting` at a prompt, and `unknown` for a
session whose harness says nothing the watcher can read. A harness that tells
only of turns has its session `busy` in one and `idle` after it.

`--json` prints one object: `letters` with `id`, `to`, `from` and
`age_seconds`, `told` with `to`, `line` and `ids`, and `sessions` with `alias`,
`state` and `since` in seconds of the epoch.

## Exit status

`0` done; `1` a failure; `2` no city named.
