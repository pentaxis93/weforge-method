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
with this repository's skills. The skills are invoked under the plugin's name,
as `/weforge:ship`.

The environment declares the marketplace and enables the plugin in Claude
Code's managed settings, the root-owned files under `/etc/claude-code` that
Claude Code treats as policy, in a file of its own,
`/etc/claude-code/managed-settings.d/weforge-method.json`:

```json
{
  "extraKnownMarketplaces": {
    "weforge-method": {"source": {"source": "directory", "path": "<checkout>"}}
  },
  "enabledPlugins": {"weforge@weforge-method": true}
}
```

`<checkout>` is the checkout's absolute path as Claude Code sees it. Claude Code
merges the file with its other managed settings, so the entries share no file
with settings that Claude Code or other tools rewrite.

Claude Code installs the plugin from that declaration itself, at session start:
one session start records the marketplace, and the next adds a managed-scope
record for the plugin to `plugins/installed_plugins.json` under the
configuration directory (observed on 2026-10-14 with Claude Code 2.1.299; a
`claude -p` run that stops at the login prompt counts as a session start). No
plugin command installs at the managed scope: `claude plugin install` and
`claude plugin uninstall` accept only `user`, `project` and `local`, and
`claude plugin update --scope managed` fails until the record exists.
`claude plugin list --json` then reports one entry for `weforge@weforge-method`,
with `"scope": "managed"` and the first 12 characters of the checkout's commit
as `version`.

After the checkout moves to another commit:

```sh
claude plugin update weforge@weforge-method --scope managed
```

The command moves the managed record to the checkout's commit, reports both
versions, and exits 0 when the record is already current. It needs no
`claude plugin marketplace add` or `marketplace update` before it. Without
`--scope`, `update` serves a user-scope record when one exists and leaves the
managed record where it was.

A session reads the plugin's skills from the checkout itself, which
`claude plugin list --json` reports as `readFromFolder`, and never from the
copy under `installPath`, which a record a session start created does not even
have on disk. A new session therefore has the checkout's skills as soon as the
checkout moves, and the update brings the installation record to the same
commit. Running sessions keep the skills they loaded.

`claude plugin install weforge@weforge-method` adds a user-scope record beside
the managed one. The record diverts the unscoped `update`, and the next session
start drops it while the managed record keeps its version, so a checkout move
followed by the unscoped update leaves the managed record stale. Remove such a
record with:

```sh
claude plugin uninstall weforge@weforge-method --scope user
```

It leaves the managed record and its directory in place, and exits 1 when there
is no user-scope record.

A lone user-scope record, as `claude plugin install` leaves in an environment
whose managed settings arrived later, becomes the managed record at the next
session start.

`python3 checks/installation.py`, run from the checkout after every install and
update, reads the managed settings and `claude plugin list --json`. It reports a
marketplace declared elsewhere, a plugin that is not enabled, missing, at
another commit or recorded at a scope other than managed, a checkout whose
route, run as Claude Code runs it in place, does not print an integration's
routing, and a skill in `~/.claude/skills` that shares a name with one of the
plugin's.
