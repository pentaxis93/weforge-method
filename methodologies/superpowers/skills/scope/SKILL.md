---
name: scope
description: Use when a project needs to decompose a broad design, select its next useful implementation unit, or revise that selection.
---

# Scope

Read [weforge-superpowers](../weforge-superpowers/SKILL.md) and relevant project
instructions. Reuse accepted intent and settled decisions; use upstream
brainstorming only for unresolved design questions.

Establish the objective, constraints, consumers and actual behavior. Split broad
work where outcomes have independent useful demonstrations; file or subsystem
boundaries alone do not define useful contributions. Keep changes needed for the
same demonstration together, including across repositories. A foundation qualifies
when it serves a concrete consumer.

Select work from the request, dependencies and authority. Explain who benefits,
what they can do when it is complete and how to demonstrate that result, with
relevant requirements, exclusions and acceptance conditions. Future work needs
only enough detail to understand purpose and dependencies. A description, issue,
patch or existing ID suffices; assign no methodology ID.

Return the selection in ordinary discussion. Create or update no record by
default. If a project keeps a roadmap or issue tracker, use that convention only
where it serves its readers; an inherited ledger is no reason to extend one.
A small settled request may already supply all the selection needed.

If planning exposes a new independent outcome, an invalidated prerequisite or
disproportionate expansion, revise the selection before adding implementation.
Preserve accepted intent and binding constraints; ask only about a decision the
available facts and authority cannot settle. Scope itself does not start
implementation. Under orchestrate, return to the coordinator; otherwise continue
only as already authorized. Use [plan-work](../plan-work/SKILL.md) when technical
choices or ordering need explanation, without making a plan document mandatory.

For a booking API client, reserve an available slot and observe it as unavailable
to another client: the endpoint and storage belong together; reminders stay
deferred. A date-arithmetic library serving an existing billing service can
demonstrate correct invoice periods without adding a new customer portal.
