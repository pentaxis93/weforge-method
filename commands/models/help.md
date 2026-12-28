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

```text
23:41Z                 left   until                  last 3 h   a run there
Claude   week           62%   Thu 14:00Z, in 3 d       −4       free
         5 hours        80%   01:00Z, in 1 h
Codex    week            0%   Tue 00:00Z, in 1 d        0       WOULD BE PAID
Gemini   NO READING NOW: agy is not signed in
         week           71%   Fri 09:00Z, in 4 d                read 2 h 31 min ago
```

- Each window an account reports is a line. A window of one model, as
  `week, Fable`, limits that model alone.
- `last 3 h` is what a window gained or lost since the reading nearest to three
  hours ago, within an hour of it. It is blank where there is none.
- `a run there` is `free`, or, once the account is used up, `stops` where
  nothing would pay, `WOULD BE PAID` where its credit would, and
  `used up, credit not known` where the account does not say. Claude says
  whether extra usage is on. Codex says when ordinary use has ended, which is
  taken as paid. Gemini says only how many credits it holds: with none a run
  stops.
- An account that could not be read says why, and shows the last figures on
  record with their age. A window that has renewed since shows no figure.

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
gc weforge-method models refresh [--check] [--table <file>] [--against <city>] [--next <city>]
```

`models.toml` in the city says which model does which work: each harness's model
at the tiers `lightweight`, `middleweight`, `heavyweight` and `premium`; what an
agent that no kind lists starts on; and the kinds of work, each with its tier,
the harness it runs `on`, its `roles` by their names without a rig, and `why`.

`refresh` writes the lines Gas City starts sessions from into
`.gc/weforge-models/in-force.toml`, which `city.toml` includes, and takes them
into the open sessions with a soft reload, which restarts none. A reload that is
not answered is asked again by the next refresh. A hand keeps its own provider,
and the control dispatcher, which runs no model, gets no line.

The file is left as it was where the table does not parse, names no harness,
effort or model where one is needed, lists a role twice, gives a kind no reason,
or has `implement` and `review` on one maker; and where Gas City, reading the
lines in a shadow of the city, runs an agent or a provider on anything else than
was written. Gas City takes any model's name, so a misspelled one is passed to
the harness as it stands.

- `--check` does all of that and writes nothing.
- `--table <file>` reads that table in place of the city's, as for a change to
  it before it merges.
- `--against <city>` prints each agent whose provider, model or effort differs
  from what that city runs now.
- `--next <city>` leaves out every agent that city no longer has, before the
  pack moves to it, since a line for a missing agent stops a city from loading.
