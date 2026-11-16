---
schema: gc.build.decomposition.v1
workflow:
  id: liaison-notebook-1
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
      hash: sha256:5a7dd77fe317007f729cfa993d9f590c6e7dacf59443a69b398c5f713b28895f
      ids: [R1, R2, R3, R4, R5]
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
---

# weforge-method decomposition: the notebook's skill and the texts that start it (liaison-notebook, part 1)

## Summary

One part, `Part 1: weforge-method, the notebook's skill and the texts that start it`, of 5 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds its 5 tasks in plan order, made by the Mayor at the sling over the tasks this plan's session created beneath the part.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 1.1 | The notebook's skill. |
| R2 | covered | 1.2 | The liaison's prompt and its declaration. |
| R3 | covered | 1.3 | `leave-note` and `fresh-start`. |
| R4 | covered | 1.4 | The README, the skills' README and the roadmap. |
| R5 | covered | 1.5 | The record. |
