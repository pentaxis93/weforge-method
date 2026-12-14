# The liaison's items

Run an act with `gc weforge-method item <act>` or `weforge-item <act>`.
Every act takes `--city <path>` and defaults to `GC_CITY`, which Gas City
sets for a pack command.

## Make the store

`item init` creates the liaison's store with prefix `lia` under
`<city>/.gc/weforge-liaison` and prints `store: <path>` with that directory's
absolute path. Run it again to keep using the same store. It refuses to use
`lia` if the city already routes that prefix. The store stays outside the
city's routing so the city's work stays separate from the liaison's items.

## Item acts

The forms and answers below describe the item interface. `item init` is
available now. The remaining acts report that they are still being built.

- `item capture --title <title> --to <party> [--priority <0-4>] [--due <time>] [--points <pointer>]... [--key <key>] [--private] [--line <text>]`
  queues an item and prints `item: <id>`. A repeated key adds ` existing`
  to the answer for the existing item.
- `item take-up <id>` puts the item in hand and prints its record, what each
  pointer opens, and the deadline.
- `item note <id> [--key <key>] <text>` adds a note.
  `item note <id> [--key <key>] --arrived [<text>]` records an arrival.
  Both print `noted: <id>`.
- `item change <id> [--add <pointer>]... [--remove <pointer>]... [--priority <0-4>] [--due <time> | --no-due] [--to <party>] [--requeue]`
  changes the item's fields and prints `changed: <id>`.
- `item set-down <id> (--queued | --waiting-on <pointer-or-party> | --waiting) [--line <text>]`
  returns the item to the queue or marks it waiting and prints
  `set down: <id> <state>`. Use bare `--waiting` for a private item.
- `item close <id> --reason <text>` closes an item and prints `closed: <id>`.
  For a private item the form is `item close <id>`.
- `item list` prints the items in hand, queued, and waiting, followed by the
  session's load.
- `item start` reports each item it returns from in hand to queued, then
  prints the list.
- `item boundary` passes when the store can be read and nothing is in hand.
  It exits 1 if something is in hand or the store cannot be read, naming
  what blocked the check.
- `item status` prints an item and load summary for the liaison's prompt hook.
- `item session` records the start hook's session information without output.
- `item backup` backs up the store and prints `backup: synced` or
  `backup: skipped <why>`.

Use `operator` or `liaison` for `<party>`. Write due times in UTC as
`YYYY-MM-DDTHH:MM:SSZ`. The waiting form accepts a pointer or
`party:<name>`.

## Exit status

`0` means the act finished. `1` means the act or one of its calls failed.
`2` means the arguments are invalid. `3` means a rule refused the act or the
act needs a store that has yet to be made. Errors go to standard error.
