# Send a proposal to the operator

Send the operator a proposal, as the Mayor's `escalate` tool does, from a
caller that is not a session. This is for the lifecycle's drill and for nothing
else: a hand sends nothing to the operator. The Mayor sends through its tool.

The city's settings file, `weforge.toml` at its root, names the ping file and
says whether silence is consent:

```toml
[autonomy]
proposal_deadline = "72h"

[channel]
escalation_ping = "/path/to/a/ping/file"
```

```sh
gc weforge-method escalate \
  --slug <slug> --position <text> --proposal <text> \
  [--option "<label>: <trade-off>"]... [--reason <text>] \
  [--deadline-hours <n> | --deadline-minutes <n>] [--deadline-reason <text>] \
  [--waits] [--needs word|hand] [--takes-minutes <n>] [--cause <tag>] \
  [--lapses-at <UTC time>] [--send-back <text>] [--city <path>]
```

`WEFORGE_CHANNEL_ESCALATION_PING`, where set, wins over `escalation_ping`. The
file holds the escalation check's ping URL, which is read from it, handed to
`curl` on standard input and never printed. With no ping file the proposal is
recorded and nothing is pinged.

Silence is consent only where `proposal_deadline` is set. Without that line
every proposal waits for the operator, what `--deadline-hours` or
`--deadline-minutes` asks is dropped and never refused, and the watchdog passes
none.

- `--slug` is the feature, as one git branch name with no `/`.
- `--position` is where the feature stands: which part, what stands, what waits.
- `--proposal` is what the Mayor intends to do; its first line is the preview
  the operator's phone shows.
- `--option "<label>: <trade-off>"` is one option; repeat it. It splits at the
  first `: `. The first option is the proposal, the default. Two at least,
  unless `--waits`.
- `--reason` is why the first option is the default. Required unless `--waits`.
- `--deadline-hours` is 24 up to the city's `proposal_deadline`, which is its
  default. A shorter one needs `--deadline-reason`.
- `--deadline-minutes` is below the tool's 24-hour floor and is used only by
  the operator's decision. It needs `--deadline-reason` and is refused with
  `--deadline-hours` or `--waits`.
- `--waits` is for a proposal that touches the operator's money, their
  accounts, a public commitment, or what cannot be undone, for a word that a
  decision of theirs says silence never passes, and for an act only a hand
  outside the city can do. The proposal has no deadline and never passes by
  silence; options and a reason are optional, and a deadline is refused. One
  that asks only their answer takes `--needs word`.
- `--needs word|hand` is what it needs of the operator. A hand requires
  `--waits`. Without it, a hand where it waits, else a word.
- `--takes-minutes <n>` is about how many minutes of theirs it takes.
- `--cause <tag>` is why it comes to them, in kebab case. Choose from
  `workstation-deploy`, `sign-in-or-key`, `workstation-act`, `outside-account`
  and `decision`, or give another, which is counted under its own name.
- `--lapses-at <UTC time>` (`YYYY-MM-DDTHH:MM:SSZ`) is when it is worth nothing
  any more. It is the bead's due date. A new proposal is refused where it is
  past, or earlier than the deadline.
- `--send-back <text>` gives, in one line, what the operator must return and
  why the city needs it from them.
- `--city <path>` names the city when `GC_CITY`, which gc sets for a pack
  command, does not. Without either the command is refused.

A new proposal whose `--proposal` names a relative day (today, tonight,
tomorrow, yesterday, this morning, afternoon or evening) is refused: give the
UTC date, since it is read on another day. The message states the need, the
minutes, what silence does, the lapse and how to answer from these fields, and
`gc weforge-method asked` counts them. How a proposal is answered, also when no
session answers, is in [the
reference](../../docs/reference.md#answering-a-proposal).

## What it does

It reads the ping file and finds the open escalation bead of this proposal or
creates it in the city's store. Where a liaison runs, it mails the proposal to
the liaison with `--notify`, records the mail on the bead and pings no one:
the liaison settles the proposal or delivers it to the operator. Where none
runs, or the mail fails, it pings the carrier twice (success, then `/fail`
with the message) and records the ping and `escalate` as its deliverer on the
bead. Whether a liaison runs is read from the city's session list; a reading
that fails is no liaison. A proposal asked for again is the same bead, also
where `proposal_deadline` has since been taken out or put in: one recorded
without the line goes on waiting (though a repeat asking a deadline the line
refuses fails and says why), and one recorded with it waits while the line is
gone, its text saying so when it is sent and naming the deadline that holds
again if the line is put back. A bead an interrupted call left without its
record or deadline is not sent with a promise of silence, and a repeat
completes it. Where the line is gone and open proposals differ only in
the deadlines they were recorded with, which is meant cannot be told: the
command fails, names them and creates nothing, and closing all but one settles
it. A repeat mails the liaison no second time and pings nothing once the
proposal was delivered. A ping that fails after the bead exists, or another
sender that holds the proposals for two minutes, leaves the proposal `queued`:
the watchdog delivers it. A proposal is `recorded`, and sent to no one, where
the city names no ping file, the item was closed or answered before it could be
sent, or it lapsed before it was delivered.

## Output

On standard output, one line each:

```text
bead: <id>
deadline: <UTC time>|none
delivery: delivered|queued|liaison|recorded
```

Where the city sets no `proposal_deadline`, the second line reads
`deadline: none (this city sets no proposal_deadline; the proposal waits for
the operator)`.

## Exit status

`0` delivered, queued, mailed to the liaison or recorded; `1` failed (the ping file, the
city's store, the clock, or a repeat that could mean either of two open
proposals), with the reason on standard error; `2` invalid
arguments or no city. An invalid proposal creates nothing.

`WEFORGE_NOW` (`YYYY-MM-DDTHH:MM:SSZ`) fixes the clock; it is for tests.
