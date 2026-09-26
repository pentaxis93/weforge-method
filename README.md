# WeForge Method

A distribution of development methodologies for the WeForge ecosystem.

WeForge is an environment where identities develop software together, whatever
kind of entity each one is. Projects choose a supported methodology and receive it
integrated with their agent harnesses, forge and delivery targets. The upstream
methodology remains canonical, independently installed and unmodified. The
WeForge package carries a methodology's work past the point where it stops:
reshaping a patch for merge, forge operations, delivery and documentation.

[Superpowers](methodologies/superpowers/README.md) is the first supported
integration. The [architecture decisions](docs/adr/) record how the distribution
is built and the rules every change respects.

## Work with Superpowers

A project selects the integration by placing its standing answers in its
instructions. Then:

1. `/superpowers:brainstorming` (`$superpowers:brainstorming` in Codex) runs
   upstream's chain: design, spec, plan and subagent-driven execution, or bounded
   implementation, ending in finishing-a-development-branch, which opens a patch.
2. `/ship` (`$ship`) on the patch reshapes it, reviews it where needed, merges it
   on the forge and delivers it.

The [integration guide](methodologies/superpowers/README.md) explains the
standing answers and the workflow.

## Packages

| Package | Contents |
|---|---|
| [Superpowers integration](methodologies/superpowers/README.md) | Standing answers to upstream's choice points and its capability catalog |
| [WeForge package](weforge/README.md) | `ship`, `reshape`, `radicle`, `documentation` |
| [Codex harness](harnesses/codex/README.md) | `codex-worker`: launch, observation and plugin-skill resolution |
| [Claude harness](harnesses/claude/README.md) | `claude-worker`: launch and observation |

Each methodology binds its model vocabulary to harnesses and models in its own
capability catalog; the Superpowers integration's is
[agent-types.toml](methodologies/superpowers/agent-types.toml). The harness
worker skills launch the model and effort a caller selects, for the standing
answers and for consumers such as weforge-gazette.

Babbie Ops consumes this repository as a Git submodule and places the catalog and
the WeForge package's and both harness packages' skills in both harness profiles,
provided its integrated revision supports the three package manifests named in
the delivery prerequisite.
The [delivery procedure](docs/delivery.md) describes placement and verification. The
[roadmap](docs/roadmap.md) describes open direction and implemented capabilities.
