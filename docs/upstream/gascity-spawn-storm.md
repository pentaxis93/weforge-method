# Gas City: `spawn-storm-detect` reads its pool and id lists through pipes

In the proxied-native trial, `spawn-storm-detect`, an order of Gas City's core
pack, failed on upstream main in both lanes with "gc ready --unassigned did not
answer a JSON array", though the output it printed began `[{`. Reading it again
in a scratch city made by `gc init` on the pack's main build found the cause in
the script, and in the place the script ran. The pack carries the fix as the
patch `spawn-storm` (gc-main-lane's plan, Task 3.5). This document holds what
goes upstream: a pull request.

## The pull request

**State:** drafted on 2026-11-23, with its reproduction, its patch and its text.
Its cold review has not run, and until it has this is not ready for the Mayor to
post.

**Its base.** Upstream main at `ffd9f6b0c`, the pack's pinned main, with the
pack's earlier main-line patches applied beneath it. None of them touches the
script or its test.

**The failure.** The script checks the pool with
`jq -e 'type == "array"' <<<"$OPEN_BEADS"` and reads its recovery metadata with
`jq -c '...' <<<"$OPEN_BEADS"`. Bash keeps a here-string of up to a pipe's
buffer, 64 KiB, in a pipe, and writes a larger one to a temp file in `$TMPDIR`.
Where that file cannot be written, or cannot be read back, jq fails on a pool
that was valid, and the script takes any jq failure for "not an array". What
was seen, in a scratch city on the main build with `$TMPDIR` on a virtiofs
mount:

- a pool of 3,010 beads (16 MB), through `gc order run spawn-storm-detect`,
  failed in both lanes, twice each, with the message above;
- `gc ready --unassigned --json` itself answered a valid array in both lanes,
  in process and through the supervisor, and the same bytes passed
  `jq -e 'type == "array"'` from a file, from a pipe, and from a here-string
  with `$TMPDIR` on tmpfs;
- a here-string of 60,004 bytes passed with `$TMPDIR` on the mount, and of
  70,004 bytes and more failed: jq printed `jq: error: Stale file handle` and
  exited 2;
- a sweep run by the supervisor in the same city when it held nine beads
  exited 0, so an order can pass until its pool grows past a pipe.

A full or quota-bound `$TMPDIR` fails the same way, in bash's write instead of
jq's read ("cannot create temp file for here-document").

**The same cause in the loops.** The script's two `while read` loops take their
lists as here-strings too: `done <<< "$RESET_IDS"`, the ids of the beads that
came back to the pool since the last sweep, and `done <<< "$PRUNE_IDS"`, the
ids the ledger tracks that this sweep must check for closing. Both grow with
the pool and the ledger. A read error in a `while` condition ends the loop
without failing the script, so with a list past a pipe on such a mount the
sweep skips its counts and alerts, or keeps closed beads in the ledger, and
exits 0. Seen with `$TMPDIR` on the mount and a local `gc` stub, 7,000 ids of
20 bytes (140 KB) each time: the reset list gave `read: 0: read error: Stale
file handle` and a ledger of 0 beads, where 7,000 were due; the prune list
gave the same error and a ledger that kept all 7,000, where none should
remain. Unlike the pool's failure, neither is loud.

**The failure, on upstream's scaffolding.** Two tests beside the script's
others. The first, in `examples/gastown/maintenance_scripts_test.go`, is
`TestSpawnStormDetectReadsAPoolLargerThanAPipeWithoutATempFile`. It answers
`gc ready` with a pool of 334 KB, one bead of it carrying
`metadata.recovered`, and runs the script under `ulimit -f 32` with SIGXFSZ
ignored, so that no file the script writes can pass 32 KiB and a here-string of
the pool fails as it does on such a mount. It requires the sweep to succeed
and to count the one reset bead. On the base:

```text
CGO_ENABLED=0 go test -count=1 ./examples/gastown/ -run TestSpawnStormDetectReadsAPoolLargerThanAPipeWithoutATempFile
```

fails with `line 86: cannot create temp file for here-document: No space left
on device`, then the script's own "did not answer a JSON array". `go vet`
passes, so the failure is the behavior's and not a compile error. The other
`TestSpawnStormDetect` cases pass on the base and with the fix.

The second, in `examples/gastown/maintenance_scripts_idlist_linux_test.go`
(Linux only), is
`TestSpawnStormDetectReadsIDListsLargerThanAPipeWithoutATempFile`. A cap on file
size cannot fail the lists alone, because the ledger and the seen file the
sweep writes are larger than the lists. The test watches `$TMPDIR` with inotify
instead: bash makes a here-string past a pipe by creating a file named
`sh-thd.*` there and unlinking it at once, and the creation is the trace. Over
450 ids of 160 bytes (70 KB) it runs a sweep that counts them all and one that
prunes them all, and requires that no `sh-*` file be created and that the
ledger hold every count, or none. On the base both fail on the temp file.

**The fix.** The pack's `nix/gascity-main/gascity-spawn-storm.patch`, one commit
with the subject `orders: spawn-storm-detect reads its pool and id lists through
pipes`. The type check, the read of the beads that came back with recovery
metadata, the seen file's copy in the mail-failure rollback and the check of
the rig list each pass their value with `printf '%s\n' "$VALUE" | jq ...`. The
two loops read `< <(printf '%s\n' "$LIST")`, which is a pipe and keeps the
loop in the parent shell, where it sets the ledger. So nothing that grows with
the pool or the ledger needs a temp file. When the type check's jq itself
fails, the message carries its error. One here-string is left: the
`grep` of one bead's answer from `gc bd show`, which holds one bead and has not
been seen to pass a pipe's buffer; a bead with very large fields could.

**The pull request's text.**

> orders: spawn-storm-detect reads its pool and id lists through pipes
>
> `spawn-storm-detect` checks the pool with `jq -e 'type == "array"'
> <<<"$OPEN_BEADS"` and reads it again with a second here-string. Bash keeps a
> here-string of up to a pipe's buffer (64 KiB) in a pipe and writes a larger
> one to a temp file in `$TMPDIR`. Where `$TMPDIR` cannot hold that file or
> serve it back, jq fails on a pool that is valid. We saw it on a virtiofs
> mount, where jq reads the file as "Stale file handle" and exits 2; a full
> directory fails the write the same way. The script takes any jq failure for
> "not an array", so every sweep fails with "gc ready --unassigned did not
> answer a JSON array" and prints the start of a pool that begins `[{`. A pool
> under 64 KiB is unaffected, so a city's order can pass for a while and fail
> when its pool grows.
>
> The two loops that count the beads that came back and prune the closed ones
> read their id lists as here-strings as well. A read error ends a `while` loop
> without failing the script, so past a pipe the sweep skips its counts and
> alerts, or keeps closed beads in the ledger, and exits 0.
>
> This passes the pool, the seen file in the mail-failure rollback and the rig
> list to jq through a pipe, and feeds the two loops through a pipe, so nothing
> that grows with the pool needs a temp file at any size. It puts jq's own error
> in the message when jq fails.
>
> `TestSpawnStormDetectReadsAPoolLargerThanAPipeWithoutATempFile` runs the
> script over a 334 KB pool under a 32 KiB cap on the size of a file it can
> write. `TestSpawnStormDetectReadsIDListsLargerThanAPipeWithoutATempFile`
> watches `$TMPDIR` for the temp file bash makes for a larger here-string, over
> id lists of 70 KB that a sweep counts and prunes. Both fail on main and pass
> with this change, with the other `TestSpawnStormDetect` cases.
>
> Checked: `go test ./examples/gastown/ -run TestSpawnStormDetect` and
> `go test ./internal/bootstrap/packs/core/` pass.

**Its limits.** The cap in the first test stands in for the mount, and the
watch in the second names the file bash 5.3 makes (`sh-thd.*`) and needs inotify,
so it skips elsewhere; the real fault was seen only on virtiofs, with bash 5.3
and jq 1.8.2, and the tests were run only with that bash. The loops' failure was
shown with a stub in place of `gc`, not in a city, and a sweep over a list of
that size takes minutes, since it runs jq for each bead. The pull request has not
been checked against upstream's current main after the base above, and nothing
has been posted.

## Filing

The Mayor posts the pull request once its own review has passed, under
[the README's rule](README.md#filing).

## The harness's own cause

The trial's scratch cities set `TMPDIR` to a directory under their own tree on
`/var/mnt/scratch`, a virtiofs mount, where the live city's supervisor sets
none. That choice is the trial harness's, not the city's configuration, and
the pack changes no file of the city. A scratch city that must run orders over
a large pool without this patch sets `TMPDIR` to tmpfs.
