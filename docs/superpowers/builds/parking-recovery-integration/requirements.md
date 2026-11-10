---
schema: gc.build.requirements.v1
workflow:
  id: parking-recovery-integration-1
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

# weforge-method requirements: the integration pack's park (parking-recovery, part 4)

## Problem Statement

When a Superpowers lane meets a failure outside the code (a host that cannot build, no space, a tool missing), it records the failure and the item enters its review loop, which iterates on a host that cannot build: the pilot spent six review rounds that way, and nobody was told. The change `parking-recovery` parks such a lane instead, in Gas City's vocabulary: the step is held in bd's `blocked` status with `gc.work_outcome=blocked` and a reason, its assignee cleared, and the Mayor is mailed once; the Mayor resumes it in place. This part gives the Superpowers integration pack that rule, as one paragraph appended to the ten Superpowers prompts that run commands, each a copy recorded by digest so that the tests prove it differs from upstream by nothing its record does not name; two of them, the task review's `spec-compliance-review` and `code-quality-review`, are already copies with one recorded substitution that says the review context path is read from workflow root metadata, and keep it. The spec is `docs/superpowers/specs/2026-11-09-parking-recovery-design.md`; the plan, `docs/superpowers/plans/2026-11-09-parking-recovery.md`, Part 4, carries each task's brief, the paragraph's duties and the ten digests.

## W6H

Who: the city's Superpowers implementer per task. What: `methodologies/superpowers/assets/` with ten copies, its `upstream.toml`, `tests/upstream.rs`, `tests/superpowers_pack.rs`, the integration README and `docs/delivery.md`. Why: so that a lane parks rather than iterates, and the copies stay faithful to upstream. Where: the integration pack. When: after part 3 merged and the city's pin moved to it. How: as the four briefs say, in one chain, test first.

## User Stories

As the operator, a task on a host that cannot build stops at its step and the Mayor is told, instead of spending review rounds.

## Technical Stories

As a maintainer, a pin bump tells me which copies append a paragraph, and a copy that differs from upstream by anything its record does not name fails the tests.

## Behavior Requirements

- R1: `upstream.toml`'s `[[copies]]` entry takes a substitution (`upstream_text`, `copy_text`), `appended_text`, or both; a prompt copy has no header, and an appended copy is upstream's bytes, with any substitution made, followed by `appended_text`; the tests check the digest of the bytes before `appended_text` with any substitution undone, and require every `appended_text` to be the same paragraph, as they already require every file under the pack's `assets/` to be recorded.
- R2: the parking paragraph gives the test of a failure outside the code, forbids working around the environment by editing the repository, counts a failure the worktree's own changes introduced as the code's, tells a reviewer to park rather than record a finding, gives the park's one command (`--status blocked`, `--assignee ""`, `gc.work_outcome=blocked`, `gc.failure_reason`, `weforge.park.count`) and its one mail, and overrides any instruction above it to close the step.
- R3: the item lane's `verify-test-fails`, `verify-test-passes` and `implement-change` carry it.
- R4: the task review's `spec-compliance-review`, `apply-spec-compliance-findings`, `code-quality-review` and `apply-code-quality-findings` carry it, the first and third beside their context-path substitution.
- R5: the convoy review's `request-code-review`, `gap-analysis-review` and `process-code-review` carry it.
- R6: the integration README and `docs/delivery.md` describe the park, the chain's gate and the two pieces that are upstream's to have.

## Example Mapping

Given `verify-test-fails`'s copy with one byte of upstream's text changed, then the digest test fails. Given a file under `methodologies/superpowers/assets/` with no entry, then the record test fails. Given two copies whose appended paragraphs differ, then the test fails.

## Acceptance Criteria

R1 to R6 hold; each task's tests, clippy and fmt pass; `gc lint methodologies/superpowers` prints `ok`; `nix flake check` passes at the preflight.

## Out Of Scope

The neutral pack (part 3); any other Superpowers prompt or formula; the city's pin; upstream.

## Open Questions

None.
