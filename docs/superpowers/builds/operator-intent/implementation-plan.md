---
schema: gc.build.plan.v1
workflow:
  id: operator-intent-1
  formula: superpowers-build-from-convoy
methodology:
  pack: weforge
  name: WeForge Method
producer:
  formula: planning-session
  stage: plan
  attempt: 1
status: approved
trace:
  upstream:
    - path: requirements.md
      hash: sha256:eb2abaae0d290f37b0790bbeedaafa316ddf3d4442703c57bc9d824ce35da899
      ids: [R1, R2, R3, R4, R5, R6, R7, R8]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
    - id: R3
      status: covered
    - id: R4
      status: covered
    - id: R5
      status: covered
    - id: R6
      status: covered
    - id: R7
      status: covered
    - id: R8
      status: covered
---

# weforge-method implementation plan: the shared rule and the texts that carry it (operator-intent, part 1)

## Summary

6 tasks in one chain. Each task's bead carries its complete brief from the change's plan, `docs/superpowers/plans/2026-11-16-operator-intent.md` (weforge-method), Part 1, with the plan's Global Constraints and Decisions.

## Current System

The pack's only fragment is `template-fragments/weforge-method-mayor.template.md`, which the city's Mayor prompt renders with `{{ template "weforge-method-mayor" . }}`. Gas City 1.5.1 parses every pack's `template-fragments/` into each prompt's template set, so a fragment of the pack renders in a pack agent's prompt and inside another fragment, as the plan's read at the pin shows (`/var/mnt/scratch/operator-intent/plan/render-read.md`). The liaison's prompt carries "the operator's word" to the Mayor, records it "in the operator's words", and keeps standing words on a bead labelled `standing-word`; it does not define the three doors it uses or say a proposal's deadline, its `## What you never do` lists seven rules with no reason but one, and its `## What you keep` opens with a sentence that reads two ways; the fragment's opening says "No step waits for the operator's word", its Record first writes what the operator tells the Mayor "in the operator's words", and its section on the liaison speaks of the liaison's word and standing words; the hand's prompt states no ownership. The skills `leave-note` and `fresh-start`, the README, the roadmap, the help for `--deadline-minutes`, three publish step prompts, the Superpowers integration's README and ADRs 0017, 0025, 0028 and 0029 use the same sense. The tests assert phrases of the prompts as written; `tests/hand.rs` holds the hand's prompt under sixty lines with the Mayor named once.

## Proposed Implementation

1. Task 1.1 (R1, R2): `template-fragments/weforge-method-operator-intent.template.md`, `agents/hand/prompt.template.md`, `tests/operator_intent.rs`, `tests/hand.rs`; commit `Give the pack one passage on what crosses from the operator's conversation, and render it in the hand's prompt`.
2. Task 1.2 (R1, R3, R8): `agents/liaison/prompt.template.md`, `agents/liaison/agent.toml`, `tests/liaison.rs`, `tests/operator_intent.rs`, `tests/capacity_pipeline.rs`; commit `Re-pour the liaison's prompt around the operator's intent and decisions, each rule with its reason`.
3. Task 1.3 (R1, R4): `template-fragments/weforge-method-mayor.template.md`, `tests/fragment.rs`, `tests/operator_intent.rs`; commit `Re-pour the Mayor's fragment around the operator's intent and decisions, and render the shared rule in Record first`.
4. Task 1.4 (R5): `skills/leave-note/SKILL.md`, `skills/fresh-start/SKILL.md`, `skills/handover/SKILL.md`; commit `Have the liaison's skills and the handover carry the operator's intent and decisions`.
5. Task 1.5 (R6): `README.md`, `docs/roadmap.md`, `commands/escalate/help.md`, `src/bin/channel.rs`, `assets/workflows/publish/{preflight,propose,merge}.md`, `methodologies/superpowers/README.md`, `tests/channel_command.rs`, `tests/channel_mcp.rs`, `tests/watchdog_lifecycle.rs`; commit `Say the operator's decision and intent in the README, the roadmap, the escalate help and the publish steps`.
6. Task 1.6 (R7): ADRs 0029, 0025, 0028 and 0017; commit `Re-pour ADR 0029 and revise ADRs 0017, 0025 and 0028 around the operator's intent and decisions`.

| ID | Status |
| --- | --- |
| R1 | covered |
| R2 | covered |
| R3 | covered |
| R4 | covered |
| R5 | covered |
| R6 | covered |
| R7 | covered |
| R8 | covered |

## Non-Goals

No change to any program's behaviour, the channel's help text aside; to the fragment's handoff, briefing or any passage the spec does not name; to what lazy consensus, the three doors or routine policy are, which the liaison's prompt states as weforge-commons' ADR 0016 has them; to the charters; to any past spec, plan, build or evidence; no new decision record; no test of the skills' prose; no test that searches for the retired sense.

## Verification

Task 1.1: `cargo test --test operator_intent --test hand --test pack --test links`. Task 1.2: `cargo test --test liaison --test operator_intent --test capacity_pipeline --test fragment --test pack --test links`. Task 1.3: `cargo test --test fragment --test operator_intent`. Task 1.4: `cargo test --test skills --test links`. Task 1.5: `cargo test --test channel_command --test channel_mcp --test publish --test superpowers_pack --test pack --test links`, and `cargo test --test watchdog_lifecycle -- --ignored liaison_answered` with `bd`, Dolt and `curl` on `PATH`. Task 1.6: `cargo test --test links --test pack`, then `nix flake check` detached with its log under `/var/mnt/scratch/operator-intent/`. Each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` where it touches Rust, and each new test seen failing before its change. Preflight: `nix flake check`. On Babbie `cargo` is the compute client; set `CARGO_TARGET_DIR=/var/mnt/scratch/operator-intent/target`.
