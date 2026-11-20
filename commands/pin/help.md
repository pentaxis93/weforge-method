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
move leaves in place). Then it fast-forwards the import checkout's default branch to the head,
makes a scratch copy of the city with each rig bound to an empty directory,
rewrites the `version` of the WeForge packs' imports in the copy, runs
`gc import install`, `gc lint` and `gc doctor` with the two `formulas-win`
checks there, stops the processes the checks started, opens a `route-audit`
task when the move changes a formula, a prompt, a check or the worker role,
which is information for the Mayor and holds no route back,
commits, proposes and merges the commit through `weforge-forge`, brings the
running checkout to it, runs `gc import install` in the running city and
removes the copy. In a city whose `capacity.toml` holds `[policy]` it then
runs `weforge-policy apply`, so that the routes fragment names the agents the
new pack has, and does the same after it finishes a move an earlier run left;
in a city of today's shape it does not. A failed `apply` does not undo the
move: the run says so and the `policy` check reports the fragment (a warning, or a failure where it
names an agent the new pack lacks) until `gc weforge-method policy apply` is
run. A failed check records a task and
mails once; the next runs leave that head alone while the task is open.

## Output

On standard output, one line each:

```text
level: pin <12 hex> is the head
waiting: programs <12 hex> differ from the head <12 hex> in <paths>
moved: pin <12 hex>..<12 hex>
moved: resumed the move to <12 hex>
policy: applied
policy: apply failed: <reason>
failed: <check> at <12 hex>
held: the check failed at <12 hex>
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
