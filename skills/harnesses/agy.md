# agy, the Antigravity CLI

Checked on agy 1.5.20 on Babbie, 2026-12-03, unless a fact says otherwise. The
pack's build turns off agy's own updates (`AGY_CLI_DISABLE_AUTO_UPDATE`), so
the version moves only with the pack. agy keeps its state under
`~/.gemini/antigravity-cli/`: `settings.json` holds the saved settings,
`brain/<conversation id>/` each conversation's artifacts and transcript, and
`cli.log` links to the latest run's log.

## Before a city run on Babbie

Use the host's `agy` wrapper. It sets `AGY_CLI_FORCE_FILE_TOKEN_STORAGE=true`
for every run, including a review. Keep that setting if invoking the binary
directly. A session can lack a keyring service. On 1.5.20 a token refresh
in such a session on 2026-12-07 failed to save to the keyring and emptied
the shared sign-in file. File storage lets the session save its refresh.

Never start a second Remote Control server. Even `serve --help` starts one
on 1.5.20. Use `agy help remote-control` for help.

## A print-mode run

```sh
agy --mode plan --output-format json \
  --model gemini-pro-orchestrator-neon \
  --settings '{"orchestrator":{"planner":"Gemini 4 Neon (High)","executor":"Gemini 4 Hydrogen (High)"}}' \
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
- `--mode plan` tells the agent to plan and to change nothing without the
  user's approval, which never comes in print mode; it is an instruction, not a
  sandbox, and the runs checked changed no file. The agent may answer with a
  plan written under `brain/<conversation id>/`, which `response` then links,
  rather than in `response` itself.
- Leave slash-command expansion enabled for a read-only review in plan mode.
  In a 2026-12-15 run on Babbie, agy 1.5.20 warned on stderr that `--mode plan`
  has no effect when `--disable-slash-commands` is set.
- `--output-format json` prints one object: `conversation_id`, `status`
  (`SUCCESS` or `ERROR`, with `error`), `response`, `duration_seconds`,
  `num_turns` and `usage`, the token counts.
- `--print-timeout` bounds the run; its default, `0`, waits until the turn
  completes.
- agy did not wait on an open stdin in print mode; give it `</dev/null` all the
  same, as every harness run.
- A print-mode run in a folder agy does not trust neither asks nor records
  trust. An interactive start there asks once and adds the folder to
  `trustedWorkspaces` in `settings.json`, a change an experiment takes out
  again as [every run](SKILL.md#every-run) says.

## Models

`agy models` lists each model's slug and display name. Choose the model and
effort for the kind of work from the city's `capacity.toml`, as the
operator decided on 2026-12-13. For Gemini reviews, use Orchestrator (Neon).
It counts as heavyweight until Gemini has a place in the city's tiers.
Other print runs use the model their kind takes, including lighter models
for indexing and cataloging. Pass the selected model explicitly, so the run
does not take Babbie's saved default.

The two ways of naming a model take different names:

- `--model` takes the slug, as in `--model gemini-pro-orchestrator-neon`.
- The `model` key of `settings.json`, and so of `--settings`, takes the display
  name, as in `"Orchestrator (Neon)"` or `"Gemini 4 Neon (Low)"`. Given a slug
  there, a run took Gemini 4 Neon (High) without complaint.

A single model's effort is part of its slug: `gemini-4-neon-low` is Gemini 4
Neon at low effort. `--effort` sets it for a run given the model's base, as in
`--model gemini-4-neon --effort low`; a slug that names an effort conflicts
with `--effort`. Omit the flag for such a slug, including in provider
overrides. A conflict can leave a session running on the default model.
On 2026-12-10 and 11 the city's 1.5.20 reviewer logs reported `failed to
apply model override` for `claude-opus-5-5-high` with that flag. The
generation metadata showed Gemini 4 Neon. Count a review only for the
model its [transcript](#what-a-run-used) shows. If it differs from the
requested model, check the review's required family before relying on it.

## An orchestrator's planner and executor

An orchestrator runs two models in one turn: the planner, which leads, and the
executor, to which the planner hands work. Each has its own model and its own
effort. `--effort` is refused for an orchestrator before the run starts:
"effort is not supported for the current model".

For Orchestrator (Neon), the `/model` picker offers:

| | Models | Default |
|---|---|---|
| Planner | Gemini 4 Neon, Gemini 4 Carbon, Claude Opus 5.5 | Gemini 4 Neon (High) |
| Executor | Gemini 4 Hydrogen, Gemini 4 Neon, Claude Sonnet 5.5 | Gemini 4 Hydrogen (High) |

Gemini 4 Neon and Hydrogen take low, medium, high and xhigh; Carbon and the
Claude models low, medium and high. In the picker, tab moves between a line's
model and its effort and enter saves; moving through it saves nothing. It saves
both under `settings.json`'s `orchestrator` key, by display name, the effort in
parentheses:

```json
"orchestrator": {
  "planner": "Gemini 4 Neon (XHigh)",
  "executor": "Gemini 4 Hydrogen (Medium)"
}
```

Without the key the defaults hold; Babbie's `settings.json` has none.

`--settings` sets them for one run, without the picker and without saving:

```sh
agy --mode plan --output-format json \
  --model gemini-pro-orchestrator-neon \
  --settings '{"orchestrator":{"planner":"Gemini 4 Neon (Medium)","executor":"Gemini 4 Hydrogen (Low)"}}' \
  -p "$PROMPT" </dev/null
