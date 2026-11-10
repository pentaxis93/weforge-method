---
schema: gc.build.decomposition.v1
workflow:
  id: parking-recovery-integration-1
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
      hash: sha256:2cfe6358e93a85f117eb4f2ba3d061b727c7b8199d712433abc32a4ad71cce08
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

# weforge-method decomposition: the integration pack's park (parking-recovery, part 4)

## Summary

One part, `weforge-method: the Superpowers integration's park (parking-recovery)`, of 4 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`.

## Implementation Convoy

The part's convoy holds wm-f5ni.1, wm-f5ni.2, wm-f5ni.3, wm-f5ni.4, in that order.

## Work Items

| ID | Status | Bead | Work |
| --- | --- | --- | --- |
| R1 | covered | wm-f5ni.1 | The record's appended form and its tests. |
| R2 | covered | wm-f5ni.1 | The parking paragraph. |
| R3 | covered | wm-f5ni.1 | The item lane's three copies. |
| R4 | covered | wm-f5ni.2 | The task review's four copies. |
| R5 | covered | wm-f5ni.3 | The convoy review's three copies. |
| R6 | covered | wm-f5ni.4 | The README and the delivery pointer. |
