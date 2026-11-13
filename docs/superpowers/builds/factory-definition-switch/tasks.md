---
schema: gc.build.decomposition.v1
workflow:
  id: factory-definition-3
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
      hash: sha256:4d8dca79e7a9c8a9a434b577506711597fbc0070b3fce40d3d1535d2e59c186b
      ids: [R1, R2, R3, R4, R5, R6]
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
---

# weforge-method decomposition: the factory and its switch (factory-definition, part 3)

## Summary

One part, `weforge-method: the factory and its switch (factory-definition)`, of 6 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds its 6 tasks in plan order, made by the Mayor at the sling over the tasks made beneath the part.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 3.1 | The supervisor's unit, the account contract and the factory. |
| R2 | covered | 3.2 | The machine module and the account check. |
| R3 | covered | 3.3 | `weforge-pin` re-aimed: the switch. |
| R4 | covered | 3.4 | The rollback, the route audit and `pin-level`, and capacity's pins. |
| R5 | covered | 3.5 | The fragment's seam and the factory in the pack's words. |
| R6 | covered | 3.6 | The README, the delivery document, the roadmap and the records. |
