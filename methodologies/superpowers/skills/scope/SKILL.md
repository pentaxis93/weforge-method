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
   coherent outcomes and dependencies. Prefer independently useful outcomes over
   horizontal parser/framework/test-infrastructure tasks; keep necessary coupled
   changes together, including across repositories when the outcome requires it.
2. Reuse suitable project-native planning/state material. If none exists, create
   and Git-track `docs/roadmap.md`; identify this one record in both harnesses'
   project instructions. For cross-repository work identify its owner and link
   participating repositories/changes back to it. Do not create a second roadmap
   alongside an existing usable work record.
3. Assign stable unit IDs, preserving existing IDs. Record each outcome, dependency,
   current stage, blockers and supporting links. Future work needs only enough
   detail to understand purpose and ordering; mark it as needing decomposition
   where appropriate. No detailed plans for all future units.
4. Select one implementation from the supplied request, dependencies and existing
   authorization. State its useful completion boundary, included requirements,
   exclusions and acceptance conditions. A small settled change can be a single
   short entry with its plan inline; no compulsory separate design document.
   Save a question for the decision participant when intent is unresolved;
   otherwise record the selection and proceed within the requested scope.
5. Record selection and next action: plan the unit (Claude `/plan-work <unit-id>`,
   Codex `$plan-work <unit-id>`). Scope itself does not start implementation.
   In an advance, return to its assigned condition; otherwise continue only when
   the supplied request already authorizes the next stage.

For a CLI, an initial useful unit might initialize a project and persist its
configuration with the minimal command/parser support it needs; methodology
selection UI and guided progression remain later outcomes. A parser-only unit is
appropriate only when it itself serves the selected consumer outcome.
