---
schema: gc.build.decomposition.v1
workflow:
  id: loop-in-city-wake-drill-1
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
      hash: sha256:65174e7608fe42ab5837432269c77ed51e576cf0300bd49ef424f2f9c9f976f8
      ids: [R1]
  coverage:
    - id: R1
      status: covered
---

# weforge-method decomposition: the wake's drill (loop-in-city, stage one)

## Summary

One part, `weforge-method: the wake's drill (loop-in-city)`, of 1 task.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing its item with `superpowers-development` under `drain_policy=separate`, whose first step is the WeForge pack's stacked `prepare-worktree`.

## Implementation Convoy

The part's convoy holds wm-pljn7.1.

## Work Items

| ID | Status | Bead | Work |
| --- | --- | --- | --- |
| R1 | covered | wm-pljn7.1 | Leave the repository as it is. |
