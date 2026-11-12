---
schema: gc.build.decomposition.v1
workflow:
  id: city-capacity-1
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
      hash: sha256:280327a1e16894d81d143cf075b0d83eeb9032164238422bc61fbdee475eec35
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

# weforge-method decomposition: the program (city-capacity, part 1)

## Summary

One part, `weforge-method: the program (city-capacity)`, of 8 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds its 8 tasks in plan order, made by the Mayor at the sling over the tasks this plan's session created beneath the part.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 1.1 | The table, the directory and the readings file. |
| R2 | covered | 1.2 | The readers, `meter` and the `capacity-meter` order. |
| R3 | covered | 1.3 | The burn. |
| R4 | covered | 1.4 | The pipeline, the lines' progress and the limits. |
| R5 | covered | 1.5 | `route`, the routes file and the proofs, with its command. |
| R6 | covered | 1.6 | `card`, its command and its help. |
| R7 | covered | 1.7 | `models` and the `models-current` check. |
| R8 | covered | 1.8 | The two records, the README and the roadmap. |
