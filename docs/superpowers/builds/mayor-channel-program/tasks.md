---
schema: gc.build.decomposition.v1
workflow:
  id: mayor-channel-program-1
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
      hash: sha256:105158dd63c05bd426e1f6c8e4ab3ea43d6fb60b9008292cecb5fc0db00a3a08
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

# weforge-method decomposition: the program (mayor-channel, part 1a)

## Summary

One part, `weforge-method: the program (mayor-channel)`, of 5 tasks in order.

## Selected Downstream Formulas

`build-from-convoy` with its defaults, implementing each item with `do-work-item` under `drain_policy=separate`; each later item's worktree starts at its blocker's commit through the pack's `do-work`.

## Implementation Convoy

The part's convoy holds wm-lds.1, wm-lds.2, wm-lds.3, wm-lds.4, wm-lds.5, in that order.

## Work Items

| ID | Status | Bead | Work |
| --- | --- | --- | --- |
| R1 | covered | wm-lds.1 | `clock::Utc`. |
| R2 | covered | wm-lds.1 | `Proposal::from_tool` and `from_command`. |
| R3 | covered | wm-lds.1 | The schema and the rendering. |
| R4 | covered | wm-lds.2 | The store's calls for the bead. |
| R4 | covered | wm-lds.3 | `channel::send`: the bead, the pings, the record. |
| R5 | covered | wm-lds.3 | The carrier and `Healthchecks`. |
| R6 | covered | wm-lds.4 | `weforge-channel escalate` and its launcher. |
| R7 | covered | wm-lds.5 | `weforge-channel serve`. |
| R8 | covered | wm-lds.2 | `run_bounded` and `RealCity`. |
| R8 | covered | wm-lds.3 | `StubEndpoint` and `curl` in the flake. |
