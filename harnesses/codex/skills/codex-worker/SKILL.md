---
name: codex-worker
description: Use when launching a Codex CLI worker (codex exec) for a delegated assignment, including resolving installed plugin skills the worker must read.
---

# Codex Worker

Launch and observe a delegated assignment in a fresh `codex exec` session. The
caller supplies the model and an effort of `low`, `medium`, `high` or `xhigh`;
use both exactly. If the harness refuses either, report it rather than
substituting another. Models served by Claude use `weforge:claude-worker`.

## Launch

First resolve the plugin skills the worker must read, as described below. Then
use this argument list, replacing the uppercase placeholders with the selected
values:

```json
["codex", "exec", "--dangerously-bypass-approvals-and-sandbox",
 "--model", "MODEL", "--config", "model_reasoning_effort=\"LEVEL\"",
 "--cd", "WORKSPACE", "--json",
 "--output-last-message", "OUTPUT_DIR/last-message.md", "-"]
```

Run it as a list of arguments, so paths with spaces stay single arguments; the
quotes around the effort value are TOML string delimiters. Pass the prompt on
stdin, and capture stdout to `OUTPUT_DIR/events.jsonl` in a directory created for
this launch. The worker runs without approvals or sandbox, like the session that
launches it.

Keep the coordinating session alive until every launched worker exits: wait for
each process, in bounded stretches if it runs long, and read its result before
ending the turn. Report any worker that exits without a result.

## Observation

The JSONL stream carries `thread.started` with the session ID and
`turn.completed` with token usage. Read the final response from
`OUTPUT_DIR/last-message.md` and inspect the returned work against the
assignment; the exit status shows only that the worker stopped.

The stream reports no served model or effort, so pass the requested values
exactly and treat them as unconfirmed. Hooks from `~/.codex/hooks.json` and
installed Codex skills load without appearing in the events.

## Resolve required plugin skills

A `codex exec` worker does not reliably load an installed plugin skill that its
prompt invokes, so it reads each required skill by path instead. Interactive
sessions and the session's own subagent tool load plugin skills normally.

When the worker works in a project whose `AGENTS.md` carries the WeForge Method
pointer, always include `weforge:method` among the required skills: plugin ID
`weforge@weforge-method`, skill `method`.

Identify each required skill by its plugin ID, in the form `NAME@MARKETPLACE`,
and its skill name. The resolver, `resolve_plugin_skill.py`, sits beside this
`SKILL.md`; invoke it by its absolute helper path for each skill:

```sh
"$absolute_helper_path" --plugin-id NAME@MARKETPLACE --skill SKILL
```

It prints the installed skill's absolute `SKILL.md` path. If any resolution
fails, report it and launch nothing. Otherwise begin the worker's prompt with one
instruction per resolved path, followed by the original brief unchanged:

```text
Before acting, read the following required skill completely from its absolute
SKILL.md path and follow it: ABSOLUTE_PATH
```

The worker reads the installed skill in place; never copy or modify it.
