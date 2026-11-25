# 36. The pack carries a pinned Gas City main line beside the release line the city runs

Date: 2026-11-23

## Status

Proposed

This amends [ADR 0034](0034-the-pack-carries-a-patch-series-against-gas-city-and-builds-every-install-s-gc-from-it.md).
It applies weforge-commons ADR 0025 (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`),
which puts Gas City in the definition's pinned set and makes a release a tag on
a revision Babbie has run. A main commit remains a pin, and a release still
ships the configuration Babbie runs. ADR 0025 remains Proposed; ADR 0034's
condition if that proposal is withdrawn still applies.

## Context

The operator chose upstream main on 2026-11-21 and 2026-11-22 to obtain the
native-read lane while keeping the changes the city needs. Waiting for a
release postpones that work. A fork adds a repository to maintain and deliver
for the same patches. The pack therefore keeps its patch series and gives it
a pinned main base alongside the qualified release build.

This record first had the city's `gc` follow main, with the series rebased
weekly once the move's stage 2 was judged. That did not hold. Stage 1 put the
city on the main build with the lane off, and its reading failed its gate
twice, on 2026-11-24 and 2026-11-25: main's calls were slower and its
supervisor ran more bd processes per minute than the release build's. By the operator's
decision of 2026-11-24, the city went back to the release line by the line
file's revert, and stage 2 was not taken
([the record](../evidence/2026-11-gc-main-lane-readings.md)). The operator
then decided that the cause of main's extra cost is to be found before any
fresh stage 1, and that a fresh stage 1 is a decision of its own.

The first main base raises upstream's beads library and its own bd pin to
1.3.4. The city keeps bd 1.3.2, as the trial ran it; building main does not
authorize changing the city's store tools. These are separate pins.

## Decision

`nix/gascity-line.txt` selects the default `gc-unwrapped`, `gascity-go` and
the packs' Gas City source. It names `release`, and the city's `gc` is built
from it. Both lines are exported explicitly, so the main build can be tested
and proved before a deploy changes any machine. Switching is one word, and
returning is its revert, with the release closure retained. The way back from
stage 1 was that revert.

The release keeps its tagged source, patches and baseline. Main uses
`nix/gascity-main/`: a base with the commit, source hash, commit time, date
and next patch version; an ordered series; and its own baseline and must-pass
list. Its version is the next patch release, `-main.<commit date>`, and the
series names joined by dots as build metadata. The commit and its time also
stamp the binary. The build and the routine use the same pinned Go.

The main line stays pinned at its base while the city runs the release
line. It is rebased onto upstream main when the operator decides to move the
city to main again, and it is rebased weekly from the time that move's stage 2
is judged. Each patch is developed as one commit in the routine's
checkout and exported from it. The unpatched base and patched suite both run;
every baseline failure has an investigated reason, and the named must-pass
packages and tests cannot be exempted by the baseline. The release build's
subset is checked against main's test names at every rebase. A fresh checkout
must export identical patch files and pass the routine before delivery.

The weekly rebase also proves the build in a scratch city. A rebase that
cannot retain a patch's intent, fails verification or fails proving is not
delivered. Raising the upstream beads library or bd floor, or changing a
store schema, goes to the operator through the liaison because the way back
reads those stores. A Go-only update follows ordinary delivery unless proving
finds such a change. Two skipped weeks in a row go to the liaison.

The hook patch follows load-once on main, as the Mayor's task decision of
2026-11-23 records. Its session-resolution work is retained where main already
implements it; its timeout handling and regression tests remain in the series.
Main already carries #7497, while the release continues to need that patch.
Later patches join main in their assigned tasks.

## Consequences

The city runs a release build. Moving it to main again is the operator's
decision, taken on the cause of the extra cost that stage 1 measured. A
release that carries the lane and every remaining fix would make the main
line unnecessary. Each patch can still retire independently. The departure
ledger records the main build itself as well as the patches.

The first main rebase stands for ADR 0034's first rebase onto a new release
when judging the cost of retaining the series. Every weekly rebase records
its conflicts, patches reworked and hours. Three conflicting rebases in a row
reopen the fork question for the operator.

The first rebase, on 2026-11-23, reworked both load-once and hook against
main at `ffd9f6b0cb6871483508735248cad3d83a44f69e`. Load-once met four
conflicting sites: init identity rewriting, CLI TestMain, site binding
persistence and the environment-read golden. It also needed main's typed
beadmail constructor and explicit build lists, complete copying of storage
fragment provenance, and reuse of the memo when a file-store prefix lookup
discards its revision snapshot. Hook met rejected hunks in fourteen files,
including moved tests, session and provider resolution, event registration
and generated schema enums. Main already implements parts of the session
resolution, so those paths were retained rather than duplicated.

Qualification also found that main's event-authorship registry needs an
entry for the hook timeout event. The rebase registers it as worker-authored,
following the existing rule for a session's `gc hook` command, and retains
that classification in the authorship regression table.

Main's checked resource inventory also needs generated counts for the
carried tests: one HTTP test server and one environment mutation for
load-once, and two subprocess calls and five Linux-tagged sleeps for hook.
Each patch carries its own generated counts so either can retire without
leaving the remaining series' inventory stale.

Implementation occupied about 2.6 hours of wall time, from 04:28 to 07:03
UTC. Through completion of the full patched suite at 11:10 UTC, implementation
and qualification occupied about 6.7 elapsed hours. That includes initial
attempts, complete base and patched runs, diagnoses and two patch corrections;
it is not 6.7 hours of active editing. Qualification required distinct build
and test temporary storage, a launcher that drops GOTMPDIR for Go 1.27's
fixtures, and a longer bound for unsharded packages.

A benchmark reading began during the final suite, after its launch-time
check, and overlapped it from 10:36 to 11:10 UTC. The overlap was reported to
the Mayor, and the remaining probes waited from about 11:18 to 11:48 UTC for a
clear window. In it, the unchanged base reproduced the storage-retry
controller-lock refusals under a delayed child exec and the Git-probe fixture's
empty branch under a 150 ms delay, and the patched tree passed all thirty-one
newly observed names on a quiet host. Thirty-one entries joined the baseline on
that evidence, and the preserved patched log then judged clean. Verification
closed at about 12:05 UTC, about 7.6 elapsed hours from the start, of which
about half an hour was the wait.

That judgment held for the preserved log alone. A fresh complete patched suite
run later, at nice 19 beside another build (13:38 to 14:33 UTC), failed
seventeen names outside the baseline without its nineteen unreproduced entries:
ten top-level tests, all storage-reverse tests in `cmd/gc`, fifteen of the
names refused on the controller lock and two timed out a runtime status
probe. No must-pass package or test failed, and the failing set differed from
run to run, so a patched suite cannot show by passing that the series adds
none. One complete unchanged-base suite under the same conditions (14:50 to
15:46 UTC, same storage-base selection, nice 19, host load average 11 to 13) settled the
question the Mayor set on 2026-11-23: it failed 38 names outside that
baseline, 35 of them the same refusal or probe timeout, in thirteen
top-level tests against the patched run's ten; the two sets overlap in only
six top-level tests. The family is therefore the unchanged base's own
behaviour under load, not the series'. The baseline records it as one class
line for `cmd/gc` in place of the 67 per-name entries it had, and the judge
covers a failure of that package only when the failing test's own output shows
the refusal or the timeout; the must-pass list is checked apart from it. The
preserved and the fresh patched logs judge clean under this baseline. The same
base run also failed three
`TestBuildParamsDefaultBranch` tests, whose git-probe deadline a loaded host
misses (`git invocations = 0, want 1`). Two of them are on the must-pass list,
so the baseline does not take them: a loaded host can fail the unchanged base
on a must-pass test, and the fresh patched run passed all three. The class
exemption is a statement about load on this host, not a promise that the suite
is green at any load. These observations measure the first rebase of two
patches, not the effort of an ordinary weekly rebase.
