---
schema: gc.build.decomposition.v1
workflow:
  id: loop-in-city-mayor-1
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
      hash: sha256:1e822aca548cfdef4ace960545e97217e810420db605121fe35d877357a5f927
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

# weforge-method decomposition: derive, publish's evidence, the fragment and the record (loop-in-city, part 5)

## Summary

One part, `weforge-method: derive, publish's evidence, the fragment and the record (loop-in-city)`, of 5 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds wm-yte2p.1, wm-yte2p.2, wm-yte2p.3, wm-yte2p.4, wm-yte2p.5, in that order.

## Work Items

| ID | Status | Bead | Work |
| --- | --- | --- | --- |
| R1 | covered | wm-yte2p.1 | `derive` reads a plan's part and renders the three files. |
| R2 | covered | wm-yte2p.2 | `gc weforge-method derive` makes the part and runs upstream's script. |
| R3 | covered | wm-yte2p.3 | Publish's evidence step, its check and the evidence commit. |
| R4 | covered | wm-yte2p.4 | The fragment re-poured; the radicle skill's two sentences. |
| R5 | covered | wm-yte2p.5 | ADR 0025, ADR 0022's amendment, the README, the roadmap and delivery. |
