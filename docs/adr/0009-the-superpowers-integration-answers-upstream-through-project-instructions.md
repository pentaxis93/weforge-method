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
[ADR 0007](0007-capability-tiers-separate-work-from-models.md) gives each
methodology a catalog of tiers bound to harnesses and models. The
[design](../superpowers/specs/2026-09-25-upstream-conformance-design.md) explains
how these parts serve the integration.

## Decision

The Superpowers integration consists of standing answers in each selecting
project's instructions, their documentation and the integration's capability
catalog ([ADR 0007](0007-capability-tiers-separate-work-from-models.md)). It has
no skills. The answers
read upstream's human partner as the caller identity and settle approvals by
reasoning, with intent as the caller's input. A stage presents its work to the
caller and proceeds when its reasoning holds; genuine trade-offs go to the caller.

The answers choose subagent-driven execution and answer finishing's menu by
opening a patch. The WeForge package's ship carries that patch through merge and
delivery ([ADR 0008](0008-weforge-practices-form-a-methodology-independent-package.md)).

The answers are the integration's selection policy. Where Superpowers asks for a
cheap, standard or most capable model, they use the integration catalog's tier of
that name, in either harness. They use the session's own subagent tool when it
honors the tier's harness, model and effort, and otherwise pass the model and
effort to `claude-worker` or `codex-worker`. They use fixed effort when configured
and otherwise choose it for the work, and report an unavailable tier, model or
effort without substitution.

## Consequences

Upstream's text is never changed or restated. Changes in its choice points reach
projects through their standing answers. Model bindings change in the catalog;
launch and observation guidance changes in the harness worker skills. Both
worker skills are installed in both harness profiles so a session can delegate
to either harness. Other consumers can use the worker skills with their own
catalogs and selection policies.