```

The values are display names as `agy models` prints them, `XHigh` included. A
slug there, such as `gemini-4-neon-low`, is taken without complaint, and the
run gets both defaults.

## What a run used

`cli.log` names only the model a run selected, as
`Propagating selected model override to backend: label="Orchestrator (Neon)"`,
not an orchestrator's planner and executor. The conversation's transcript
names the model of each step, the executor's once the planner has handed it
work:

```sh
grep -oE '"model":"[^"]*"' \
  ~/.gemini/antigravity-cli/brain/"$ID"/.system_generated/logs/transcript_full.jsonl \
  | sort | uniq -c
```

`ID` is the run's `conversation_id`. A run of Orchestrator (Neon) at its
defaults shows `gemini-4-neon-high` and `gemini-4-hydrogen-high`.

## The account's quota

Checked on agy 1.5.20 on Babbie, 2026-12-08. The quota is read without a
turn:

```sh
agy --output-format json --log-file /dev/null -p /usage </dev/null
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
- With no sign-in stored, the run prints a JSON answer whose `status` is
  `ERROR` and `error` is "authentication failed or timed out", then waits for
  a sign-in until it is killed: a script bounds the run, or first checks that
  `~/.gemini/antigravity-cli/antigravity-oauth-token` exists.
- `--log-file /dev/null` keeps the run from writing a log under `log/` and from
  moving `cli.log`, which then still links the last real run.
- Run with `AGY_CLI_FORCE_FILE_TOKEN_STORAGE=true`, while an interactive session
  and the remote-control daemon were signed in, the reading left the stored
  sign-in's tokens and expiry as they were, compared by hash, and both stayed
  signed in. A refresh of the access token by another run, near its expiry,
  kept the refresh token too. The capacity meter reads Gemini's line this
  way, hourly.

## Conversations

Every run is saved as a conversation in the operator's history. An experiment
removes its own with `agy conversations clean --yes <id>...`, after the same
command with `--dry-run` has listed exactly those; the clean leaves
`brain/<id>/` in place.

## Skills

agy finds a skill in a workspace's `.agents/skills` when it is a real directory,
or a link that stays inside the workspace, a submodule included, and not
through a link that leaves the workspace. Established on agy 1.5.20 on Babbie,
2026-12-07: from two scratch workspaces and one prompt, the same skill was
listed when it was a copied directory and not listed (`NONE`) when it was a link
into `~/.gc/cache`, which is how Gas City writes a session's skills. The
city's series patch `antigravity-session` makes a session's directory hold
copies, marked with `.gc-skill-copy` and redone at each start.

agy names a skill by the `name` in its `SKILL.md`, not by its directory: the
directory `weforge-method.harnesses` is listed as `harnesses`. To see what a
session was given, ask it for the skills its harness loaded, with no command
and no file read, and compare with the six that agy ships (`agy-customizations`,
`antigravity-guide`, `conversations`, `run-workflow`, `swarm_monitor`,
`swarm_pane`).

## Trust

An interactive start in a folder `trustedWorkspaces` does not name stops at
"Do you trust the contents of this project?", and agy loads the folder's
`.agents/hooks.json` only after it is answered (`cli.log`: `loaded 0 named
hooks` before, `loaded 3 named hooks from 1 hooks.json file(s)` after). The
trust is of the exact directory: a trusted parent, `/var/home/pentaxis93`
among them, does not cover a folder below it. Answering writes the folder
into the operator's `settings.json`.

`--settings '{"trustedWorkspaces":["/exact/dir"]}'` trusts the directory for
that run alone and writes nothing to `settings.json`; a parent directory in
it did not stop the dialog (two scratch runs on 1.5.20, 2026-12-07). Gas City
adds it to the launch command of a session on the antigravity provider, with
the session's own directory.

## Under gc

On agy 1.5.20 a nudge to a session (`gc session nudge`) is queued, and gc says
"live delivery is unsupported for antigravity; the queued dispatcher delivers
it": it reaches the session at its next turn, through the
`gascity-nudge-drain` hook, and does not wake an idle one. The hooks gc
installs in the session's `.agents/hooks.json` (`gascity-prime`,
`gascity-nudge-drain`, `gascity-mail-check`) run before each model invocation:
unread mail reached a session's context with no command of its own, and the
prime's beacon line came with later turns too.
