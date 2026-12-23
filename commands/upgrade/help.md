# Upgrade the installed factory

Move the account's installed factory to the revision you give.

```sh
gc weforge-method upgrade <revision>
gc weforge-method upgrade --rollback
gc weforge-method upgrade --check
```

The factory is one profile of the account,
`~/.local/state/nix/profiles/weforge-factory`, so an upgrade is the account's:
it moves every city registered in Gas City's home (`GC_HOME`, or `~/.gc`) whose
`factory` link names that profile. It takes no city, and it is the same
whichever city it is run from. A registered city with no such link is neither
checked nor counted.

Nothing runs this command but its owner. No order runs it, no file names a
target, and nothing in the factory looks for a newer version. What follows a
branch is the owner's own timer, which gives the command the revision it found.

## The revision

`<revision>` is one of:

- a flake reference that names a revision, with `rev=` or a full commit, such as
  `git+file://<repository>?ref=main&rev=<commit>`;
- the store path of a built factory, whose `release.toml` names its revision. It
  is not built again.

A reference that names no revision is refused.

## A run

1. It takes the account's one lock. A run that cannot take it says `busy:`.
2. A revision held by an open task, after a failed check or a rollback, is not
   tried: `held:`.
3. A revision that is installed already is `level:`, and a task that waited for
   an upgrade is closed; a rollback that waits for a seam stays.
4. The target is built. A build that fails is recorded in one task with one mail
   to a Mayor, and the run says `waiting:`.
5. The target is checked in a scratch copy of each city, with the target's own
   programs: `gc lint`, the packs' `formulas-win` checks by `gc doctor`, and
   `weforge-settings check`, so that a target that cannot read a city's settings
   file is never switched to. In a city whose table holds `[policy]` and whose
   `city.toml` includes the routes fragment, the target's routes are rendered
   and loaded in the copy too, so that a target on which `policy apply` would
   fail is never switched to either. A clean git repository is copied as a detached
   worktree, any other city as its files. The city itself is not touched. A check
   that fails leaves a task in that city and one mail to its Mayor, the run says
   `failed:`, and the revision is held while the task is open.
6. A target that changes a route opens a `route-audit` task in each city.
7. The factory is switched only at a seam, when no dispatched build is in flight
   in any city. Otherwise a task records that the upgrade waits, and running the
   command again tries again.
8. In each city with routes, the target's are written into the fragment beside
   the installed ones and reloaded before anything moves, so that no load of
   the city resolves an agent of the new pack by the old routes. Where they
   cannot be, nothing is switched.
9. The profile moves to the target and the new routes are written alone. A city
   whose table holds `[policy]` then runs `policy apply`, which reloads softly;
   any other reloads softly. Where Gas City, the supervisor's unit, or what the
   starter and `gc` hand the supervisor changed, the unit is restarted, keeping
   its sessions. An apply that fails fails the run. An apply, reload or restart
   that did not happen is made by the next run that names the installed
   revision.

A target that adds an agent may, between the two writes of the fragment, make a
command run in that city fail for naming an agent the city lacks. Run it again.
Where a run was killed there, that city does not load until the next run, which
applies its routes again before it reads anything. By hand,
`weforge-policy apply --city <city>` does the same.

The tasks are labelled `weforge-upgrade`. Close the task of a failed check for
the revision to be tried again.

## Rollback and check

`--rollback` returns to the generation before the installed one, under the same
seam, and holds the revision it left. It checks that generation's settings and
routes first, and moves the routes as a run does.

`--check` changes nothing. It exits 0 when no upgrade waits, 1 when one does,
naming its case, target and since when, and 2 when it cannot read them.

## Exit status

`0` done, level, busy or waiting recorded; `1` a command failed; `2` refused.
