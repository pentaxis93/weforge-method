# agy, the Antigravity CLI

The facts here were checked on agy 1.5.20, each on the date it
gives; a fact marked as reported rests on the session named and has not been
checked again. The pack's build turns off agy's own updates
(`AGY_CLI_DISABLE_AUTO_UPDATE`), so the version moves only with the pack. agy
keeps its state under `~/.gemini/antigravity-cli/`: `settings.json` holds the
saved settings, `brain/<conversation id>/` each conversation's artifacts and
transcript, and `cli.log` links to the latest run's log.

## Before a run

Use the host's `agy` wrapper where it has one that sets
`AGY_CLI_FORCE_FILE_TOKEN_STORAGE=true` for every run, a review included; keep
that setting when invoking the binary directly. It matters on a host with no
keyring service: on 2026-12-07, on such a host, a print run that refreshed the hourly
access token failed to save it to the keyring and emptied the shared sign-in
file to `{"token":null}`. Every agy process was then signed out
("not authenticated, trying silent auth") until the operator signed in again,
which only a person can do. File storage lets the run save its refresh; the
log says "Using file-based token storage because
AGY_CLI_FORCE_FILE_TOKEN_STORAGE is set". Before a long run, check that the
sign-in is there:

```sh
wc -c ~/.gemini/antigravity-cli/antigravity-oauth-token
```

Fourteen bytes, the emptied file, is the signed-out state seen on 2026-12-07;
a run still reads its answer's `status` rather than trust the size alone.

A plugin's sign-in is shared the same way, and its refresh token rotates, as
circle-model reported on 2026-12-07: when two agy processes hold one plugin
connection, as a circle and a print run might, the one that refreshes second
gets `invalid_grant`, and agy drops the shared entry from `plugin-secrets.json`,
which signs every process out of that plugin. Never start a second agy that
holds a connection an open circle uses.

Never start a second Remote Control server. The daemon already serves the
operator's instance, and a second server beside it flaps the connection. Even
`agy remote-control serve --help` starts one, since `serve` takes no flags; use
`agy help remote-control` for help. A global flag goes before the subcommand,
as the daemon's own unit runs `agy --model <slug> remote-control serve`.

## A print-mode run

