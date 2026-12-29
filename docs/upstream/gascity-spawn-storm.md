# Gas City spawn storm sweep and large bead lists

For gastownhall/gascity. Base: Gas City `main`
`67a0c21ba0ca19de2e1cfdff4febe2906351aa60`.
[Patch](patches/gascity-spawn-storm.patch).

## Reproduction

In the original scratch-city run on virtiofs, a 16 MB response from
`gc ready --unassigned --json` passed jq's array check through a pipe.
Through Bash's here-string, jq reported `Stale file handle` and the
sweep reported an invalid array. A separate run with a local `gc`
stub reproduced the silent read failures in the counting and pruning
loops. At that time, a 60,004-byte here-string passed on the mount and
a 70,004-byte input failed. That threshold was specific to the tested
Bash and mount. Babbie's live supervisor uses its local temporary
directory.

The first regression test supplies a large valid array and caps the size
of files the sweep can write at 32 KiB. It requires the sweep to finish
and count the recovered bead. The Linux test uses inotify in `$TMPDIR`
because the files the sweep intentionally writes can be larger than its
input lists. It runs both the counting and pruning paths and checks the
ledger as well as the absence of here-string temp files.

## Pull request text

> **Stream the spawn storm sweep's pool and ledger inputs**
>
> `spawn-storm-detect` feeds the output of `gc ready --unassigned --json`
> to jq using here-strings. Bash can put a large here-string in a temp
> file. If `$TMPDIR` cannot write or serve back that file, the array check
> fails even when the response is valid. The counting and pruning loops
> also use here-strings. Their reads can fail and end the loops without
> failing the sweep.
>
> Pass the growing pool and ledger values to jq through pipes and feed
> the loops with process substitution, keeping the ledger changes in the
> parent shell. Check ID-list membership in Bash so a short-circuiting
> grep cannot make a pipe fail under `pipefail`. Include jq's error, when
> available, in the pool validation message.
>
> The regression tests cover a valid pool under a file-size cap and
> counting and pruning from ID lists large enough to spill to disk.
