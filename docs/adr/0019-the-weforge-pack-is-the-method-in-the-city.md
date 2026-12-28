# 19. The WeForge pack is the Method in the city

Date: 2026-11-03

## Status

Proposed

Supersedes [ADR 0013](0013-weforge-method-installs-as-a-plugin-attached-through-managed-configuration.md) and amends ADRs [3](0003-weforge-method-is-a-methodology-distribution.md), [5](0005-each-methodology-is-a-self-contained-integration.md), [6](0006-harness-packages-are-separate-from-methodologies.md), [8](0008-weforge-practices-form-a-methodology-independent-package.md) and [18](0018-the-weforge-pack-is-founded-at-the-repository-s-root.md).

Amended 2026-11-09 by [ADR 0022](0022-the-weforge-pack-names-no-methodology-and-a-methodology-s-integration-is-a-pack-beside-it.md): the Method in the city is two packs, the WeForge pack and the Superpowers integration beside it, and the material it kept is retired.

Amended 2026-11-15 by [ADR 0031](0031-the-city-s-pin-follows-the-pack-by-an-order-and-never-names-a-pack-whose-programs-are-not-installed.md): the city's pin moves by an order, `weforge-pin`, to the pack's head once the installed programs are the head's, and never names a pack whose programs are not installed.

Amended 2026-12-23 by [ADR 0060](0060-the-weforge-pack-is-installed-with-the-factory-it-runs-on-and-a-city-imports-it-by-path.md): the factory holds the packs beside their programs, and a city of an installed factory imports them by path, with no entry in `packs.lock`.

Amended 2026-12-28 by [ADR 74](0074-no-release-is-planned-for-others-so-the-definition-builds-no-environment-to-install.md):
ADR 60 is superseded: no factory is installed, and a city follows the pack by
its pin.

## Context

[ADR 0018](0018-the-weforge-pack-is-founded-at-the-repository-s-root.md) founded
the WeForge pack at the repository's root and left the Method's directories
(the plugin, the loader, the harness packages and the installation check) to
serve sessions started by hand until adoption retired them. It amended none of
the earlier records and asked adoption to record the decisions that change
their responsibilities.

On 2026-11-03 the operator decided, in weforge-commons' `rust-shop` design
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), that WeForge's sessions start through the
city. The plugin is not installed on the new Babbie, so nothing starts a
session through it, and the pack already supplies what a city's sessions need:
formulas, an order, a command and the programs they call. weforge-commons ADR
0014 (`docs/adr/0014-weforge-writes-its-programs-in-rust.md` in
`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`) records that WeForge writes its programs
in Rust. Porting the Python loader, route and installation check would keep a
second distribution alive for a session start that no longer exists.

## Decision

The WeForge pack at the repository's root is the Method's distribution. A city
imports it as `weforge-method`, and Gas City exposes the pack's skills under
that import name, for example `weforge-method.ship`. Superpowers' skills come
from the city's own import, for example `superpowers.brainstorming`.

The pack's programs, `weforge-forge`, `weforge-bridge`, `weforge-merged-check`
and `weforge-move-parts`, are Rust binaries. The environment installs them from
this repository's flake package `weforge-method`, and the pack's order, command
and gate call them by name on `PATH`. The pack's skills are in `skills/`:
`ship`, `radicle`, `reshape` and `documentation`.

The Claude Code and Codex plugin, the marketplace, the loader and its route,
the harness packages with their worker skills, the installation check and every
Python file are retired. They are not ported. Nothing reads
`.weforge/method.toml` any more; the seed registration file
`.weforge/config.toml` stays.

The Superpowers integration is the pack beside the WeForge pack, at
`methodologies/superpowers/`, and the material it kept is retired
([ADR 0022](0022-the-weforge-pack-names-no-methodology-and-a-methodology-s-integration-is-a-pack-beside-it.md)).

## Consequences

The compatibility surface that [ADR 0002](0002-release-with-semantic-versioning.md)
makes consumers rely on is the pack: its import name, its commands, its
programs' contracts and its skills' names. The plugin's names, the route's
output and the installation check no longer belong to it.

Delivery is the flake's package. A merge to `main` reaches Babbie through
pentaxis93-nix-config's `weforge-method` input and a rebuild, and reaches a
city when its pin in `packs.lock` moves to a compatible commit, as
[the delivery procedure](../delivery.md) describes. weforge-method is public
and registered with seed.weforge.build.

`~/.config/weforge/workspace.toml`, which
[ADR 0012](0012-an-environment-configures-where-scratch-and-worktrees-go.md)
defines, has no reader in this repository now that the loader is gone. Whether
and how the pack reads it is left to a later change.

[ADR 0013](0013-weforge-method-installs-as-a-plugin-attached-through-managed-configuration.md)
is superseded. ADRs 3, 5, 6 and 8 are amended where they name the plugin or the
harness packages, and ADR 18 where it keeps the Method's directories for hand
sessions; each of those records says so in its status.
