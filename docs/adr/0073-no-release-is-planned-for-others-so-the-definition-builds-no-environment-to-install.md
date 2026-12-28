# 73. No release is planned for others, so the definition builds no environment to install

Date: 2026-12-28

## Status

Proposed

Supersedes ADRs [57](0057-the-machine-module-declares-a-machine-s-one-city-and-writes-in-its-account-only-what-is-absent.md)
and [60](0060-the-weforge-pack-is-installed-with-the-factory-it-runs-on-and-a-city-imports-it-by-path.md).

Amends ADRs [2](0002-release-with-semantic-versioning.md),
[3](0003-weforge-method-is-a-methodology-distribution.md),
[18](0018-the-weforge-pack-is-founded-at-the-repository-s-root.md),
[19](0019-the-weforge-pack-is-the-method-in-the-city.md),
[28](0028-a-person-s-own-pack-is-served-at-named-templates-and-strategy-hooks-and-the-factory-interprets-none-of-it.md),
[61](0061-a-city-s-integrations-and-its-autonomy-are-set-in-its-own-settings-file-and-the-program-that-performs-an-act-holds-its-cautious-default.md)
and [71](0071-the-factory-has-no-installer-and-no-city-template.md).

It carries out, for this repository, weforge-commons
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), its ADR 0059.

## Context

On 2026-12-27 the operator decided that releases of the factory that others
install are no longer planned, and that what stands only for them comes out,
because the city is private.

[ADR 60](0060-the-weforge-pack-is-installed-with-the-factory-it-runs-on-and-a-city-imports-it-by-path.md)
had the flake build one environment that an account installs, and
[ADR 57](0057-the-machine-module-declares-a-machine-s-one-city-and-writes-in-its-account-only-what-is-absent.md)
a machine module that gives an account that environment. WeForge's city takes
neither.

## Decision

The flake builds the packs' programs and the tools a machine takes by name. It
builds no environment that holds them as one, no combined tree of packs and no
machine module.

WeForge's city takes the programs and the tools through its machine's
configuration, and follows the pack by its pin, as
[ADR 19](0019-the-weforge-pack-is-the-method-in-the-city.md) has it.

## Consequences

Keeping the environment against a later use was rejected: every change to the
pack and its programs carried it, and the repository's history keeps it.
