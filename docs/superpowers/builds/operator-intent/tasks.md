---
schema: gc.build.decomposition.v1
workflow:
  id: operator-intent-1
  formula: superpowers-build-from-convoy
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

# weforge-method decomposition: the shared rule and the texts that carry it (operator-intent, part 1)

## Summary

One part, `Part 1: weforge-method, the shared rule and the texts that carry it`, of 6 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds its 6 tasks in plan order, made by the Mayor at the sling over the tasks this plan's session created beneath the part.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 1.1 | The shared rule, and the hand's prompt. |
| R2 | covered | 1.1 | The shared rule, and the hand's prompt. |
| R1 | covered | 1.2 | The liaison's prompt and description. |
| R3 | covered | 1.2 | The liaison's prompt and description. |
| R8 | covered | 1.2 | The liaison's prompt: the three doors, a proposal's deadline, what it keeps, each rule with its reason. |
| R1 | covered | 1.3 | The Mayor's fragment. |
| R4 | covered | 1.3 | The Mayor's fragment. |
| R5 | covered | 1.4 | The three skills. |
| R6 | covered | 1.5 | The other live text, the help and the fixtures. |
| R7 | covered | 1.6 | The records. |
