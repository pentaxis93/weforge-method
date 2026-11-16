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
      hash: sha256:411b42ff925079fbd435e6d1ad6f392ba52748dd4eb81e2b8dd59fef6866663b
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

# weforge-method decomposition: the settings file and the factory's autonomy (factory-definition, part 3)

## Summary

One part, `weforge-method: the settings file and the factory's autonomy (factory-definition)`, of 5 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds its 5 tasks in plan order, made by the Mayor at the sling over the tasks made beneath the part.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 3.1 | The settings file, its example, and channels that expand nothing. |
| R2 | covered | 3.2 | A proposal with nothing configured, and the deadline's line. |
| R3 | covered | 3.3 | The merge held by `weforge-forge`, and the build that stops at its proposal. |
| R4 | covered | 3.4 | The stores published by the line alone. |
| R5 | covered | 3.5 | The skills' merge, the `autonomy` command and the Mayor's account of the table. |
