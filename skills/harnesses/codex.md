# codex, the Codex CLI

Checked on codex-cli 0.167.0 on Babbie, 2026-12-03, from its installed help,
its saved settings and runs.

## A print-mode run

```sh
codex exec -s read-only -m "$MODEL" \
  -c model_reasoning_effort="$EFFORT" \
  "$PROMPT" </dev/null
```

- `codex exec` reads its stdin to the end, as the prompt when none is given and
  otherwise appended to the prompt as a `<stdin>` block. It prints
  `Reading additional input from stdin...` whatever stdin is; given a pipe left
  open, it then waits without end. `</dev/null` ends at once.
- `-s read-only` runs the agent's shell commands in the read-only sandbox.
- `-o <file>` writes the agent's last message to a file; `--json` prints the
  run's events as JSON lines.
- `--ephemeral` keeps no session files of the run.

## Models

The saved settings are the operator's, in `~/.codex/config.toml`: `model` and
`model_reasoning_effort` are the defaults a run that names neither takes. `-m`
names a run's model, and `-c key=value` overrides any key of that file for the
run alone, its value read as TOML, as in `-c model_reasoning_effort="high"`.

## What a run used

`codex exec` prints a header to stderr before the run, naming among others the
`model`, the `sandbox` and the `reasoning effort` it runs with, as
`reasoning effort: low`; the agent's answer goes to stdout.
