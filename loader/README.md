# Instructions loader

A project selects its methodology in `.weforge/method.toml`, committed at the
repository root:

    methodology = "superpowers"

The file holds that one key. Its value names a methodology whose instructions
WeForge Method installs at `~/.config/weforge/<methodology>/instructions.md`.

[load-instructions](load-instructions) runs as a SessionStart hook in Claude
Code and Codex. It finds the nearest `.weforge/method.toml` above the session's
directory and adds the selected methodology's instructions to the session. It
adds nothing for a project without a selection. When the selection or the
instructions cannot be read, it adds a notice that tells the agent to report the
problem before doing any work. Instructions in the project's `AGENTS.md` take
precedence over the loaded ones.

## Install

The loader needs Python 3.11 or later, for `tomllib`. Place `load-instructions`
at `~/.local/share/weforge/load-instructions`, mode 0755, and register it in
each harness as the harness packages describe:
[Claude Code](../harnesses/claude/README.md#instructions-loader) and
[Codex](../harnesses/codex/README.md#instructions-loader).

## Checks

`python3 loader/checks/check.py` exercises the loader against fixture
installations; the repository check `python3 checks/check.py` runs it.
