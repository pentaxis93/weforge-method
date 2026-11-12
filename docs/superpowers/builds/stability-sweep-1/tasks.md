---
schema: gc.build.decomposition.v1
workflow:
  id: stability-sweep-1-1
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
      hash: sha256:befd42c063138b35c820b4febcde02d28d3c593b7f0f18238daa97d87a2050e4
      ids: [R1, R2, R3]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
    - id: R3
      status: covered
---

# weforge-method decomposition: the watchdog, the wake and the hubs (stability-sweep-1, part 1)

## Summary

One part, `weforge-method: the watchdog, the wake and the hubs (stability-sweep-1)`, of 3 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds its three tasks in plan order, named by the Mayor when it makes them at the plan's approval.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 1.1 | The watchdog's reads 45 s, its run 210 s, its order 4 minutes; its last lines kept. |
| R2 | covered | 1.2 | The wake's sweep lists each scope once. |
| R3 | covered | 1.3 | The bridge owns its hubs' maintenance, one run at a time under a stable lock, and fails a scope whose hub names a missing object. |
