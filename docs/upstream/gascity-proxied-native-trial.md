# Gas City: the proxied-native trial's findings on three open issues

The city's trial of upstream main's proxied-native lane, on 2026-11-21, met
three issues already open upstream: #9206 (by-id walks across stores), #9156
(fallbacks after `head_moved`) and #9173 (a one-shot command's recover rung).
Its record, `docs/evidence/2026-11-city-performance-proxied-native.md` at `f91be196`,
drafted a comment for each. This document holds the three comments in the form
[the contributions' README](README.md) asks, as one contribution, since they
come from one run and add evidence to issues others filed. The
[archived trial](../adr/0036-the-pack-carries-a-pinned-gas-city-main-line-beside-the-release-line-the-city-runs.md)
carried upstream's proposed fix #7835 for #9173.

**State:** drafted on 2026-11-22 from the trial's record; its cold review ran
the same day, against the trial's raw files and upstream's source, and its
changes are applied. Ready for the Mayor to post. The README's form asks for a
reproduction on upstream's scaffolding and a patch; evidence comments have
neither, and their bar is the trial's record and its kept raw files.

**The reproduction.** Each comment reports a run of the trial, whose record
gives the build, the cities, the commands and the kept raw readings under the
scratch tree. Each names its build (main at `9ba0ebde1` with a local
measurement probe that changes no read), bd 1.3.2, and the city's shape (five
proxied-server stores with never-idle proxies). Nothing here was run again.

## 1. A comment on #9206

> Reproduced on main at `9ba0ebde1` plus a local measurement probe that
> changes no read, with `GC_BEADS_PROXIED_NATIVE=1`, bd
> 1.3.2, a city of 5 proxied-server stores and no suspended rig. In 25
> minutes the supervisor's API made 80 bd processes through
> `ProxiedStore.Get`'s miss fallback (`internal/beads/proxied_store.go:592`),
> 40 `bd show` and 40 `bd query ephemeral=true AND id=<id>`, every one for an
> id in a store that does not own its prefix, all from `humaHandleConvoyGet`,
> half through `FederatedReader.Get`. Over the run's ticks 2 to 21 every bd
> process the supervisor started was a write; these 80 came at the end of the
> run, and in ticks 22 to 41 they were all of its bd reads. Direction (a), or
> (c)'s prefix check on the fallback, would have avoided all 80; we read that
> from the ids, not from a run with either change.

## 2. A comment on #9156

> One more shape of the same fallback, on main at `9ba0ebde1`, bd 1.3.2: the
> commit that moved HEAD was the supervisor's own bd write. A one-shot `gc
> order sweep-tracking` opening a rig store natively logged
> `proxied_native_head_moved site=open` (once in a 25-minute run, logged
> twice). `dolt_log` names the two HEADs as consecutive `bd: update <id>`
> commits, and the second is the commit of the supervisor's completion-sweep
> stamp (`gc.completion_facts_converged`) on that bead, started through the
> lane's bd leaf 0.65 s earlier, with no other writer of it at the time. So on
> a city where the controller writes steadily, the lane's own write path can
> demote its read path's opens. The open cannot tell such a commit from its
> own (the verdict's message, `ProxiedOpenUnmoved` at
> `internal/beads/schema_cursor.go:280`, says as much). Here the writer was
> another process, so a record kept by the opener would not catch it; the
> commit's message would: the beads library's own open commits are
> `schema: ...` (read in beads v1.3.4), and this one was `bd: update <id>`,
> which is this issue's second ask.

## 3. A comment on #9173

> Tried on main at `9ba0ebde1`, bd 1.3.2, a proxied-server city with
> never-idle local proxies and no supervisor: the city store's Dolt stopped
> with SIGSTOP, then two `gc mail inbox --json` at once with
> `GC_BEADS_PROXIED_NATIVE=1`, three times. Neither one-shot ever issued
> `bd dolt stop`. The first time each spent one `bd ping`, bd's ping replaced
> the stopped Dolt itself, and both were served natively. The second time,
> with `bd ping` forced to exit 1, and the third, a real zombie again,
> neither spent a ping: both took the bd front door and failed after about
> 120 s, against 111 s with the lane off. Why the ladder stopped before the
> ping we did not establish; the verdict is not logged at that level. The
> forced failure was therefore never reached, so this does not test the
> hazard; it stands as the code reads, and by its diff #7835's restriction
> addresses it.

## Filing

The Mayor posts them once the review has passed, under
[the README's rule](README.md#filing). Comments on others' open issues add
evidence and ask nothing of a maintainer's queue, so the Mayor may post the
three together; whether they wait behind another open contribution of the
city's to Gas City is the Mayor's reading of that rule. The comment on #9173
does not test the hazard, and the Mayor may hold it back.
