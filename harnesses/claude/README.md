# Claude harness

This package supplies `claude-worker` for launching and observing delegated
Claude Code sessions with the model and effort its caller selects. The
Superpowers standing answers select them from the integration's
[capability catalog](../../methodologies/superpowers/agent-types.toml); other
consumers, such as weforge-gazette, bring their own selection.

Install the skills in [skills.json](skills.json) in both Claude and Codex
profiles. Follow [claude-worker](skills/claude-worker/SKILL.md) for launch argv,
workspace selection, prompt input and result inspection. Run
`python3 harnesses/claude/checks/check.py` before delivery.

## Launch evidence

`claude --help` (Claude Code 2.1.274) listed `low`, `medium`, `high`, `xhigh`, `max` for
`--effort`; that is CLI-wide spelling evidence, not evidence that every model
accepts every effort. Bounded probes observed `claude-opus-5` with `high`
(2026-09-16, Claude Code 2.1.273) and `claude-opus-5[1m]` with `high`
(2026-09-21, 2.1.278). On 2026-09-24 (2.1.282), probes observed
`claude-opus-5-5` with `low`, `medium`, `high` and `xhigh`, and
`claude-opus-5-5[1m]` with `high`.

## Observation evidence

For every `[1m]` probe, `init` exposed the literal requested model. `result.modelUsage` reported canonical
`claude-opus-5` for the 2.1.278 probe and the literal `claude-opus-5-5[1m]` for
the 2.1.282 probe, both with `contextWindow: 1000000`. Served effort was absent.

A probe also reported `claude-haiku-4-5-20251001` in `result.modelUsage`,
showing that usage may include auxiliary models. The worker skill uses `init`
for the session model comparison.
