---
schema: gc.build.decomposition.v1
workflow:
  id: loop-in-city-wake-1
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
      hash: sha256:ba502cd7cd9d4f7e05fb763a87d41a16c91a489d270636f6df384cec49183bca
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

# weforge-method decomposition: the wake (loop-in-city, part 1)

## Summary

One part, `weforge-method: the wake (loop-in-city)`, of 5 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds wm-j3plw.1, wm-j3plw.2, wm-j3plw.3, wm-j3plw.4, wm-j3plw.5, in that order.

## Work Items

| ID | Status | Bead | Work |
| --- | --- | --- | --- |
| R1 | covered | wm-j3plw.1 | `weforge-wake`, its state, and `wake-crashed`. |
| R2 | covered | wm-j3plw.2 | `wake-closed`: a build's end, merged or failed. |
| R3 | covered | wm-j3plw.3 | `wake-sweep`: the waiting hand, the blocked step, the health check. |
| R4 | covered | wm-j3plw.1 | The three orders (Tasks 1.1 to 1.3). |
| R5 | covered | wm-j3plw.4 | The hand's sentence; the fragment's wake, charge and audit. |
| R6 | covered | wm-j3plw.5 | ADR 0024, the README, the roadmap and delivery. |
