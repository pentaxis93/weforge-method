# Gas City: native reads return the same Bead as BdStore's (#9385)

The city posted upstream issue gastownhall/gascity#9385 on 2026-11-21: through
the proxied-native lane, `beadFromNativeIssue` drops the update time, reads P2
as no priority and misses a sender kept in metadata. gc-main-lane's design
(`docs/superpowers/specs/2026-11-22-gc-main-lane-design.md`) found the
conversion differs from BdStore's in more fields than the issue reports. The
pack carries the fix as the patch `native-reads` (its plan's Task 3.3), and
this document holds what goes upstream: a comment on #9385 now, and the pull
request once the patch and its reproduction exist.

## 1. The comment on #9385

**State:** drafted on 2026-11-22; awaiting its cold review.

**Its evidence.** Read in upstream main's source at `9ba0ebde1`, the trial's
build, and checked unchanged in the conversion at `e3a0d1b31`. The comment
reports what the source shows and makes no claim it did not test.

**Its text.**

> The conversion differs in more fields than the three above, read at
> `9ba0ebde1` and unchanged at `e3a0d1b31`. Beside `UpdatedAt`, P2 and the
> metadata sender, `beadFromNativeIssue`
> (`internal/beads/native_dolt_store.go:3384`), compared with BdStore's
> `toBead` (`internal/beads/bdstore.go:1252`):
>
> - sets no `Ref`, `Needs` or `IsBlocked`, which `toBead` sets from bd's JSON;
> - takes `ParentID` from the first parent-child dependency, where `toBead`
>   takes the issue's own parent first and then a parent-child dependency whose
>   `IssueID` is the bead's;
> - does not truncate `CreatedAt` to seconds, which `toBead` does because Dolt
>   stores seconds.
>
> `IsBlocked` is read by demand's stale-stamp check
> (`cmd/gc/build_desired_state.go:4710`) and the awake bridge
> (`cmd/gc/compute_awake_bridge.go:202`). The caching store sets the
> projection for the beads it holds; we have not checked whether every native
> read reaches those callers through it.
>
> A conformance test that reads one set of issue rows through both
> conversions and compares the whole `Bead` would hold every field together,
> including ones added later. We are writing that test with a fix and will
> offer it here as a pull request.

## 2. The pull request

**State:** awaiting its reproduction and patch (the plan's Task 3.3), then its
cold review.

**What it will hold**, in this document's form
([the contributions' README](README.md)):

- **The failure, on upstream's scaffolding:**
  `TestNativeAndBdStoreReturnTheSameBead` in
  `internal/beads/native_bead_conformance_test.go`, failing on main for each
  field above, over fixtures of a bead at each priority, a molecule root with
  steps, a blocked bead, a wisp, a closed bead with its reason, a deferred
  bead and a message whose sender is only in its metadata; and
  `TestBeadFieldsAreAllCompared`, which fails when `Bead` gains a field the
  fixtures leave unset in both.
- **The fix:** the pack's `nix/gascity-native-reads.patch`, as one commit with
  the subject `beads: return the same Bead from native and bd reads (#9385)`.
- **The pull request's text:** written by Task 3.3 from the test's output and
  the patch, naming each changed upstream test and why.
- **Its review:** by a session that wrote none of it.

## Filing

The Mayor posts the comment once its review has passed, and the pull request
once its own has, under [the README's rule](README.md#filing): one
contribution open at a time to Gas City, the next waiting for the first's
response.
