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
      hash: sha256:defd0d72b9a05ab29761f95b0267bccef3c8a520f53eab913c3913dddfa9a5ea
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

The part's convoy holds TASK1, TASK2, TASK3, TASK4, TASK5, in that order.

## Work Items

| ID | Status | Bead | Work |
| --- | --- | --- | --- |
| R1 | covered | TASK1 | `derive` reads a plan's part and renders the three files. |
| R2 | covered | TASK2 | `gc weforge-method derive` makes the part and runs upstream's script. |
| R3 | covered | TASK3 | Publish's evidence step, its check and the evidence commit. |
| R4 | covered | TASK4 | The fragment re-poured; the radicle skill's two sentences. |
| R5 | covered | TASK5 | ADR 0025, ADR 0022's amendment, the README, the roadmap and delivery. |
