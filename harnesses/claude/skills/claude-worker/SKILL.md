---
name: claude-worker
description: Use when launching a Claude Code CLI worker (claude --print) for a delegated assignment.
---

# Claude Worker

Launch and observe a delegated assignment in a fresh Claude print-mode session.
Read the selected tier from `~/.config/weforge/agent-types.toml` and use its
harness and model exactly. Use its fixed effort when present; otherwise choose
`low`, `medium`, `high` or `xhigh` for the work. Report an unavailable tier,
model or effort; never substitute another. A Codex tier uses `codex-worker`.
A Claude worker invokes installed plugin skills normally.

## Launch

Pass the prompt on stdin, never interpolated into a command. Use this argv as
an exec list, replacing the uppercase placeholders with the selected values:

```json
["claude", "--print", "--dangerously-skip-permissions",
 "--model", "MODEL", "--effort", "LEVEL",
 "--output-format", "stream-json", "--verbose"]
```

Claude has no working-directory flag: set the process cwd to the workspace.
Keep a model's literal `[1m]` suffix in its argument. Paths with spaces remain
single arguments. Create an output directory and capture stdout (stream JSON)
to `OUTPUT_DIR/events.jsonl`. The permission-bypass flag is deliberate:
delegated agents run unrestricted on this host, as the invoking sessions do.
CLI-wide effort spellings do not establish which efforts a model accepts.

The coordinator keeps its session alive until every launched worker exits. It
waits for each process, in bounded stretches if it runs long, and reads its
result before ending the turn. It reports any worker that exits without a result.

## Observation

Read the captured `system`/`init` event for the session ID and model. Compare
that model with the request; a mismatch is a failure. The final `result` event
contains terminal status, the last message and any `permission_denials`.
`result.modelUsage` may include auxiliary models and may spell the model
differently; only `init` identifies the session model. Served effort is absent
from observed telemetry. Absent model or effort telemetry is unknown, never
confirmation.

Ambient user settings still apply: hooks, MCP servers and installed skills load
unless the launch narrows them. Exit status alone says only that the session
stopped. Inspect the returned work against the assignment.
