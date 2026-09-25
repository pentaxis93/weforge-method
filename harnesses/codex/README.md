# Codex harness

This package supplies [codex-worker](skills/codex-worker/SKILL.md), the skill for
launching and observing a delegated `codex exec` session with the model and
effort its caller selects, and for giving it the installed plugin skills it must
read. Superpowers projects use it for tiers the integration's
[capability catalog](../../methodologies/superpowers/agent-types.toml) binds to
Codex, whenever the session's own subagent tool cannot set the tier's model and
effort. Projects with their own selection policies, such as weforge-gazette, use
it the same way.

Install the skills listed in [skills.json](skills.json) in both the Claude and
Codex profiles. The package's [checks](checks/README.md) exercise the resolver;
the repository check runs them.

## Launch evidence

`codex exec` rejects `--ask-for-approval` (a probe failed immediately with
`unexpected argument`) and `--search`.

On 2026-09-17 the local model cache (`codex-cli 0.154.0`) listed `low`,
`medium`, `high` and `xhigh` for `gpt-6-astra`, `gpt-reserve`, `gpt-5.6-sol`,
`gpt-5.6-terra`, `gpt-5.6-luna` and `gpt-5.5`. On 2026-09-24
(`codex-cli 0.156.1`) it listed all four for `gpt-6-sol` as well, and a `medium`
probe completed. The cache is undocumented and local to the user, so it indicates
support without guaranteeing it.

Sandboxed modes restrict what a worker can do: under `workspace-write`, AF_UNIX
sockets are refused without network access and `.git` is read-only (observed
with Codex 0.154.0). Workers therefore run with the sandbox bypassed.

## Observation evidence

The JSONL stream carries `thread.started` with a session ID and `turn.completed`
with token usage; it reports no served model or effort. Hooks from
`~/.codex/hooks.json` and installed skills load without appearing in the events.
The last message is written to the requested last-message file.

## Plugin skills in `codex exec`

A `codex exec` worker does not reliably load an installed plugin skill that its
prompt invokes. Interactive sessions and the session's own subagent tool load
plugin skills normally. The [workaround record](workarounds/plugin-skills-in-exec.md)
holds the probes and the criteria for retiring the workaround; `codex-worker`
resolves each required skill to its installed path and tells the worker to read
it.
