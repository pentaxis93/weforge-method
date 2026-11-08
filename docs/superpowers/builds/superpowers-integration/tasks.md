---
schema: gc.build.decomposition.v1
workflow:
  id: superpowers-integration-1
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
      hash: sha256:c840d932cd806cccb087ff941247ec4760a30ed01eac2644bd9798d564c696f0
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

# weforge-method decomposition: the neutral root and the Superpowers integration pack (superpowers-integration, parts 1 and 2)

## Summary

One part, `weforge-method: the neutral pack and the Superpowers integration (superpowers-integration)`, of 8 tasks in one chain.

## Selected Downstream Formulas

`build-from-convoy` with its defaults, implementing each item with `do-work` under `drain_policy=separate`; each later item's worktree starts at its blocker's commit through the pack's `do-work`.

## Implementation Convoy

The part's convoy holds wm-zvfe.1, wm-zvfe.2, wm-zvfe.3, wm-zvfe.4, wm-zvfe.5, wm-zvfe.6, wm-zvfe.7, wm-zvfe.8, in that order.

## Work Items

| ID | Status | Bead | Work |
| --- | --- | --- | --- |
| R1 | covered | wm-zvfe.1 | The root's `upstream.toml` and the digest tests. |
| R2 | covered | wm-zvfe.2 | The fragment's `--on <continuation>` and its sentence. |
| R3 | covered | wm-zvfe.3 | ADR 0022 and the amendment lines. |
| R4 | covered | wm-zvfe.4 | The root's documents. |
| R5 | covered | wm-zvfe.5 | The root's import removed; the integration pack, its record and the four copies. |
| R6 | covered | wm-zvfe.6 | `superpowers-build-from-convoy`. |
| R7 | covered | wm-zvfe.7 | `weforge-superpowers:formulas-win`. |
| R8 | covered | wm-zvfe.8 | `docs/upstream/` and the pointers. |
