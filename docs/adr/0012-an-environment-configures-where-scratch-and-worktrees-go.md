# 12. An environment configures where scratch and worktrees go

Date: 2026-09-30

## Status

Proposed

Amended 2026-11-30 by [ADR 0039](0039-a-closed-change-s-scratch-is-removed-and-a-filling-share-is-told.md): the close's sweep removes what a closed change keeps under the scratch directory, named by its slug, and the wake tells the Mayor when the scratch share fills; both read `scratch` from this configuration.

## Context

The methodologies tell agents to work in an isolated worktree and say nothing
about where, and nothing at all about temporary files. Agents filled the gap
differently each time: worktrees in a different place for each tool that made
them, and hidden directories beside the clones for previews, rehearsals and
second clones. Where such files should go is a fact about the environment, not
about a methodology or a project: one host has a scratch volume and another
has none.

A setting in a project's `.weforge/method.toml` was rejected: the same project
is worked on from machines with different disks, and the file is committed.
Environment variables were rejected: a harness session does not reliably
inherit them, and an agent would have to go and look instead of being told. An
instruction to read the file was rejected for the same reason: stating the
resolved paths in the session's context costs the agent nothing.

## Decision

An environment names its directories in `~/.config/weforge/workspace.toml`,
format version 1, with `format_version` and the optional keys `scratch` and
`worktrees`, each an absolute path or a path beginning `~/`. The environment
writes this file; WeForge Method ships none and knows no paths of its own. The
file is in the home directory, outside the checkout an environment installs from
([ADR 0013](0013-weforge-method-installs-as-a-plugin-attached-through-managed-configuration.md)),
and belongs to no methodology, because where files go does not depend on the
methodology a project selects
([ADR 0008](0008-weforge-practices-form-a-methodology-independent-package.md)).

The `weforge:method` route reads the file whenever a session in a connected
project follows the pointer, and states the resolved paths in the session's
context after its header: scratch under the scratch directory, worktrees at
`<worktrees>/<repository>/<name>`, and nothing of either kind inside or beside
a clone. With no file, sessions behave as they do without the configuration. A
file that cannot be read or breaks the format yields a notice, after the
routing, to report the problem before doing any work.

An integration whose methodology creates worktrees defers to the configured
directory in its files.

## Consequences

The configuration's path and format are public API
([ADR 0002](0002-release-with-semantic-versioning.md)). The Method says where
worktrees and scratch go and does not remove them: an environment that
configures the directories decides their retention, and the finishing and ship
practices keep removing the worktrees they create.
