# Record that a proposal waits for its owner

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

## What it writes

Where the bead holds no `weforge.wait.proposal`, the proposal, the repository
(`weforge.wait.repository`) and the time (`weforge.wait.since`, UTC). Where the
head is not among `weforge.wait.heads`, the heads with the head added after
those held. Nothing else changes, so running it again writes nothing. A
bead whose record names another proposal is refused and nothing is written. The
bead is not set `blocked`.

## Who runs it

`ship` and the Mayor's form for a hand's branch, at the refusal to merge. A
round's hand, before each `propose` on the part's proposal.

## Output

On standard output, one line each:

```text
recorded: <key>
level: <bead>
```

`recorded:` names a key the run wrote; `level:` is printed when it wrote
nothing. A stored value that does not fit its layout is read as absent, with
one line on standard error.

## Exit status

`0` done or level; `1` a command failed; `2` a refusal, before any write.
