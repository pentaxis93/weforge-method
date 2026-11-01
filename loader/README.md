# Loader

The loader connects a project's sessions to the WeForge Method integration the
project selects. It is one skill, [`weforge:method`](skills/method/SKILL.md),
and the [route](skills/method/route) beside it.

## Connecting a project

A project connects with two committed things. `.weforge/method.toml`, at the
repository root, selects the methodology and turns WeForge Method on:

    methodology = "superpowers"
    enabled = true

`methodology` names an integration in `methodologies/<methodology>/` of this
repository. `enabled` switches the Method on or off for the project: with
`enabled = false` the route says the Method is off, and the file keeps its
selection for when the project turns it back on. The file holds no other key.
Every WeForge service file carries the same switch, under ADR 0010 in
weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`).

Write `enabled` explicitly. The route reads a selection without it as on while
WeForge's own repositories add the key, and will read it as off once they have.

The project's `AGENTS.md` carries a pointer to the skill, in the project's own
words, to this effect:

```markdown
## WeForge Method

This project works under WeForge Method. Before acting on a request, use the
`weforge:method` skill (`/weforge:method` in Claude Code, `$weforge:method` in
Codex) and follow what it gives you.
```

The pointer names no methodology, so it reads the same in every project. A
project without the pointer receives nothing from WeForge Method.

A repository that WeForge's delegates own also adds this sentence to its
`AGENTS.md`:

> Decisions that bind more than one WeForge repository are recorded in weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a public repository; a change that touches such a decision cites the record there or proposes one.

## The skill and the route

The skill's name and its contract are public API: invoked before acting on a
request, it tells the session what to read and when, for the project's
selection and the environment's configuration. It has the session run
`python3 <the skill's directory>/route` from the project's directory, read each
file the route names now, read each other file when its moment comes, and
report any notice the route prints to its caller before doing any work.

The route finds the nearest `.weforge/method.toml` above the working directory.
When that selection turns the Method on, the route reads the selected
integration's [routing](#routing) from the plugin that holds the route, which
it finds from its own real path, so a session reads the files of the plugin
version it has installed. It prints:

```text
This project selects WeForge Method's superpowers integration in <selection>. The integration's files are in <integration directory>. Instructions in the project's AGENTS.md take precedence over them.

# Workspace

<the Workspace section>

# Reading

Read now: <integration directory>/working.md
When you use superpowers:brainstorming, first read <integration directory>/brainstorming.md
When you use superpowers:writing-plans, first read <integration directory>/planning.md
When you use superpowers:finishing-a-development-branch, first read <integration directory>/finishing.md
When you use weforge:ship, first read <integration directory>/ship.md
```

Every path is absolute. The Workspace section appears only when the
environment's [workspace configuration](#workspace-configuration) names a
directory. The route always exits 0.

When the selection sets `enabled = false`, the route reads no integration and
prints only:

```text
WeForge Method is off in this project, since <selection> does not set enabled = true, and gives it no methodology instructions.
```

When the selected integration has a `contract.toml`, the route also checks that
the copy of the upstream plugin installed in the harness running it holds each
skill and phrase the contract lists. It finds that harness from its own path
when it sits in a harness's plugin cache, and otherwise recognises Claude Code,
which loads a plugin from a directory marketplace in place, by `CLAUDECODE=1`
in its environment. In Claude Code, it checks each user-scope or managed-scope
entry of `plugins/installed_plugins.json` under `CLAUDE_CONFIG_DIR` or
`~/.claude`; in Codex, each copy of the plugin in its plugin cache. A copy that
the harness's settings disable (`enabledPlugins` in Claude Code's
`settings.json`, `enabled = false` in Codex's `config.toml`) is not checked. A
phrase matches however upstream wraps it. For each copy that falls short, and
when no copy is installed, the route prints a notice after the routing, which
the session reports to its caller before doing any work. Run from anywhere
else, the route checks no contract.

## Routing

An integration's routing is `methodologies/<name>/routes.toml`, which belongs to
the integration:

```toml
format_version = 1
now = "working.md"

[skills]
"superpowers:brainstorming" = "brainstorming.md"
```

`format_version` is 1. `now` names the file every session reads at once.
`[skills]` maps a skill's invoked name, `<plugin>:<skill>`, to the file read
when that skill is used, in the order the route lists them. Each value is a
file name in the integration's directory. The route knows nothing about a
methodology beyond its routing.

## Notices

The route prints a notice in place of its output when:

- no `.weforge/method.toml` is found above the working directory;
- the selection cannot be read, is not valid TOML, lacks `methodology` or holds
  a key other than `methodology` and `enabled`, sets `enabled` to anything but
  `true` or `false`, or does not name the methodology in lowercase letters,
  digits and hyphens, starting with a letter.

These checks apply whether the selection turns the Method on or off. When it
turns the Method on, the route also prints a notice in place of its output
when:

- the selected integration has no `routes.toml`, or its routing cannot be read
  or breaks the format above;
- a file the routing names is missing.

Each notice says what is wrong and ends "Report this problem to your caller
before doing any work."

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

In a project with a selection, the route prints a Workspace section after its
header, with `~/` resolved:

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

With no file, or a file that sets neither directory, the route prints no
section, and sessions behave as they do without the configuration. When the
file cannot be read or breaks this format, the route still prints the routing
and adds a notice after it that tells the agent to report the problem before
doing any work. The route says where files go; removing them is the
environment's business.
[ADR 0012](../docs/adr/0012-an-environment-configures-where-scratch-and-worktrees-go.md)
records the decision.

## Install

The route needs Python 3.11 or later, for `tomllib`, as `python3`. It is part of
the `weforge` plugin, which each harness installs from a checkout of this
repository: [Claude Code](../harnesses/claude/README.md#install) and
[Codex](../harnesses/codex/README.md#install). The workspace configuration is
the one file it reads from the home directory.

## Checks

`python3 loader/checks/check.py` runs the route from fixture plugin trees
against fixture projects, with and without a workspace configuration, through
every notice; the repository check `python3 checks/check.py` runs it.
