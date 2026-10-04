# Codex harness

This package supplies [codex-worker](skills/codex-worker/SKILL.md), installed as
`weforge:codex-worker`: the skill for launching and observing a delegated
`codex exec` session with the model and effort its caller selects, and for
giving it the installed plugin skills it must read. Superpowers projects use it
for tiers the integration's
[capability catalog](../../methodologies/superpowers/agent-types.toml) binds to
Codex, whenever the session's own subagent tool cannot set the tier's model and
effort. Projects with their own selection policies, such as weforge-gazette, use
it the same way.

The skill is part of the `weforge` plugin, which both harnesses install;
[Install](#install) covers Codex. The package's [checks](checks/README.md)
exercise the resolver; the repository check runs them.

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
holds the probes and the criteria for retiring the workaround;
`weforge:codex-worker` resolves each required skill to its installed path and
tells the worker to read it.

## Worktrees at a configured path

Codex has no tool for creating or entering a worktree. On 2026-09-30
(`codex-cli 0.159.1`) a `codex exec` worker started in a fixture clone ran
`git worktree add <worktrees>/<repository>/<name> -b <name>` for a directory
outside the clone, reported no worktree tool, and continued by giving its shell
tool the worktree as its working directory and `apply_patch` absolute paths
inside it. `pwd` and `git rev-parse --show-toplevel` printed the worktree, and
the clone gained no file. A Codex session therefore works in a configured
worktree by its path.

## Install

An environment keeps a Git checkout of this repository at one absolute path,
`<checkout>` below; `~/.local/share/weforge/method` is the conventional one. The
checkout is a marketplace, `weforge-method`, that offers one plugin, `weforge`,
with this repository's skills. Install it once:

```sh
codex plugin marketplace add <checkout>
codex plugin add weforge@weforge-method
```

Codex copies the plugin into `plugins/cache/weforge-method/weforge/local` under
`$CODEX_HOME`, and sessions read the copy. After the checkout moves to another
commit, run `codex plugin add weforge@weforge-method` again to replace the copy.
Running sessions keep the skills they loaded. The skills are invoked under the
plugin's name, as `$weforge:ship`.

## Instructions loader

WeForge Method's [instructions loader](../../loader/load-instructions)
brings the instructions of the methodology a project selects into each session
([integration guide](../../methodologies/superpowers/README.md#select-the-integration)).
Codex runs it as a SessionStart hook. The environment registers it in Codex's
managed configuration, the root-owned `/etc/codex/requirements.toml` that Codex
treats as policy, by adding this group:

```toml
[[hooks.SessionStart]]
[[hooks.SessionStart.hooks]]
type = "command"
command = "<checkout>/loader/load-instructions"
timeout = 10
```

`<checkout>` is the checkout's absolute path as Codex sees it. Codex hands the
command to a shell, so the path holds no spaces. The group has no matcher, so
the hook runs on startup, resume, clear and compaction. Codex runs a managed
hook without a trust entry, beside the user hooks in `~/.codex/hooks.json`,
which keep their own trust. A `requirements.toml` that does not parse, or that
holds a hook with an empty command, stops every Codex session from starting, so
the environment validates the file before it installs it.

Setting `allow_managed_hooks_only` in Codex's configuration would stop those
user hooks; it is unset by default. An untrusted hook in `~/.codex/hooks.json`
stops the interactive TUI at a review screen, which is why the installation
check reports any hook that is `untrusted`.

Observed on 2026-09-30 with Codex CLI 0.159.2: `codex exec` and the interactive
TUI ran the managed hook with no `hooks.state` entry, and `hooks/list` from
`codex app-server` reported it with `trustStatus` `managed` and `timeoutSec` 10.

A machine whose operator cannot write under `/etc` adds the same hook to
`hooks.SessionStart` in `~/.codex/hooks.json` instead and trusts it through
`/hooks` in an interactive session:

```json
{"hooks": {"SessionStart": [{"hooks": [
  {"type": "command", "command": "<checkout>/loader/load-instructions", "timeout": 10}]}]}}
```

The installation check verifies the managed registration, so it does not pass
there. The "Codex runs the checkout's loader as a managed hook" line fails
because the hook's `trustStatus` is `trusted`, not `managed`.

`python3 checks/installation.py`, run from the checkout after every install and
update, asks `codex app-server` for `hooks/list` and reads
`codex plugin list --json`. It reports a loader hook that is missing, points
elsewhere, is doubled or is not `managed`, any hook that is `untrusted`, a
plugin that is missing or whose copied skills differ from the checkout's, and a
skill in `~/.codex/skills` or `~/.agents/skills` that shares a name with one of
the plugin's.

Codex limits a SessionStart hook's additional context to 2,500 tokens by default,
estimating a token as four bytes, and replaces longer text with a truncated
preview. The [loader check](../../loader/checks/check.py) confirms that
each methodology's instructions, with their header and the Workspace section,
fit, so the registration sets no `additionalContextLimit`.
