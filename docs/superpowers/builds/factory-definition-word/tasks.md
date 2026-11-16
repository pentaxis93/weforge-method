---
schema: gc.build.decomposition.v1
workflow:
  id: factory-definition-6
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
      hash: sha256:9827c2c2e83bc79f6875d8b46d0aabbf585203e592bb6483c1e5824e3e90f6ea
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

# weforge-method decomposition: the word, the loop and the documents (factory-definition, part 6)

## Summary

One part, `weforge-method: the word, the loop and the documents (factory-definition)`, of 5 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds its 5 tasks in plan order, made by the Mayor at the sling over the tasks made beneath the part.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 6.1 | The skill `weforge-method.loop`, and the prompts that cite it. |
| R2 | covered | 6.2 | The cuts, and what a released factory does said as it does it. |
| R3 | covered | 6.3 | The word. |
| R4 | covered | 6.4 | What the product is free of. |
| R5 | covered | 6.5 | The README, the delivery document, the roadmap and the records. |
