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
      hash: sha256:d569de0a5c78d7193b4bb2ce9c5e4cf82d56df75f05f4f4f55bc294ddbb760a1
      ids: [R1, R2, R3, R4]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
    - id: R3
      status: covered
    - id: R4
      status: covered
---

# weforge-method decomposition: the flake (factory-definition, part 1)

## Summary

One part, `weforge-method: the flake (factory-definition)`, of 4 tasks in one chain.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds its 4 tasks in plan order, made by the Mayor at the sling over the tasks made beneath the part.

## Work Items

| ID | Status | Task | Work |
| --- | --- | --- | --- |
| R1 | covered | 1.1 | Gas City, `bd` and Dolt pinned once in the flake. |
| R2 | covered | 1.2 | The tools, the harnesses and the wrappers. |
| R3 | covered | 1.3 | One version, read from `Cargo.toml`. |
| R4 | covered | 1.4 | The packs as an output, with Python bound. |
