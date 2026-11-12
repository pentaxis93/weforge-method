---
schema: gc.build.decomposition.v1
workflow:
  id: city-capacity-5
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
      hash: sha256:393bb97425bb9578d001e99603a01008bcc37915a2c4f4e2877e4d61ff75ade2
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

# weforge-method decomposition: the fragment (city-capacity, part 5)

## Summary

One part, `weforge-method: the fragment (city-capacity)`, of 3 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds its 3 tasks in plan order, made by the Mayor at the sling over the tasks this plan's session created beneath the part.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 5.1 | The Capacity section and the briefing's card. |
| R2 | covered | 5.1 | The Capacity section and the briefing's card. |
| R3 | covered | 5.2 | Standing proofs, and a change opened at its brief. |
| R4 | covered | 5.2 | Standing proofs, and a change opened at its brief. |
| R5 | covered | 5.3 | The hand's prompt on its phase bead. |
