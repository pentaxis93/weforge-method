# Codex harness

This package supplies `codex-worker` for launching and observing delegated Codex
sessions and resolving installed plugin skills. The Superpowers standing answers
and consumers such as weforge-gazette use this launch path. Capability
descriptions, models and fixed effort live in the shared
[agent catalog](../../config/agent-types.toml), installed at
`~/.config/weforge/agent-types.toml` for both harness profiles.

Install this package's manifest skills in both Claude and Codex profiles. Follow
[codex-worker](skills/codex-worker/SKILL.md) for launch argv, prompt input,
telemetry and result inspection. Run the package's [checks](checks/README.md)
before delivery.

## Launch evidence

A `codex exec` probe using `--ask-for-approval` failed immediately with
`unexpected argument`; the command also does not accept `--search`.

On 2026-09-17, the local model cache (`codex-cli 0.154.0`) listed `low`,
`medium`, `high` and `xhigh` for `gpt-6-astra`,
`gpt-reserve`, `gpt-5.6-sol`, `gpt-5.6-terra`, `gpt-5.6-luna` and `gpt-5.5`.
On 2026-09-24 (`codex-cli 0.156.1`) it also listed all four for `gpt-6-sol`,
and a `medium` probe completed. The cache is undocumented, user-local evidence,
not a guarantee.

Sandboxed modes have observed limits worth knowing if a restricted launch is
ever reintroduced: under `workspace-write`, AF_UNIX sockets are refused without
network access and `.git` is read-only (observed with Codex 0.154.0).

## Observation evidence

The observed JSONL stream exposes `thread.started` with a session ID and
`turn.completed` with token usage, but no served model or effort. Ambient
`~/.codex/hooks.json` hooks and installed skills loaded without appearing in
the events. The last message was written to the requested last-message file.

## Plugin skills in `codex exec`

A noninteractive `codex exec` worker does not reliably receive an installed
plugin skill through prompt-level invocation. The active
[workaround](workarounds/plugin-skills-in-exec.md) records the probes and
retirement criteria. `codex-worker` supplies the resolver and explicit-read
instructions. Interactive sessions and the session's own subagent tool keep
normal `$skill` invocation.
