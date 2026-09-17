---
name: codex-worker
description: Use when configured routing selects a Codex worker that needs installed plugin skill paths resolved for its effective brief.
---

# Codex Worker

Ordinary delegation in this integration goes through `weforge-run menu --json`
and `weforge-run dispatch`; the operator configuration, not this skill, selects
the backend, model and effort. The caller supplies the task, workspace, context,
fresh output path and authorized backend-keyed permissions in the dispatch
request. The shared dispatcher and Codex lifecycle adapter own launch, process
results, event capture and session observation. Do not invoke a native subagent
or vendor command as an alternate launch path.

This skill retains one compatibility job: resolve every required installed Codex
plugin skill from a `(plugin-id, skill)` pair, where the plugin ID has the form
`NAME@MARKETPLACE`, into the absolute readable `SKILL.md` path required by the
backend-independent dispatch request.

## Resolve required plugin skills

Locate `resolve_plugin_skill.py` beside this loaded `SKILL.md`. For every
required plugin skill, invoke that absolute helper path; installed skill
directories are not assumed to be on `PATH`:

```sh
"$absolute_helper_path" --plugin-id NAME@MARKETPLACE --skill SKILL
```

Abort before dispatch if any resolver invocation fails. Put each successful
absolute path in the request's `required_skills` array. During Codex worker
preparation, the lifecycle adapter constructs the effective brief by prepending
this instruction for every resolved path:

```text
Before acting, read the following required skill completely from its absolute
SKILL.md path and follow it: ABSOLUTE_PATH
```

The adapter appends the original brief unchanged. This is explicit filesystem
loading, not plugin injection. Never copy or modify the installed plugin skill.
A worker-side read denial is an execution failure; neither the resolver nor the
dispatcher widens filesystem permissions.

## Dispatch and ownership

Follow the method's installed configured-routing reference for the complete
request and result contract. Standalone delegation uses:

```sh
weforge-run dispatch --request /absolute/path/request.json
```

When the calling methodology already has a prepared runtime invocation, keep
that runner's supervision, limits, stop handling and ownership by using:

```sh
weforge-run dispatch --request /absolute/path/request.json \
  --invocation /absolute/path/to/invocation.json
```

Managed dispatch registers and launches the worker through the runner's existing
worker lifecycle before execution. An invalid or unreachable invocation never
falls back to standalone execution. Authentication, model, sandbox, process and
event failures are reported without permission broadening, model substitution or
automatic routing retry. The calling methodology still owns role, task, workflow,
review and substantive evaluation of the returned response.
