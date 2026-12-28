# 18. The WeForge pack is founded at the repository's root

Date: 2026-11-01

## Status

Proposed

Amended 2026-11-03 by [ADR 0019](0019-the-weforge-pack-is-the-method-in-the-city.md): the hand-session directories (the plugin, the loader, the harness packages and the installation check) are retired.

Amended 2026-11-09 by [ADR 0022](0022-the-weforge-pack-names-no-methodology-and-a-methodology-s-integration-is-a-pack-beside-it.md): the pack's import surface is none and its `do-work` copy is pinned by its own record; the unlisted pointer and the proposals to upstream are documented under `docs/upstream/`.

Amended 2026-12-28 by [ADR 74](0074-no-release-is-planned-for-others-so-the-definition-builds-no-environment-to-install.md):
no release is planned for others to install, so no release bundles the pack
and no compatibility surface is declared for others.

## Context

WeForge Method connects upstream methodologies to WeForge's harnesses, forge
and delivery. Gas City runs that work as a graph of formula steps, supplied
by packs that a city imports. Its `superpowers` pack supplies the methodology,
but its inherited publishing path assumes GitHub. WeForge needs delivery on
Radicle and the commands and orders that operate a city working the WeForge
way.

The `gascity-pilot` design in weforge-commons
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`,
`docs/superpowers/specs/2026-11-01-gascity-pilot-design.md`) adopted the
WeForge pack on 2026-11-01 as the Method's successor in Gas City. The pilot
starts with the functions it uses; completing the replacement belongs to
adoption, informed by the pilot's findings.

Building these functions in the city's own pack and extracting them later
would tie reusable methodology to one city and postpone working out its pack
boundary. A pack directory inside the city's repository has the same ownership
problem when another city needs it. A separate repository would give the pack
a new home even though it is to replace the Method. Founding it here keeps
that home and lets the pack grow beside the directories that still serve
sessions started by hand.

## Decision

The WeForge pack is a reusable Gas City methodology pack at the root of the
weforge-method repository. A city working the WeForge way imports it; the
city's own root pack holds that city's configuration and imports. The WeForge
pack's `pack.toml` sits beside `loader/`, `methodologies/`, `weforge/` and
`harnesses/`, which the pilot leaves unchanged. Its assets, formulas, orders
and commands use Gas City's pack directories without colliding with those
of the Method.

The manifest's `[pack] name` and a city's import binding are both
`weforge-method`, matching the repository's name. Commands are invoked as
`gc weforge-method <words>`; the pilot's migration command is
`gc weforge-method move-parts`.

The pack imports gascity-packs' `superpowers` pack at a commit pinned in
`pack.toml`, inheriting its gascity dependency. A city imports a committed
checkout of this repository with a `file://` source and
`version = "sha:<commit>"`, and Gas City records the resolved pin in
`packs.lock`. A local source still requires a version: checkout edits take
effect only after committing them and updating the pin.

Customization of the inherited workflow uses the gascity pack's stable
override points for the `publish` helper's steps and
`assets/workflows/publish/preflight.md`. Two pointer prompts reach that helper:
one at `build-base`'s publish step, a listed override contract, and one at
`build-from-review-base`'s publish step, which upstream does not list as stable.
The pack keeps both because upstream's publish stages do not reach the
`publish` helper. When publication does not end in a confirmed merge, a
pointer closes its own step failed and mails `human` once, since Gas City's
finalizer takes a workflow's outcome from that step's close. The unlisted pointer is a pilot exception to the stable
override boundary, to be raised with upstream. The helper retains its inputs,
step identities and output contracts while proposing and merging through the
forge contract. Review and merge remain visible in the graph; the merge
step's executable check requires a confirmed merge. The pack also overrides
`do-work`'s `prepare-worktree`, a stable advanced step, with a copy of the
formula whose only change is that step's prompt. Upstream's separate drains
base every task on the default branch, so a task blocked on another task of
its convoy would lack its blocker's commit; the pack's step starts it from
that commit instead. The pilot does not
replace the other methodology stages or run the Method's ship inside a step.

A rig's own imports are a higher formula layer than the city's packs, and a
rig's `gc` import, the gascity roles pack, imports the gascity pack, so in a
rig gascity's formulas outrank the pack's unless the rig imports the pack too.
A city therefore imports the pack at rig scope beside `gc` as well as at city
scope. Gas City 1.5.1's source (`internal/config/pack.go`,
`ComputeFormulaLayers`; `internal/formula/parser.go`, `winningAssetPath`) and
a scratch city on 2026-11-05 established this; neither Gas City's nor the
gascity pack's documents state it.

Every forge operation goes through the `weforge-forge` command, which the
environment installs from this repository's flake. Its neutral verbs
separate the publishing steps and bridge from a forge's commands, with
Radicle as the first adapter. The bridge runs as an order, and moving parts
runs as a pack command. The pack's tests run through `cargo test`, which the
repository's flake runs as a check.

## Consequences

The pack is available to any city working the WeForge way without taking that
city's configuration with it. A second forge can be supplied behind the forge
contract. Upstream workflow changes are assessed against the stable override
interface and the unlisted publish pointer, which needs reassessment at each
pin update; the copied `do-work` formula is compared with upstream's and
brought into step at each pin update too. The layer order a rig gives its
imports is undocumented upstream and is re-checked at each pin update of Gas
City or the gascity packs, as `docs/delivery.md` says; the pack's doctor check
`formulas-win` reports a rig that resolves the gascity pack's publish helper.
The other stage prompts remain upstream's.

The Method's directories continue serving hand sessions until adoption
retires them. [ADR 0003](0003-weforge-method-is-a-methodology-distribution.md)
through [ADR 0008](0008-weforge-practices-form-a-methodology-independent-package.md)
continue to describe that distribution: upstream dependencies, integrations,
harness packages, capability tiers and the independent WeForge practices.
[ADR 0013](0013-weforge-method-installs-as-a-plugin-attached-through-managed-configuration.md)
continues to govern its plugin installation. This record adds the pack's
boundary and import surface; it amends none of those records. Adoption must
record the decisions that change their responsibilities or retire them.

The pack ships with this repository, so a release includes it alongside the
Method's existing packages under
[ADR 0002](0002-release-with-semantic-versioning.md). Its import name, command
invocations and behavioral contracts become part of the compatibility surface
consumers rely on. A city chooses when to take a new commit by updating its
pin; releasing or editing the checkout alone does not update the city's
cached pack. The repository check covers the pack together with the existing
distribution.
