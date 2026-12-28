# What the watcher holds

Show what stands: what the watcher has told the Mayor and the liaison and still
remembers, with the beads each line concerns, the mail no session will take, the
waits that name nothing that can be checked, and how long each session has been
in its state.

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
letter  <mail ID>  to <recipient>  from <sender>  <age>[  now <alias>]
wait    <scope>  <bead ID>  <status>  <age>  <slug or ->  <class>
session  <alias>  <busy, shell, idle or unknown>  <age>
free findings and tasks with no wait: <number>
not judged since <time>: <case>: <why>
```

The `letter` and `wait` lines are those of
[`gc weforge-method lost`](../lost/help.md). A session's state is Claude Code's
own word for it: `busy` in a turn, `shell` when the turn is over and a command
it started still runs, `idle` when nothing runs, and `unknown` for a session
whose harness says nothing the watcher can read.

`--json` prints one object: `letters` and `waits` with the fields `lost --json`
gives them, `told` with `to`, `line` and `ids`, `sessions` with `alias`,
`state` and `since` in seconds of the epoch, and `free`.

## Exit status

`0` done; `1` a failure; `2` no city named.
