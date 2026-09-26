# Claude harness

This package supplies [claude-worker](skills/claude-worker/SKILL.md), the skill
for launching and observing a delegated Claude Code session from the command
line, with the model and effort its caller selects. Superpowers projects use it
for tiers the integration's
[capability catalog](../../methodologies/superpowers/agent-types.toml) binds to
Claude, whenever the session's own subagent tool cannot set the tier's model and
effort. Projects with their own selection policies, such as weforge-gazette, use
it the same way.

Install the skills listed in [skills.json](skills.json) in both the Claude and
Codex profiles. `python3 harnesses/claude/checks/check.py` checks the manifest,
the skill definition and its links; the repository check runs it.

## Launch evidence

`claude --help` (Claude Code 2.1.274) lists `low`, `medium`, `high`, `xhigh` and
`max` for `--effort`. The list shows which spellings the CLI accepts; each
model's accepted efforts are established by probes. Bounded probes observed
`claude-opus-5` with `high` (2026-09-16, Claude Code 2.1.273) and
`claude-opus-5[1m]` with `high` (2026-09-21, 2.1.278). On 2026-09-24 (2.1.282),
probes observed `claude-opus-5-5` with `low`, `medium`, `high` and `xhigh`, and
`claude-opus-5-5[1m]` with `high`.

## Observation evidence

For every `[1m]` probe, the `init` event carried the literal requested model.
`result.modelUsage` reported the canonical `claude-opus-5` for the 2.1.278 probe
and the literal `claude-opus-5-5[1m]` for the 2.1.282 probe, both with
`contextWindow: 1000000`. No event reported the served effort.

One probe also listed `claude-haiku-4-5-20251001` in `result.modelUsage`: usage
can include auxiliary models, which is why the worker skill compares the session
model from `init`.

## Instructions loader

WeForge Method's [instructions loader](../../loader/load-instructions)
brings the instructions of the methodology a project selects into each session
([integration guide](../../methodologies/superpowers/README.md#select-the-integration)).
Claude Code runs it as a SessionStart hook. To register it, add this matcher
group to `hooks.SessionStart` in `~/.claude/settings.json`:

```json
{"hooks": [{"type": "command", "command": "/home/user/.local/share/weforge/load-instructions", "timeout": 10}]}
```

`command` is the absolute path of the installed loader as Claude Code sees it,
`~/.local/share/weforge/load-instructions`. The group has no matcher, so it runs
on startup, resume, clear and compaction. Registration leaves every other entry
in the settings as it is. A group whose hook command is the loader's path is the
loader's earlier registration: registration replaces it rather than adding a
second, so running it again changes nothing.

Claude Code caps a hook's `additionalContext` at 10,000 characters and has no
setting to raise the cap. The
[loader check](../../loader/checks/check.py) confirms that each
methodology's instructions, with their header, fit.
