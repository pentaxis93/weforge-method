# Send a proposal to the operator

Send the operator a proposal, as the Mayor's `escalate` tool does, from a
caller that is not a session. This is for the lifecycle's drill and for nothing
else: a hand sends nothing to the operator. The Mayor sends through its tool.

```sh
WEFORGE_CHANNEL_ESCALATION_PING=/run/secrets/pings/mayor-escalation gc weforge-method escalate \
  --slug <slug> --position <text> --proposal <text> \
  [--option "<label>: <trade-off>"]... [--reason <text>] \
  [--deadline-hours <24..72> | --deadline-minutes <n>] [--deadline-reason <text>] \
  [--waits] [--city <path>]
```

The ping file's variable is the caller's to set; it names the file that holds
the escalation check's ping URL. The URL is read from that file, handed to
`curl` on standard input and never printed.

- `--slug` is the change, as one git branch name with no `/`.
- `--position` is where the change stands: which part, what stands, what waits.
- `--proposal` is what the Mayor intends to do; its first line is the preview
  the operator's phone shows.
- `--option "<label>: <trade-off>"` is one option; repeat it. It splits at the
  first `: `. The first option is the proposal, the default. Two at least,
  unless `--waits`.
- `--reason` is why the first option is the default. Required unless `--waits`.
- `--deadline-hours` is 24 to 72 and defaults to 72. A shorter one needs
  `--deadline-reason`.
- `--deadline-minutes` is below the tool's 24-hour floor and is used only by
  the operator's decision. It needs `--deadline-reason` and is refused with
  `--deadline-hours` or `--waits`.
- `--waits` is for an act only a hand outside the city can do. The proposal has
  no deadline and never passes by silence; options and a reason are optional,
  and a deadline is refused.
- `--city <path>` names the city when `GC_CITY`, which gc sets for a pack
  command, does not. Without either the command is refused.

## What it does

It reads the ping file and finds the open escalation bead of this proposal or
creates it in the city's store. Where a liaison runs, it mails the proposal to
the liaison with `--notify`, records the mail on the bead and pings no one: the
liaison settles the proposal or delivers it to the operator. Where none runs,
or the mail fails, it pings the carrier twice (success, then `/fail` with the
message) and records the ping and `escalate` as its deliverer on the bead.
Whether a liaison runs is read from the city's session list; a reading that
fails is no liaison. A proposal asked for again is the same bead, mails the
liaison no second time and pings nothing once it was delivered. A ping that
fails after the bead exists leaves the proposal `queued`: the watchdog delivers
it.

## Output

On standard output, one line each:

```text
bead: <id>
deadline: <UTC time>|none
delivery: delivered|queued|liaison
```

## Exit status

`0` delivered, queued or mailed to the liaison; `1` failed (the ping file, the
city's store or the clock), with the reason on standard error; `2` invalid
arguments or no city. An invalid proposal creates nothing.

`WEFORGE_NOW` (`YYYY-MM-DDTHH:MM:SSZ`) fixes the clock; it is for tests.
