---
name: codex-worker
description: Use when a coordinator launches a Codex CLI worker that must read an installed Codex plugin skill, and needs that skill's absolute SKILL.md path.
---

# Codex Worker

A noninteractive `codex exec` worker does not reliably receive an installed
plugin skill through prompt-level invocation. This skill resolves such a skill
from a `(plugin-id, skill)` pair, where the plugin ID has the form
`NAME@MARKETPLACE`, into its absolute readable installed `SKILL.md`, so the
coordinator can tell the worker to read it. Native subagents and interactive
sessions invoke skills normally and do not need it.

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
the installed plugin skill. The coordinator still owns the launch, described in
the delegation reference, and the evaluation of the worker's result.