The example names the model by the display names `agy models` printed on
2026-12-21; those names have not yet been checked in the planner and executor
keys, as [the planner and executor](#an-orchestrators-planner-and-executor)
says, so read the first such run's transcript before relying on its effort.

```sh
agy --mode plan --output-format json --print-timeout 40m \
  --model gemini-pro-orchestrator-neon \
  --settings '{"orchestrator":{"planner":"Gemini Neon (High)","executor":"Gemini Hydrogen (High)"}}' \
  -p "$PROMPT" </dev/null
```

- `--model` and `--settings` name the orchestrator and its planner and executor,
  each with its effort, here at their defaults; without them the run takes
  whatever the host has saved. [Models](#models) and
  [the planner and executor](#an-orchestrators-planner-and-executor) give the
  forms.
- `-p` takes the word after it as its prompt, so give it last, with the prompt.
  `agy -p --mode plan "$PROMPT"` is refused with exit status 2, since `-p` took
  `--mode` for its prompt.
- `--print-timeout` takes a duration with its unit, as `40m`, `20m` or
  `1400s`; its default, `0s`, waits until the turn completes. A bare number is
  refused before any turn: on 2026-12-21, `--print-timeout 1200` exited 2 with
  `invalid value "1200" for flag -print-timeout: time: missing unit in
  duration "1200"` and the usage on standard error, and nothing on standard
  output. One report of 2026-12-18 saw a bare number exit 0 without running.
  A script therefore takes a run's `response` only from a JSON object on
  standard output whose `status` is `SUCCESS`, and treats an empty output or
  `ERROR` as a failed run, whatever the exit status.
- `--mode plan` tells the agent to plan and to change nothing without the
  user's approval, which never comes in print mode; it is an instruction, not a
  sandbox, and the runs checked changed no file. The agent may answer with a
  plan written under `brain/<conversation id>/`, which `response` then links,
  rather than in `response` itself.
- Leave slash-command expansion enabled for a read-only review in plan mode.
  On 2026-12-15, agy warned on stderr that `--mode plan` has no effect when
  `--disable-slash-commands` is set.
- `--output-format json` prints one object: `conversation_id`, `status`
  (`SUCCESS` or `ERROR`, with `error`), `response`, `duration_seconds`,
  `num_turns` and `usage`, the token counts. A run refused for quota answers
  `ERROR` with "Individual quota reached ... Resets in 16h10m7s." and exits 3
  (2026-12-21).
- agy did not wait on an open stdin in print mode; give it `</dev/null` all the
  same, as every harness run.
- A print-mode run in a folder agy does not trust neither asks nor records
  trust. An interactive start there asks once and adds the folder to
  `trustedWorkspaces` in `settings.json`, a change an experiment takes out
  again as [every run](SKILL.md#every-run) says.

## Models

`agy models` lists each model's slug and display name. Choose the model and
effort for the kind of work from the city's `capacity.toml`, as the operator
decided on 2026-12-13. A review takes the model the table gives the kind
`review` on Gemini. Other print runs use the model their kind takes, including
lighter models for indexing and cataloging.

Name the model on every run. The saved default in `settings.json` is the
operator's, set for their own work, and moves without the city's knowledge: it
was Gemini 4 Hydrogen (Medium) on 2026-12-07 and Claude Opus 5.5 (High) on
2026-12-21, when a run that named no model would have reviewed on Claude. A
named model held, and left `settings.json` byte-identical (2026-12-07).

The two ways of naming a model take different names:

- `--model` takes the slug, as in `--model gemini-pro-orchestrator-neon`.
- The `model` key of `settings.json`, and so of `--settings`, takes the display
  name, as in `"Orchestrator (Neon)"` or `"Gemini Neon (Low)"`. Given a slug
  there, a run took Gemini 4 Neon (High) without complaint (2026-12-03).

The display names changed between 2026-12-03 and 2026-12-21, while the slugs
stayed: `agy models` printed `Gemini 4 Neon (High)` then and prints
`Gemini Neon (High)` now. An old name is still taken, without complaint and
not always as meant: on 2026-12-21 `--settings '{"model":"Gemini 4 Neon
(XHigh)"}'` ran `gemini-4-neon-high`, and `cli.log` said `model alias "Gemini
4 Neon (XHigh)" resolved to "Gemini Neon (High)"`. Copy a display name from
`agy models` on the day of the run.

A single model's effort is part of its slug: `gemini-4-neon-low` is Gemini
Neon at low effort, and a run given such a slug, as `--model
gemini-4-neon-high`, runs that one model with no orchestrator (2026-12-19 and
21). `--effort` sets the effort for a run given the model's base, as in
`--model gemini-4-neon --effort low`; a slug that names an effort conflicts
with `--effort`. Omit the flag for such a slug, including in provider
overrides. A conflict can leave a session running on the default model. On
2026-12-10 and 11 the city's reviewer logs reported `failed to apply model
override` for `claude-opus-5-5-high` with that flag. The generation metadata
showed Gemini 4 Neon. Count a review only for the model its
[transcript](#what-a-run-used) shows. If it differs from the requested model,
check the review's required family before relying on it.

### The crafting circle's model

The crafting circle runs in the private sigil-workings project, and a project's
file holds no model, so its start names one. The nix-config names it in the
`agy` wrapper, for a start in that project, and in the remote-control daemon's
unit, for Remote Control's browser view. Read them for the model of the day.

A subagent's file takes `model: inherit` and runs on its parent's model. A
named model, a display name or a slug, made the agent unavailable
("subagent not found or not allowed"), reported by circle-model on
2026-12-07.

## An orchestrator's planner and executor

An orchestrator runs two models in one turn: the planner, which leads, and the
executor, to which the planner hands work. Each has its own model and its own
effort. `--effort` is refused for an orchestrator before the run starts:
"effort is not supported for the current model".

For Orchestrator (Neon), the `/model` picker offered on 2026-12-03, under the
names of that day:

| | Models | Default |
|---|---|---|
| Planner | Gemini 4 Neon, Gemini 4 Carbon, Claude Opus 5.5 | Gemini 4 Neon (High) |
| Executor | Gemini 4 Hydrogen, Gemini 4 Neon, Claude Sonnet 5.5 | Gemini 4 Hydrogen (High) |

Gemini Neon and Hydrogen take low, medium, high and xhigh; Carbon and the
Claude models low, medium and high. In the picker, tab moves between a line's
model and its effort and enter saves; moving through it saves nothing. It saves
both under `settings.json`'s `orchestrator` key, by display name, the effort in
parentheses, as it saved them on 2026-12-03 under that day's names:

```json
"orchestrator": {
  "planner": "Gemini 4 Neon (XHigh)",
  "executor": "Gemini 4 Hydrogen (Medium)"
}
```

Without the key the defaults hold.

`--settings` sets them for one run, without the picker and without saving.
The values are display names as `agy models` prints them, `XHigh` included. A
slug there, such as `gemini-4-neon-low`, is taken without complaint, and the
run gets both defaults. These two keys were checked with the names of
2026-12-03. The names of 2026-12-21, which the example below uses, are
unverified in them, since Gemini's week was spent, and an old name in the
`model` key was resolved to another effort, so a run that sets them reads its
[transcript](#what-a-run-used) before relying on the planner's and executor's
effort:

```sh
agy --mode plan --output-format json --print-timeout 40m \
  --model gemini-pro-orchestrator-neon \
  --settings '{"orchestrator":{"planner":"Gemini Neon (Medium)","executor":"Gemini Hydrogen (Low)"}}' \
  -p "$PROMPT" </dev/null
```

A run at the defaults, as in [the first example](#a-print-mode-run), cannot
show whether its names were taken.

## What a run used

`cli.log` names the model a run selected, as
`Propagating selected model override to backend: label="Orchestrator (Neon)"`,
and, where a display name was resolved by alias, the line before it says to
what; it does not name an orchestrator's planner and executor. The
conversation's transcript names the model of each step, the executor's once the
planner has handed it work:

```sh
grep -oE '"model":"[^"]*"' \
  ~/.gemini/antigravity-cli/brain/"$ID"/.system_generated/logs/transcript_full.jsonl \
  | sort | uniq -c
```

`ID` is the run's `conversation_id`. A run of Orchestrator (Neon) at its
defaults shows `gemini-4-neon-high` and `gemini-4-hydrogen-high`; a run of a
single model shows its one slug.

## The account's quota

The quota is read without a turn:

```sh
timeout 60 agy --output-format json --log-file /dev/null -p /usage </dev/null
```

- `-p` comes last, with `/usage` as its prompt, as in every print-mode run.
- It starts no agent turn, spends no quota and leaves no conversation; its
  `conversation_id` is empty. `agy usage`, the same reading as a subcommand,
  came with agy 1.5.22, and 1.5.20 refuses it.
- `command.data.groups[]` holds two groups, "Gemini Models" and "Claude and GPT
  models", whose quotas are separate. Each group's `buckets[]` holds a weekly
  and a five-hour window, by `id` (`gemini-weekly`, `gemini-5h`, `3p-weekly`,
  `3p-5h`), each with `window` (`weekly` or `5h`), `remaining_fraction` from 0
  to 1, and `reset_time` in UTC.
- A window not yet begun shows a `reset_time` at the epoch, or one a whole
  window from now while nothing is used; a window starts at its first use.
  Once a group's weekly window is spent, its five-hour bucket carries
  `"disabled": true` and no `reset_time` (2026-12-21).
- With no sign-in stored, the run prints a JSON answer whose `status` is
  `ERROR` and `error` is "authentication failed or timed out", then waits for
  a sign-in until it is killed. The `timeout` bounds it; a script takes the
  reading only from an answer whose `status` is `SUCCESS`.
- `--log-file /dev/null` keeps the run from writing a log under `log/` and from
  moving `cli.log`, which then still links the last real run.
- Run with `AGY_CLI_FORCE_FILE_TOKEN_STORAGE=true`, while an interactive session
  and the remote-control daemon were signed in, the reading left the stored
  sign-in's tokens and expiry as they were, compared by hash, and both stayed
  signed in (2026-12-08). The capacity meter reads Gemini's line this way,
  hourly.
- One reading can be off. On 2026-12-10, consecutive readings seconds apart,
  with no agy work running, returned one of two fixed snapshots at random, about
  0.6 weekly points and 1 five-hour point apart; on 2026-12-21 eight readings
  agreed. To measure what a run cost, take several readings before and after
  it.

Quota is spent in proportion to the cost of the tokens, as the reading's own
description says, so a heavy model in a long run spends far more than its turn
count suggests. What runs have cost:

- A round of renders on Orchestrator (Neon) took about 2 to 3.5 points of the
  Gemini weekly window on the operator's Ultra plan (field-notes-voice,
  2026-12-08, reported).
- A plan-mode review on Claude Opus 5.5 (High) of about 300k tokens took about
  half the Claude and GPT group's five-hour window: two fitted, and the third
  stopped with "5-hour third-party usage limit reached ... Resets in 4h28m"
  (packet-builder's design, 2026-12-18, reported). Weigh that before routing a
  review to Claude through agy.

## Conversations

Every run that takes a turn is saved as a conversation in the operator's
history. An experiment
removes its own with `agy conversations clean --yes <id>...`, after the same
command with `--dry-run` has listed exactly those ids; keep any conversation a
record cites. The clean leaves `brain/<id>/` in place (2026-12-21).

## Skills

agy finds a skill in a workspace's `.agents/skills` when it is a real directory,
or a link that stays inside the workspace, a submodule included. A skill whose
directory link, or whose `SKILL.md` link, leaves the workspace is not listed.
Established on 2026-12-07: from two scratch workspaces and one prompt, the same
skill was listed when it was a copied directory and not listed (`NONE`) when it
was a link into `~/.gc/cache`, which is how Gas City writes a session's skills.
The city's series patch `antigravity-session` makes a session's directory hold
copies, marked with `.gc-skill-copy` and redone at each start.

A start that cannot hold copies has two ways round. `--add-dir` with the
folder the link leads to lists the skill (lineage-reference, 2026-12-03,
reported). A project started from the phone takes no such flag; there the
circle reads the `SKILL.md` by its path.

agy names a skill by the `name` in its `SKILL.md`, not by its directory: the
directory `weforge-method.harnesses` is listed as `harnesses`. To see what a
session was given, ask it for the skills its harness loaded, with no command
and no file read, and compare with the six that agy ships (`agy-customizations`,
`antigravity-guide`, `conversations`, `run-workflow`, `swarm_monitor`,
`swarm_pane`).

## An interactive start

A fresh agy starts a workspace's plugin servers only at its first message or
when `/mcp` opens, and a turn keeps the tools it began with. So unless `/mcp`
was opened first, a start's first turn lacks `call_mcp_tool` and its second
has it (circle-model, 2026-12-07, reported).

With `--remote-control`, `-i`'s prompt is never sent: `/remote-control` takes
its place as the first input (wheel-page-setup, 2026-12-08, reported). Start
the session with `--remote-control` alone and send the prompt as its first
message.

## Trust

An interactive start in a folder `trustedWorkspaces` does not name stops at
"Do you trust the contents of this project?", and agy loads the folder's
`.agents/hooks.json` only after it is answered (`cli.log`: `loaded 0 named
hooks` before, `loaded 3 named hooks from 1 hooks.json file(s)` after). The
trust is of the exact directory: a trusted parent, the account's home
among them, does not cover a folder below it. Answering writes the folder
into the operator's `settings.json`.

`--settings '{"trustedWorkspaces":["/exact/dir"]}'` trusts the directory for
that run alone and writes nothing to `settings.json`; a parent directory in
it did not stop the dialog (two scratch runs, 2026-12-07). Gas City adds it to
the launch command of a session on the antigravity provider, with the
session's own directory.

## Under gc

A nudge to a session (`gc session nudge`), and the notice of a mail sent with
`--notify`, is queued: gc says "live delivery is unsupported for antigravity;
the queued dispatcher delivers it". The dispatcher opens a turn with it once the
session is idle. The city's series patch `antigravity-wake` reads that from
agy's footer alone, the last line of the pane, which starts with
`? for shortcuts` only while the composer is empty and no turn runs. While a
turn runs or a menu is open it reads `esc to cancel`, and text typed and not
sent leaves it without a hint, so a nudge waits for a person to send or clear
their line. gc reads the footer before it claims the nudge and types it, and
not again in between, so a line a person begins then goes out with the nudge.
Without the patch an idle session is never woken: gc waits for 3 seconds without
terminal output, and an idle agy writes 15 bytes every 2.1 seconds.

If nudges stop waking idle sessions after a move of agy's version, look at that
line first (`tmux capture-pane -p -t <agy's pane>`), since a new wording of the
hint brings the wait back. `gc nudge status <session>` shows what is held, and
`gc session nudge --delivery immediate` types without asking whether the
session is idle.

The hooks gc installs in the session's `.agents/hooks.json` (`gascity-prime`,
`gascity-nudge-drain`, `gascity-mail-check`) run before each model invocation:
unread mail reached a session's context with no command of its own, and the
prime's beacon line came with later turns too. So a nudge queued while a turn
runs may reach that turn at its next model call, with no turn of its own after
it: seen on 2026-12-27, where the model answered the turn's task alone.

### A tool server for an agent

Gas City writes an agent's declared tool servers (`agents/<name>/mcp/*.toml`)
into the configuration of other harnesses and not of agy, which takes a tool
server from a plugin in its workspace. The agent's overlay supplies the plugin,
with no patch: Gas City copies `agents/<name>/overlay/per-provider/antigravity/`
into the session's directory when the agent runs on antigravity, and leaves it
out on any other provider. For the server `weforge-channel` the overlay holds two
files under `.agents/plugins/weforge-channel/`:

```json
{"name": "weforge-channel"}
```

as `plugin.json`, and as `mcp_config.json`:

```json
{"mcpServers": {"weforge-channel": {"command": "weforge-channel", "args": ["serve"]}}}
```

On 2026-12-26, on agy 1.5.20, a session of an agent named `liaison` called the
server's `alert` from its second turn, and a test target received the line. agy
starts the server in the plugin's directory with the session's environment, so
`GC_CITY` and `GC_TEMPLATE`, by which the channel knows its city and its caller,
arrive with no `env` entry. The [first turn](#an-interactive-start) may lack the
tool.

To repeat it, give a scratch city an agent named `liaison`, since the server
offers `alert` to that one alone, on antigravity, with a named model and the
overlay. Name a file holding a test URL as `[channel] escalation_ping` in that
city's `weforge.toml`. `WEFORGE_CHANNEL_ESCALATION_PING` outranks the setting,
and the server reads it from the session's environment, so start the city's
supervisor without that variable and give the city a tmux directory of its own,
or an older tmux server may hand it on and the alert reaches the operator. In
the session's second turn, ask it to call `alert` with a `line`.

An agent with no `work_dir` of its own also gets the plugin in its scope's root,
where every agy session started there loads it. The channel offers its tools
only to the Mayor's and the liaison's sessions, so it does no harm there.
Another server may not be as careful.
