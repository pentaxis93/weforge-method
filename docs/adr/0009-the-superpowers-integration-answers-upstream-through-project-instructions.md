# 9. The Superpowers integration answers upstream through project instructions

Date: 2026-09-25

## Status

Accepted

## Context

Superpowers carries work from brainstorming to integration and leaves choices
about execution, delegation and finishing to project instructions. Its
`using-superpowers` ranks those instructions above skills. WeForge projects
need standing answers that connect this workflow to their identities, capability
catalog, forge and delivery procedure.

[ADR 0003](0003-weforge-method-is-a-methodology-distribution.md) permits adapters
that bind upstream's model guidance to concrete models.
[ADR 0006](0006-harness-packages-are-separate-from-methodologies.md) assigns
launch and observation to harness packages, and
[ADR 0007](0007-capability-tiers-separate-work-from-models.md) separates capability
tiers from their harness and model bindings. The
[design](../superpowers/specs/2026-09-25-upstream-conformance-design.md) explains
how these parts serve the integration.

## Decision

The Superpowers integration consists of standing answers in each selecting
project's instructions and their documentation. It has no skills. The answers
read upstream's human partner as the caller identity and settle approvals by
reasoning, with intent as the caller's input. A stage presents its work to the
caller and proceeds when its reasoning holds; genuine trade-offs go to the caller.

The answers choose subagent-driven execution and answer finishing's menu by
opening a patch. The WeForge package's ship carries that patch through merge and
delivery ([ADR 0008](0008-weforge-practices-form-a-methodology-independent-package.md)).

The answers bind upstream's model guidance to the shared catalog's tiers across
harnesses. Choose the tier whose description fits the work; delegated writing or
review of skills, documentation, specs, plans and architecture decisions uses
`advanced`. Use the session's own subagent tool when it honors the selected
harness, model and effort; otherwise launch through `claude-worker` or
`codex-worker`. Use fixed effort when configured and otherwise choose it for the
work. Report an unavailable tier, model or effort without substitution.

This amends ADR 0007: the Superpowers selection policy is the standing answers
in project instructions. It also amends ADR 0006's consequence: launch templates
live in the harness packages' worker skills, where consumers can install them,
rather than with a selection policy.

## Consequences

Upstream's text is never changed or restated. Changes in its choice points reach
projects through their standing answers. Model bindings change in the catalog;
launch and observation guidance changes in the harness worker skills. Both
worker skills are installed in both harness profiles so a session can delegate
to either harness. Other consumers can use the catalog and worker skills with
their own selection policies.
