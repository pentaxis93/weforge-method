# 73. No release is planned for others, so the definition builds no environment to install

Date: 2026-12-28

## Status

Proposed

Supersedes ADRs [57](0057-the-machine-module-declares-a-machine-s-one-city-and-writes-in-its-account-only-what-is-absent.md)
and [60](0060-the-weforge-pack-is-installed-with-the-factory-it-runs-on-and-a-city-imports-it-by-path.md).

Amends ADRs [2](0002-release-with-semantic-versioning.md),
[28](0028-a-person-s-own-pack-is-served-at-named-templates-and-strategy-hooks-and-the-factory-interprets-none-of-it.md),
[61](0061-a-city-s-integrations-and-its-autonomy-are-set-in-its-own-settings-file-and-the-program-that-performs-an-act-holds-its-cautious-default.md)
and [71](0071-the-factory-has-no-installer-and-no-city-template.md).

It carries out, for this repository, weforge-commons
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), its ADR 0059.

## Context

[ADR 60](0060-the-weforge-pack-is-installed-with-the-factory-it-runs-on-and-a-city-imports-it-by-path.md)
had the flake build one environment that an account installs as a profile, and
[ADR 57](0057-the-machine-module-declares-a-machine-s-one-city-and-writes-in-its-account-only-what-is-absent.md)
a machine module that gives an account that profile.
[ADR 71](0071-the-factory-has-no-installer-and-no-city-template.md) took the
installer's last parts out and kept both.

On 2026-12-27 the operator decided that releases of the factory that others
install are no longer planned, and that what stands only for them comes out.
Their reason: the installer goes because the city is private, and that reason
covers releases for others too.

WeForge's city installs no profile and imports no module. It follows the pack by
its pin
([ADR 31](0031-the-city-s-pin-follows-the-pack-by-an-order-and-never-names-a-pack-whose-programs-are-not-installed.md))
and takes the programs, Gas City, `bd` and Dolt from the flake's packages
through its machine's configuration. Keeping the environment against a later use
was rejected: every change to the pack and its programs carried it, its checks
and its texts, and the repository's history keeps it.

## Decision

The flake builds the packs' programs and the tools a machine takes by name. It
builds no environment that holds them as one, no combined tree of packs and no
machine module, and nothing states what an install places outside the Nix
store.

The `gc` of the flake's tools keeps handing an account's own supervisor to the
user unit `weforge-factory.service`, because a machine that declares that unit
runs on it. The repository ships no unit.

A city follows the pack by its pin, as
[ADR 19](0019-the-weforge-pack-is-the-method-in-the-city.md) has it.

A version, where one is marked, is marked as
[ADR 2](0002-release-with-semantic-versioning.md) says. No public API is
declared for a release to others, no changelog is kept for one and no consumer
follows a version line: WeForge's city takes each merge to `main`.

The names at which a person's own pack is served keep their meaning, because a
pack is written against them; no version number speaks of them.

The autonomy settings, their cautious defaults and the programs that hold them
stand for WeForge's own city: a city with no line turned on, such as a scratch
city made to try a change, merges nothing, publishes no store and passes
nothing at silence. The example of the settings file is
`factory/weforge.example.toml` in this repository.

## Consequences

The check of the installed layout, the one that started each shipped check
under that layout's search path, the machine module's two checks and the check
that upstream's packs run with no Python on the search path go with what they
checked. No check of this repository now starts a shipped check script under a
bare search path.

Releasing to others again starts from a decision that reverses weforge-commons'
ADR 0059, and brings its own record.
