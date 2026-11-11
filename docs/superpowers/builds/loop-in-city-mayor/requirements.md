---
schema: gc.build.requirements.v1
workflow:
  id: loop-in-city-mayor-1
  formula: superpowers-build-from-convoy
methodology:
  pack: weforge
  name: WeForge Method
producer:
  formula: planning-session
  stage: requirements
  attempt: 1
status: approved
trace:
  upstream: []
  coverage: []
---

# weforge-method requirements: derive, publish's evidence, the fragment and the record (loop-in-city, part 5)

## Problem Statement

The Mayor reads three sets of instructions, Gas City's Mayor template, upstream's `gc.mayor` skill and the WeForge pack's fragment, which repeat each other where they agree and contradict each other on how beads are made, on approvals and on the sling. The loop the arc settled, a change as phase beads with a checkpoint between each, is written only in the arc's record and the Mayor's memory. A build's inputs are composed by hand and committed with store IDs in them, against the pack's rule that public text names a change by its slug, and the Mayor's context grows until someone notices. The change `loop-in-city` gives the Mayor one coherent set of instructions, the loop written where every session reads it, build inputs derived by a command, and a handoff at a seam; this part is the WeForge pack's share. The spec is `docs/superpowers/specs/2026-11-10-loop-in-city-design.md`; the plan, `docs/superpowers/plans/2026-11-11-loop-in-city.md`, Part 5, carries each task's complete brief into its bead.

## W6H

Who: the city's Superpowers implementer per task. What: a new program `weforge-derive` with its command `gc weforge-method derive`; a new step `write-evidence` in the pack's publish helper with its check and a new program `weforge-evidence-check`; `propose.md`'s evidence commit; the Mayor's fragment re-poured; the radicle skill's two sentences; ADR 0025 and ADR 0022's amendment; the README, the roadmap and `docs/delivery.md`; their tests. Why: so that a part's beads and inputs come from the approved plan by re-arrangement, a build adds nothing to its repository but its final report by slug, and the Mayor reads only what upstream has no notion of in the pack's layer. Where: the pack's root. When: after stage one's drill, on the pin moved to part 1's merged commit, under the wake. How: as the five briefs say, in one chain, test first.

## User Stories

As the Mayor, `gc weforge-method derive <plan> --part <n>` makes a part's epic, its tasks and its convoy from the approved plan through upstream's script and prints what I sling.

As the Mayor, my fragment holds the slug across scopes, the forge's flags, the parks, the hand, escalation, the wake's answers, the audit, the handoff, who closes each phase bead, record first and the posture, and nothing upstream says.

## Technical Stories

As publish, I write the final report as the change's evidence, checked for store IDs before any proposal is made, and commit it last at `docs/evidence/` by slug.

## Behavior Requirements

- R1: `weforge-derive` reads a part of an approved plan and the spec in the plan's form and writes the skill's three files into the build's working directory outside the checkout, re-arranging their text.
- R2: `gc weforge-method derive` finds or makes the part's epic, runs upstream's script unmodified, puts the tasks beneath the part, rewrites a changed brief, names a removed task, refuses what it cannot read, and prints the part, the convoy and the sling's variables.
- R3: publish writes the final report as the change's evidence, by slug, into the proposal as one commit, behind a check that fails while a store ID remains.
- R4: the Mayor's fragment holds only what upstream has no notion of, with the wake's responses, the audit, the handoff, the phase beads' closes, record first and the posture; the radicle skill carries its two sentences.
- R5: ADR 0025 records the decision and amends ADR 0022; the README, the roadmap and the delivery procedure describe eleven programs and `derive`.

## Example Mapping

Given this plan's Part 8, then `derive` renders two tasks, 8.2 depending on 8.1, each brief verbatim, and every path absolute. Given a part of pentaxis93-nix-config, then `derive` refuses with exit 2, naming upstream's script reaching rigs alone. Given a rerun after a brief changed and its task unclaimed, then that bead's description is rewritten and nothing else is made. Given an evidence file holding `wm-x1y2.3`, then `weforge-evidence-check` exits 1 naming its line, and the step repairs it before `push`.

## Acceptance Criteria

R1 to R5 hold; each task's tests, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the assembled tree at the preflight.

## Out Of Scope

The city's prompt and its advisory (part 7); delivering the programs to Babbie (part 6); weforge-commons' record and CONTRIBUTING (part 8); removing a merged part's worktrees and moving the city's pin by publish (clean close); any upstream change or contribution.

## Open Questions

None.
