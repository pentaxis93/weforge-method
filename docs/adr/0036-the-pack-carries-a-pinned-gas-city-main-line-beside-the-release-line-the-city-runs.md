# 36. Keep the Gas City upstream-main trial under a tag

Date: 2026-12-24

## Status

Proposed

This amends [ADR 0034](0034-the-pack-carries-a-patch-series-against-gas-city-and-builds-every-install-s-gc-from-it.md).
It applies weforge-commons ADR 0025 (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`),
which puts Gas City in the definition's pinned set. ADR 0034's condition if
that proposal is withdrawn still applies.

## Context

The operator chose upstream main on 2026-11-21 and 2026-11-22 to try the
proxied-native read lane with the city's patches. Stage 1 ran the candidate
with the lane off. Its readings failed on 2026-11-24 and 2026-11-25. Calls
took longer and the supervisor started more bd processes per minute than on the
release. The city returned to the release and stage 2 did not run. The operator
reserved a fresh stage 1 for a separate decision once the extra cost was understood.

## Decision

On 2026-12-24 the liaison decided to remove the candidate from `main`
and keep the trial whole. The city uses the patched release, and keeping a
second build in the working tree invites sessions to copy tooling for a trial
that failed qualification. The annotated tag `archive/gascity-main-trial`
on the canonical Radicle repository preserves the last revision with both
builds, `c804e269bf6316764a14b943590194cca0967570`. It holds the pin, patches,
tests, November measurements and rebase procedure. The readings are in
`docs/evidence/2026-11-gc-main-lane-readings.md` at that tag.

## Consequences

The flake builds one Gas City from the release pin and patch series. To
retrieve the trial tag from the canonical seed, run:

```sh
git fetch https://seed.weforge.build/z2LuffJQq988nTwt4xePkdaD8kpYE.git \
  refs/namespaces/z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD/refs/tags/archive/gascity-main-trial:refs/tags/archive/gascity-main-trial
```

A fresh trial starts from the archived design and findings. Rebase the
candidate onto the chosen upstream base, review the patches and qualification
lists, and compare it with the current release build in a scratch city.
Recheck any change to the bd floor, beads library or store schema against the
return path. Decide how to measure a candidate on today's city before asking
the operator to approve another stage 1.
