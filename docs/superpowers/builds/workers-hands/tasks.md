---
schema: gc.build.decomposition.v1
workflow:
  id: workers-hands-method-1
  formula: build-from-convoy
methodology:
  pack: weforge
  name: WeForge Method
producer:
  formula: planning-session
  stage: decompose
  attempt: 1
status: approved
trace:
  upstream:
    - path: requirements.md
      hash: sha256:048b605e37efeaa08cfd52f22a0955ca2f7eb4eee591bc4dbc3f62a237d50ea8
      ids: [R1, R2, R3, R4, R5, R6, R7]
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
---

# weforge-method decomposition: the hand and its command (workers-hands, part 2)

## Summary

One part, `weforge-method: the hand and its command (workers-hands)`, of three tasks in order.

## Selected Downstream Formulas

`build-from-convoy` with its defaults, implementing each item with `do-work-item` under `drain_policy=separate`; each later item's worktree starts at its blocker's commit through the pack's `do-work`.

## Implementation Convoy

The part's convoy holds wm-eyn.1, wm-eyn.2 and wm-eyn.3, in that order.

## Work Items

| ID | Status | Bead | Work |
| --- | --- | --- | --- |
| R1 | covered | wm-eyn.1 | The manifest `agents/hand/agent.toml`. |
| R2 | covered | wm-eyn.1 | The prompt `agents/hand/prompt.template.md`. |
| R3 | covered | wm-eyn.1 | `tests/hand.rs` and `tests/pack.rs`'s owned list. |
| R4 | covered | wm-eyn.2 | `weforge-hand`'s behaviour. |
| R5 | covered | wm-eyn.2 | The launcher, its help and the `[[bin]]`. |
| R6 | covered | wm-eyn.2 | `tests/hand_command.rs`. |
| R7 | covered | wm-eyn.3 | The pack's documents. |
