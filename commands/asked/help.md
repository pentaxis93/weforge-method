# Count what was asked of the operator

Print what the city's proposals asked of the operator, over a window of days
that ends now and, in brackets, over the window before it. It writes nothing to
the city's store and sends nothing.

```sh
gc weforge-method asked [--days <n>] [--city <path>]
```

- `--days <n>` is each window's length, a whole number of days, 1 or more;
  7 without it.
- `--city <path>` names the city when `GC_CITY`, which gc sets for a pack
  command, does not. Without either the command is refused.

## What it prints

A proposal belongs to the window in which it was made. Each pair is the window,
then the one before it.

- **Put**: the proposals, and how many asked for a word and for a hand.
- **Minutes**: the sum of `takes_minutes`, the Mayor's estimate.
- **Rings**: first deliveries through the carrier and reminders, and apart from
  them those recorded as put in conversation. A bead keeps only its latest
  reminder, so the count is a floor.
- **Sent back**: those with `send_back`.
- **Day words**: those whose text names a relative day.
- **Lapsing**: those sent less than 24 hours before their `lapses_at`.
- **Open now**: every open proposal, however old, and the age of the oldest.
- **Causes**: the `cause` tags, the most frequent first. Choose from
  `workstation-deploy`, `sign-in-or-key`, `workstation-act`,
  `outside-account` and `decision`; a tag outside the list is counted under its
  own name.
- **City waited**: from a proposal's making to its close, for those closed: the
  time within which half and nine in ten closed, or, of fewer than five, the
  longest. It is the city's wait, not the operator's time.
- **Gaps**: proposals with no readable time of making, which neither window
  holds. The line is absent where there are none.

What a record does not say is counted as `not stated`, never as none. A
proposal made before a field existed does not say it.

## Exit status

`0` printed; `1` failed (the city's store or the clock), with the reason on
standard error; `2` invalid arguments or no city.

`WEFORGE_NOW` (`YYYY-MM-DDTHH:MM:SSZ`) fixes the clock; it is for tests.
