# See what each account has left, and say which model does which work

```sh
gc weforge-method models [--json] [--city <path>]
```

Each account, Claude, Codex and Gemini, is read at the moment you ask, which
starts no agent and spends nothing. Below them stand the host and, from `Next`
down, the work that can start, the stages and what runs. `--city` names the city; otherwise
`GC_CITY`. Without either, the accounts and the host print alone. No table and
nothing of Gas City is needed for the accounts.
Where Gas City itself does not load, run `weforge-models` in its place.

## The accounts

- Each window an account reports is a line; agy's second group, of other
  makers' models, is not read. A window of one model, as `week, Fable`, limits
  that model alone.
- `last 3 h` is what a window gained or lost since the reading nearest to three
  hours ago, within an hour of it. It is blank where there is none.
- `a run there` is `free`, or, once the account is used up, `stops` where
  nothing would pay, `WOULD BE PAID` where its credit would, and
  `used up, credit not known` where the account does not say. Claude says
  whether extra usage is on. Codex says when ordinary use has ended, which is
  taken as paid. Gemini says only how many credits it holds: with none a run
  stops.
- An account that could not be read says why, and shows the last figures on
  record with their age. A window that has renewed since shows no figure. Each
  account is signed in through its own program, `agy` for Gemini.

## JSON output

`--json` prints one object: `at`; `accounts`, each with `account` (`claude`,
`codex` or `antigravity`), `room`, `read_at`, `run` (`free`, `stops`, `paid`
or `unknown`), `failure` and `windows` of `name`, `left`, `until`, `one_model`
and `change`; `machine`; and, in a city, `queue`, `queues`, `pipeline` and
`running` in the capacity card's forms, with `unreadable`. A field with nothing
to say is left out of an account.

`room` is the percent above the reserve in the tightest window that can stop
any run on the account. An account with a failed current reading has no
`room` field.

## The record

In a city, each look adds a line to `.gc/weforge-models/readings.jsonl`, with
the `at` and `accounts` that `--json` gives, and keeps eight weeks of them.

## Exit status

`0` the page printed, with any account that could not be read saying so; `1` a
store could not be read or the reading could not be recorded, which the output
says; `2` invalid arguments or clock.

## The table and its lines

```sh
gc weforge-method models refresh [--check] [--table <file>] [--against <city>]
```

`models.toml` in the city says which model does which work, and why. `refresh`
writes the lines Gas City starts sessions from into
`.gc/weforge-models/in-force.toml`, which `city.toml` includes, and has Gas City
accept them with a soft reload, which restarts no session: a running one keeps
its model until it next starts. A reload that is not answered is asked again by
the next refresh. A hand keeps its own provider, and the control dispatcher,
which runs no model, gets no line.

A refused table or result leaves the previous lines in force. A role whose
pack is absent appears in the look.

- `--check` validates the candidate without writing to the city. It warns when
  a successful model catalogue leaves out an ID the table names. The model
  may work before the catalogue lists it.
- `--table <file>` reads a proposed table in place of the city's table.
- `--against <city>` prints each agent whose harness, model or effort differs
  from what that city runs now.

## Move a kind temporarily

```sh
gc weforge-method models for-now plan --on claude --until 2027-01-02 --reason "Codex has no room"
gc weforge-method models for-now plan --end
```

Add `--rig <rig>` to set or end a move in one rig. Its move takes precedence
over a citywide move. A move can change the account, move one tier with
`--tier up` or `--tier down`, or do both. The tier always starts from the
table. Refresh applies the move immediately and removes it when its date
begins in UTC. The look shows active moves and their reasons. A move onto a
held account is refused, as is one that gives a build's review to its own
maker.

## Subscription holds

Refresh holds pool starts on a used-up account. A window scoped to a model
holds starts on that model alone. Claude reserves the last 5% for the Mayor
and liaison until 12 hours before the weekly renewal. Existing work can
finish. The Mayor, liaison and hands remain eligible to start.

Fresh room or renewal lifts the subscription hold. An unreadable account
keeps its existing hold until a known renewal. Gas City's manual suspensions
remain in force. The Mayor gets mail when a subscription hold begins, expands,
eases, or ends, and when a previously read catalogue offers a new model.

The pack's `models-refresh` order has a manual trigger until the change-over.
A city using the model lines sets its trigger to `cooldown` to refresh every
ten minutes.

## Start a print run

```sh
gc weforge-method models run review --not-by codex -- "Read the proposed change."
```

Name a kind and give one quoted prompt after `--`. You can give print options
for the selected harness before the prompt. The command starts a fresh session,
so leave out the print subcommand or flag, model, effort and resume options.
It defaults to plan mode in Claude and Antigravity and a read-only sandbox in
Codex.

A shell run for a kind without an account takes the eligible account with
the most room at its tier.

For `review` and `critique`, name the maker that wrote the work with
`--not-by`. If the usual account is that maker or has no room, the command
chooses the eligible account with the most room at the same tier. With
`--on <account>`, `--tier up` or `--tier down`, give a one-line `--reason`.
The explicit move takes the place of any temporary move for this run. An
explicit account must have room. If the task excludes two makers, select the
remaining account with `--on` and name the author with `--not-by`.

The answer goes to standard output only when the harness's record shows the
requested model. Standard error names the model, session and reason for a
move. A missing record, a different model, or a failed run gives a nonzero
exit status.
