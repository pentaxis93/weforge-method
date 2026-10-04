# 13. WeForge Method installs as a plugin attached through managed configuration

Date: 2026-09-30

## Status

Proposed

## Context

WeForge Method reaches a session in two ways: the harness finds its skills, and
the instructions loader adds the selected methodology's instructions when the
session starts
([ADR 0005](0005-each-methodology-is-a-self-contained-integration.md)). Claude
Code and Codex each have a plugin mechanism that installs and updates skills,
and each reads root-owned managed configuration that it treats as policy.

The loader is a sidecar in the sense of *Software Architecture: The Hard Parts*
(chapter 8, "Reuse Patterns"): one cross-cutting concern, owned in one place and
attached the same way to every session, with one attachment per harness. The
book warns that services can be assumed to carry a sidecar only when fitness
functions govern it, and a hook that fails to attach does so quietly, so the
installation needs a check that an environment runs. Codex's plugin manifest has
no field for depending on another plugin, so the plugin declares no dependency
on Superpowers and the check verifies the supported major version instead.
*Building Microservices* (second edition, "DRY and the Perils of Code Reuse")
asks that consumers stay in charge of when they upgrade, which versioned
releases provide ([ADR 0002](0002-release-with-semantic-versioning.md)).

Three other arrangements were considered.

In the first, the environment places and registers files. An installer copies
each skill into both harness profiles and the loader, instructions and catalog
into the home directory, and adds the loader's hook to each harness's user
settings. Codex runs a user hook only once it is trusted, and has no supported
way to record that trust without a review in an interactive session, so the
installer derived the trust entry from Codex's source. The entry is keyed by the
hook's position in a file that other tools rewrite, and Codex skips an untrusted
hook without a diagnostic: a session then starts without the project's
instructions and nothing reports it. The installer also mirrored this
repository's layout in another repository's code.

In the second, the plugin carries the hook. Codex runs a plugin's hook only with
the same trust entry as a user hook. The loader is also what reports a broken
installation, so it has to run when the plugin is missing or failed to install.

In the third, per-project plugin settings replace `.weforge/method.toml`. Every
project would need a settings file for each harness, and nothing else that
starts sessions for a project could read its selection.

Probes found that a SessionStart hook in managed configuration runs without
approval in both harnesses: in Claude Code's print mode, and in Codex's `exec`
mode and interactive sessions.

## Decision

WeForge Method is one plugin, `weforge`, for Claude Code and Codex, and this
repository is the marketplace, `weforge-method`, that offers it. The plugin
manifests list the directories that hold the repository's skills, and each
harness installs and updates the plugin with its own plugin commands. The plugin
declares no hooks.

An environment keeps a Git checkout of this repository at one absolute path that
both harnesses read. The checkout is the marketplace each harness installs from
and the place the loader runs from. The loader reads each integration's
instructions from the checkout, and sessions read its capability catalog there
([ADR 0007](0007-capability-tiers-separate-work-from-models.md)). The
environment's workspace configuration stays in the home directory
([ADR 0012](0012-an-environment-configures-where-scratch-and-worktrees-go.md)).

The environment registers the loader as a SessionStart hook in each harness's
managed configuration. The registration belongs to the environment's image and
the loader to the checkout, so a change to the loader needs no image build, and
no tool that rewrites user settings can drop the registration.

`checks/installation.py`, run from the checkout after every install and update,
verifies the installation without a model call: the plugin installed from the
checkout in both harnesses (Claude Code at its revision, Codex with skills that
match the checkout's), the Superpowers major version the integration supports,
one managed hook for the checkout's loader, and no skill in the user skill
directories that shares a name with the plugin's.

A project selects its methodology in `.weforge/method.toml`, which names no
harness.

## Consequences

The plugin's name, its skills' names in the form `weforge:<skill>`, and the
installation layout of checkout, managed registration and installation check are
public API ([ADR 0002](0002-release-with-semantic-versioning.md)). Until the
first release the plugin manifests carry no version and an environment follows
`main`; the first release gives them one.

An environment installs by keeping the checkout, registering the loader and
running plugin commands, and holds no code that mirrors this repository's
layout. Writing managed configuration needs root. A machine without it registers
the hook in the user settings and, in Codex, trusts it by hand.

Anything that starts sessions for a project can read `.weforge/method.toml` and
the integration's files in the checkout, so a program that launches sessions
itself can hand them the instructions directly.
