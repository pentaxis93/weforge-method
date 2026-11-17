A rig's own imports are a higher formula layer than the city's packs, and a
rig's formula layers run in the sorted order of their binding names, a later
layer winning. A rig that does not import the Superpowers integration, bound as
`weforge-superpowers`, therefore compiles Superpowers' formulas with upstream's
check paths, `.gc/scripts/checks/`, a directory that only a copy installed in
the rig fills and that importing the pack does not provide, and cannot resolve
`superpowers-build-from-convoy` at all. The check reads, in every rig, the
compiled `superpowers-development`, `superpowers-development-item`,
`superpowers-code-review` and `superpowers-task-review`, and requires each
`gc.check_path` to run through the gascity pack's `assets/scripts/checks/`; it
also requires the continuation to resolve. Add
`[rigs.imports.weforge-superpowers]` to each rig in `city.toml` and
`[defaults.rig.imports.weforge-superpowers]` for rigs added later, beside `gc`,
`superpowers` and `weforge-method`, then run `gc import install`;
`docs/delivery.md` explains the order.
