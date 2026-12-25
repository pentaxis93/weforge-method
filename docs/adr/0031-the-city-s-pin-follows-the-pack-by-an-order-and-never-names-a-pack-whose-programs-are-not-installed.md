# 31. The city's pin follows the pack by an order and never names a pack whose programs are not installed

Date: 2026-11-15

## Status

Proposed

Amends ADR [19](0019-the-weforge-pack-is-the-method-in-the-city.md).

Superseded 2026-12-23 by [ADR 0062](0062-the-factory-is-upgraded-at-its-owner-s-command.md) for a city of an installed factory. A city still pinned through `packs.lock` keeps this rule, with the order in its own files, until it runs an installed factory.

Amended 2026-12-23 by [ADR 0067](0067-a-move-of-the-pack-leads-the-new-routes-in-ahead-of-it.md): in a city of the policy's shape the move leads the new routes in ahead of the pack, and a failed `policy apply` fails the run.

## Context

[ADR 0019](0019-the-weforge-pack-is-the-method-in-the-city.md) made delivery the
flake's package on Babbie plus the city's pin in `packs.lock`, and left the pin
to move by hand "to a compatible commit". The pack's orders, commands and gate
call its programs by name on `PATH`, so a pack commit and an installed build must
agree on the programs' contracts. A pin that moved ahead of the programs named
a pack whose commands called programs that did not yet exist; a pin that stayed
behind kept a merged change out of the city.

Moving it by hand made each merge wait for someone to remember, and made the
pin a question a reader could not answer from its commit. The first idea was to
compare the pack's text and leave the pin where nothing the city reads had
changed. An outside review showed what that costs: a list of paths whose first
omission would leave the pin behind with nothing saying so, and a pin whose
commit no longer says whether it is level.

The arc's principle governs the answer: a distribution supplies the minimum
glue, and users adapt to the system, so the city's pin follows the pack and not
the other way round.

## Decision

The pack supplies one program, `weforge-pin`, and a city-scoped order, `pin`,
that runs it on a cooldown with no work gate, beside the bridge and the wake.
`gc weforge-method pin` runs it by hand. Each run brings the pin level or says
why it cannot. The order's interval and timeout may be changed by the city.

It compares three commits of weforge-method. The pin is the commit of the
`packs.lock` entry for the pack. The head is the forge's default branch, read
through `weforge-forge` in the checkout the city imports the pack from. The
installed build is the commit `weforge-forge --version` prints, read from
Babbie's system profile and never from a path an order's override sets. The
programs are level when nothing differs between the installed commit and the
head under `src/`, `Cargo.toml`, `Cargo.lock`, `flake.nix`, `flake.lock`, `nix/`
and `rust-toolchain.toml`. A build that prints no commit, or a commit the
checkout lacks, differs.

| The pin | The programs, installed to head | The run |
| --- | --- | --- |
| is the head | the same | does nothing: the pin is level |
| is not the head | the same | moves the pin to the head |
| either | differ | waits |

The pin therefore never names a pack whose programs are not installed, and once
they are installed it names the head. Every merge moves it, one that touched
only documents or tests too.

**The move** is made in a scratch copy of the city, not in the running one. The
copy is a worktree of the city at its own default branch, with each rig bound to
an empty directory inside it, so that `gc` resolves the rigs and their formulas
there and opens none of the running rigs' stores. In the copy the run rewrites
the `version` of the WeForge packs' imports, in `pack.toml` and in the rig and
default-rig tables of `city.toml`, to the head, and nothing else. It then runs
`gc import install`, `gc lint` and `gc doctor` with the two `formulas-win`
checks, each with an environment that names no city, store or runtime but the
copy's own. It stops the store processes those checks started for the copy.
When the move changes a formula, a step's prompt, a check, the worker role or a
program a step or gate runs, it opens a `route-audit` task before the pin
moves, naming the files and the pins,
as information for the Mayor, which holds no pair back
([ADR 0027](0027-a-route-s-proof-belongs-to-a-pair-and-is-kept-standing.md)).
It then commits the three files, proposes and merges the commit on the city's forge through
`weforge-forge`, brings the running checkout to it and runs `gc import install`
there. The copy is removed on every path out. The move's progress is kept in a
state file written whole by rename, and a run that finds an unfinished move
resumes it before reading anything else, so the pin never reads level with an
install undone.

**A proposal that cannot merge** is not merged again and again. Resuming is for
a merge that can still succeed. Where the default branch has moved so that the
recorded proposal cannot fast-forward it, and the proposal still ends in the
commit the factory made, the run deletes it and makes the move again from the
branch as it now is; a rebase of the old commit was rejected, since the move is
cheap to make afresh and its checks then run on what will be merged. Any other
refusal, but those that only say not yet (the operator's merge, checks still
running), and a proposal closed without a merge, is recorded in a task, mailed
once and holds the head, and the proposal is left untouched, so the factory
never replaces a commit it did not make.

**Waiting and failure.** A run that waits records it in one task in the city's
scope, which names the head, the installed commit and what differs, and mails
the Mayor once. A moved head rewrites the task and mails nothing. When the
installed build is level, the next run moves the pin and closes the task. A
check that fails in the copy touches nothing of the running city: the run
removes the copy, records a `check-failed` task with the output, mails once, and
does not try that head again while the task is open. An urgent fix to a program
may run ahead of Babbie's from a path override in `city.toml`, which the waiting
task records and which is removed before the task closes.

**The check.** `weforge-method:pin-level` passes when the pin is the head and the
programs are the head's. Otherwise it warns, naming which of the three is behind
and whether a waiting task records it, and it warns while an override sets a
path.

## Consequences

A merge reaches the city within one bridge period once Babbie has the programs,
and the delivery procedure's last step is no longer a person's. The Mayor
carries the gap while the pin waits: the input in pentaxis93-nix-config, the
pin in weforge-infra and the deploy from a workstation.

The city's own repository is where the city writes to its `main` with no review.
The pin is the city's runtime state and the copy has proved it before the
commit, so this is the arc's decision and not a new exception.

The move leaves the pack cache alone, since a build running when the pin moves
may still read the pack it started under. The clone of the pin just left is
pruned later by the sweep ([ADR 0030](0030-what-merged-work-leaves-is-removed-by-the-step-that-confirms-the-merge.md)).

The installed path and the program paths are stated in
[the delivery procedure](../delivery.md), and a program that moves outside them
is a path the pin does not watch.

## Note, 2026-12-23 (change-path)

The deploy that levels the programs now runs from Babbie, by weforge-infra's
restart deploy, which Babbie's next boot confirms or the host rolls back
([the delivery procedure](../delivery.md), step 2). "Deploy from a workstation",
above, holds for a change to weforge-infra's protected paths and for recovery.
