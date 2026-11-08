---
schema: gc.build.requirements.v1
workflow:
  id: superpowers-integration-1
  formula: build-from-convoy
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

# weforge-method requirements: the neutral root and the Superpowers integration pack (superpowers-integration, parts 1 and 2)

## Problem Statement

The city's dispatched path, `build-from-convoy`, drains a part's convoy with Gas City's contract defaults in all three methodology slots (`do-work`, `review`, `fix-loop-base`), which upstream marks as placeholders for a methodology pack to fill. The WeForge pack imports Superpowers itself, so every rig carries nine `weforge-method.<role>` agents no formula targets, and its Superpowers material under `methodologies/superpowers/` is loaded by nothing. The change `superpowers-integration` makes the pack's root methodology-neutral and founds, beside it in this repository, the Superpowers integration: a Gas City pack bound as `weforge-superpowers` that carries the continuation `superpowers-build-from-convoy`, a shadow of upstream's check paths and its own record of the copies, each staged as an upstream contribution. This part is the spec's parts 1 and 2, one patch. The spec is `docs/superpowers/specs/2026-11-08-superpowers-integration-design.md`; the plan, `docs/superpowers/plans/2026-11-08-superpowers-integration.md`, Parts 1 and 2, carries each task's complete brief into its bead, and its spike settled the subdirectory import, the compiled continuation, the review seam, the shadow's digests and the doctor check.

## W6H

Who: the city's implementation worker per task. What: `pack.toml` and `upstream.toml` at the root; the Mayor's fragment; ADR 0022 and the records it amends; the root's documents; `methodologies/superpowers/` replaced by the integration pack (`pack.toml`, `upstream.toml`, `README.md`, four shadow copies, the continuation, a doctor check); `docs/upstream/`; their tests. Why: so that the city's methodology is the city's own import and the dispatched path runs Superpowers' stages as upstream built them. Where: the pack's root, `methodologies/superpowers/`, `docs/`. When: first part of the change, after the plan's merge. How: as the eight briefs say, in one chain, test first where there is code.

## User Stories

As the Mayor, I sling a part with `--on <continuation>`, the name the city's prompt gives, and the WeForge pack's fragment names no methodology.

As a maintainer, a pin bump of the gascity packs tells me exactly which copied files to bring into step, and a copy that differs from upstream by more than its one substitution fails the tests.

## Technical Stories

As a city, I import `weforge-superpowers` from the same checkout and commit as `weforge-method`, and its formulas win over Superpowers' in every rig, which its doctor check reports.

## Behavior Requirements

- R1: `upstream.toml` at the root records gascity-packs' source and commit and the `do-work` copy's upstream path, pristine SHA-256 and substitution; the tests undo the substitution, compare the digest by `sha256sum`, require the copy's header to name the commit, and read the copy's pin from the record.
- R2: The Mayor's fragment slings `--on <continuation>` and says that `<continuation>` is the formula the city's prompt names in the line "Its methodology's continuation formula is `<name>`"; its tests pin the placeholder and the sentence, and that it names no `build-from-convoy`, `superpowers-build` or `superpowers.` role.
- R3: ADR 0022, *The WeForge pack names no methodology, and a methodology's integration is a pack beside it*, is in the series, amending ADRs 0004, 0018 and 0019, with ADR 0019's wording revised in place; ADRs 0005, 0007, 0009, 0010, 0016 and 0017 carry an amendment line naming it.
- R4: The README, the roadmap, the skills' README, `AGENTS.md` and the delivery procedure describe a pack that names no methodology, the city's own Superpowers import, the integration pack beside it, and the pin step that moves both packs' records at one commit.
- R5: In one commit, the root's `pack.toml` comes to hold the `[pack]` table alone and `methodologies/superpowers/` holds the integration pack and none of the material: `pack.toml` named `weforge-superpowers` with no imports, `upstream.toml` with the four copies' digests at `0b0d962`, `README.md`, and copies of `superpowers-development`, `superpowers-development-item`, `superpowers-code-review` and `superpowers-task-review` whose only change is `.gc/scripts/checks/` to `../assets/scripts/checks/`; both records name one commit.
- R6: `superpowers-build-from-convoy` extends `build-from-convoy-base` with Superpowers' selector defaults and overrides `implement`, `implement-same-session`, `review` and `finalize` exactly as the plan's Task 2.2 fixes, inheriting every other step and shipping no prompt of its own.
- R7: The doctor check `weforge-superpowers:formulas-win` passes when every rig's compiled shadowed formulas carry gascity's check paths and the continuation resolves, and fails naming each rig and formula otherwise.
- R8: `docs/upstream/` lists the four contributions in the proposed filing order, holds the documents of the continuation and the check-path fix, and `docs/delivery.md` points at it.

## Example Mapping

Given the patch's history, then no commit drops the root's Superpowers import before the integration pack exists. Given a copy whose body differs from upstream by one more byte, then the digest test fails. Given the fragment, then its one sling ends `--on <continuation>`. Given a rig whose compiled `superpowers-code-review` carries `"gc.check_path":".gc/scripts/checks/implementation-review-approved.sh"`, then the doctor check exits 2 naming that rig and formula. Given a rig whose formula prose names `.gc/scripts/checks/` and whose check paths are gascity's, then it passes.

## Acceptance Criteria

R1 to R8 hold; each task's tests, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `gc lint methodologies/superpowers` prints `ok`; `nix flake check` passes on the assembled tree at the preflight.

## Out Of Scope

The city's imports, pin, patches and prompt line, and the hand copies in weforge-commons (part 3, the Mayor's hand); the drill (part 4); any change to Superpowers' or gascity's files upstream; the Mayor's prompt and fragment beyond the one sling edit (the Mayor change); the pack's programs.

## Open Questions

None.
