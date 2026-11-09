---
schema: gc.build.decomposition.v1
workflow:
  id: parking-recovery-drill-1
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
      hash: sha256:3adc8c09c7335ac24ba3daff9c1dcc7c31cac9c49f1c139a3a9b62460a7aa543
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

# weforge-method decomposition: rust-shop's deferred review findings (parking-recovery, the drill's part)

## Summary

One part, `weforge-method: rust-shop's deferred review findings (parking-recovery drill)`, of 3 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds wm-d02i.1, wm-d02i.2, wm-d02i.3, in that order.

## Work Items

| ID | Status | Bead | Work |
| --- | --- | --- | --- |
| R1 | covered | wm-d02i.1 | The forge fails on a timeline entry that is not a string. |
| R2 | covered | wm-d02i.1 | DEL escaped as `\u007f`. |
| R3 | covered | wm-d02i.2 | The bridge streams its child's output; the `hq` comment. |
| R4 | covered | wm-d02i.3 | The package's tests off, its check on, `meta.mainProgram`. |
| R5 | covered | wm-d02i.3 | The four document fixes. |
