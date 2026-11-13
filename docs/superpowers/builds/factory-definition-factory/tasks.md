---
schema: gc.build.decomposition.v1
workflow:
  id: factory-definition-1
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
      hash: sha256:d983f3f465565e0810090160bc8c90ddaecf0f4849de3ee7894012996e968d19
      ids: [R1, R2, R3, R4, R5, R6, R7, R8, R9, R10, R11, R12, R13, R14, R15, R16]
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
    - id: R9
      status: covered
    - id: R10
      status: covered
    - id: R11
      status: covered
    - id: R12
      status: covered
    - id: R13
      status: covered
    - id: R14
      status: covered
    - id: R15
      status: covered
    - id: R16
      status: covered
---

# weforge-method decomposition: the factory (factory-definition, part 1)

## Summary

One part, `weforge-method: the factory (factory-definition)`, of 16 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds its 16 tasks in plan order, made by the Mayor at the sling over the tasks made beneath the part.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 1.1 | Gas City, `bd` and Dolt pinned once in the flake. |
| R2 | covered | 1.2 | The tools, the harnesses and the wrappers. |
| R3 | covered | 1.3 | One version, read from `Cargo.toml`. |
| R4 | covered | 1.4 | The packs as an output, with Python bound. |
| R5 | covered | 1.5 | The settings file and its example. |
| R6 | covered | 1.6 | One state directory for each city. |
| R7 | covered | 1.7 | The Mayor in the pack, its prompt and its channel. |
| R8 | covered | 1.8 | WeForge's defaults and the template's two copies. |
| R9 | covered | 1.9 | What the template is free of. |
| R10 | covered | 1.10 | The doctor check of the copied remainder. |
| R11 | covered | 1.11 | The supervisor's unit, the account contract and the factory. |
| R12 | covered | 1.12 | The machine module and the VM check. |
| R13 | covered | 1.13 | `weforge-pin` re-aimed: the switch. |
| R14 | covered | 1.14 | The rollback, the route audit and `pin-level`, and capacity's pins. |
| R15 | covered | 1.15 | The fragment's seam and the factory in the pack's words. |
| R16 | covered | 1.16 | The README, the delivery document, the roadmap and the records. |
