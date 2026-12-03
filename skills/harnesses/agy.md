# agy, the Antigravity CLI

Checked on agy 1.5.20 on Babbie, 2026-12-03, unless a fact says otherwise. The
pack's build turns off agy's own updates (`AGY_CLI_DISABLE_AUTO_UPDATE`), so
the version moves only with the pack. agy keeps its state under
`~/.gemini/antigravity-cli/`: `settings.json` holds the saved settings,
`brain/<conversation id>/` each conversation's artifacts and transcript, and
`cli.log` links to the latest run's log.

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

`agy models` lists each model's slug and display name. The city's Gemini work,
outside reviews included, runs on Orchestrator (Neon), the operator's choice of
2026-12-03. It is Babbie's saved default, `"model": "Orchestrator (Neon)"`, so a
run that names no model takes it; a run names it anyway, so that it does not
depend on the host.

The two ways of naming a model take different names:

- `--model` takes the slug, as in `--model gemini-pro-orchestrator-neon`.
- The `model` key of `settings.json`, and so of `--settings`, takes the display
  name, as in `"Orchestrator (Neon)"` or `"Gemini 4 Neon (Low)"`. Given a slug
  there, a run took Gemini 4 Neon (High) without complaint.

A single model's effort is part of its slug: `gemini-4-neon-low` is Gemini 4
Neon at low effort. `--effort` sets it for a run given the model's base, as in
`--model gemini-4-neon --effort low`; a slug that names an effort conflicts
with `--effort`, and the run is refused.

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

## Conversations

Every run is saved as a conversation in the operator's history. An experiment
removes its own with `agy conversations clean --yes <id>...`, after the same
command with `--dry-run` has listed exactly those; the clean leaves
`brain/<id>/` in place.

## Skills

Reported, from a trial on agy 1.5.4 (2026-11-30): agy finds a skill in a
workspace's `.agents/skills` when it is a directory, or a link that stays inside
the workspace, a submodule included, and not through a link that leaves the
workspace. Gas City links a session's skills from its worktree into a cache
outside it, so an agy session in a city worktree may find none of them.
