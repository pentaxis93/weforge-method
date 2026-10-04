# Instructions loader

A project selects its methodology in `.weforge/method.toml`, committed at the
repository root:

    methodology = "superpowers"

The file holds that one key. Its value names a methodology whose instructions
are `methodologies/<methodology>/instructions.md` in this repository.

[load-instructions](load-instructions) runs as a SessionStart hook in Claude
Code and Codex. It finds the nearest `.weforge/method.toml` above the session's
directory and adds the selected methodology's instructions to the session, under
a header that names the selection file and the integration's directory. It adds
nothing for a project without a selection. When the selection or the
instructions cannot be read, it adds a notice that tells the agent to report the
problem before doing any work. Instructions in the project's `AGENTS.md` take
precedence over the loaded ones.

## Workspace configuration

An environment says where scratch files and worktrees go by writing
`~/.config/weforge/workspace.toml`:

```toml
format_version = 1
scratch = "/var/mnt/scratch/work"
worktrees = "/var/mnt/scratch/worktrees"
```

`format_version` is required and is 1. `scratch` and `worktrees` are each
optional, and each is an absolute path or a path beginning `~/`, on one line.
The file holds no other key. The environment writes it; WeForge Method ships
none and knows no paths of its own.

In a project with a selection, the loader adds a Workspace section after the
methodology's instructions, with `~/` resolved:

- **Scratch**, when `scratch` is set: temporary files, throwaway clones, build
  output and experiments go in the session's own scratch directory when the
  harness provides one, and otherwise in a directory of the agent's own under
  the configured directory. Nothing there is kept or backed up.
- **Worktrees**, when `worktrees` is set: every worktree is created at
  `<worktrees>/<repository>/<name>`, where `<repository>` is the clone's
  directory name.
- **Clones**: a clone and the directory that holds it are left as they are. The
  statement names only what the configuration gives a place: no worktree in or
  beside a clone when `worktrees` is set, and no scratch or hidden directory
  there when `scratch` is set. With only `scratch` set, a harness tool that
  places worktrees inside the clone stays usable, since nothing names anywhere
  else for them.

With no file, or a file that sets neither directory, the loader adds no
section, and sessions behave as they do without the configuration. When the
file cannot be read or breaks this format, the loader still delivers the
methodology's instructions and adds a notice that tells the agent to report
the problem before doing any work. A project without a selection gets nothing,
as before. The loader says where files go; removing them is the environment's
business. [ADR 0012](../docs/adr/0012-an-environment-configures-where-scratch-and-worktrees-go.md)
records the decision.

## Install

The loader needs Python 3.11 or later, for `tomllib`. It runs from a Git
checkout of this repository and reads the instructions from the checkout its own
real path is in, so a change to the checkout reaches the next session that
starts. The workspace configuration is the one file it reads from the home
directory. An environment keeps the checkout at one absolute path that both
harnesses can read; `~/.local/share/weforge/method` is the conventional one.
Register `<checkout>/loader/load-instructions` in each harness as the harness
packages describe:
[Claude Code](../harnesses/claude/README.md#instructions-loader) and
[Codex](../harnesses/codex/README.md#instructions-loader).

## Checks

`python3 loader/checks/check.py` runs the loader from fixture checkouts, with
and without a workspace configuration, and confirms that each methodology's
instructions, under their header and with the Workspace section added, fit both
harnesses' limits on hook context; the repository check
`python3 checks/check.py` runs it.
