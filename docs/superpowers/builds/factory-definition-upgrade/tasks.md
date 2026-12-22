---
schema: gc.build.decomposition.v1
workflow:
  id: factory-definition-5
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
      hash: sha256:6bdadc16bf736627b0c152bcb2241098d7c6677148425dbbc1f2753634d4c0ae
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

# weforge-method decomposition: the factory and its upgrade (factory-definition, part 5)

## Summary

One part, `weforge-method: the factory and its upgrade (factory-definition)`, of 6 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds its 6 tasks in plan order, made by the Mayor at the sling over the tasks made beneath the part.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 5.1 | The supervisor's unit, the account contract and the factory. |
| R2 | covered | 5.2 | The machine module and the account check. |
| R3 | covered | 5.3 | `weforge-upgrade` beside `weforge-pin`: the target, the build, the check and the wait. |
| R3 | covered | 5.4 | The upgrade's seam, its switch and its restart. |
| R4 | covered | 5.5 | The rollback, the route audit, `upgrade-waits`, capacity's pins, and the account check's upgrade. |
| R5 | covered | 5.6 | Three phases, no deploy, and the seam for an upgrade. |
