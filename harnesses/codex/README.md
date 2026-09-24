# Codex harness

How a coordinator launches a delegated Codex agent from the command line, what
its output exposes, and one active compatibility path for installed plugin
skills. The launch prefix itself lives in the orchestrate skill's
[`routing.toml`](../../methodologies/superpowers/skills/orchestrate/routing.toml);
the [delegation reference](../../methodologies/superpowers/skills/weforge-superpowers/references/routing.md)
explains how a coordinator reads routing first, then its named catalog to fill
it in. Capability descriptions, models and fixed effort live in the shared
[agent catalog](../../config/agent-types.toml), installed once at
`~/.config/weforge/agent-types.toml` for both harness profiles. Methodology owns
role, workflow and review.

Install this package's manifest skills ([`codex-worker`](skills/codex-worker/SKILL.md))
in both Claude and Codex profiles. Run the package's [checks](checks/README.md)
before delivery.

## Launch

A delegated agent is a fresh `codex exec`. The prompt goes on stdin (`-`), never
interpolated into a command, and the argv is an exec list, so paths with spaces
need no quoting:

```text
codex exec --dangerously-bypass-approvals-and-sandbox
           --model MODEL --config model_reasoning_effort="LEVEL"
           --cd WORKSPACE --json --output-last-message OUTPUT_DIR/last-message.md -
```

Capture stdout (JSONL events) to a file in the launch's output directory.
`--dangerously-bypass-approvals-and-sandbox` is deliberate: delegated agents run
unrestricted on this host, matching the operator's earlier `danger-full-access`
/ `never` profile. `codex exec` is narrower than interactive `codex`: it does not
accept `--ask-for-approval` or `--search`, and a probe using
`--ask-for-approval` failed immediately with `unexpected argument`.

Missions use exactly `low`, `medium`, `high` or `xhigh` effort. On 2026-09-17,
the local model cache (`codex-cli 0.154.0`) listed all four for `gpt-6-astra`,
`gpt-reserve`, `gpt-5.6-sol`, `gpt-5.6-terra`, `gpt-5.6-luna` and `gpt-5.5`.
On 2026-09-24 (`codex-cli 0.156.1`) it also listed all four for `gpt-6-sol`,
and a `medium` probe completed. The cache is undocumented, user-local evidence,
not a guarantee. A rejected
model or effort is reported as it happened, never substituted.

Sandboxed modes have observed limits worth knowing if a restricted launch is
ever reintroduced: under `workspace-write`, AF_UNIX sockets are refused without
network access and `.git` is read-only (observed with Codex 0.154.0).

## Observation

The JSONL stream starts with `thread.started` (the session ID, which Codex issues
itself) and ends with `turn.completed` (token usage). The last message is written
to `last-message.md`.

- The stream exposes no served model or effort, so a model mismatch cannot be
  detected from telemetry. The requested model is passed exactly; its absence
  from the output is unknown, not confirmation.
- Ambient `~/.codex/hooks.json` hooks and installed Codex skills load without
  appearing in the events. Exit status alone says only that the agent stopped;
  inspect the returned work.

## Plugin skills in `codex exec`

A noninteractive `codex exec` worker does not reliably receive an installed
plugin skill through prompt-level invocation. While that
[workaround](workarounds/plugin-skills-in-exec.md) is active, resolve each
required plugin skill to its absolute installed `SKILL.md` with the
[`codex-worker`](skills/codex-worker/SKILL.md) resolver and begin the prompt with
an instruction to read that file completely before acting. The installed skill
is read where it is installed, never copied or edited. Interactive sessions and
native subagents keep normal `$skill` invocation.
