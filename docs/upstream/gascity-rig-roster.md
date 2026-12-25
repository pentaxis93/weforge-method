# Gas City: a scope's rig is named without composing the city

For gastownhall/gascity. **Not ready to post**: the filing text has had no cold
review.

## What happens

`providerScopeOwnershipKey` turns a scope's path into `rig:<name>` to find the
scope in the ownership journal. For a rig's scope it gets the name from
`loadCityConfig`, which composes the whole city, every pack and import. In a
city that keeps a scope ownership journal, building a proxied rig session's
environment asks twice, through `applySessionSharedServerOptOut` →
`gcOwnsProxiedScope`: once inside `scopeUsesProxiedDoltMode` and once for the
ownership itself. The controller builds that environment when the demand
snapshot resolves a session, and each of a tick's two refreshes resolves again
every session it knows only from its bead.

On a city of 6 rigs and 185 agents, with the pack's build of v1.5.1
(2026-12-25), a composition took 68 to 172 ms in one run and about 300 ms under
more load. A 15 minute CPU profile of the running controller put more than 80%
of the time it spent resolving session templates under this one call, and 16 of
its 150 CPU-seconds in all.

## Reproduction

The pack's patch carries the case:
`TestProviderScopeOwnershipKeyDoesNotComposeTheCity` asks for a rig's key and
a detached path's and counts no city load, where each composed the city before.
`TestLoadRigsMatchesTheFullLoad` holds the new reader to the full load's rig
names and paths, across a fragment, a rig patch that moves a rig and a site
binding.

## The fix

[`nix/gascity-rig-roster.patch`](../../nix/gascity-rig-roster.patch):
`config.LoadRigs` reads `city.toml`, its fragments, rig patches and
`.gc/site.toml`, which alone declare or place a rig, and the key asks it. It
reads afresh at each call, so there is no cache to go stale.

Projecting one rig session's environment on that city, five times a scope in
each of two runs: 150 to 370 ms before, 16 to 46 ms after.

One difference: where the full load fails for a reason that is not about rigs,
such as a pack that cannot be resolved or a bad agent patch, the key fell back to
`path:<scope>`, which misses the drift check against the rig's own record, and a
new record was written under that path. `LoadRigs` still names the rig. It also
skips the full load's checks, such as its refusal of a fragment that includes
another, since a city that fails them cannot run.

On `main` at `4e28f697` (2026-12-25) the include loop is
`mergeIncludeFragments`, which `LoadRigs` calls instead of walking the includes
itself; the two cases and `cmd/gc`'s ownership tests pass there.

## The issue text

> **controller: a rig session's environment composes the whole city twice**
>
> `providerScopeOwnershipKey` calls `loadCityConfig` to turn a rig's path into
> its name. In a city with a scope ownership journal,
> `applySessionSharedServerOptOut` reaches it twice for each proxied rig
> session, and a session known only from its bead is resolved three times a
> tick. On a city with 6 rigs and 185 agents one composition takes 70 to 300 ms,
> and this call was most of the CPU the controller spent resolving session
> templates. Only `city.toml`, its fragments, rig patches and `.gc/site.toml`
> name or place a rig, so a reader that stops there answers the same without
> expanding packs. We carry a patch against v1.5.1 that does this, and have it
> applying to `main`.
