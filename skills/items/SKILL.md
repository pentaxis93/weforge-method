---
name: items
description: Use in the liaison's session for each act on an item, including capture, take-up, recording an arrival, set-down, close, listing, and the checks at a start and before a fresh start.
---

# The liaison's items

Use this skill when you act on an item by your prompt's section on items.
Read `$GC_ALIAS` first. Where it is not `liaison`, say that the item command
is the liaison's and do nothing else.

Run the forms below as `gc weforge-method item <act>`. Every act accepts
`--city <path>` and defaults to `GC_CITY`.

## When work comes in or moves

- `item capture --title <title> --to <party> [--priority <0-4>] [--due <time>] [--points <pointer>]... [--key <key>] [--private] [--line <text>]`
  queues something that will outlast the turn. Use a title of at most 80
  characters and a party of `operator` or `liaison`. Capture prints
  `item: <id>`, with ` existing` appended if it found the item by its key.
- `item note <id> [--key <key>] <text>` records where an item stands.
  `item note <id> [--key <key>] --arrived [<text>]` records an arrival
  on the item it belongs to. Record a mail that leaves work in motion
  before marking it read. Use the source's identity as the key so a retry
  records the arrival once. Both forms print `noted: <id>`.
- `item change <id> [--add <pointer>]... [--remove <pointer>]... [--priority <0-4>] [--due <time> | --no-due] [--to <party>] [--requeue]`
  updates what the item points at, its priority, its own due time or its
  party, or puts it back in the queue. It prints `changed: <id>`.
  A due time uses UTC in the form `YYYY-MM-DDTHH:MM:SSZ`. Use the deadline
  on a pointed bead when it has one. If the item already has a due time,
  pass `--no-due` when adding that bead.
- `item set-down <id> (--queued | --waiting-on <pointer-or-party> | --waiting) [--line <text>]`
  records where you stopped and releases the item so you can take up the
  next. It prints `set down: <id> <state>`. The waiting form accepts a
  pointer or `party:<name>`. Use bare `--waiting` only for a private item.
- `item close <id> --reason <text>` ends the item and prints `closed: <id>`.
  For a private item, use `item close <id>`. The closed item keeps its
  record in the store.

## When you take up work or start

- `item list` shows the open items and your session's load. Use it to choose
  an item by the prompt's order or to answer where things stand.
- `item take-up <id>` puts the item in hand and prints its fields and
  record whole. It shows pointed beads with their comments, peeks at pointed
  mail, reports the recorded and current digests of pointed files and
  whether they changed, and prints the governing deadline. It names each
  pointer it could not open or read. Open what it names before making a
  product that needs that thing. A take-up or party change that would give
  a party a second item in hand is refused. Your prompt gives the rule for
  serving one item at a time.
- `item start` reports each item it returns from in hand to queued, then
  prints the list. Run it at a start after reading the notebook's index, so
  an item left by the session that ended can be taken up again.
- `item boundary` checks that the store can be read and nothing is in hand.
  The fresh-start skill runs it before asking the controller to restart.
  It exits 1 and names what is in hand or that the store could not be read
  when the check fails.

`item init` makes the store for a city and prints `store: <path>`.
`weforge-item status` is the prompt hook that prints the status line.
`weforge-item session` is the start hook that records the session without
output. `item backup` is the order's act and prints `backup: synced` or
`backup: skipped <why>`.

## Pointers and private items

Copy exact identities from tools. Use `bead:<id>`, `mail:<id>`,
`patch:<id>`, `change:<slug>`, `session:<name>` or
`file:<absolute-path>@<sha256>`. If you supply `file:<absolute-path>`,
capture and change read the file and compute its digest so the pointer
identifies the version you saw.

Use `--private` with a neutral handle of 1 to 32 ASCII lowercase letters,
digits or hyphens as the title. Keep the matter in the operator's own
record under that handle, since even a pointer or a reason could disclose
it. Leave pointers and free text out of every act, including the capture
line, an arrival's text, on whom it waits and the close reason. Use bare
`--arrived` to record an arrival and bare `--waiting` to set the item down
waiting. A key is allowed because only its digest is stored. Give an item
a due time only where the time itself discloses nothing. Take-up prints
the handle and state and directs you to the operator's own record. If you
cannot reach it, take a fresh start at your next boundary. Where that does not
mend it, tell the project and take the item up from their answer.

## Exit status

- `0` means the act finished. Read its result before going on.
- `1` means a call failed. Run the failed act again before the turn ends.
  A failure before a write leaves the store as it was. A retry finds and
  completes any write that began and keeps one record of the act.
- `2` means the arguments are invalid. Correct them and run the act again.
- `3` means a rule refused the act or the store has yet to be made. Read the
  reason on standard error and correct the condition before repeating the
  act.

Tell the Mayor and the project when the store cannot be reached, as your prompt
says, since the items are what a later liaison takes up.
