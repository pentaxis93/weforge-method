# 34. The pack carries a patch series against Gas City and builds every install's gc from it

Date: 2026-11-21

## Status

Proposed

Amended by [ADR 0036](0036-the-pack-carries-a-pinned-gas-city-main-line-beside-the-release-line-the-city-runs.md),
which adds a pinned main line alongside the release line the city runs, and
makes moving the city to main, and the weekly rebases that follow, the
operator's choice.

It supersedes and amends no record. It applies weforge-commons ADR 0025
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), which puts Gas City in the pinned set
of the definition that every install and every city takes. ADR 0025 is itself
Proposed, and passes by lazy consensus under weforge-commons ADR 0016, so this
decision rests on a proposal and not yet on an accepted record. If ADR 0025 is
withdrawn, this decision goes to weforge-commons as a proposal of its own,
because it binds every install and not this repository alone.

## Context

Gas City is not in nixpkgs, and the machines of WeForge run one build of it.
`nix/gascity.nix` already builds `gc` from the source of Gas City's v1.5.1 with
one upstream fix applied, #7497, which keeps expanded latches out of worker
claims and demand and which no release carries. The flake exports that build
and the pack's check names its version.

The change `city-performance` found causes in Gas City's own code for the
city being limited by its machine. Its fixes are changes to Gas City, and
upstream may take some of them and not others. They have to reach a first
user's install and the reference machine in the same `gc` that Babbie runs, and
they have to be kept when Gas City releases a new version.

The operator decided on 2026-11-20 that the pack carries Gas City's fixes as
patches against the release it builds, rather than as a fork or as fixes
awaiting upstream. A fork is a repository to keep current and to deliver;
a series of patches is files in this repository that its own flake builds, that
retire one at a time as releases carry them, and that are listed in one place.

## Decision

The pack carries a patch series against Gas City and builds every install's
`gc` from it.

- The series is the patches of `nix/gascity-series.txt`, one name a line, in the
  order they apply. Each is the file `nix/gascity-<name>.patch`, in the form of
  `git format-patch`, with its reason as its commit message. The first is
  `7497`.
- `nix/gascity.nix` reads that list for its patches and for the version `gc`
  reports, the release and the names of the series joined by dots. So the order
  and the version have one source.
- The routine `nix/gascity-series.sh` applies the series to a checkout of the
  release's tag, runs Gas City's whole suite there against the baseline of
  tests that already fail
  (`nix/gascity-test-baseline.txt`) and regenerates the patch files from the
  checkout. A patch is developed and rebased in that checkout, never by
  editing its file.
- The build returns to a release's own only once every patch in the series has
  retired. The departures ledger lists each patch with what retires it.
- A fork is revisited at the series' first rebase onto a new upstream release,
  judged by what that rebase costs.

## Consequences

A patch of the series retires alone, when a release carries its fix. Upstream
taking a fix is the wanted end of every patch, so the series is not a fork's
head start.

The pack's flake exports the Go that builds `gc`, so that the routine and the
build use the same one. Gas City's suite runs in the routine's checkout and not
in the build, because about fifty of the tests of `cmd/gc` fail in the build's
sandbox; a patch's own tests join the build's subset.

Every install's `gc` is built by the pack from the release's source. A change to
the series is a change to the pack, and its delivery to a machine is a deploy of
the patched `gc`.
