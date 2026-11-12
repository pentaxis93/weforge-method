---
schema: gc.build.decomposition.v1
workflow:
  id: clean-close-5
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
      hash: sha256:fdbbaa8ac893581e0484d8f1a1e85c75684e3ec5a6f3875d26586896f8eb0455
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

# weforge-method decomposition: the callers (clean-close, part 5)

## Summary

One part, `weforge-method: the callers (clean-close)`, of 5 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds its 5 tasks in plan order, made by the Mayor at the sling over the tasks this plan's session created beneath the part.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 5.1 | `push` proposes the stacked worktree's last head. |
| R1 | covered | 5.2 | The merge step confirms; the pointers close the build. |
| R2 | covered | 5.2 | The merge step confirms; the pointers close the build. |
| R3 | covered | 5.3 | `ship`, the hand's prompt and the `radicle` skill. |
| R4 | covered | 5.4 | The fragment carries the closure. |
| R5 | covered | 5.5 | The help, the order's comment and the documents. |
| R6 | covered | 5.5 | The help, the order's comment and the documents. |
