# Claude harness

This package supplies [claude-worker](skills/claude-worker/SKILL.md), installed
as `weforge:claude-worker`: the skill for launching and observing a delegated
Claude Code session from the command line, with the model and effort its caller
selects. Superpowers projects use it for tiers the integration's
[capability catalog](../../methodologies/superpowers/agent-types.toml) binds to
Claude, whenever the session's own subagent tool cannot set the tier's model and
effort. Projects with their own selection policies, such as weforge-gazette, use
it the same way.

The skill is part of the `weforge` plugin, which both harnesses install;
[Install](#install) covers Claude Code. `python3 harnesses/claude/checks/check.py`
checks the skill definition and its links; the repository check runs it.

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

## Worktrees at a configured path

Claude Code's EnterWorktree tool creates a worktree only inside the clone, at
`.claude/worktrees/`, and has no setting for another location. Given `path`
instead of `name`, it enters a worktree that already exists. On 2026-09-30
(Claude Code 2.1.285) a print-mode session started in a fixture clone ran
`git worktree add <worktrees>/<repository>/<name> -b <name>` for a directory
outside the clone and called EnterWorktree with that path. The tool answered
"Entered worktree at" the path, `pwd` and `git rev-parse --show-toplevel` then
printed it, and the clone gained no file. ExitWorktree with `keep` returned the
session to the clone and left the worktree on disk.

Two limits follow from the tool's own description and the probe. From a
session already in a worktree, and from a subagent whose directory was pinned
at launch, EnterWorktree accepts only a path under `.claude/worktrees/` of the
same repository; such a session works in a configured worktree by its path.
While entered, the session refuses git commands that redirect to the main
checkout with `-C`, so work that must touch the main checkout, such as ship's
update of its default branch, first leaves with ExitWorktree and `keep`.

## Install

An environment keeps a Git checkout of this repository at one absolute path,
`<checkout>` below; `~/.local/share/weforge/method` is the conventional one. The
checkout is a marketplace, `weforge-method`, that offers one plugin, `weforge`,
with this repository's skills. Install it once:

```sh
claude plugin marketplace add <checkout>
claude plugin install weforge@weforge-method
```

After the checkout moves to another commit:

```sh
claude plugin marketplace update weforge-method
claude plugin update weforge@weforge-method
```

`claude plugin list --json` then reports `weforge@weforge-method` at the first
12 characters of the checkout's commit. The skills are invoked under the
plugin's name, as `/weforge:ship`.

Observed on 2026-09-30 with Claude Code 2.1.285: a session reads the plugin's
skills from the checkout itself, not from the copy the install caches. A new
session therefore has the checkout's skills as soon as the checkout moves, and
the update commands bring the installation record to the same commit. Running
sessions keep the skills they loaded.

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
methodology's instructions, with their header and the Workspace section, fit.
