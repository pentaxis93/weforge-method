A rig's own imports are a higher formula layer than the city's packs, and a
rig's `gc` import, the gascity roles pack, carries the gascity pack's formulas
with it. A rig that does not import the WeForge pack beside `gc` therefore runs
the gascity pack's publish helper and `do-work` instead of the pack's, and its
delivery never reaches the forge contract. Add `[rigs.imports.weforge-method]`
to each rig in `city.toml` and `[defaults.rig.imports.weforge-method]` for rigs
added later, then run `gc import install`; `docs/delivery.md` explains the
order and how it was proved.
