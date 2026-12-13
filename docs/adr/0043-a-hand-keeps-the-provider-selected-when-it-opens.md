# 43. A hand keeps the provider selected when it opens

Date: 2026-12-13

## Status

Proposed

## Context

The city's capacity policy directs work to the models available for each
kind. The capacity decision is ADR 0027 in weforge-commons
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`). A hand takes its kind from its charge,
so two hands of the same rig
can need different providers at the same time. Gas City chooses the
provider from the session's template. A launcher that substitutes another
harness after that choice would leave Gas City using the original
provider's resume and transcript handling.

The Mayor decided on 2026-12-13 to keep phone access through Claude Remote
Control for hands a person works in. Codex hands are accessible by terminal
attachment. Phone access to the same city-launched Codex thread is tracked
in `wm-xnp7q4`.

## Decision

The hand command selects the provider from the kind and the governing
charge. A hand working alone takes the kind's provider. A hand working
with a person takes the kind's tier on Claude. A hand without a readable
charge also keeps Remote Control available on Claude. A tier move is
applied on the provider selected for the hand.

The pack supplies a template and launcher provider for each harness.
The templates share the hand prompt, worktree layout and alias namespace.
Each provider inherits from its harness's city provider and shares its
name with an agent to avoid creating an implicit pool worker.

The hand command records the provider before creating the session. The
session keeps its template, and each launch resolves model and effort on
the recorded provider with the recorded tier move. The launcher records
the allowance alongside the harness's events in the policy audit log.

## Consequences

Changing the kind's provider affects newly opened hands. A change that
needs another provider closes and opens the hand again under the same
alias. The launcher can detect a mismatch between the running template
and the hand's record. A Codex hand is created through the hand command,
which writes that record before launch.

Run `gc weforge-method policy apply` after installing the matching programs
and loading the pack so the generated fragment covers both hand templates.
The launchers use the harness executables on `PATH`. A city that wraps either
harness can supply its own hand provider definition that preserves the launch
record, the selected model and the harness's resume behavior.
