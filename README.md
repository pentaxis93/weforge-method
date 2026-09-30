# WeForge Method

WeForge Method is a distribution of development methodologies for WeForge
projects. A project chooses a methodology and gets it working with Claude Code
and Codex, the Radicle forge and the project's delivery target. Each methodology
comes from its own maintainers and installs through its own distribution;
WeForge Method supplies what connects it to WeForge, and the practices that carry
work from an open patch to delivery.

[Superpowers](methodologies/superpowers/README.md) is the first supported
methodology. The [architecture decisions](docs/adr/) explain how the
distribution is put together.

## Working with Superpowers

A project selects the integration by committing `.weforge/method.toml`, and
WeForge Method's loader brings the integration's instructions into each session.
Work then runs in two stages:

1. `/superpowers:brainstorming` (`$superpowers:brainstorming` in Codex) starts
   Superpowers' own sequence: design, spec, plan and subagent-driven execution,
   or a short design and direct implementation for a small change. It ends by
   opening a patch.
2. `/weforge:ship` (`$weforge:ship`) carries the patch the rest of the way: it
   tidies the patch's history, has the change reviewed where needed, merges it
   on the forge and delivers it.

The [integration guide](methodologies/superpowers/README.md) explains the
integration's instructions and each stage.

## Packages

| Package | Contents |
|---|---|
| [Superpowers integration](methodologies/superpowers/README.md) | Instructions answering Superpowers' choice points, and its capability catalog |
| [WeForge package](weforge/README.md) | `weforge:ship`, `weforge:reshape`, `weforge:radicle`, `weforge:documentation` |
| [Codex harness](harnesses/codex/README.md) | `weforge:codex-worker`: launching and observing Codex workers, and reading plugin skills by path |
| [Claude harness](harnesses/claude/README.md) | `weforge:claude-worker`: launching and observing Claude Code workers |
| [Instructions loader](loader/README.md) | `load-instructions`: loads the instructions of the methodology a project selects in `.weforge/method.toml` at session start |

A methodology's capability catalog binds the models it asks for to harnesses,
models and efforts; the Superpowers integration's is
[agent-types.toml](methodologies/superpowers/agent-types.toml), with a tier for
each of Superpowers' cheap, standard and most capable models. The worker skills
launch whatever model and effort their caller selects, so projects with their own
selection policies, such as weforge-gazette, use them too.

## Install

WeForge Method installs from a Git checkout of this repository, kept at one
absolute path that both harnesses can read; `~/.local/share/weforge/method` is
the conventional one. The checkout serves three purposes:

- It is the marketplace `weforge-method`, which offers one plugin, `weforge`,
  holding the skills above. Each harness installs and updates the plugin with
  its own plugin commands.
- It holds the instructions loader, which the environment registers as a
  SessionStart hook in each harness's managed configuration, the root-owned
  files under `/etc` that the harness treats as policy.
- It holds each integration's instructions and capability catalog, which the
  loader and the sessions read where they are.

The [Claude](harnesses/claude/README.md#install) and
[Codex](harnesses/codex/README.md#install) harness packages give the commands
and the managed files. After every install and update,
`python3 checks/installation.py`, run from the checkout, confirms that both
harnesses have the plugin installed from the checkout (Claude Code at its
revision, Codex with skills that match the checkout's), each registers the
checkout's loader once in its managed configuration, and no skill in the user
skill directories shares a name with the plugin's. The qualification scenario
[Instructions arrive](methodologies/superpowers/README.md#qualification-scenarios)
shows the instructions arriving in a live session.

Babbie Ops runs the first such environment; the
[delivery procedure](docs/delivery.md) covers it. The [roadmap](docs/roadmap.md)
describes where the project is heading.
