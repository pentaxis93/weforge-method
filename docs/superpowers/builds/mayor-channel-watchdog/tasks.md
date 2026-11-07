---
schema: gc.build.decomposition.v1
workflow:
  id: mayor-channel-watchdog-1
  formula: build-from-convoy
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
      hash: sha256:966c81acbf5ec7797627438aeb37d23c549b7170955309dd1645a2b836b683f6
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

# weforge-method decomposition: the watchdog (mayor-channel, part 1b)

## Summary

One part, `weforge-method: the watchdog (mayor-channel)`, of 3 tasks in order.

## Selected Downstream Formulas

`build-from-convoy` with its defaults, implementing each item with `do-work-item` under `drain_policy=separate`; each later item's worktree starts at its blocker's commit through the pack's `do-work`.

## Implementation Convoy

The part's convoy holds (Task 1b.1), (Task 1b.2), (Task 1b.3), in that order.

## Work Items

| ID | Status | Bead | Work |
| --- | --- | --- | --- |
| R1 | covered | (Task 1b.1) | The order's manifest and its test. |
| R2 | covered | (Task 1b.1) | Conditions 1, 2 and 4 (1b.2 adds condition 1's third clause). |
| R3 | covered | (Task 1b.1) | The dead-man's ping and the exit status. |
| R2 | covered | (Task 1b.3) | Condition 1's third clause. |
| R4 | covered | (Task 1b.2) | Reports of the operator's comments and closes. |
| R5 | covered | (Task 1b.2) | Delivery of a proposal whose ping failed. |
| R5 | covered | (Task 1b.3) | Reminders, the hold and the pass. |
| R6 | covered | (Task 1b.2) | The carrier's `clear` between proposals. |
