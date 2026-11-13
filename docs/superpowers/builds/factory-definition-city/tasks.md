---
schema: gc.build.decomposition.v1
workflow:
  id: factory-definition-2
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
      hash: sha256:b8fae60e72ff484416748c0f94b71840f64a2517c8cc8720fcfd4e91b2476295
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

# weforge-method decomposition: the city's side (factory-definition, part 2)

## Summary

One part, `weforge-method: the city's side (factory-definition)`, of 6 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds its 6 tasks in plan order, made by the Mayor at the sling over the tasks made beneath the part.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 2.1 | The settings file and its example. |
| R2 | covered | 2.2 | One state directory for each city. |
| R3 | covered | 2.3 | The Mayor in the pack, its prompt and its channel. |
| R4 | covered | 2.4 | WeForge's defaults and the template's two copies. |
| R5 | covered | 2.5 | What the template is free of. |
| R6 | covered | 2.6 | The doctor check of the copied remainder. |
