A proposal whose merge is its owner's waits on the forge, and nothing in the
city fails while it does. A setting that keeps the owner from merging it, or
keeps what they write there from being read, would leave it waiting in
silence, so this check names each one.

It reads `weforge-forge default-branch --owner` once for every repository
where a proposal waits and, in a city whose `weforge.toml` sets no `merge =
"factory"`, for every rig's repository on Radicle, since any of them may hold
a proposal for its owner. It also reads `owner_dids` from `radicle.toml`:
where that list is not empty and no repository was read, it reads one rig's to
learn whether the list holds the factory's own DID, and where it is empty and a
proposal waits on Radicle it says so. Each line names the repository, or
`radicle` for the list, and what is wrong:

| Case | What is wrong, and what mends it |
| --- | --- |
| `owner-not-delegate` | None of the owner's DIDs is a delegate, so they cannot merge. Make one a delegate with `rad id update` |
| `threshold` | The owner's DIDs among the delegates are fewer than the threshold, so they cannot merge alone. Add their delegates or lower the threshold |
| `diverged` | The factory's copy of the default branch and an owner delegate's are not on one line, so the owner's merges do not reach it. The owner merges the factory's copy into theirs and pushes |
| `owner-unnamed` | `radicle.toml` lists no `owner_dids`, so nothing written there is taken as the owner's word. List each of the owner's devices |
| `owner-is-factory` | `owner_dids` holds the factory's own DID, so what is written there is not read. Take it out |
| `device-not-held` | A listed DID that is no delegate is neither followed by the node nor covered by a seeding scope of `all`, so what it writes may never arrive. Follow it with `rad follow` |
| `factory-not-delegate` | The factory's node is no longer a delegate, so the network may not carry its answers. Make it one again |
| `unread` | The reading could not be made. Read why on the line |

`owner-is-factory` is an error; every other case is a warning.
