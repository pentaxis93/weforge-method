# 20. The bridge mirrors a scope's hub to its forge

Date: 2026-11-04

## Status

Proposed

Amended 2026-11-09 by [ADR 0023](0023-a-failure-outside-the-code-parks-the-work-and-a-park-resumes-in-place.md): the bridge publishes and touches no claim.

Amended 2026-11-12: the bridge owns its hubs' maintenance, one run at a time.

Amended 2026-12-22 by [ADR 0054](0054-every-forge-operation-goes-through-the-forge-contract-to-the-forge-a-project-names.md): the forge the bridge publishes to is the one the scope's repository names, and a hub on GitHub is leased there by git.

Amended 2026-12-23 by [ADR 0061](0061-a-city-s-integrations-and-its-autonomy-are-set-in-its-own-settings-file-and-the-program-that-performs-an-act-holds-its-cautious-default.md): the bridge publishes the scopes the city's `weforge.toml` names, and no argument or variable names one.

## Context

The bridge publishes each scope's Dolt history to a hub of its own and, for the
scopes a city names, pushes the hub's `refs/dolt/data` to the scope's forge
through `weforge-forge push-ref`. Dolt's git remote does not keep one chain on
that ref. It bounds the commits it keeps reachable, so that git can prune old
objects, and when it removes obsolete table files it writes a commit with no
parent. The hub's new head then does not descend from what the forge holds, and
Radicle refuses the plain push as `target-moved`. Every later run is refused the
same way until someone replaces the forge's ref by hand, although the new head's
Dolt history holds every commit the forge's copy had.

Dolt's settings could keep one chain, by keeping every commit reachable and
never resetting the history when it prunes, but the hub and the forge would then
keep every table file Dolt ever wrote. Replacing the ref without checks would
let the bridge overwrite a ref someone else wrote, or publish a history that
lost what the forge held. Reading the hub's new head through a Dolt clone would
check the published bytes themselves, at the cost of a clone at every cut; the
scope's own Dolt server already knows whether its history holds a commit.

git cannot lease the forge's ref: Radicle's remote helper does not list
`refs/dolt/data`, so git's own lease reports stale info. Radicle's storage holds
the ref in the namespace of the node that pushes it.

## Decision

After every push the forge accepts, the bridge records in the scope
repository's git directory the git commit it published and the Dolt commit that
commit carries, which Dolt's `dolt_remote_branches` names after the push to the
hub.

When the forge refuses a push as `target-moved`, the bridge mirrors the hub. It
asks the scope's Dolt server whether the Dolt commit just pushed to the hub has
the recorded one in its history, and if it has, calls
`weforge-forge push-ref --lease <recorded commit>`. The forge contract's lease
replaces a ref with a forced push only after reading from the forge's own
storage that it holds the leased commit, and then reads the ref back. It
refuses a lease on a branch, which only a merge moves, and refuses a stale
lease with the commit it found. A replace the forge accepts is recorded like
any other push.

A refusal the bridge does not resolve fails the scope: no record yet, a history
that does not hold the recorded commit, a stale lease, or any other refusal. No
later run resolves one by itself, so the bridge mails the Mayor at once. Any
other failure may pass by itself, so it mails the Mayor when a scope has failed
three runs in a row. Either way one mail covers the failures until the scope has
succeeded once, whatever their text: telling one cause from the next by its
words took more code than it was worth. The mail holds the end of what the
failed command printed, with secrets taken out, and every failed scope is
declared in the order's outcome.

## Consequences

The forge's copy of a scope follows its hub across Dolt's history cuts without a
person. Besides `propose`'s update of a rewritten patch revision, which git
leases on the patch's previous head, the lease is the pack's only forced write.
It never moves a branch, and it replaces a ref only after the forge's storage
shows the commit the bridge last published there. Each scope keeps
one small record of what the forge accepted and how many runs in a row have
failed. A refusal before the first publish is recorded needs one replace by
hand, through the same lease, and the next accepted push writes the record. The
history check relies on Dolt's push sending the history it reports.

The bridge publishes scopes and touches no claim: it runs no `bd reclaim`, and
Gas City's orphan sweep and lease recovery alone release a claim.

## Amendment: the bridge owns hub maintenance

A hub's automatic maintenance can repack it beside the bridge's push. A push
can then leave a ref naming an object the hub lacks, stopping publication
until a person repairs it. The bridge is the hubs' only writer, so it also
owns their maintenance and runs one at a time.

Each run holds an exclusive, nonblocking kernel `flock` on `bridge.lock` in
the directory containing `hub.git` and `hubs/`, normally
`~/.local/share/weforge/beads/`. This location survives a pack pin move, and the
host's backup takes the same lock. A competing run exits successfully with one
line saying another run holds the lock and touches no hub. The lock file stays
in place; killing the process releases its lock.

Before a scope's push the bridge sets the hub's `receive.autoGc` to `false`, so
the hub runs no maintenance of its own. After the push, whether or not it
succeeded, the bridge removes objects that nothing has reached for an hour,
which a cut-off push leaves, and lets `git gc --auto` repack when enough has
piled up. Git's own prune fails on a ref that names a missing object, which
fails the scope with the ref named; the bridge repairs nothing itself. It
publishes to the forge only after that, so that a hub that fails is sent
nowhere, and nothing slow stands between what the forge accepts and the record
of it.

## Amendment: the scopes run side by side

One scope's slow or failing push used to leave the scopes after it undone, so
the scopes run side by side, each against its own hub. A push can take far
longer than what changed suggests: Dolt's git remote now and then joins its
table files and sends most of a store again. A cut-off push starts over, so the
order gives a run longer than an exec order's usual limit.
