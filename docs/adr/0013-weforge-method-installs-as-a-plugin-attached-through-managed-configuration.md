# 13. WeForge Method installs as a plugin attached through managed configuration

Date: 2026-09-30

## Status

Proposed

## Context

WeForge Method reaches a session through skills: the harness finds them, and a
connected project's `AGENTS.md` points its sessions to `weforge:method`, whose
route reads the selected integration's routing and files
([ADR 0005](0005-each-methodology-is-a-self-contained-integration.md)). Claude
Code and Codex each have a plugin mechanism that installs and updates skills,
and Claude Code reads root-owned managed settings that it treats as policy.

An incomplete installation fails quietly: a session without the plugin, or with
a stale copy of it, finds no skill or reads the wrong files, and nothing reports
it, so the installation needs a check that an environment runs. Codex's plugin
manifest has no field for depending on another plugin, so the plugin declares
no dependency on Superpowers, and the route and the check verify the
integration's contract instead. *Building Microservices* (second edition, "DRY
and the Perils of Code Reuse") asks that consumers stay in charge of when they
upgrade, which versioned releases provide
([ADR 0002](0002-release-with-semantic-versioning.md)).

Two other arrangements were considered.

In the first, the environment places files. An installer copies each skill into
both harness profiles and the integrations' files into the home directory. The
installer mirrors this repository's layout in another repository's code, and
nothing the harnesses manage records what it placed.

In the second, per-project plugin settings replace `.weforge/method.toml`. Every
project would need a settings file for each harness, and nothing else that
starts sessions for a project could read its selection.

## Decision

WeForge Method is one plugin, `weforge`, for Claude Code and Codex, and this
repository is the marketplace, `weforge-method`, that offers it. The plugin
manifests list the directories that hold the repository's skills, and each
harness installs and updates the plugin with its own plugin commands. The plugin
declares no hooks.

An environment keeps a Git checkout of this repository at one absolute path that
both harnesses read. The checkout is the marketplace each harness installs from.
The installed plugin holds each integration's routing, files and capability
catalog beside its skills, so a session reads those of the plugin version it has
installed ([ADR 0007](0007-capability-tiers-separate-work-from-models.md)). The
environment's workspace configuration stays in the home directory
([ADR 0012](0012-an-environment-configures-where-scratch-and-worktrees-go.md)).

Claude Code's managed settings declare the marketplace and enable the plugin, in
a file of the environment's own that belongs to its image.

`checks/installation.py`, run from the checkout after every install and update,
verifies the installation without a model call: the managed declaration, the
plugin installed from the checkout in both harnesses (Claude Code at its
revision, Codex with skills and integration files that match the checkout's),
the route in each installed copy printing each integration's routing, the
integration's contract met by each harness's Superpowers, and no skill in the
user skill directories that shares a name with the plugin's.

A project selects its methodology in `.weforge/method.toml`, which names no
harness.

## Consequences

The plugin's name, its skills' names in the form `weforge:<skill>`, and the
installation layout of checkout, managed settings and installation check are
public API ([ADR 0002](0002-release-with-semantic-versioning.md)). Until the
first release the plugin manifests carry no version and an environment follows
`main`; the first release gives them one.

An environment installs by keeping the checkout, writing Claude Code's managed
settings and running plugin commands, and holds no code that mirrors this
repository's layout. Writing managed settings needs root; a machine without it
adds the marketplace with the plugin commands alone, and the installation check
reports the managed declaration missing.

Anything that starts sessions for a project can read `.weforge/method.toml` and
the integration's files in the checkout, so a program that launches sessions
itself can hand them the files directly.
