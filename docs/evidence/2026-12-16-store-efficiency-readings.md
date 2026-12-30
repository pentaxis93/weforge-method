# The bead store's cost after store-efficiency's fixes

Readings of 16 December 2026 on Babbie (10 vCPUs, load 7, steal under 3.2%),
kept to compare a later build against. The full record, with its conditions
and callers, is this file at `f91be196`.

Median of five runs of each read, by the factory reading's `reading.sh`:

| Read | Nov 19 baseline (8 vCPUs, load 6) | Dec 16 |
| --- | ---: | ---: |
| City `gc bd show` | 7.79 s | 0.63 s |
| City `gc bd ready` | 6.09 s | 0.51 s |
| A 50-row list in weforge-method | 5.49 s | 0.69 s |
| The card through `gc` | 28.47 s | 5.18 s |

| Reading | Before the fixes | Dec 16 |
| --- | --- | --- |
| `gc rig list` starts a minute | about 4.5 | about 2 to 3, none from a WeForge program |
| `weforge-capacity card`, wall | 67.6 s | 6.1 to 9.4 s |
| The close sweep's dry run, wall | 23 minutes | 127 to 259 s |
| `bd` calls a minute | 259 to 342 | 499, about 10 of them from WeForge programs |

A bare `bd show` took 0.14 s of CPU where the `gc bd show` that wraps it took
0.51 s. The store's long-lived processes held 1.07 cores.
