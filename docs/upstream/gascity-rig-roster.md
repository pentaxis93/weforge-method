# Gas City scope ownership keys from the rig roster

For gastownhall/gascity. Based on Gas City `main` at
`67a0c21ba0ca19de2e1cfdff4febe2906351aa60`.
[Patch](patches/gascity-rig-roster.patch).

## Reproduction

`TestProviderScopeOwnershipKeyUsesRigRoster` looks up a rig declared in an
include fragment and a path outside the roster. It checks both keys and
counts full city compositions. The roster uses the same include merger as
the full load, then applies rig patches and site bindings.

## Issue text

> **Scope ownership lookup composes the city to find a rig name**
>
> When a city has a scope ownership journal, a proxied rig session's
> environment setup consults it repeatedly. `providerScopeOwnershipKey`
> calls `loadCityConfig` on each rig lookup to map the scope path to
> `rig:<name>`. That expands the city's packs and imports even though the
> key only needs the rig's name and path.
>
> Read the city file and its include fragments, apply rig patches and site
> bindings, then resolve the path against that roster. This reads the
> config afresh and uses the existing fragment loader, including its
> rejection of recursive includes. An unavailable pack no longer makes a
> declared rig fall back to a path key. A path outside the roster still
> uses its normalized path.
