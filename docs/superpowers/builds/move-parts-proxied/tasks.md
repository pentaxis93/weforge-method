---
schema: gc.build.decomposition.v1
workflow:
  id: move-parts-proxied-1
  formula: build-from-convoy
methodology:
  pack: weforge
  name: WeForge Method
producer:
  formula: mayor
  stage: decompose
  attempt: 1
status: approved
trace:
  upstream:
    - path: requirements.md
      hash: sha256:a31b6f0d61047f047205fdc2c80934a23680012176e082d5fc9a35cdc2bfd059
      ids: [R1, R2, R3]
  coverage:
    - id: R1
      status: covered
    - id: R2
      status: covered
    - id: R3
      status: covered
---

# weforge-method decomposition: move-parts reads proxied stores

## Summary

One part, `weforge-method: move-parts reads proxied stores`, of one task.

## Selected Downstream Formulas

`build-from-convoy` with its defaults, implementing the item with `do-work-item` under `drain_policy=separate`.

## Implementation Convoy

The part's convoy holds wm-e5e.1.

## Work Items

| ID | Status | Bead | Work |
| --- | --- | --- | --- |
| R1 | covered | wm-e5e.1 | Fall back to a plain listing in `Store::all` on `proxy.readonly.unsupported`, with shim-based tests and a help sentence. |
| R2 | covered | wm-e5e.1 | Keep every other listing failure an error and the read-only listing where the store allows it. |
| R3 | covered | wm-e5e.1 | Say so in `commands/move-parts/help.md`. |
