---
name: scope
description: Use when a project needs to decompose a broad design, select its next useful implementation unit, or revise that selection.
---

# Scope

**Required:** Read [weforge-superpowers](../weforge-superpowers/SKILL.md) and the
authoritative project record before acting. Reuse approved brainstorming and
existing decisions. Use upstream brainstorming only for unresolved design intent;
do not repeat approved design to earn another handoff.

Preserve an active advance's context, assignment and return condition; checkpoint
selection through the policy's shared state contract. Standalone scope retains
its request bounds and proportionate inline state. Observe conflicts before
writing in either mode.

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
4. Select one implementation from the request, dependencies and authority. Record
   its consumer, what they can do when it is complete, and a concrete demonstration
   distinguishing that result from a partial foundation, with requirements,
   exclusions and acceptance conditions. When planning evidence invalidates this
   boundary, revise selection and dependencies with the affected plan before added
   implementation; retain stable IDs, rationale and valid evidence. Save a specific
   decision only for unsettled intent or authority. A small settled change can use
   one short entry with an inline plan; no compulsory separate design document.
5. Record selection and next action: resolve a blocking decision or plan the unit
   (Claude `/plan-work <unit-id>`, Codex `$plan-work <unit-id>`).
   Scope itself does not start implementation.
   In an advance, return to its assigned condition; otherwise continue only when
   the supplied request already authorizes the next stage.

For a CLI user, initialize a project and load/use its saved configuration in a
fresh invocation: parser, command and persistence changes belong together for
that demonstration; guided setup remains deferred. Conversely, a parser serving
an existing editor extension can be a unit demonstrated by that consumer's valid
input handling and useful diagnostics, without adding unrelated CLI persistence.
