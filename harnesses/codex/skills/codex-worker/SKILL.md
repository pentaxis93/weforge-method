---
name: codex-worker
description: Use when launching a Codex CLI worker (codex exec) for a delegated assignment, including resolving installed plugin skills the worker must read.
---

# Codex Worker

Launch and observe a delegated assignment in a fresh `codex exec` session.
Read the selected tier from `~/.config/weforge/agent-types.toml` and use its
harness and model exactly. Use its fixed effort when present; otherwise choose
`low`, `medium`, `high` or `xhigh` for the work. Report an unavailable tier,
model or effort; never substitute another. A Claude tier uses `claude-worker`.

## Launch

Resolve required plugin skills as described below before launching. Pass the
prompt on stdin, never interpolated into a command. Use this argv as an exec
list, replacing the uppercase placeholders with the selected values:

```json
["codex", "exec", "--dangerously-bypass-approvals-and-sandbox",
 "--model", "MODEL", "--config", "model_reasoning_effort=\"LEVEL\"",
 "--cd", "WORKSPACE", "--json",
 "--output-last-message", "OUTPUT_DIR/last-message.md", "-"]
```

Paths with spaces remain single arguments; the quotes around the effort value
are literal TOML string delimiters. Create the output directory and capture
stdout to `OUTPUT_DIR/events.jsonl`. The permission-bypass flag is deliberate:
delegated agents run unrestricted on this host, matching the invoking session's
`danger-full-access` / `never` profile. `codex exec` accepts neither
`--ask-for-approval` nor `--search`.

The coordinator keeps its session alive until every launched worker exits. It
waits for each process, in bounded stretches if it runs long, and reads its
result before ending the turn. It reports any worker that exits without a result.

## Observation

The JSONL stream exposes `thread.started` with the session ID and
`turn.completed` with token usage. Read the final response from
`OUTPUT_DIR/last-message.md` and inspect the returned work against the assignment.
Exit status alone says only that the worker stopped.

The stream exposes no served model or effort. Pass the requested values exactly;
absent telemetry is unknown, never confirmation. Ambient `~/.codex/hooks.json`
hooks and installed Codex skills load without appearing in the events.

## Plugin skills

A noninteractive `codex exec` worker does not reliably receive an installed
plugin skill through prompt-level invocation. Resolve each required plugin skill
from a `(plugin-id, skill)` pair, where the plugin ID has the form
`NAME@MARKETPLACE`, to its absolute installed `SKILL.md` path so the coordinator
can tell the worker to read it. The session's own subagent tool and interactive
sessions invoke skills normally and do not need this workaround.

## Resolve required plugin skills

Locate `resolve_plugin_skill.py` beside this loaded `SKILL.md`. For every
required plugin skill, invoke that absolute helper path; installed skill
directories are not assumed to be on `PATH`:

```sh
"$absolute_helper_path" --plugin-id NAME@MARKETPLACE --skill SKILL
```

If any resolution fails, report it and do not launch the worker. Otherwise
begin the worker's prompt with one instruction per resolved path, then the
original brief unchanged:

```text
Before acting, read the following required skill completely from its absolute
SKILL.md path and follow it: ABSOLUTE_PATH
```

This is explicit filesystem loading, not plugin injection. Never copy or modify
the installed plugin skill. The resolver only supplies skill paths; launch and
observation follow the sections above.
