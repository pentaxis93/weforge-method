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
Codex runs it as a SessionStart hook. To register it, add this matcher group to
`hooks.SessionStart` in `~/.codex/hooks.json`:

```json
{"hooks": [{"type": "command", "command": "/home/user/.local/share/weforge/load-instructions", "timeout": 10}]}
```

`command` is the absolute path of the installed loader as Codex sees it,
`~/.local/share/weforge/load-instructions`. The group has no matcher, so it runs
on startup, resume, clear and compaction. Registration leaves every other entry
in `hooks.json` as it is. A group whose hook command is the loader's path is the
loader's earlier registration: registration replaces it in place rather than
adding a second, and otherwise appends the group. Keeping each group's index
keeps every other hook's trust entry valid.

Codex runs a hook from `hooks.json` only once `~/.codex/config.toml` records that
it is trusted. For the loader group's index `N` in `hooks.SessionStart`,
registration writes this entry, replacing any entry already under that key and
leaving the rest of the file as it is:

```toml
[hooks.state."/home/user/.codex/hooks.json:session_start:N:0"]
trusted_hash = "sha256:…"
```

The key holds the absolute path of `hooks.json` as Codex sees it (under
`$CODEX_HOME`, `~/.codex` by default), the event, the group's index and the
hook's index within the group. The hash is `sha256:` followed by the hex
SHA-256 of the compact, key-sorted JSON of the group as Codex normalises it, with
non-ASCII characters left unescaped:

```python
import hashlib
import json

def trusted_hash(command, timeout=10):
    identity = {"event_name": "session_start",
                "hooks": [{"type": "command", "command": command,
                           "timeout": timeout, "async": False}]}
    encoded = json.dumps(identity, sort_keys=True, separators=(",", ":"),
                         ensure_ascii=False)
    return "sha256:" + hashlib.sha256(encoded.encode()).hexdigest()
```

The recipe follows Codex `rust-v0.157.1`, `codex-rs/hooks/src/engine/discovery.rs`
and `codex-rs/config/src/fingerprint.rs`, and reproduces the hashes Codex 0.157.1
stored for the hooks it trusted. It covers a group with one command hook, no
matcher, no `statusMessage` and no `additionalContextLimit`. When a Codex release
changes either source, re-derive the recipe and update this section.

Codex limits a SessionStart hook's additional context to 2,500 tokens by default,
estimating a token as four bytes, and replaces longer text with a truncated
preview. The [loader check](../../loader/checks/check.py) confirms that
each methodology's instructions, with their header and the Workspace section,
fit, so registration sets no `additionalContextLimit`.
