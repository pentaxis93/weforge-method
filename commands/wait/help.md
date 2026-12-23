# Record what a bead waits for

One run takes one form: `--proposal` with `--head`, for a proposal its owner
has to answer; `--for` or `--for-none`, for [other beads](#what-a-bead-waits-for);
or `--on` or `--off`, for [a hand's wait](#a-hands-wait).

## A proposal that waits for its owner

Write the wait's record on the bead a proposal belongs to, so that the city
knows the work waits for its owner and not that it has failed. Run it for a
hand's proposal or one the Mayor proposes; a build's close writes the record
for its own.

```sh
gc weforge-method wait <bead> --proposal <id> --head <commit> [--repo <path>] [--city <path>]
```

- `<bead>` is the bead the work belongs to: a part, or the phase bead of a
  plan.
- `--proposal <id>` is the proposal's identifier, as the forge contract gives
  it. A blank one is refused.
- `--head <commit>` is a full commit the factory has put on the proposal. A
  short one is refused. A head is recorded before it can reach the forge, so
  that its owner cannot merge a head the record lacks.
- `--repo <path>` is a checkout of the repository that stays. It defaults to
  the main checkout of the repository the working directory is in, which is
  not a hand's worktree, since a hand's worktree does not stay.
- `--city <path>` names the city whose store holds the bead, when the working
  directory's `gc bd` does not reach it.

### What it writes

Where the bead holds no `weforge.wait.proposal`, the proposal, the repository
(`weforge.wait.repository`) and the time (`weforge.wait.since`, UTC). Where the
head is not among `weforge.wait.heads`, the heads with the head added after
those held. Nothing else changes, so running it again writes nothing. A
bead whose record names another proposal is refused and nothing is written. The
bead is not set `blocked`.

### Who runs it

`ship` and the Mayor's form for a hand's branch, at the refusal to merge. A
round's hand, before each `propose` on the part's proposal.

### Output

On standard output, one line each:

```text
recorded: <key>
level: <bead>
```

`recorded:` names a key the run wrote; `level:` is printed when it wrote
nothing. A stored value that does not fit its layout is read as absent, with
one line on standard error.

### Exit status

`0` done or level; `1` a command failed; `2` a refusal, before any write.

## What a bead waits for

```sh
gc weforge-method wait <bead> --for <bead>:<merged|closed> [--for ...] [--city <path>]
gc weforge-method wait <bead> --for-none [--city <path>]
```

The order between beads that no one store can hold: between a plan's parts in
different scopes, and a wait that ends at a merge while its bead stays open.
The run states the whole order. It replaces `weforge.wait.for` and adds
nothing to it, so a wrong entry is mended by saying the order again. `--city`
defaults to `GC_CITY`, and each bead's scope is read from its ID's prefix.

`--for-none` records that the bead waits for no other. That is not the same as
a bead with no record, whose order is unknown.

### What satisfies an entry

- `<bead>:merged`: the named bead records `weforge.close.merged_commit`,
  whatever its status, or is closed with a reason that opens with `Merged as `
  and a commit of 7 to 64 hexadecimal digits. A bead closed any other way does
  not satisfy it.
- `<bead>:closed`: the named bead is closed.

For `:closed` within the bead's own scope the run also adds the store's
blocking edge, where there is none. It removes no edge, since nothing shows who
made one. Where a replaced entry has such an edge the run says
`still linked: <bead>`, and if only the old order asked for it, remove it with
`gc bd dep remove <this bead> <that bead>`. Until then the bead waits.

### What is refused

An entry that is not `<bead>:merged` or `<bead>:closed`, or is given twice; a
bead that names itself; a prefix no scope has; a bead the store does not
return; and an entry that closes a circle, which is sought along each named
bead's entries and unmet blocking edges. A refusal names what is wrong and
writes nothing. A bead further along such a chain that cannot be read fails
the run, and nothing is written.

### Output and exit status

```text
linked: <bead>
still linked: <bead>
recorded: weforge.wait.for
level: <bead>
```

`linked:` names an edge the run added, `still linked:` one a replaced entry
leaves, `recorded:` the key it wrote, and `level:` is printed when nothing
changed. The edges are written before the key, so a run cut short leaves the
old record, and the same command run again finishes it.

`0` done or level; `1` a command failed; `2` a refusal, before any write.

### Who runs it

`gc weforge-method derive`, from a plan's **Waits on:** line; the Mayor, for a
part whose plan does not say; and a hand that sets its bead aside for another
bead.

## A hand's wait

```sh
gc weforge-method wait <bead> --on <owner|liaison> [--city <path>]
gc weforge-method wait <bead> --off [--city <path>]
```

The key `weforge.wait.on` says that the hand holding the bead waits on its
`owner` or on the `liaison`, with no proposal or other bead to name. The sweep
reads such a bead as waiting and not failed: the hand is neither quiet nor gone,
whether or not it has a session. A hand that waits on its owner and has no
session is named in the report the sweep makes after a start of the city.

`--on` writes the key and `--off` removes it. Neither changes another key or the
bead's status, and running either again writes nothing. The hand sets the bead
`blocked` itself, and sets it back when the wait ends.

`--on` and `--off` refuse each other and every other form, and write nothing.
On standard output, one line each: `recorded: weforge.wait.on`,
`removed: weforge.wait.on`, or `level: <bead>`. Exit status is as for a
proposal.
