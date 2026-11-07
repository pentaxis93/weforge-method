---
schema: gc.build.decomposition.v1
workflow:
  id: mayor-channel-senders-1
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
      hash: sha256:65e9494a1fde3624e1c0316aba9706b55d4f1c98ac4357356aaf79b91690caa3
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

# weforge-method decomposition: the senders and the record (mayor-channel, part 1c)

## Summary

One part, `weforge-method: the senders and the record (mayor-channel)`, of 3 tasks in order.

## Selected Downstream Formulas

`build-from-convoy` with its defaults, implementing each item with `do-work-item` under `drain_policy=separate`; each later item's worktree starts at its blocker's commit through the pack's `do-work`.

## Implementation Convoy

The part's convoy holds (Task 1c.1), (Task 1c.2), (Task 1c.3), in that order.

## Work Items

| ID | Status | Bead | Work |
| --- | --- | --- | --- |
| R1 | covered | (Task 1c.1) | The bridge's outcome and exit status. |
| R2 | covered | (Task 1c.1) | The fingerprint, the third-run mail, the refusal to the Mayor. |
| R3 | covered | (Task 1c.2) | The three prompts. |
| R4 | covered | (Task 1c.2) | The Mayor's fragment. |
| R5 | covered | (Task 1c.3) | ADR 0021, ADR 0020 and the documents. |
