# Bring the city's pin level with the pack

Move the city's pin of weforge-method to the head of its default branch, when
the programs installed on this machine are the head's. The `pin` order runs
this every ten minutes; run it by hand to see why the pin is where it is.

```sh
gc weforge-method pin [--check]
```

`--city <path>` names the city when `GC_CITY`, which gc sets for a pack
command, does not. Without either the command is refused.

## What it compares

Three commits of weforge-method: the pin (`commit` of the `packs.lock` entry
for the import in `pack.toml`), the head of the default branch
(`weforge-forge default-branch` in the checkout the import names), and the
installed build (`weforge-forge --version` run from
`/run/current-system/sw/bin/weforge-forge`, never from `PATH`). The programs
are level when nothing differs between the installed commit and the head under
`src/`, `Cargo.toml`, `Cargo.lock`, `flake.nix`, `flake.lock`, `nix/` and
`rust-toolchain.toml`. A build that prints no commit differs.

| The pin | The programs | The run |
| --- | --- | --- |
| is the head | the same | does nothing |
| is not the head | the same | moves the pin to the head |
| either | differ | waits |

A run that waits keeps one open task labelled `weforge-pin` in the city's
scope and mails the Mayor once. The next run that finds the programs level
moves the pin where it is not the head and closes the task.

## The move

It first finishes a move an earlier run left (`pin.json` in the pack's own
directory for the city, `<city>/.gc/runtime/packs/weforge-method`, which the
move leaves in place), as [below](#a-proposal-that-did-not-merge). Then it fast-forwards the import checkout's default branch to the head,
makes a scratch copy of the city with each rig bound to an empty directory,
rewrites the `version` of the WeForge packs' imports in the copy, runs
`gc import install`, `gc lint` and `gc doctor` with the two `formulas-win`
checks there, stops the processes the checks started, opens a `route-audit`
task when the move changes a formula, a prompt, a check, the worker role or a
program a step or gate runs (`weforge-forge`, `weforge-evidence-check`,
`weforge-merged-check`, `weforge-stop` and `weforge-close`, with the modules
their code names), which is information for the Mayor and holds no route back,
commits, proposes and merges the commit through `weforge-forge`, brings the
running checkout to it, runs `gc import install` in the running city and
removes the copy. In a city whose `capacity.toml` holds `[policy]` it then
runs `weforge-policy apply`, so that the routes fragment names the agents the
new pack has, and does the same after it finishes a move an earlier run left;
in a city of today's shape it does not. A failed `apply` does not undo the
move: the run says so and the `policy` check reports the fragment (a warning, or a failure where it
names an agent the new pack lacks) until `gc weforge-method policy apply` is
run. A failed check records a task and
mails once; the next runs leave that head alone while the task is open. Where
the city's default branch already holds the move, made by another since the
running checkout was brought level, there is nothing to propose: the run
brings the checkout to that branch and installs.

## A proposal that did not merge

A move left after its merge is finished; a running checkout that was since
brought past the merged commit counts as brought to it. A move left at its
proposal is merged by the next run. When that merge does not
succeed, the run reads the proposal and the city's default branch:

- A proposal the forge holds merged, by the operator, is finished: the checkout
  is brought to the merged commit.
- A proposal closed without a merge, archived or made a draft, records one
  `merge-refused` task, as below.
- An open proposal whose head is still the factory's commit, on a default
  branch it can no longer fast-forward, is deleted, and the run makes the move
  again from that branch. A proposal that cannot be deleted stays open and is
  said (`left:`).
- Any other refusal but `operator-merge` and `ci-pending`, which say not yet,
  and any failed merge of another's revision on a branch that moved, records one `merge-refused` task and
  mails once, leaves the proposal as it is, and leaves that head alone while
  the task is open. So a proposal revised by someone else is never replaced,
  and a `target-moved` refusal the branch's reading does not bear out is not
  tried again.
- Otherwise (a proposal waiting for the operator or for its checks, a merge
  that failed with no refusal, or a proposal or branch that could not be read) the record is kept
  and the next run tries again.

## Output

On standard output, one line each:

```text
level: pin <12 hex> is the head
waiting: programs <12 hex> differ from the head <12 hex> in <paths>
moved: pin <12 hex>..<12 hex>
moved: resumed the move to <12 hex>
dropped: proposal <id>, which the target moved past
failed: merge of <id> at <12 hex>: <reason>
left: proposal <id> stays open: <reason>
policy: applied
policy: apply failed: <reason>
failed: <check> at <12 hex>
held: the check failed at <12 hex>
held: the merge was refused at <12 hex>
opened: route-audit for <12 hex>
blocked: <checkout>: <reason>
left: override <order> sets PATH
```

With `--check`, which changes nothing, `behind:` names each of the three that
is behind, `recorded:` or `unrecorded:` says whether a waiting task records the
programs, `override: <order> sets PATH` names each order whose override in
`city.toml` sets `PATH` (it does not change the status), and `level:` is
printed when none of the three is behind.

## Exit status

`0` done or level (with `--check`, level); `1` a command failed, the import
checkout could not move (`blocked:`), or with `--check` the pin is not level;
`2` a refusal, such as a missing city or a pin or head that cannot be read.
An installed build that cannot be read is `unknown` and differs from the head.
