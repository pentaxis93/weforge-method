# 42. The pack builds bd from its pinned tag with backports of upstream's later fixes

Date: 2026-12-12

## Status

Proposed

This applies to bd what [ADR 0034](0034-the-pack-carries-a-patch-series-against-gas-city-and-builds-every-install-s-gc-from-it.md)
decided for Gas City. It keeps weforge-commons ADR 0012
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), which pins bd and Dolt to the releases
every machine that syncs the planning store runs.

## Context

Until this change the pack installed bd's own release binary, verified by its
published SHA-256. Babbie's city store showed that binary's cost: every bd
open of a current store asked INFORMATION_SCHEMA eight times whether a table
exists and once whether a column does, and Dolt answers those questions by
walking the catalog of every database on the server. At about 300 opens a
minute the probes held 63% of the city store's active statements and about 60%
of its connection time.

Upstream had already fixed the probes, in #7592 and #7596, but only in bd 1.4.0.
That release brings migrations of its own. bd refuses a database that a newer
bd has migrated, so moving one machine's bd moves every machine that syncs
the planning store (weforge-commons ADR 0012), and the store-efficiency change
had no such move to make. Waiting for the pin's next move would have left the
cost in place until then. A fork of bd would mean a repository to keep for two
patches. The two fixes apply to 1.3.2's tag with conflicts only of context, and
they change how an open asks its questions, not the schema it writes.

## Decision

The pack builds bd from the tag of the release the pin names, with the patches
of `nix/beads.nix`'s series applied in order. Each patch is the file
`nix/beads-<name>.patch`, in the form of `git format-patch`. It is upstream's
change as merged, backported to the tag, and its commit message says what the
backport changed. The build is the release's own build: cgo on, the pure-Go
regex engine (the `gms_pure_go` tag), version stamped as the release. The
build's check runs the series' tests that need no running Dolt server: the
schema package whole and the open path's case by name. Upstream's cases against
a running server start it in a container, which the build's sandbox cannot, so
they run outside it with a container runtime before a patch is carried.

A patch carried here changes no schema and writes nothing a store's other
readers would have to know. Only a fix already merged upstream is carried, so
the pin's move to a release that has it retires the patch with nothing to
rebase. The departures ledger lists each patch with that release as what
retires it. When the series is empty, the pack goes back to the release's own
binary.

## Consequences

Every machine that installs the pack runs the patched bd under the release's
version, so the pin's agreement across machines holds: the schema is the
release's, and a machine without the pack that runs the release binary reads and
writes the same stores. `bd version` names the series in its build field.

The pack now compiles bd. Its source hash and its modules' hash are pinned in
`nix/beads.nix`, and a pin's move changes both. bd's series has no routine of
its own, as Gas City's has in `nix/gascity-series.sh`: each backport is made as
a commit on a checkout of the tag, by cherry-picking upstream's commit, and
exported with `git format-patch --text --zero-commit`.
