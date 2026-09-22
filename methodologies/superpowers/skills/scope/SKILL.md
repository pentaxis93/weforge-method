---
name: scope
description: Use when a project needs to decompose a broad design, select its next useful implementation unit, or revise that selection.
---

# Scope

**Required:** Read [weforge-superpowers](../weforge-superpowers/SKILL.md) and the
authoritative project record before acting. Reuse approved brainstorming and
existing decisions. Use upstream brainstorming only for unresolved design intent;
do not repeat approved design to earn another handoff.

When composed under orchestrate, work within its assignment and endpoint and
return the selection to the coordinator. Standalone scope retains its request
bounds. Record selection under the policy's
[durable state](../weforge-superpowers/references/durable-state.md) reference.

1. Establish the objective, supplied constraints and actual behavior. Identify
   consumers, useful outcomes and dependencies. Split only where each outcome
   has its own useful demonstration; file or subsystem boundaries alone do not
   define units. Keep changes needed for one demonstration together, including
   across repositories. A foundation qualifies when it serves a concrete consumer.
2. Reuse suitable project-native planning/state material. If none exists, create
   and Git-track `docs/roadmap.md`; identify this one record in both harnesses'
   project instructions. For cross-repository work identify its owner and link
   participating repositories/changes back to it. Do not create a second roadmap
   alongside an existing usable work record.
3. Assign stable unit IDs, preserving existing IDs. Record each outcome, dependency,
   current stage, blockers and supporting links. Future work needs only enough
   detail to understand purpose and ordering; mark it as needing decomposition
   where appropriate. No detailed plans for all future units.
4. Select one implementation unit from the request, dependencies and authority.
   Record its consumer, what they can do when it is complete, and a concrete demonstration
   distinguishing a usable result from unused groundwork, with requirements,
   exclusions and acceptance conditions. Apply
   [plan-work's planning-feedback rule](../plan-work/SKILL.md) for revisions during
   planning; retain stable IDs, rationale and valid evidence. Save a specific
   decision only for unsettled intent, a binding constraint or authority. A small
   settled change can use one short entry with an inline plan; no compulsory
   separate design document.
5. Record selection and next action: resolve a blocking decision or plan the unit
   (Claude `/plan-work <unit-id>`, Codex `$plan-work <unit-id>`).
   Scope itself does not start implementation.
   Under orchestrate, return to the coordinator; otherwise continue only when
   the supplied request already authorizes the next stage.

For a booking API client, reserve an available slot and observe it as unavailable
to another client: the endpoint and storage belong together; reminders stay
deferred. Conversely, a date-arithmetic library serving an existing billing
service can demonstrate correct invoice periods across month boundaries without
adding a new customer portal.
