# Workspace configuration: where scratch and worktrees go

Date: 2026-09-30. Status: design accepted in conversation; awaiting spec review.

## Purpose

The Method tells agents to work in an isolated worktree and says nothing about
where. It says nothing at all about temporary files. Agents fill the gap
differently each time. On Babbie, the directory that holds our clones had
collected twelve entries that are not clones: worktree roots from two tools,
and eight hidden directories agents invented for previews, rehearsals and
second clones. Worktrees sat in three places depending on which tool made
them. Build output from all of it landed on the one disk the host cannot
afford to fill, and filled it every few days.

Where such files should go is a fact about the environment, not about the
Method. Babbie has a scratch volume; a laptop has none. So the Method takes it
as configuration: an environment names a scratch directory and a worktrees
directory, and the Method tells each session to use them.

The first consumer is Babbie, whose design is
`docs/superpowers/specs/2026-09-30-scratch-volume-design.md` in
pentaxis93-babbie-ops.

### Success criteria

- In an environment with the configuration, a session is told the scratch
  directory and the worktrees directory by their paths at its start.
- A worktree made by an agent following the Method lands at
  `<worktrees>/<repository>/<name>`, whichever harness the agent runs in.
- An agent creates nothing inside or beside a clone except commits to it.
- In an environment without the configuration, sessions behave as they do
  today.
- An unreadable or malformed configuration is reported before work starts,
  as an unreadable selection is.

## Decisions

### One file, methodology-independent

The configuration is `~/.config/weforge/workspace.toml`:

```toml
format_version = 1
scratch = "/var/mnt/scratch/work"
worktrees = "/var/mnt/scratch/worktrees"
```

`format_version` is required and is 1. `scratch` and `worktrees` are each
optional, and each is an absolute path or a path beginning `~/`, as
`library.toml`'s `catalogue` is. No other key is accepted. The environment
writes the file; the Method ships none and knows no paths of its own.

It sits beside the methodology directories, not inside one, because where
files go does not depend on the methodology a project selects
([ADR 0008](../../adr/0008-weforge-practices-form-a-methodology-independent-package.md)).

A per-project setting in `.weforge/method.toml` is rejected: the same project
is worked on from machines with different disks, and the file is committed.
Environment variables are rejected: a harness session does not reliably
inherit them, and an agent would have to go and look instead of being told.

### The loader states the paths

The instructions loader already runs at the start of every session in a
project with a selection. It reads the configuration and adds a Workspace
section, after the methodology's instructions, with the paths resolved:

- **Scratch.** Temporary files, throwaway clones, build output and experiments
  go in the session's own scratch directory when the harness provides one, and
  otherwise in a directory of the agent's own under the configured scratch
  directory. Nothing there is kept or backed up.
- **Worktrees.** Every worktree is created at
  `<worktrees>/<repository>/<name>`, where `<repository>` is the clone's
  directory name.
- **Clones.** A clone and the directory that holds it are left as they are: no
  worktree, scratch directory or hidden directory inside or beside a clone.

A key that is absent produces no statement about it. No file produces no
section. A file that cannot be read, or that breaks the format above, produces
the loader's existing kind of notice: report the problem to the caller before
doing any work.

Stating the paths in the session's context is chosen over an instruction to
read the file because it costs the agent nothing and cannot be skipped.

### The Superpowers Worktrees answer defers to the configured directory

`using-git-worktrees` prefers a harness's native worktree tool and only then
falls back to `git worktree add`, honouring a declared directory preference in
the fallback alone. Claude Code's native tool creates worktrees inside the
clone and has no location setting, so under upstream's order the configured
directory would never be used there.

The integration's Worktrees answer therefore becomes: always work in an
isolated worktree, created without asking; when the Workspace section names a
worktrees directory, create it there with `git worktree add` and then enter it
with the harness's tool, where the harness has one that enters an existing
worktree. Claude Code's does. With no configured directory the answer is
today's, and upstream's order applies.

Planning confirms the behaviour in both harnesses with a probe, and records
the evidence in the harness packages as launch evidence is recorded today.

### Cleaning up is the environment's business

The Method says where worktrees and scratch go. It does not remove them. An
environment that configures the directories decides their retention; Babbie's
design removes merged, clean worktrees and ages scratch out. The finishing
and ship practices keep removing the worktrees they create, as they do now.

## Components

- `loader/load-instructions`: reading and validating `workspace.toml`, and the
  Workspace section.
- `loader/README.md`: the configuration, its format, and what a session is
  told.
- `loader/checks/`: fixtures and checks for the cases under Testing.
- `methodologies/superpowers/instructions.md` and its README: the Worktrees
  answer.
- `harnesses/claude/README.md` and `harnesses/codex/README.md`: how each
  harness enters a worktree created at the configured path, with the probe
  evidence.
- `docs/adr/0012-…`: the configuration path and format are public API
  ([ADR 0002](../../adr/0002-release-with-semantic-versioning.md)); the ADR
  records the decision and the alternatives rejected above.
- `docs/delivery.md`: nothing new is placed, since the environment writes the
  file; the procedure notes that.
- `docs/roadmap.md`: the capability.

## Testing

`python3 checks/check.py`, through the loader's checks, against fixture
installations:

- No configuration: output identical to today's.
- Both keys: the section names both paths, with `~/` resolved.
- One key: the section states only that one.
- A relative path, an unknown key, a wrong `format_version`, invalid TOML and
  an unreadable file: each yields the notice, and the methodology's
  instructions are still delivered.
- The instructions with the section and header fit Claude Code's 10,000
  character cap on a hook's additional context, which the loader check already
  enforces for the instructions alone.

Qualification: in each harness, a session in a fixture project with a
configured worktrees directory is asked to start a change; the worktree it
creates is at `<worktrees>/<repository>/<name>`, the session is working in
it, and the clone's tree holds nothing new.
