---
schema: gc.build.decomposition.v1
workflow:
  id: clean-close-1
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
      hash: sha256:2764fed356d6502b3b6c31f22d0fbad28769a7b705c4d1922ea63b1f006d9494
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

# weforge-method decomposition: the programs (clean-close, part 1)

## Summary

One part, `weforge-method: the programs (clean-close)`, of 8 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds its 8 tasks in plan order, made by the Mayor at the sling over the tasks this plan's session created beneath the part.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 1.1 | `delete-ref` and `branches` on the Radicle adapter, and the forge's help. |
| R2 | covered | 1.1 | `delete-ref` and `branches` on the Radicle adapter, and the forge's help. |
| R2 | covered | 1.2 | Every program prints the commit it was built from. |
| R3 | covered | 1.3 | The litter, and `hand` taking a directory of litter as absent. |
| R4 | covered | 1.4 | `weforge-close hand`, its command and its help. |
| R5 | covered | 1.5 | `weforge-close build`. |
| R6 | covered | 1.6 | `weforge-close sweep` and the `left-behind` check. |
| R7 | covered | 1.7 | `weforge-pin`, the `pin` order, its command and the `pin-level` check. |
| R8 | covered | 1.8 | The two records. |
