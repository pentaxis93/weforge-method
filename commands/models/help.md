# See what each account has left, and say which model does which work

```sh
gc weforge-method models [--json] [--city <path>]
```

Each account, Claude, Codex and Gemini, is read at the moment you ask, which
starts no agent and spends nothing. Below them stand the host and, from `Next`
down, the work that can start, the stages and what runs, as
`gc weforge-method capacity` shows them. `--city` names the city; otherwise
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

`room` is the percent left in the tightest window that can stop any run on the
account. An account not read just now has none.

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
the next refresh. A hand keeps its own provider, and an agent with its own start
command, as the control dispatcher has, gets no line.

A table or a result that is wrong is refused, saying why, and the file stays as
it was. Gas City takes any model's name, so a misspelled one is passed to the
harness as it stands.

- `--check` does all of that and writes nothing into the city.
- `--table <file>` reads that table in place of the city's, as for a change to
  it before it merges.
- `--against <city>` prints each agent whose harness, model or effort differs
  from what that city runs now.
