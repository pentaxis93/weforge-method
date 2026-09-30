---
name: claude-worker
description: Use when launching a Claude Code CLI worker (claude --print) for a delegated assignment.
---

# Claude Worker

Launch and observe a delegated assignment in a fresh Claude Code print-mode
session. The caller supplies the model and an effort of `low`, `medium`, `high`
or `xhigh`; use both exactly. If the harness refuses either, report it rather
than substituting another. Models served by Codex use `weforge:codex-worker`. A
Claude worker invokes installed plugin skills as any Claude Code session does.

## Launch

Use this argument list, replacing the uppercase placeholders with the selected
values:

```json
["claude", "--print", "--dangerously-skip-permissions",
 "--model", "MODEL", "--effort", "LEVEL",
 "--output-format", "stream-json", "--verbose"]
```

Run it as a list of arguments, so paths with spaces stay single arguments, and
keep a model's literal `[1m]` suffix. Claude Code has no working-directory flag,
so start the process with the workspace as its current directory. Pass the prompt
on stdin, and capture stdout, the stream of JSON events, to
`OUTPUT_DIR/events.jsonl` in a directory created for this launch. The worker runs
without permission prompts, like the session that launches it.

A print-mode session ends when its turn ends, and nothing it leaves running
wakes it again. Open the prompt by telling the worker that it runs in print
mode, where nothing wakes it once its turn ends, and that before ending its turn
it waits for, or stops, every process, background task and subagent it started
and reads its result.

Keep the coordinating session alive until every launched worker exits: wait for
each process, in bounded stretches if it runs long, and read its result before
ending the turn. Report any worker that exits without a result.

## Observation

The `system`/`init` event gives the session ID and the session model; compare
that model with the one requested, and treat a mismatch as a failure. The final
`result` event gives the terminal status, the last message and any
`permission_denials`. `result.modelUsage` can include auxiliary models and spell
the model differently, so the session model comes from `init`. No event reports
the served effort, which therefore stays unconfirmed.

The worker loads the ambient user settings, including hooks, MCP servers and
installed skills. Its exit status shows only that it stopped: inspect the
returned work against the assignment.
