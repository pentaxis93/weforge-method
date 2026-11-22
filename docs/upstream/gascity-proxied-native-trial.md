# Gas City: the proxied-native trial's findings on three open issues

The city's trial of upstream main's proxied-native lane, on 2026-11-21, met
three issues already open upstream: #9206 (by-id walks across stores), #9156
(fallbacks after `head_moved`) and #9173 (a one-shot command's recover rung).
Its record, `docs/evidence/2026-11-city-performance-proxied-native.md`,
drafted a comment for each. This document holds the three comments in the form
[the contributions' README](README.md) asks, as one contribution, since they
come from one run and add evidence to issues others filed. Neither carries a
patch: the city carries no fix for them. Upstream's #7835, which the city does
carry for #9173 (gc-main-lane's plan, Task 3.4), is upstream's own pull
request.

**State:** drafted on 2026-11-22 from the trial's record; awaiting its cold
review.

**The reproduction.** Each comment reports a run of the trial, whose record
gives the build, the cities, the commands and the kept raw readings under the
scratch tree. Each names its build (main at `9ba0ebde1` with a local
measurement probe that changes no read), bd 1.3.2, and the city's shape (five
proxied-server stores with never-idle proxies). Nothing here was run again.

## 1. A comment on #9206

> Reproduced on main at `9ba0ebde1` with `GC_BEADS_PROXIED_NATIVE=1`, bd
> 1.3.2, a city of 5 proxied-server stores and no suspended rig. In 25
> minutes the supervisor's API made 80 bd processes through
> `ProxiedStore.Get`'s miss fallback (`internal/beads/proxied_store.go:592`),
> 40 `bd show` and 40 `bd query ephemeral=true AND id=<id>`, every one for an
> id in a store that does not own its prefix, from `humaHandleConvoyGet` and
> `FederatedReader`'s legs. On the controller's ticks in the same run, the
> supervisor's bd processes were all writes; these walks are the largest of
> the bd reads it still makes. Direction (a), routing a by-id read by its
> prefix, would remove all 80.

## 2. A comment on #9156

> One more shape of the same fallback, on main at `9ba0ebde1`, bd 1.3.2: the
> commit that moved HEAD was this gc's own. A one-shot `gc order
> sweep-tracking` opening a rig store natively logged
> `proxied_native_head_moved site=open`. `dolt_log` names the two HEADs as
> consecutive `bd: update <id>` commits, and the second's bead is the one the
> supervisor's completion sweep had stamped (`gc.completion_facts_converged`)
> through the lane's bd leaf 0.65 s before, with no other writer of it at the
> time. So on a city where the controller writes steadily, the lane's own
> write path can demote its read path's opens. The open cannot tell such a
> commit from its own (the verdict's message, `ProxiedOpenUnmoved` at
> `internal/beads/schema_cursor.go:280`, says as much), so keeping the native
> lane in this case would need a way to know the commit came through bd, such
> as the process's own record of the writes its bd leaf made.

## 3. A comment on #9173

> Tried on main at `9ba0ebde1`, bd 1.3.2, a proxied-server city with
> never-idle local proxies and no supervisor: the city store's Dolt stopped
> with SIGSTOP, then two `gc mail inbox --json` at once with
> `GC_BEADS_PROXIED_NATIVE=1`, three times. Neither one-shot ever issued
> `bd dolt stop`. The first time each spent one `bd ping`, bd's ping replaced
> the stopped Dolt itself, and both were served natively. The second time,
> with `bd ping` forced to exit 1, and the third, a real zombie again,
> neither spent a ping: both took the bd front door and failed after about
> 120 s, against 111 s with the lane off. The forced failure was therefore
> never reached, so this does not test the hazard; it stands as the code
> reads, and #7835's restriction addresses it.

## Filing

The Mayor posts them once the review has passed, under
[the README's rule](README.md#filing). Comments on others' open issues add
evidence and ask nothing of a maintainer's queue, so the Mayor may post the
three together; whether they wait behind another open contribution of the
city's to Gas City is the Mayor's reading of that rule.
