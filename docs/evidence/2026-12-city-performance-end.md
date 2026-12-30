# city-performance: what was asked, what was reached, and how it ended

On 26 December 2026 the operator ended the performance work. The city keeps the
speed it reached, which misses the figures set, because the remaining gap costs
little in use and closing it costs either rent or lasting upkeep. The work can
be opened again at any time.

## What the watch holds now

`weforge-benchmark watch` warns when the tick's p95 over an hour passes 90 s, so
that a warning again means a city clearly slower than the one the work ended on.
**90 s is not the target.** The target was 45 s, and it was not met. To read the
tick over any span:

    weforge-benchmark ticks --city <city> --from <time> --to <time>

## What was asked, and what was reached

The figures are the operator's, set from 20 to 22 November 2026 for normal load:
the Mayor, the liaison, a build and two or three hands. Babbie (10 vCPUs) was
read on 25 and 26 December, at its 60 s patrol.

| Measure | Asked | Reached | |
| --- | --- | --- | --- |
| The tick, p95 | 75% of the patrol or less: 45 s on Babbie | 60.6 s (a timed run of 25 December, stopped before it was judged); 65.6 s (13:00Z to 14:00Z, 26 December); 88.1 s (the one judged run, 25 December) | missed |
| Coordination's CPU | 1.5 cores or less | 2.7 cores | missed |
| `gc bd show` | median 1 s, p95 2 s or less | median 0.98 s, p95 3.3 s | missed |
| `gc events --since 2m` | median 1 s, p95 2 s or less | median 4.4 s, p95 7.3 s | missed |
| Coordination wait share | 2% or less | 3.4% in the judged run, 0.4% in the stopped one | missed |
| The capacity card | median 5 s, p95 10 s or less | medians of 13.6 s and 8.7 s, on 2 and 5 samples of the 30 wanted | not shown to hold |
| The hook pair | p95 5 s or less | p95 9.5 s on 25 samples of the 30 wanted | not shown to hold |
| Hook timeouts | none | none in the readings' own samples; some in the live city, below | held in the samples |
| `gc version`, `gc events --seq` | median 1 s, p95 2 s or less | medians 0.56 s and 0.70 s, p95 1.9 s each | held |
| A bare `bd show` | median 0.5 s or less | median 0.32 s | held |
| No collapse under load | each median at most twice the quiet run's | no quiet run of that build to compare with | not judged |

With hands alone and no build the tick was about 35 s, which is not normal load.

The operator fixed two conditions from the start. No hook was to be cut off by a
timeout. In the readings' own samples none was, but the city's event log records
live ones: 235 on 23 December, 45 on 24 December, 2 on 25 December (19:05 and
20:22, while the judged run was going) and 1 on 26 December. The tick was to fit
inside the patrol, and at 65.6 s against 60 s it did not.

The work was to end with every figure met on Babbie and on a reference machine
(4 vCPUs, 8 GB, a 30 s patrol). The reference machine was read for the exit on
24 and 25 December, once quiet and twice at normal load. Quiet, every figure
read held. At normal load the hooks held, and both runs missed: the tick's p95
at 24.3 s and 25.6 s against 22.5 s, coordination's CPU at 1.82 and 1.65 cores
against 1, the wait share at 7.5% and 4.8% against 2%, and medians up to 2.4 and
2.6 times the quiet ones. The record is weforge-infra's
`docs/evidence/2026-12-reference-exit-reading.md`.

## If the work is opened again

The timed reading that took these figures is gone from `main`, with its trigger,
its figures file and its command. Commit `e51473bd` holds them, under
`src/benchmark/`, `assets/benchmark/` and `commands/reading/`, and holds the
watch's rule for the proxied-native lane, which a move to Gas City's main line
would want back. The same commit holds the design:
`docs/superpowers/specs/2026-11-21-city-performance-design.md`, with the
figures, the sampling rule and the causes found; the plan of the same name under
`docs/superpowers/plans/`; and the build notes under
`docs/superpowers/builds/city-performance-plan/`. The results of the timed
runs are in the city's own state directory, under
`.gc/runtime/packs/weforge-method/benchmark/readings/`.

Three things the design decided or found still hold:

- The operator kept Gas City's rule for where a bead is read from, since
  upstream is the anchor, so `gc bd show` starts two `bd` processes.
- Gas City's main line, taken for its lane, was tried and turned back:
  [the archived trial](../adr/0036-the-pack-carries-a-pinned-gas-city-main-line-beside-the-release-line-the-city-runs.md).
- Babbie's 60 s patrol and 8 dispatches a tick remain
  [a departure](../upstream/departures.md) that stands for the tick's cost.
