# WeForge Method

WeForge Method is the WeForge pack: the Gas City pack by which a city works the
WeForge way. It connects upstream methodologies to WeForge's forge and
delivery, and supplies the practices that carry work from an open patch to
delivery. Each methodology comes from its own maintainers; the pack supplies
what connects it to WeForge.

[Superpowers](methodologies/superpowers/README.md) is the first supported
methodology. The [architecture decisions](docs/adr/) explain how the pack is put
together, and [ADR 0019](docs/adr/0019-the-weforge-pack-is-the-method-in-the-city.md)
records that the pack is the Method.

## Working with Superpowers

A city's sessions have Superpowers' skills from the Superpowers pack that this
pack's `pack.toml` imports through `gc`, and this pack's own as
`weforge-method`. Gas City exposes each pack's skills under its import name.
Work then runs in two stages:

1. `superpowers.brainstorming` starts Superpowers' own sequence, which ends by
   opening a patch.
2. `weforge-method.ship` carries the patch the rest of the way: it tidies the
   patch's history, has the change reviewed where needed, merges it on the
   forge and delivers it.

The [integration guide](methodologies/superpowers/README.md) holds the
integration's answers to Superpowers' choice points and each stage. They are
material for adoption: nothing loads them into a session yet.

## The WeForge pack

The pack's root holds `pack.toml`, `agents/`, `formulas/`, `orders/`,
`commands/` and `assets/`, and its skills are in `skills/`. A city imports a
committed checkout through its `pack.toml`:

```toml
[imports.weforge-method]
source = "file://<absolute path of the weforge-method checkout>"
version = "sha:<40-hex commit>"
```

Replace the placeholders with the checkout's absolute path and full commit ID.
The version is required even for a local source. From the city directory,
`gc import add <checkout> --name weforge-method` writes the same import, and
`gc import install` records the pin in `packs.lock` and loads a cache copy at
that commit; checkout edits need a new commit and pin to take effect.

The pack's programs are written in Rust, as weforge-commons' ADR 0014
(`docs/adr/0014-weforge-writes-its-programs-in-rust.md` in
`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`) decides: `weforge-forge`, `weforge-bridge`,
`weforge-merged-check`, `weforge-move-parts` and `weforge-hand`, five programs
built from the crate at the repository root. The flake's package
`weforge-method` installs all five: its `postInstall` removes only the test
double, so a program the crate declares needs no change to the flake. `nix flake
check` builds the crate and runs its tests, including those that need `bd` and
Dolt. The pack's order, commands and gate call the programs by
name, found on `PATH`; `WEFORGE_FORGE_CMD` still overrides the forge. Every
forge operation goes through `weforge-forge`.

The pack's `do-work` formula is the gascity pack's with its `prepare-worktree`
step's prompt replaced. A task blocked on another task of its convoy starts its
worktree at its blocker's commit, so a part's dependent tasks build one on
another; any other task starts at the forge's default branch. The copy is
brought into step with upstream's at each pin update
([ADR 0018](docs/adr/0018-the-weforge-pack-is-founded-at-the-repository-s-root.md)).

A rig's own imports are a higher formula layer than the city's packs, and a
rig's `gc` import carries the gascity pack's formulas with it, so a city
imports the pack into each rig beside `gc`:

```toml
[[rigs]]
name = "<rig>"
[rigs.imports.gc]
source = "https://github.com/gastownhall/gascity-packs/tree/main/gascity/roles"
version = "sha:<commit>"
[rigs.imports.weforge-method]
source = "file://<absolute path of the weforge-method checkout>"
version = "sha:<40-hex commit>"
```

with the same `weforge-method` entry under `[defaults.rig.imports]` for rigs
added later. `gc doctor` then runs the pack's check, registered as
`weforge-method:formulas-win`, which fails while a rig still resolves the
gascity pack's publish helper ([delivery](docs/delivery.md)).

A person who works in a WeForge project, or a part of a repository that no rig
can take, needs a session of its own, and the pack supplies one: the agent
`hand`. It is declared without a scope, so a city that imports the pack gets
`weforge-method.hand` and every rig gets `<rig>/weforge-method.hand`. A hand is
interactive. It claims nothing and never drains, and it does nothing until its
first message arrives, because that message is its charge. Its `work_dir` is the
change's worktree, named `weforge-method.<slug>`, under the rig's `worktrees`
link or the city's `.gc/worktrees` link. The posture these sessions work under
is weforge-commons' ADR 0015 (`docs/adr/0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md`
in `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`).

The command starts one for you:

    gc weforge-method hand <rig|city> <slug> [--repo <path>] [--no-attach]

It makes the change's worktree on a branch named for the slug, from the forge's
head when the branch is new, and reuses a worktree or branch that already
exists. It then starts the hand session in that worktree with the slug as its
alias, or attaches to an open session that has the alias, and prints the
session's mail address, `<rig>/weforge-method.<slug>` or
`weforge-method.<slug>`. `city` is for a part no rig can take and needs
`--repo <path>`; a rig names its own repository. You can run the command from
inside your own tmux: it starts the session without `TMUX`, so tmux does not
refuse the nested client. The [command's help](commands/hand/help.md) holds the
details and exit codes.

A city configures the pack in `city.toml` and uses its migration command:

- Set the comma-separated scopes allowed to publish with `WEFORGE_BRIDGE_PUSH`
  through `[[orders.overrides]]` with `name = "bridge"` and
  `[orders.overrides.env]`. During the pilot only the city's scope publishes;
  every scope still publishes to its hub.
- Keep every scope on Gas City's default proxied transport. The bridge
  publishes a proxied scope alone, through `bd sql` and Dolt's `DOLT_PUSH`,
  and refuses any other. When Dolt cuts a hub's history, the bridge mirrors a
  pushed scope to its forge under a lease, and mails `human` once when it
  cannot ([ADR 0020](docs/adr/0020-the-bridge-mirrors-a-scope-s-hub-to-its-forge.md)).
- In `[orders]`, set `skip = ["dolt-remotes-patrol"]`,
  so the bridge owns the scopes' remotes.
- Run `gc weforge-method move-parts --from <city/.beads> --to <rig/.beads>
  --member <repository>` when moving a repository's open parts into its rig.

## Packages

| Package | Contents |
|---|---|
| [WeForge skills](skills/README.md) | `weforge-method.ship`, `weforge-method.reshape`, `weforge-method.radicle`, `weforge-method.documentation` |
| [Superpowers integration](methodologies/superpowers/README.md) | Answers to Superpowers' choice points, and its capability catalog, kept as material for adoption |

A methodology's capability catalog binds the models it asks for to harnesses,
models and efforts; the Superpowers integration's is
[agent-types.toml](methodologies/superpowers/agent-types.toml), with a tier for
each of Superpowers' cheap, standard and most capable models.

## Install

The environment installs the programs, and the city imports the pack.
pentaxis93-nix-config takes this repository's flake as its `weforge-method`
input and installs the package `weforge-method`, which puts the programs on the
system `PATH`; Babbie has had the first four there since the 2026-11-04 deploy,
and `weforge-hand` arrives with the first deploy of a merge that contains it. The
city pins the pack in `pack.toml` and `packs.lock` as above. weforge-method is
public and registered with seed.weforge.build.

The [delivery procedure](docs/delivery.md) covers how a merge reaches Babbie and
the city. The [roadmap](docs/roadmap.md) describes where the project is heading.
