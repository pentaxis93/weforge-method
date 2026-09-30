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

Babbie Ops installs this repository's skills and catalog in its Claude Code and
Codex profiles; the [delivery procedure](docs/delivery.md) covers placement and
verification. The [roadmap](docs/roadmap.md) describes where the project is
heading.
