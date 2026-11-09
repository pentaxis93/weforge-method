---
schema: gc.build.decomposition.v1
workflow:
  id: parking-recovery-1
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
      hash: sha256:1542213539d4e5b1471b7ab3ac12d2f39b3d859aeb82829cdb83695878c33509
      ids: [R1, R2, R3, R4, R5, R6, R7]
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
---

# weforge-method decomposition: the neutral pack (parking-recovery, part 3)

## Summary

One part, `weforge-method: the neutral pack's parking and recovery (parking-recovery)`, of 5 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds wm-gg7s.1, wm-gg7s.2, wm-gg7s.3, wm-gg7s.4, wm-gg7s.5, in that order.

## Work Items

| ID | Status | Bead | Work |
| --- | --- | --- | --- |
| R1 | covered | wm-gg7s.1 | Propose takes each item's commits from its worktree record. |
| R2 | covered | wm-gg7s.1 | The publish helper parks and resumes. |
| R3 | covered | wm-gg7s.2 | The stacked retry keeps parked work at a ref and starts from the base. |
| R4 | covered | wm-gg7s.2 | The `prepare-review` hold on a failed drain. |
| R5 | covered | wm-gg7s.3 | `weforge-stop` and its command. |
| R6 | covered | wm-gg7s.4 | The bridge without reclaim; the fragment's rules. |
| R7 | covered | wm-gg7s.5 | ADR 0023, ADR 0020, the README and delivery. |
