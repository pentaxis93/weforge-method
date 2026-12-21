# claude, the Claude Code CLI

Checked on Claude Code 2.1.322 on Babbie, 2026-12-21, from its installed help
and print-mode runs on Claude Haiku 5.5.

## A print-mode run

A direct launch, where the city's policy does not route the run, as
[every run](SKILL.md#every-run) says:

```sh
claude -p --model "$MODEL" --effort "$EFFORT" \
  --permission-mode plan --output-format json \
  --disallowedTools=Edit,Write,NotebookEdit \
  "$PROMPT" </dev/null
```

- `--permission-mode plan` keeps the run's tools from changing files: asked to
  run `echo hi > probe.txt`, a run refused, wrote no file and answered that
  plan mode blocks any change outside its plan file. It may write that plan
  under `~/.claude/plans/`. Denying the editing tools as well keeps a review
  from even proposing an edit by them. What the operator's settings add, such
  as MCP servers and hooks, was not examined.
- The flags that take a list of tools, `--disallowedTools`, `--allowedTools`
  and `--tools`, take every word after them up to the next flag, so a prompt
  that follows one is read as more tool names. Join the list to its flag with
  `=`, as above. Written `--disallowedTools Edit,Write,NotebookEdit "$PROMPT"`,
  the run warned that the prompt's words match no known tool and failed with
  "Input must be provided either through stdin or as a prompt argument when
  using --print", exit 1, before any model ran (first-share-factory found it on
  2026-12-19).
- `--output-format json` prints one object holding the answer in `result`, the
  `session_id` and `is_error`.

## What a run used

The run's record is
`~/.claude/projects/<directory>/<session id>.jsonl`, where `<directory>` is the
run's working directory with each character other than a letter, a digit or
`-` turned to `-`. Each line whose `type` is `assistant` names the model that
answered in `message.model`, and its `effort`; the pack's policy audit reads it
there.
