# 13. WeForge Method installs as a plugin attached through managed configuration

Date: 2026-09-30

## Status

Proposed

Superseded by [ADR 0019](0019-the-weforge-pack-is-the-method-in-the-city.md) on 2026-11-03.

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
integration's contract instead. Consumers should stay in charge of when they
upgrade (library record, 1), which versioned releases provide
([ADR 0002](0002-release-with-semantic-versioning.md)). What the reference
library gave is kept privately in
`pentaxis93-library: citations/weforge-method/0013-weforge-method-installs-as-a-plugin-attached-through-managed-configuration.md`.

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
manifests list the directories that hold the repository's skills. Claude Code
installs the plugin itself from its managed declaration, as a record at managed
scope that the environment keeps at the checkout's commit. Codex installs and
updates the plugin with its plugin commands. The harness packages give the
commands. The plugin declares no hooks.

An environment keeps a Git checkout of this repository at one absolute path that
both harnesses read. The checkout is the marketplace each harness installs from.
The plugin holds each integration's routing, files and capability catalog beside
its skills ([ADR 0007](0007-capability-tiers-separate-work-from-models.md)).
Claude Code sessions read them in place from the checkout; Codex sessions read
its installed copy, which the environment replaces after the checkout moves. The
environment's workspace configuration stays in the home directory
([ADR 0012](0012-an-environment-configures-where-scratch-and-worktrees-go.md)).

Claude Code's managed settings declare the marketplace and enable the plugin, in
a file of the environment's own that belongs to its image.

`checks/installation.py`, run from the checkout after every install and update,
verifies the installation without a model call: the managed declaration, the
plugin installed from the checkout in both harnesses (Claude Code at its
revision, Codex with skills and integration files that match the checkout's),
the route printing each integration's routing from the checkout for Claude Code
and from the installed copy for Codex, the integration's contract met by each
harness's Superpowers, and no skill in the user skill directories that shares a
name with the plugin's.

A project selects its methodology in `.weforge/method.toml`, which names no
harness.

## Consequences

The plugin's name, its skills' names in the form `weforge:<skill>`, and the
installation layout of checkout, managed settings and installation check are
public API ([ADR 0002](0002-release-with-semantic-versioning.md)). Until the
first release the plugin manifests carry no version and an environment follows
`main`; the first release gives them one.

An environment installs by keeping the checkout, writing Claude Code's managed
settings, starting Claude Code sessions to create the managed record, and
running Codex's plugin commands. It holds no code that mirrors this repository's
layout. Writing managed settings needs root; a machine without it adds the
marketplace and installs at user scope with Claude Code's plugin commands, and
the installation check reports the managed declaration missing and the user
scope.

Anything that starts sessions for a project can read `.weforge/method.toml` and
the integration's files in the checkout, so a program that launches sessions
itself can hand them the files directly.
