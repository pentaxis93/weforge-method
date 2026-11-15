---
schema: gc.build.decomposition.v1
workflow:
  id: liaison-agent-2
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
      hash: sha256:f8dc1368746ad72dd3bfbf211264963371dd052004347ea0ff5d5215071b61ad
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

# weforge-method decomposition: the liaison (liaison-agent, part 2)

## Summary

One part, `weforge-method: the liaison (liaison-agent)`, of 8 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds its 8 tasks in plan order, made by the Mayor at the sling over the tasks this plan's session created beneath the part.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 2.1 | The liaison's agent, its prompt and its channel. |
| R2 | covered | 2.2 | The three skills. |
| R3 | covered | 2.3 | The Mayor's section on the liaison and its four sentences. |
| R4 | covered | 2.4 | First refusal in `escalate`. |
| R5 | covered | 2.5 | The liaison's button. |
| R6 | covered | 2.6 | The watchdog's bound. |
| R7 | covered | 2.1 | The liaison's agent, its prompt and its channel. |
| R8 | covered | 2.7 | The README, the roadmap and the delivery document. |
| R8 | covered | 2.8 | The record. |
