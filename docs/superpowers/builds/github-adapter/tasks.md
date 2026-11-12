---
schema: gc.build.decomposition.v1
workflow:
  id: github-adapter-1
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
      hash: sha256:a3ec0d9d683a01ad773b99276ede2142b8fee00ed65cdc24d75d10928ec989fc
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

# weforge-method decomposition: the GitHub adapter (github-adapter, part 4)

## Summary

One part, `weforge-method: the GitHub adapter (github-adapter)`, of 7 tasks in one chain, the arc `gascity-adoption`'s proof run.

## Selected Downstream Formulas

`superpowers-build-from-convoy` with its defaults, implementing each item with `superpowers-development` under `drain_policy=separate`, its code review `superpowers-code-review` and its finalize routed to `superpowers.finisher`; each later item's worktree starts at its blocker's commit through the WeForge pack's `do-work`, which `superpowers-development` extends.

## Implementation Convoy

The part's convoy holds wm-o1l1a.1, wm-o1l1a.2, wm-o1l1a.3, wm-o1l1a.4, wm-o1l1a.5, wm-o1l1a.6, wm-o1l1a.7, in that order.

## Work Items

| ID | Status | Bead | Work |
| --- | --- | --- | --- |
| R1 | covered | wm-o1l1a.1 | The forge read from the project's file, the adapters behind one seam. |
| R2 | covered | wm-o1l1a.2 | The GitHub adapter's repository, credential, `default-branch` and `push-ref`. |
| R3 | covered | wm-o1l1a.3 | `propose` and `state`, with `ci` and the wait. |
| R4 | covered | wm-o1l1a.4 | `merge` and `delete`. |
| R5 | covered | wm-o1l1a.5 | `review` and `reviews` on both adapters. |
| R6 | covered | wm-o1l1a.6 | The callers: publish, `ship`, the forge skill, the `radicle` skill, the fragment, the hand's prompt. |
| R7 | covered | wm-o1l1a.7 | The documents, the record and the test that there is one path. |
