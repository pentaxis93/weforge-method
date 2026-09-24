# Claude harness

How a coordinator launches a delegated Claude Code agent from the command line,
and what its output exposes. The launch prefix itself lives in the orchestrate
skill's [`routing.toml`](../../methodologies/superpowers/skills/orchestrate/routing.toml);
the [delegation reference](../../methodologies/superpowers/skills/weforge-superpowers/references/routing.md)
explains how a coordinator reads routing first, then its named catalog to fill
it in. Capability descriptions, models and fixed effort live in the shared
[agent catalog](../../config/agent-types.toml), installed once at
`~/.config/weforge/agent-types.toml` for both harness profiles. Methodology owns
role, workflow and review; this package imports nothing and runs nothing.

## Launch

A delegated agent is a fresh print-mode session. The prompt goes on stdin, never
interpolated into a command, and the argv is an exec list, so paths with spaces
need no quoting:

```text
claude --print --dangerously-skip-permissions --model MODEL --effort LEVEL
       --output-format stream-json --verbose
```

Claude has no working-directory flag: start the process with its cwd set to the
workspace. Capture stdout (stream JSON) to a file in the launch's output
directory. `--dangerously-skip-permissions` is deliberate: delegated agents run
unrestricted on this host, as the invoking sessions already do.

Missions use exactly `low`, `medium`, `high` or `xhigh` effort. `claude --help`
(Claude Code 2.1.274) listed `low`, `medium`, `high`, `xhigh`, `max` for
`--effort`; that is CLI-wide spelling evidence, not evidence that every model
accepts every effort. Bounded probes observed `claude-opus-5` with `high`
(2026-09-16, Claude Code 2.1.273) and `claude-opus-5[1m]` with `high`
(2026-09-21, 2.1.278). On 2026-09-24 (2.1.282), probes observed
`claude-opus-5-5` with `low`, `medium`, `high` and `xhigh`, and
`claude-opus-5-5[1m]` with `high`.
Keep the literal `[1m]` suffix in the model argument. A rejected model or effort
is reported as it happened, never substituted.

## Observation

The captured stream JSON has a `system`/`init` event with the session ID and the
session model, and a final `result` event with the terminal status, the last
message and any `permission_denials`. For every `[1m]` probe, `init` exposed
the literal requested model. `result.modelUsage` reported canonical
`claude-opus-5` for the 2.1.278 probe and the literal `claude-opus-5-5[1m]` for
the 2.1.282 probe, both with `contextWindow: 1000000`. Served effort was absent.

- Compare the `init` model with the request; a mismatch is a failure. Absent
  model or effort telemetry is unknown, never confirmation.
- `result.modelUsage` may name auxiliary models besides the session model (a
  probe also used `claude-haiku-4-5-20251001`); only the `init` model is the
  session model.
- Ambient user settings still apply: hooks, MCP servers and installed skills
  load unless the launch narrows them. Exit status alone says only that the
  session stopped; inspect the returned work.
