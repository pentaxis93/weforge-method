# List what is lost

List the mail no session will take, the waits that name nothing that can be
checked, and what strands each feature or is at fault in it. The wake's sweep
mails you only how many there are, since its mail is public; this is where you
read which. Gas City has no command that lists any of them.

```sh
gc weforge-method lost [--json] [--city <path>]
```

`--city <path>` names the city when `GC_CITY`, which gc sets for a pack
command, does not. Without either the command is refused.

## What it lists

One line for each item: letters first, then waits, the oldest first in each,
then the findings on features, in the queue's order.

```text
letter  <mail ID>  to <recipient>  from <sender>  <age>[  now <alias>]
wait    <scope>  <bead ID>  <status>  <age>  <slug or ->  <class>
feature  <slug or epic ID>  <class>  <parts or ->  <remedy>
```

- A **letter** is an open mail that is unread and addressed to no address an
  open session can receive at: its ID, its alias, an earlier alias or its
  runtime name. Mail to `human` is a person's and is never listed.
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

  A bead whose `weforge.wait.for` names a bead that can still end, one not
  closed, is not listed. An entry that is broken, one closed without the merge
  it waits for or held by no scope, names nothing.

  Name the wait of any of the three with `bd dep add <bead> <the bead it waits
  on>` or `gc weforge-method wait <bead> --for <other>:merged`, of a `blocked`
  one with `bd update <bead> --due <date>`, and of a `deferred` one with `bd
  defer <bead> --until <date>`. Or end it: assign an `unheld` bead to whoever
  holds it, return any of them to `open`, or close it.

- A **feature** line is a finding on an open feature, as the capacity card
  reads it, closed beads included: the classes and their remedies are in `gc
  weforge-method capacity --help`. A feature with no one plain label is named by
  its epic's ID. A part is its number in the plan and its repository, and
  several are set apart by `; `.

A letter or a wait is listed once it is older than the sweep's quiet limit:
`WEFORGE_WAKE_QUIET` as `city.toml` gives it to the order `wake-sweep`, or else
as the environment sets it, or else `quiet` under `[wake]` in the city's
`weforge.toml`, or else fifteen minutes.
With nothing to list it says so.

A finding on a feature is listed at once.

`--json` prints one object: `letters`, each with `id`, `to`, `from`,
`age_seconds` and `now`; `waits`, each with `scope`, `id`, `status`,
`age_seconds`, `slug` and `class`; `changes`, each with `slug`, `epic`,
`class`, `parts` and `remedy`; and `epics`, every epic at P0 to P3 with no
parent that is not closed, each with `id` and `place`, `change` or `outside`,
which an audit compares with the store. `from`, `now` and `slug` are `null`
where there is none.

## What it changes

Nothing. It takes no lock, keeps no state, marks no mail read and mails no one.

## Exit status

`0` done; `1` a read failed, a scope or the sessions among them, or a row had
no ID or time that could be read, in which case the rest is listed; `2`
invalid arguments.
