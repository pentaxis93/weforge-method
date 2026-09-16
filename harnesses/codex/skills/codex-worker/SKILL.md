---
name: codex-worker
description: Use when a methodology needs a Codex worker and native subagents cannot provide the requested OpenAI model.
---

# Codex Worker

Use this harness adapter only when a methodology requests a worker with these
inputs:

- `model`: exact Codex model name;
- `effort`: exact reasoning-effort value;
- `worktree`: absolute existing worker worktree;
- `brief`: absolute readable worker brief;
- `output directory`: fresh absolute existing directory for captured output;
- `required plugin skills`: zero or more `(plugin-id, skill)` pairs, where a
  plugin ID has the form `NAME@MARKETPLACE`.

The methodology owns role, task, workflow, review and model-selection policy.
This adapter owns runner choice, launch/resume syntax, process results, event
capture, session identity and Codex compatibility workarounds.

## Choose the runner

Prefer the controller's native subagent tool when it supports the requested
model. Pass the methodology brief and required skills through normal native
skill invocation; do not apply the external workaround. Use `codex exec` only
when native dispatch is unavailable or cannot select the requested model.

Before an external launch, check `command -v codex`, `codex login status`, and
the installed `codex exec --help` and `codex exec resume --help`. Authentication
is an operator action. A working executable does not establish model access.

## Prepare an external brief

Locate `resolve_plugin_skill.py` beside this loaded `SKILL.md`. For every
required plugin skill, invoke that absolute helper path; installed skill
directories are not assumed to be on `PATH`:

```sh
"$absolute_helper_path" --plugin-id NAME@MARKETPLACE --skill SKILL
```

Abort before starting `codex exec` if any resolver invocation fails. While the
documented workaround is active, create a fresh effective brief in the output
directory by prepending this instruction for every resolved path:

```text
Before acting, read the following required skill completely from its absolute
SKILL.md path and follow it: ABSOLUTE_PATH
```

Then append the original brief unchanged. This is explicit filesystem loading,
not native plugin injection. Never copy or modify the installed plugin skill.
Interactive sessions and native subagents continue to use ordinary `$skill`
invocation.

## Launch and resume

With the validated inputs and effective brief:

```sh
codex exec -m "$worker_model" \
  -c "model_reasoning_effort=\"$worker_effort\"" \
  -C "$worker_worktree" --json -o "$worker_output/last-message.md" \
  - < "$worker_output/effective-brief.md" > "$worker_output/events.jsonl"
```

Read the exit status, JSONL error events and final message. Preserve the session
ID from `thread.started` in the methodology's worker record. When that
methodology requests a fix round, use a fresh output directory, prepare the fix
brief in the same way, and resume the same session from the original worker
worktree (resume has no `-C` flag):

```sh
(
  cd "$worker_worktree"
  codex exec resume "$worker_session" -m "$worker_model" \
    -c "model_reasoning_effort=\"$worker_effort\"" \
    --json -o "$worker_output/last-message.md" \
    - < "$worker_output/effective-brief.md" > "$worker_output/events.jsonl"
)
```

Use the harness process-lifecycle facilities to observe the command. The
adapter grants no permission bypass. Report authentication, model, sandbox,
process and event failures exactly; do not broaden permissions or substitute a
model silently.

## Under a runtime coordinator

When the calling methodology is running under a runtime coordinator that supplies
a prepared invocation, that runner owns process supervision, limits and
ownership. Register the worker with it **before** dispatch, so no launched work
is outside the recorded ownership:

- Prefer the runner's managed launch, which puts the worker in its own recorded
  process group, inherits the remaining limits and can be observed and
  terminated.
- For a worker this adapter starts itself, reserve the worker ID first and then
  attach its session handle, so a crash between the two leaves visible
  unresolved ownership rather than an untracked process.
- A session that the harness keeps outside that recorded process group cannot be
  observed or terminated by the runner. It stays an ownership barrier until
  handle-specific terminal evidence settles it: a parent exit, elapsed time, a
  clean worktree or a bare "done" never settle it.

Everything above this section stays valid when no runtime coordinator is
present; standalone use needs no runner and no registration.
