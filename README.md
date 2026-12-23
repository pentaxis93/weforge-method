# WeForge Method

This is the software factory we use to build WeForge. It gives people and
coding agents a way to take an idea through design and implementation, check
the result against the design, and follow the change all the way to verified
delivery.

A good deal of that work falls between coding sessions. A reviewer finds a
bug, someone fixes it, and the fix needs another look. A build stops because
the disk is full. A patch merges and the old code is still running. This
repository holds the workflows, agent instructions, and programs we use to
carry that work from one session to the next.

We run the factory in one place today, our own installation of Gas City,
which runs coding agents and coordinates their work across Git repositories.
We have designed an installer for the factory but have yet to build it.

The install script at `weforge.build/install.sh` installs the
[WeForge Hub](https://weforge.build/nodes/seed.weforge.build/rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr)'s
`weforge` command. It adds a project to WeForge. It does not install the
factory.

## How a change goes through

We call a running installation of Gas City a *city*. We keep our code,
issues, patches, and reviews on Radicle, a peer-to-peer Git forge.

In our city, a person or an agent acting on their behalf approves a design
and an implementation plan. The coordinating agent then runs a command to
turn a part of the plan into tasks and starts the build for that part.
Each task gets its own Git worktree. If one task depends on another, the
agent working on it starts from the commit that finished the earlier task.

Agents review the implementation against the design and check the quality
of the code. They send findings back for repair and review the fixes.

If a machine runs out of disk space, the agent running the affected step
pauses it and tells the coordinating agent why. The coordinating agent
frees up space or asks the operator for help. It then reopens the step.
Work resumes there without repeating the checks that passed.

An agent runs `weforge-evidence-check` to catch internal issue IDs and
broken relative links in the build report. It commits the report alongside
the change and opens a patch on Radicle. In our city, where merging is
turned on, the agent merges the patch once the project's checks pass.

After the merge, a person or agent follows the project's delivery procedure.
This repository's [delivery procedure](docs/delivery.md) starts with
deploying the new programs to the host. A person runs the deployment if it
will restart the host. Once the installed programs match the new version,
a scheduled job installs and lints the update in a scratch copy of our city.
It checks that Gas City picks up the right workflow definitions before
switching the live city over.

In one [nine-task build](docs/evidence/2026-12-liaison-discipline.md),
the first review caught a bug that reset the displayed waiting time on an
item that was still waiting. The second review verified the fix. We also
keep records of changes we backed out. When we tried Gas City's development
branch, [two rounds of measurements](docs/evidence/2026-11-gc-main-lane-readings.md)
showed slower calls. We [went back to version 1.5.1](docs/adr/0036-the-pack-carries-a-pinned-gas-city-main-line-beside-the-release-line-the-city-runs.md).

## Documentation skill

One piece of the factory works without a city. The `documentation` skill
helps a coding agent write, improve, or assess documentation. It starts with
what the reader needs to do, checks the text against technical sources, and
returns a diff or a read-only assessment. It leaves code alone and does
not commit or publish changes.

The repository's MIT License covers the skill. The
[three checks adapted from Matthew Blode's work](skills/PROVENANCE.md#documentation-skill)
keep their own MIT notice in the skill.

To inspect the skill and the rest of the repository, you can get a checkout
with Git alone, without installing Radicle.

```sh
git clone https://seed.weforge.build/z2LuffJQq988nTwt4xePkdaD8kpYE.git
```

[Documentation on its own](skills/README.md#documentation-on-its-own)
describes the standalone setup for Claude Code and Codex. It takes a copy
of the skill from a commit you choose and requires Bash, Git, and `tar`.
Updates are manual.

## What needs a city

The rest of the factory needs a city like ours. A Gas City *pack* supplies
workflows, commands, scheduled jobs, and agent skills. We use Nix on
x86-64 Linux to build a patched Gas City, the packs, and their programs
together.

We track work in Beads, an issue tracker that stores its data in the Dolt
database. The city also needs a Radicle identity, a seed that hosts copies
of the repositories, signed-in coding agents, and a way to reach a person
when work needs attention.

We use Superpowers, an independent development methodology, for design
and implementation. The [Superpowers integration](methodologies/superpowers/README.md)
connects its workflow to the WeForge pack, which carries the change through
merge and delivery.

Gas City's `gc doctor` runs the packs' checks of a city. Three of them warn
about what a city holds that an update of the factory cannot reach:

- `weforge-method:factory-remainder` names each line the city copied from the
  factory's template that now differs from it, or a missing link to the
  installed factory.
- `weforge-method:template-names` names each template the city and its own
  packs define that nothing calls, such as a misspelt one.
- `weforge-method:feature-type` names each bead of type `feature`; a feature's
  record is an epic.

Adapting the factory to a second city still takes manual work. We have
tested it only in ours.

## A person's own pack

You can give the factory two things of your own: what you want its sessions to
know from you, and the tool in which you keep what you make of the work. Both go
in a pack of your own, an ordinary Gas City pack that your city imports beside
the factory's. A pack may take any of these templates and leave the rest, and
each renders nothing where no pack defines it. A city with no such pack is whole.

| Template | What it holds | Where it is rendered |
| --- | --- | --- |
| `mayor-charter` | Your own words to the Mayor | First in the Mayor's prompt |
| `strategy-tool` | What your strategy tool is, how it is reached and where its instructions are | In the Mayor's section on your tool, and in the liaison's prompt |
| `liaison-charter` | Your own words to the liaison, the session you talk with | First in the liaison's prompt |
| `hand-design-research` | What a hand, a session for one piece of work, consults when it designs | At the end of every hand's charge |

### The strategy hooks

With `strategy-tool` defined, the Mayor serves your tool at each of these
times, from what the city's stores recorded:

| Strategy hook | What happened in the city |
| --- | --- |
| `change-opened` | The Mayor made a change's epic and its phase beads |
| `spec-approved` | A brainstorm ended at its approved spec |
| `plan-approved` | A plan was approved and its parts' beads made |
| `decision` | A call was made that binds later work |
| `course-changed` | Something the plans did not foresee stopped, reordered, deferred or dropped a change |
| `change-closed` | A change was closed against its completion condition |
| `position` | A line moved from one stage of the pipeline to another |

Your tool's own instructions say what is done at each, and the factory
interprets none of them. Where they say nothing of a strategy hook, there is
nothing to do. The city never waits for your tool: what cannot be served stays
owed.

### Make one and enable it

1. As the account your city runs as, from the city's directory, copy the
   example, a charter of one line and a strategy tool that is one Markdown file,
   to a directory of your own that does not yet exist:

   ```sh
   cp -rL --no-preserve=mode factory/packs/weforge-method/assets/own-pack "$HOME/my-pack"
   realpath "$HOME/my-pack"
   ```

2. Edit the copy. Put your words in the charter, and say in the entry what your
   tool is; the example's `strategy.md` says how that file is kept. Delete a
   template you do not want.

3. Import it in the city's own `pack.toml`, by the path `realpath` printed:

   ```toml
   [imports.my-pack]
   source = "/the/path/realpath/printed"
   ```

   The example's entry names this import, `my-pack`. If you give it another
   name, write that name in the entry too.

4. Run `gc doctor`.

The import is yours: no upgrade rewrites it, and removing it turns the pack
off. The Mayor reads it, and every later change to the pack, at its next start.
It begins the record of what your tool has been served with
`gc weforge-method strategy start`.

### What can go wrong

- **A directory that is not there stops the whole city from loading.** Remove
  the import before you move or remove your pack. Gas City's own `gc doctor`
  reports the failed load.
- **A path other than an absolute one does not travel.** `~` is not expanded,
  and a relative path does not resolve in a copy of the city.
- **A name of the factory's replaces or is replaced.** Choose a binding other
  than `core`, `bd`, `gc`, `superpowers`, `weforge-method` and
  `weforge-superpowers`, and template names of your own beside the four above.
- **A template that fails.** Run `gc doctor` after changing your pack. Its
  check `weforge-method:mayor-prompt` renders the Mayor's prompt. It fails on a
  template that does not parse, which Gas City would otherwise drop without a
  sign, on a render that fails, after which the Mayor would start on the
  prompt's unrendered text, on an appended fragment that is missing or fails,
  and on a suspended city, whose prompt it cannot render. It warns where your
  pack and a factory pack define one name. It renders as `gc prime` does,
  outside a session, so what only a start sets, such as `.WorkDir`, is empty and
  what depends on it is not checked; the check warns of your template that names
  `.WorkDir` or `.Branch`.
- **The check renders the Mayor's prompt alone.** After changing
  `strategy-tool` or `liaison-charter`, render the liaison's prompt with
  `gc prime --strict liaison`. After changing `hand-design-research`, render
  each hand template your city starts, with
  `gc prime --strict weforge-method.hand` and
  `gc prime --strict weforge-method.hand-codex` for the city's hands, and the
  same names after `<rig>/` for a rig's. Read each command's standard error.

The template names, the place each is rendered and the strategy hooks' names
and meanings are the factory's public interface: a released name keeps its
meaning, a new strategy hook is a minor version, and renaming or removing a
name is a major version
([ADR 0028](docs/adr/0028-a-person-s-own-pack-is-served-at-named-templates-and-strategy-hooks-and-the-factory-interprets-none-of-it.md)).
Anything else your pack carries, such as agents, formulas or orders, is yours
to keep working across upgrades.
||||||| parent of 52205db5 (Ship one program that stops everything of a city's account and nothing else)

## Stopping a city

The installed factory's supervisor is the user unit `weforge-factory.service`.
Stopping that unit leaves the city's sessions, stores, and tmux server running,
so that an upgrade does not end work in flight. To stop everything of a city's,
run this as the city's account:

```sh
~/.local/state/nix/profiles/weforge-factory/libexec/weforge-factory-stop
```

It interrupts the supervisor, which ends every registered city's work, keeps
the unit from starting it again, and says what it stopped. It kills nothing
else: where a program of the account's still works in a city or a rig, it
names it and exits with an error. To start everything again, run
`systemctl --user start weforge-factory.service`.

## Planned

The [installation design](docs/superpowers/specs/2026-12-04-light-install-design.md)
calls for one command to install the factory on Linux and one to remove it.
We have [pinned the versions of the tools we build together](docs/evidence/2026-11-factory-definition.md).
We still have work to do to
[separate our city's choices from the defaults for a new city](docs/superpowers/specs/2026-11-13-factory-definition-design.md).

Under that design, three actions require the owner's consent in advance.
The factory can merge changes, publish the city's issue stores to a forge,
or treat an unanswered proposal as approved when its deadline passes.
All three are off by default. The owner chooses when to upgrade.

These settings hold the factory's own programs. The factory works with its
owner's keys, so a session that runs the forge's own tools could still push to a
branch. An owner who wants a branch unwritable protects it on the forge.

We plan to move the `weforge` command into this repository and, in a
separate change, rename the repository to `weforge`.

## Next

- Explore the approach in our [architecture decisions](docs/adr/).
- See what works independently in the [documentation skill](#documentation-skill).
- See how our city is configured in the [full reference](docs/reference.md).
- Start work in this repository with [AGENTS.md](AGENTS.md).
- [Report a problem or propose a change](CONTRIBUTING.md).
- Without a Radicle identity, reach us at <a href="mailto:contact@weforge.build">contact@weforge.build</a>.

The [roadmap](docs/roadmap.md) covers current capabilities and open work.
For work across repositories, see `CONTRIBUTING.md` in
[weforge-commons](https://weforge.build/nodes/seed.weforge.build/rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY).
That is also where we record decisions that bind more than one project.

## Working on GitHub

A factory that works on GitHub acts as a GitHub App of its owner's, registered
once from the pack's manifest, as the minter's account on the factory's
machine:

1. Run `weforge-github-register <your GitHub login>` at a terminal there. It
   talks you through the rest, one step at a time.
2. Open the link it prints, in any browser, a phone's included, signed in to
   GitHub as the login you gave, and create the App; another account's App is
   refused. If the browser then shows a page that does not load, paste its address
   into the terminal.
3. Install the App on the repositories you choose, with Only select
   repositories. The command waits for the installation and prints what the
   factory can reach.

Run again, the command goes on from where it stopped. A lost key is never
restored from a copy: make a new one in the App's settings and give it to the
command, which `--replace-key` asks for although the key in place works. Where a
factory's workers could become administrator of its machine, a session that did
could read the key. The factory writes only to the repositories the App is
installed on. Its commits there name the App's bot, so they no longer count
toward your own account's activity.

## Source

This repository's source is on Radicle, at `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`;
read it at
<https://weforge.build/nodes/seed.weforge.build/rad:z2LuffJQq988nTwt4xePkdaD8kpYE>,
or clone it without credentials from
<https://seed.weforge.build/z2LuffJQq988nTwt4xePkdaD8kpYE.git>. GitHub holds a
read-only mirror of its main branch and tags. GitHub is not the forge this
repository is developed with: it takes no issues or pull requests. Propose a
change, or report a problem, with a patch or an issue on Radicle.

## License

This repository is licensed under the MIT License. See [LICENSE](LICENSE).
