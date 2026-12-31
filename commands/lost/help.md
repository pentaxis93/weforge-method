# List what is lost

List the mail no session will take, and the waits that name nothing that can
be checked. `gc weforge-method watch` lists the mail, and the features and parts
set aside with no wait, and takes this command's place. This one stays while the
wake's sweep, whose limit it reads, is installed.

```sh
gc weforge-method lost [--json] [--city <path>]
```

`--city <path>` names the city when `GC_CITY`, which gc sets for a pack
command, does not. Without either the command is refused.

## What it lists

One line for each item, letters first, the oldest first in each:

```text
letter  <mail ID>  to <recipient>  from <sender>  <age>[  now <alias>]
wait    <scope>  <bead ID>  <status>  <age>  <slug or ->  <class>
```

- A **letter** is an open mail that is unread and addressed to no address an
  open session can receive at: its ID, its alias, an earlier alias or its
  runtime name. Mail to `human` is a person's and is never listed, nor is a
  session's own note of its compaction, the empty `context cycle` mail.
  `now <alias>` says that an open session holds the alias a closed recipient
  had, so that you can send the letter on. Read a letter with `gc mail read
  <mail ID>`, send on what still matters to whoever holds that work now, and
  archive the rest with `gc mail archive <mail ID>`.
- A **wait** is a bead set aside with nothing named that ends it. `<scope>` is
  `city` or the rig's name, `<age>` is the time since its last update, and
  `<class>` says what is missing:
  - `blocked`: the status, with no open bead that blocks it, no due date and
    no record of what it waits on;
  - `deferred`: no defer date and no open bead that blocks it; a due date does
    not count, since nothing calls a deferred bead at one;
  - `unheld`: in progress, with no assignee and no open bead that blocks it.
    Phase beads and epics are left out.

  A hand's wait (`gc weforge-method wait --on`) names a wait only on a bead
  with an assignee, since the sweep reads it from the beads a hand holds.

  A bead whose `weforge.wait.for` names a bead still to end is not listed.

  Name the wait of any of the three with `bd dep add <bead> <the bead it waits
  on>` or `gc weforge-method wait <bead> --for <other>:merged`, of a `blocked`
  one with `bd update <bead> --due <date>`, and of a `deferred` one with `bd
  defer <bead> --until <date>`. Or end it: assign an `unheld` bead to whoever
  holds it, return any of them to `open`, or close it.

An item is listed once it is older than the sweep's quiet limit:
`WEFORGE_WAKE_QUIET` as `city.toml` gives it to the order `wake-sweep`, or else
as the environment sets it, or else `quiet` under `[wake]` in the city's
`weforge.toml`, or else fifteen minutes.
With nothing to list it says so.

`--json` prints one object: `letters`, each with `id`, `to`, `from`,
`age_seconds` and `now`, and `waits`, each with `scope`, `id`, `status`,
`age_seconds`, `slug` and `class`. `from`, `now` and `slug` are `null` where
there is none.

## What it changes

Nothing. It takes no lock, keeps no state, marks no mail read and mails no one.

## Exit status

`0` done; `1` a read failed, or a row had no ID or time that could be read, in
which case the rest is listed; `2` invalid arguments.
