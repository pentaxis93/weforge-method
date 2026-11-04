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

A project selects the integration and turns it on by committing
`.weforge/method.toml` with `enabled = true`, and connects to WeForge Method
with a pointer in its `AGENTS.md` to the `weforge:method` skill, which tells
each session which of the integration's files to read, and when. Work then runs
in two stages:

1. `/superpowers:brainstorming` (`$superpowers:brainstorming` in Codex) starts
   Superpowers' own sequence, which ends by opening a patch.
2. `/weforge:ship` (`$weforge:ship`) carries the patch the rest of the way: it
   tidies the patch's history, has the change reviewed where needed, merges it
   on the forge and delivers it.

The [integration guide](methodologies/superpowers/README.md) explains the
integration's instructions and each stage.

## The WeForge pack

The `weforge-method` pack is the WeForge methodology for Gas City cities,
being built in `gascity-pilot` as the successor to the Method's directories.
Those directories continue to serve hand sessions until adoption.

A city imports a committed checkout through its `pack.toml`:

```toml
[imports.weforge-method]
source = "file://<absolute path of the weforge-method checkout>"
version = "sha:<40-hex commit>"
```

Replace the placeholders with the checkout's absolute path and full commit ID.
The version is required even for a local source. From the city directory,
`gc import add <checkout> --name weforge-method` writes the same import.
Gas City records the pin in `packs.lock` and loads a cache copy at that commit;
checkout edits need a new commit and pin to take effect.

Every forge operation in the pack goes through the `weforge-forge` command,
which the environment installs from this repository's flake.

The pack's programs are written in Rust: `weforge-forge`, `weforge-bridge`,
`weforge-merged-check` and `weforge-move-parts`, built from the crate at the
repository root. The flake's package `weforge-method` installs the four, and
`nix flake check` builds the crate and runs its tests, including those that
need `bd` and Dolt. The pack's order, command and gate call the programs by
name, found on `PATH`; `WEFORGE_FORGE_CMD` still overrides the forge. The
Python programs stay in `assets/scripts` and `commands/move-parts` until they
are removed.

A city configures the pack in `city.toml` and uses its migration command:

- Set the comma-separated scopes allowed to publish with `WEFORGE_BRIDGE_PUSH`
  through `[[orders.overrides]]` with `name = "bridge"` and
  `[orders.overrides.env]`. During the pilot only the city's scope publishes;
  every scope still publishes to its hub.
- Keep every scope on Gas City's default proxied transport. The bridge
  publishes a proxied scope alone, through `bd sql` and Dolt's `DOLT_PUSH`,
  and refuses any other.
- In `[orders]`, set `skip = ["dolt-remotes-patrol"]`,
  so the bridge owns the scopes' remotes.
- Run `gc weforge-method move-parts --from <city/.beads> --to <rig/.beads>
  --member <repository>` when moving a repository's open parts into its rig.

## Packages

| Package | Contents |
|---|---|
| [Superpowers integration](methodologies/superpowers/README.md) | Instructions answering Superpowers' choice points, and its capability catalog |
| [WeForge package](weforge/README.md) | `weforge:ship`, `weforge:reshape`, `weforge:radicle`, `weforge:documentation` |
| [Codex harness](harnesses/codex/README.md) | `weforge:codex-worker`: launching and observing Codex workers, and reading plugin skills by path |
| [Claude harness](harnesses/claude/README.md) | `weforge:claude-worker`: launching and observing Claude Code workers |
| [Loader](loader/README.md) | `weforge:method`: tells a session in a connected project which of its integration's files to read, and when |

A methodology's capability catalog binds the models it asks for to harnesses,
models and efforts; the Superpowers integration's is
[agent-types.toml](methodologies/superpowers/agent-types.toml), with a tier for
each of Superpowers' cheap, standard and most capable models. The worker skills
launch whatever model and effort their caller selects, so projects with their own
selection policies, such as weforge-gazette, use them too.

## Install

WeForge Method installs from a Git checkout of this repository, kept at one
absolute path that both harnesses can read; `~/.local/share/weforge/method` is
the conventional one. The checkout is the marketplace `weforge-method`, which
offers one plugin, `weforge`, holding the skills above and each integration's
routing, files and capability catalog. Claude Code's managed settings, the
root-owned files under `/etc/claude-code` that it treats as policy, declare the
marketplace and enable the plugin. Claude Code installs it at session start
from that declaration;
`claude plugin update weforge@weforge-method --scope managed` brings its record
to the checkout's commit. Codex installs and updates it with its plugin
commands.

The [Claude](harnesses/claude/README.md#install) and
[Codex](harnesses/codex/README.md#install) harness packages give the commands
and the managed file. After every install and update,
`python3 checks/installation.py`, run from the checkout, confirms that both
harnesses have the plugin installed from the checkout (Claude Code at its
revision, Codex with skills and integration files that match the checkout's),
that the route prints each integration's routing from the checkout for Claude
Code and from the installed copy for Codex, and that no skill in the user skill
directories shares a name with the plugin's.
The qualification scenario
[Pointer followed](methodologies/superpowers/README.md#qualification-scenarios)
shows a live session following the pointer.

Babbie Ops runs the first such environment; the
[delivery procedure](docs/delivery.md) covers it. The [roadmap](docs/roadmap.md)
describes where the project is heading.
