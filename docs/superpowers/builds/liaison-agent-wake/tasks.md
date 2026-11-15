---
schema: gc.build.decomposition.v1
workflow:
  id: liaison-agent-1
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
      hash: sha256:9d46c0404ed613fa117efbb91ac19ce500fc643d850226b4ee2698f94126ec22
      ids: [R1, R2]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
---

# weforge-method decomposition: the wake (liaison-agent, part 1)

## Summary

One part, `weforge-method: the wake (liaison-agent)`, of 1 task.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds its 1 task in plan order, made by the Mayor at the sling over the tasks this plan's session created beneath the part.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 1.1 | The owed turn in the wake's sweep. |
| R2 | covered | 1.1 | The owed turn in the wake's sweep. |
