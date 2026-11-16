---
schema: gc.build.decomposition.v1
workflow:
  id: factory-definition-4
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
      hash: sha256:a72252e8560230905b02908f497f85a6ce30f5d706219fec5174a0771cd62d48
      ids: [R1, R2, R3, R4]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
    - id: R3
      status: covered
    - id: R4
      status: covered
---

# weforge-method decomposition: the city's side (factory-definition, part 4)

## Summary

One part, `weforge-method: the city's side (factory-definition)`, of 4 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds its 4 tasks in plan order, made by the Mayor at the sling over the tasks made beneath the part.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 4.1 | The Mayor in the pack, its prompt and its channel. |
| R2 | covered | 4.2 | WeForge's defaults and the template's two copies. |
| R3 | covered | 4.3 | The programs' state and a build's evidence in Gas City's directory for the pack. |
| R4 | covered | 4.4 | The doctor's three checks of a city. |
