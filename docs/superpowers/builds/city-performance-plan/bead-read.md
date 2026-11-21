# The bead read's processes

`gc bd show <id>` starts ten processes besides itself: two `bd` and eight `git`.
The load memo removes ten of the eleven loads it makes and none of these
processes. This record names each process and the line that starts it, says
which stay and why, and compares the cost they leave with the spec's median of
0.7 s. It is the evidence under Decision 9 of the plan, which sets the bead
read's figure from part 1's first reading instead of holding it at 0.7 s. It
changes no code.

The counts are from one traced run of `gc bd show` on Babbie, before the memo
(11 loads, 2 `bd`, 8 `git`). Every line is in Gas City v1.5.1
(`nix/gascity.nix`) with `nix/gascity-7497.patch` and
`nix/gascity-load-once.patch` applied, as they stand in the commit that adds
this record. A later change to those patches moves the lines. A path below is
relative to that tree.

## The processes

| P | Process | Started by |
| --- | --- | --- |
| P1 | `bd show --json <id>` | The front door's residence probe. `doBd` calls `maybeRouteBdByID` (`cmd/gc/cmd_bd.go:533`, defined at `cmd/gc/cmd_bd_by_id.go:1066`), which resolves the id against the class binding (`cmd/gc/cmd_bd_by_id.go:835`). The resolver's first leg is a `Get` (`internal/storeref/resolve.go:699`), which is `bd show --json` (`internal/beads/bdstore.go:1421`) through `runBDTransientRead` (`internal/beads/bdstore.go:2462`) and the exec at `internal/beads/bdstore.go:138`. The work store's id is not in the binding, so the probe misses and `doBd` goes on. |
| P2 | `bd show <id>` | The passthrough. After the probe, `doBd` resolves the pinned bd (`cmd/gc/cmd_bd.go:665`), starts it with the exec at `cmd/gc/cmd_bd.go:671` and waits for it (`cmd/gc/cmd_bd.go:708`). Its `argv[0]` is the pinned bd's path, which is how the trace tells it from P1. |
| P3 | `git rev-parse HEAD` (first pack cache) | Pack validation inside the load. `validateLockedRemoteCache` reads the cache's HEAD (`internal/config/pack_include.go:571`) through `defaultRunRepoCacheGit` (`internal/config/pack_include.go:599`). |
| P4 | `git status --porcelain` (first pack cache) | The same function, next line of the check (`internal/config/pack_include.go:583`, exec at `internal/config/pack_include.go:599`). |
| P5 | `git rev-parse HEAD` (second pack cache) | As P3, for the second locked pack (`internal/config/pack_include.go:571`). |
| P6 | `git status --porcelain` (second pack cache) | As P4 (`internal/config/pack_include.go:583`). |
| P7 | `git rev-parse HEAD` (third pack cache) | As P3, for the third locked pack (`internal/config/pack_include.go:571`). |
| P8 | `git status --porcelain` (third pack cache) | As P4 (`internal/config/pack_include.go:583`). |
| P9 | `git rev-parse --git-dir --git-common-dir --show-toplevel` (under P1) | `bd` itself, when P1 starts. The call is inside `bd`, whose source is not in this tree, so what is recorded is `gc`'s side: the exec that starts that `bd` (`internal/beads/bdstore.go:138`). |
| P10 | `git rev-parse --git-dir --git-common-dir --show-toplevel` (under P2) | `bd` itself, when P2 starts; `gc`'s side is the exec that starts it (`cmd/gc/cmd_bd.go:671`). |

How the six pack-validation processes are reached, from the top: the load
composes the city (for one include, `internal/config/compose.go:425`), each pack
reference goes through `resolvePackRef` (`internal/config/pack_include.go:100`),
and a locked remote import through `resolveLockedRemoteImport`
(`internal/config/pack_include.go:125`, `:154`). That calls
`validateInstalledRemoteCacheLocked` (`internal/config/pack_include.go:178`,
`:461`), then `validateInstalledRemoteCache` (`:541`) and
`validateLockedRemoteCache` (`:570`). The traced city locks three pack caches,
each checked by one `rev-parse` and one `status`, which is why there are six.

## Which stay, and why

- **P1 and P2 stay.** The first is upstream's by-ID front door. `show <id>`
  names a subject, so it passes the argv test (`cmd/gc/cmd_bd_by_id.go:1073`),
  and the city has a class binding, so `openBdByIDClassFrontDoor` routes it
  (`:1087`, `:1092`). Ownership is decided by residence, for every subject, by
  design. Removing the probe departs from that rule. The second is the
  passthrough, which is the read itself. This is the operator's decision of
  2026-11-21: keep Gas City's residence rule, since upstream is the anchor.
- **P3 to P8 stay in this part.** They are once per process already:
  `validateInstalledRemoteCacheLocked` keeps a success in a process-wide map
  (`internal/config/pack_include.go:431`, tested at `:464`, stored at `:491`
  and `:496`), so a second load in the same process skips them. That is why the
  eleven loads of the trace made six and not sixty-six. The memo adds nothing
  to this and takes nothing from it. They go only with the stamp that is held
  for the after-deploy reading (Task 3.1).
- **P9 and P10 stay.** They are `bd`'s own start-up and are removed only by
  removing P1 or P2.

## The cost they leave

The unit costs are the baseline's, from the spec: one load off virtiofs is
0.22 s (experiment E1; the spec's table of causes, C2), and a bare `bd show`
read is 0.44 s (the spec's problem statement) with 0.30 to 0.34 s in the
investigation's decomposition of one `bd show` at quiet load.

With the memo a `gc bd show` is one load and two `bd` reads:

| Reads at | One load | Two reads | Total |
| --- | --- | --- | --- |
| 0.30 s | 0.22 s | 0.60 s | 0.82 s |
| 0.44 s | 0.22 s | 0.88 s | 1.10 s |

The total leaves out `gc`'s own start and the eight `git` processes, which
the baseline does not cost separately. The lower figure is already above the
spec's set median of 0.7 s, and the plan reads the whole at about 0.9 to
1.1 s. So 0.7 s cannot be held while the front door's probe stays, which is
why the figure is set from the first reading and not held. The spec's figure
for a bare `bd show`, 0.5 s, stands.

This record does not set the new figure. The reading does, as Decision 9
says.
