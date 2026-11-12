# Clean close: implementation plan

Date: 2026-11-12. Status: planned by the Mayor's session on 2026-11-12,
approved by the Mayor on 2026-11-12. Slug: `clean-close`. Home: weforge-method,
the WeForge pack. Change 7 of the city upgrade (`gascity-adoption`), planned
from the approved spec
`docs/superpowers/specs/2026-11-12-clean-close-design.md` in this
repository, as revised on 2026-11-12 from this plan's spike, and the arc's
record in the weforge repository,
`docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`.

> **For agentic workers:** parts 1 and 5 are rig parts built by the
> dispatched path (`superpowers-build-from-convoy` over one convoy each,
> slung by the Mayor), and part 6 is the third, made into beads by
> `gc weforge-method derive` from its section of this plan. A task's brief is
> what its bead carries. For parts 1 and 5 the bead carries the brief with
> this plan's Global Constraints and Decisions, and nothing else of the plan
> is needed; a derived part's bead carries its task's section alone, which is
> written to stand by itself. Parts 2, 3, 4 and 7 are worked by hands and by
> the Mayor. Steps use checkbox (`- [ ]`) syntax.

**Goal:** the step that confirms a merge removes what the work left, for a
dispatched part and for a hand, by one program that removes only what it can
prove merged or empty; the city's pin follows the pack by an order and never
names a pack whose programs are not installed; publish proposes the stacked
worktree's last head instead of assembling a copy; and a check shows what is
left behind.

**Architecture:** part 1 builds, in the pack's crate, the forge contract's
`delete-ref` and `branches` on the Radicle adapter, the build commit every
program prints, `hand`'s two changes, `weforge-close` with its entries
`build`, `hand` and `sweep`, the `left-behind` check, `weforge-pin` with its
order, command and the `pin-level` check, and the two records. Parts 2 and 3
deliver the programs to Babbie. Part 4 moves the pin by the program by hand
and runs the sweep's first run. Part 5 re-pours publish, the pointers,
`ship`, the hand's prompt, the `radicle` skill, the fragment and the
documents, so that every merge runs `close`; its merge is the first the
order follows with no hand, and opens the route audit. Part 6, derived,
writes weforge-commons' record and is the route's proving run and the
drill's dispatched half; part 7 is the drill's hand half.

**Tech Stack:** Gas City 1.5.1+7497, bd 1.3.2, Dolt 2.6.2, pinned in
pentaxis93-nix-config; gascity-packs at `0b0d962`; both WeForge packs at the
city's pin `3951ca0` until part 4; Rust 1.98.1 in the pack's crate with its
existing dependencies and no new one (weforge-commons' ADR 0014); POSIX
`sh` for command shims and check scripts; Nix flakes; Radicle 1.10.3.

**Spec:** `docs/superpowers/specs/2026-11-12-clean-close-design.md`
(weforge-method).

## Global Constraints

Every dispatched task's brief includes these.

- Gas City 1.5.1+7497, bd 1.3.2 and Dolt 2.6.2 are pinned in
  pentaxis93-nix-config. Gas City's source at v1.5.1 is at
  `/var/mnt/scratch/gascity-src/gascity`, read only; nothing in this change
  edits upstream or prepares a contribution.
- The principles bind every task: a distribution supplies the minimum glue,
  users adapt to the system, and a close removes only what it can prove is
  merged or empty, lists what it leaves and why, and removes work that will
  never merge only on a decision someone recorded. No timer, name or age
  decides that work is finished.
- The city's scope is bridged to the public weforge repository and a rig's
  scope to its repository: every bead, mail, patch, commit message, report
  and test fixture is public text, names the change by its slug,
  `clean-close`, never by a store ID, and carries no credential, key or ping
  URL. `close` and `pin` print store IDs only on standard output, which the
  pointer records on the build root in the rig's scope; no mail or proposal
  carries one.
- Every read and every removal on a forge goes through `weforge-forge`.
- A decision about the pack is a record in weforge-method's series at the
  next free number in `docs/adr/` at the build, Proposed until a release
  contains it (ADR 0001), naming no model or version. A record another one
  changes gains `Amended <date> by [ADR NNNN](<file>): <what>.` under its
  Status.
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows. No em-dashes in any text.
- weforge-method's `Checks:` line, which publish's preflight runs, is `nix
  flake check`. A task's own verification runs the smaller checks it names,
  each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt
  --check`.
- On Babbie `cargo` is the compute-pool client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/clean-close/target`. A tool call ends
  after ten minutes, so `nix flake check` is started detached (`setsid -f
  nohup nix flake check < /dev/null >
  /var/mnt/scratch/clean-close/<task>-check.log 2>&1`) and read from the
  log's end. One Nix command at a time; `free -m` first, stop below 1 GiB
  available.
- Programs start children as the pack's programs do (`src/process.rs`), with
  an explicit environment and `gc --city <city>` on every call, and name the
  rig in every store call (`gc --city <city> bd --rig <rig> ...`), the rig
  found from a bead ID's prefix in `gc --city <city> rig list --json` as
  `weforge-stop` finds it.
- Tests run programs against the test double (`src/bin/test_double.rs`,
  answers mode: canned answers keyed by the program's name and its exact
  arguments, popped per call, and the call log), in `tests/stop.rs`'s and
  `tests/hand_command.rs`'s style; tests that need real git repositories
  make them in a temporary directory, as `tests/hand_command.rs` does. Prompt,
  skill and fragment tests squash the text and assert phrases, in
  `tests/publish.rs`'s and `tests/fragment.rs`'s style.
- The build runs on `main` as it stands at the sling. Where the GitHub
  adapter's part has landed first, the Radicle adapter sits behind a seam in
  `src/forge/`; a brief that changes a file names its change by content, and
  the task applies it to the text it finds.
- Historical records under `docs/evidence/` and `docs/superpowers/` keep
  their words; only the documents a task names are rewritten.
- A part's blockers form one chain: each task is blocked by the one before
  it alone.

## Review Focus

Inputs the spec implies that no task's tests exercise by themselves; each
line's test is added to the task that owns it.

1. **A commit no merge holds.** A hand's branch with one commit past the
   default branch's head, or a forge branch whose tip is not on it: `close
   hand` refuses with exit 2 and removes nothing, and the sweep lists the
   branch and removes nothing (Tasks 1.4, 1.6).
2. **A path through the link.** The worktree named through the rig's
   `worktrees` link and by its real path is the same worktree: `close hand`
   compares real paths and `hand` prints the real one (Tasks 1.3, 1.4).
3. **A close from inside.** `close hand` run by the session it closes
   detaches before the close, and the detached copy finishes every later
   step (Task 1.4).
4. **A late write.** A directory removed by `close hand` that comes back
   holding only `.gc/tmp/skill-catalog-<template>.b64` within the look-again
   time is removed again, and one that comes back holding anything else is
   left and reported (Task 1.4).
5. **A checkout that cannot move.** A rig's checkout on another branch, with
   a change to a tracked file, or with a local commit past the forge's head:
   `close build`, `close hand` and the sweep leave it and say what blocked
   it, and the pin's run, whose import checkout is such a checkout, moves
   nothing and says why (Tasks 1.5, 1.6, 1.7).
6. **A move that changes the route.** A pin move whose diff touches a
   formula, a step's prompt, a check or the worker role opens exactly one
   `route-audit` task before the commit; one that touches only documents
   opens none (Task 1.7).

---

## What the spike settled

Run on 2026-11-12, 15:55Z to 17:05Z, from Babbie, by this plan's session;
the log, item by item with each command and its result, is
`/var/mnt/scratch/clean-close/plan/results.md`, the traces and probes under
`spike/` beside it, and the reads of Gas City's source at v1.5.1 in
`gc-source-reads.md` there. Every `gc` call ran under `env -i` with `HOME`,
`XDG_RUNTIME_DIR`, `TMUX_TMPDIR` and `GC_HOME` inside the spike, traced for
every exec and connection; no command named the running city except reads,
nothing registered with a supervisor, no session of the running city was
touched, and every scratch process and the scratch worktree were removed at
the end.

- **The scratch copy (run).** A detached worktree of the city at its `main`
  with `.gc/site.toml` copied in installed weforge-method's head (two
  `version` lines in `pack.toml`, ten in `city.toml`, nothing else), and
  `gc lint <copy>` passed, both without connecting anywhere. With the
  running city's rig bindings, `gc rig list`, which both `formulas-win`
  checks run first, connected to every rig's store proxy of the running
  city. With each rig bound to an empty scratch directory, nothing connected
  to the running city, `gc formula --rig weforge-method show publish --json`
  was identical, and at the head `weforge-method:formulas-win` passed and
  `weforge-superpowers:formulas-win` passed alone with `--check-timeout 5m`
  (at the default minute it was abandoned). Each `gc rig list` in the copy
  starts a Dolt server for the copy's own scope with a watchdog daemon, both
  outliving the command. **Settled:** the move as the spec states it,
  Decisions "The pin's move".
- **The import checkout (run).** With the head only on a remote-tracking
  ref of the checkout, install failed, `unable to read tree`; after a
  fast-forward of the local `main`, it passed. **Settled:** the move's first
  step.
- **The pointer's wait (read).** `gc session wait --on-beads --sleep`
  refuses without a controller; the source has it drain and kill the
  session and start it again, resuming its conversation, when the beads
  close. Not run, since a controller is the running city's. **Settled:** the
  pointer's wait stays as it is in this change; the run is the Mayor's (Left
  to the Mayor).
- **Radicle's branch delete (run).** On a private repository made for the
  spike and removed after: a push of the empty ref under git's
  `--force-with-lease` deletes the branch from the node's namespace in
  storage, a stale lease is refused `(stale info)`, and the delete of a ref
  storage does not hold is rejected `not found`. **Settled:** Task 1.1.
- **A close from inside (run).** In a minimal scratch city, a script in a
  session's pane that ran `gc session close` on its own session died before
  the command returned, in the foreground and under `setsid -w`; under
  `setsid -f` it outlived the close (16 seconds), removed the directory and
  went on. **Settled:** Task 1.4's detach.
- **The late write (read).** The reconciler writes the skill catalog into
  every open session's directory on each tick, and sees a close made by `gc
  session close` at its cache's next reconcile, 30 to 120 seconds, with a
  30-second patrol tick: about two and a half minutes. Not run, since it
  needs a controller. **Settled:** `close hand` looks again for 150 seconds;
  the drill reads the real gap (Task 7.2).
- **A session's litter (read, and seen on the machine).** A Claude
  session's directory holds `.gc/` (`settings.json`, `tmp/`, `scripts/`)
  and `.claude/skills/`; a Codex session's `.agents/` and `.codex/`. Seven
  hand directories hold only the catalog file, an empty `weforge-method.hand`
  stands in each worktrees root, and two copies of the city that `gc` loaded
  hold `.gc/scripts/gc-beads-bd.sh`. **Settled:** Decisions "The litter".

## Decisions this plan makes

Within the spec and its "Left to the builder", settled here so that every
brief can carry them.

- **The litter** is the four directory names `.gc`, `.claude`, `.agents`
  and `.codex` at a worktree's top level, the constant `LITTER` in
  `src/litter.rs`: the directories Gas City and its providers write into a
  session's directory, as the spike read and saw them. A directory holds
  nothing but litter when every entry at its top is one of them; an empty
  directory holds nothing. Litter is only ever untracked: a change to a
  tracked file under one of these names is a change like any other.
  `.mcp.json` is not litter: the city tracks one by hand.
- **`weforge-close`'s interface.** A program of the crate, `src/close.rs`
  (with `src/close/` for its entries where the file grows) and
  `src/bin/close.rs`, run as `gc weforge-method close` through
  `commands/close/run.sh` (`exec weforge-close "$@"`), help at
  `commands/close/help.md` in `commands/hand/help.md`'s form:
  - `weforge-close build <build root> [--rig <rig>] [--discard] [--city <path>]`
  - `weforge-close hand <rig|city> <slug> [--repo <path>] [--proposal <id>] [--discard] [--city <path>]`
  - `weforge-close sweep [--dry-run] [--city <path>]`

  The city is `--city`, else `GC_CITY`, refused without either.
- **Its lines,** one each on standard output: `removed: <kind> <path or
  ref>`, `closed: <kind> <id>`, `recorded: <kind> <id> <key>`, `moved:
  <checkout> <old 12 hex>..<new 12 hex>`, `gone: <kind> <path or ref>` for a
  thing already absent, `left: <kind> <path, ref or id>: <reason>`,
  `waiting: <path> for Gas City's last write`, `returned: <path> at <UTC>,
  its newest file written at <UTC>: <entries>` for a directory that came
  back, printed before it is removed again, `detached: <pid>`; in a dry
  run `would-remove:`, `would-close:` and `would-move:` in place of
  `removed:`, `closed:` and `moved:`, and `untracked: <checkout> <path>` for
  litter that shows in a checkout's `git status`. Kinds: `worktree`,
  `branch`, `forge-branch`, `parked-ref`, `directory`, `working-directory`,
  `report`, `session`, `convoy`, `part`, `proposal`, `store-process`,
  `pack-clone`, `checkout`. Exit 0 done; 1 a command it ran failed, after
  every later step has run; 2 a refusal or invalid arguments, before
  anything is changed.
- **A merge recorded on a part** that `close build` leaves open:
  `weforge.close.merged_commit=<40 hex>` and `weforge.close.merged_at=<UTC,
  RFC 3339>`, set with `gc --city <city> bd --rig <rig> update <part>
  --set-metadata`. Whoever closes the part's last task closes the part with
  the reason `Merged as <commit>`.
- **What is merged.** A build's: `weforge-forge --repo <repository> state
  <proposal>` answers `status` `merged`, a `head` equal to
  `weforge.publish.tested_commit`, a nonempty `merged_commit` and `ci`
  `pass` or `none`, the merged check's rule (`src/merged.rs`, made a public
  function `merged_commit(state: &Value, tested: &str) -> Option<String>`
  that both use). A hand's: `git merge-base --is-ancestor <tip> <head>` with
  the head `weforge-forge --repo <repo> default-branch` answers, or the
  `--proposal` reading merged as above with `head` the tip.
- **Bringing a checkout level.** In a repository whose checkout is on the
  forge's default branch with nothing in `git status --porcelain
  --untracked-files=no`: `git -C <repo> merge --ff-only <commit>`. Any other
  case, or a refused merge, is `left: checkout <repo>: <what blocked it>`.
- **Who a store process belongs to.** The process table read from
  `/proc/<pid>/cmdline`, behind a seam the tests fill. Two forms tie a
  process to the scope at `<root>`: a proxied scope's `bd db-proxy-child
  --root <root>/.beads/dolt` with its `dolt sql-server --config
  <root>/.beads/dolt/config.yaml`, and a managed scope's `gc
  __gc-managed-dolt-scope-watchdog <root>/.gc/runtime/packs/dolt/...` with
  its `dolt sql-server --config <root>/.gc/runtime/packs/dolt/dolt-config.yaml`,
  as the spike saw. The sweep stops a scope's processes only when `<root>`
  is a path named in the city's `.gc/scope-ownership.json` and is neither
  the city's path nor a path in `gc --city <city> rig list --json`; it sends
  `SIGTERM` to what restarts the server first (the proxy or the watchdog),
  then to the server, and prints `removed: store-process <pid> <root>`.
- **The litter's exclusion.** The sweep appends to `<git common
  dir>/info/exclude` of each rig's repository and the city's, once, the
  block `# weforge-close: a session's files` followed by `/.gc/`,
  `/.claude/`, `/.agents/` and `/.codex/`, when that marker line is absent.
- **`close hand`'s look-again** lasts `WEFORGE_CLOSE_LOOK_AGAIN` seconds,
  default 150, the spike's estimate from the source (a cache reconcile of
  up to 120 seconds and a 30-second patrol tick), which the drill measures
  and the variable lets the city change; it polls every 5 seconds; tests set
  it to 1.
- **A close from inside.** `close hand` is run by the session it closes when
  `GC_ALIAS` equals the session's alias or `GC_SESSION_ID` its id. It then
  forks; the parent prints `detached: <child pid>` and exits 0 at once; the
  child calls `setsid`, then waits until its parent has exited
  (`libc::getppid()` no longer the parent's pid, polled every 100 ms), so
  that it is outside both the pane's process tree and its process group, as
  the spike's surviving probe was, and only then runs every step
  (`libc::fork`, `libc::setsid` and `libc::getppid`, which the crate's
  `libc` already offers). The child's
  output goes to `<city>/.gc/runtime/packs/weforge-method/close-hand-<slug>.log`,
  which the hand's prompt names.
- **`weforge-forge --version`** prints `weforge-forge <commit>`, the commit
  40 hex digits or `unknown`; every program of the crate prints `<name>
  <commit>` for `--version`, clap's own output with the commit as the
  version, and `weforge-merged-check`, which parses no arguments, by
  answering `--version` itself. The commit is the build-time environment
  variable `WEFORGE_BUILD_COMMIT`, read with `option_env!` in
  `src/version.rs`, which the flake sets to `self.rev or "unknown"`.
- **`weforge-pin`'s interface.** `src/pin.rs` and `src/bin/pin.rs`, run by
  the order and as `gc weforge-method pin` through `commands/pin/run.sh`,
  with help at `commands/pin/help.md`: `weforge-pin [--check] [--city
  <path>]`. Lines: `level: pin <12 hex> is the head`, `waiting: programs
  <12 hex> differ from the head <12 hex> in <paths>`, `moved: pin <12
  hex>..<12 hex>`, `failed: <check> at <12 hex>`, `held: the check failed at
  <12 hex>`, `opened: route-audit for <12 hex>`, `blocked: <checkout>:
  <reason>`. Exit 0 done or level; 1 a command failed; 2 refused. With
  `--check` it changes nothing and exits 0 when level, 1 when not, naming
  which of the three is behind and whether a waiting task records it, and 2
  when it cannot read them.
- **The three commits.** The pin: `commit` of the `packs.lock` entry whose
  key is `[imports.weforge-method]`'s `source` in the city's `pack.toml`.
  The import checkout: that `source`'s `file://` path. The head: `head` of
  `weforge-forge --repo <checkout> default-branch`. The installed build: the
  second word of `weforge-forge --version` run from the installed
  path: the program at `/run/current-system/sw/bin/weforge-forge`, Babbie's
  system profile, where pentaxis93-nix-config installs the package and
  which the supervisor's `PATH` directory joins (`modules/gascity.nix`,
  `gascity-supervisor-path`); read on Babbie on 2026-11-12, both resolve to
  the same build. Never one an order's override puts ahead of it. `WEFORGE_PIN_INSTALLED_FORGE` names another path, for
  the tests alone. `docs/delivery.md` states the path.
- **The programs' paths,** the constant `PROGRAM_PATHS` in `src/pin.rs` and
  the list in `docs/delivery.md`: `src/`, `Cargo.toml`, `Cargo.lock`,
  `flake.nix`, `flake.lock`, `nix/` and `rust-toolchain.toml`. The installed
  build and the head are level when `git -C <checkout> diff --quiet
  <installed> <head> -- <paths>` exits 0; `unknown`, or a commit the
  checkout lacks, differs.
- **The pin's tasks** are in the city's scope, labelled `weforge-pin`, with
  `weforge.pin.case` `waiting` or `check-failed`, `weforge.pin.head`,
  `weforge.pin.installed` and, while an order's override sets a `PATH`,
  `weforge.pin.overrides=<order names>`. Titles: `weforge: the pin waits for
  weforge-method's programs at <12 hex>` and `weforge: the pin's check failed
  at weforge-method <12 hex>`. A run finds them with `gc --city <city> bd
  list --label weforge-pin --status open --json`. A level run that finds an
  override still setting a `PATH` moves the pin and leaves the waiting task
  open, with `left:`; the run after the override is gone closes it.
- **The pin's mail:** `gc --city <city> mail send mayor --notify --from
  controller --dedup weforge.pin.<case>.<12 hex of the head> -s <the task's
  title> -m <two lines: the case, and "Read gc --city <city> bd list --label
  weforge-pin">`, once per task; `<case>` is `waiting`, `check-failed` or
  `route-audit`.
- **The `pin` order,** `orders/pin.toml`: `scope = "city"`, `no_work_gate =
  true`, `trigger = "cooldown"`, `interval = "10m"`, `timeout = "20m"`,
  `exec = 'weforge-pin'`. The interval is the builder's by the spec and the
  bridge's cooldown, so that a merge reaches the city within one bridge
  period; the timeout covers an install, `gc lint` and two checks at the
  five-minute check timeout the spike needed, with room. The city may
  change either through `[[orders.overrides]]`.
- **The pin's move,** in the spec's eight steps:
  1. In the import checkout, fast-forward local `main` to the head as
     "Bringing a checkout level" says; when it cannot, print `blocked:` and
     change nothing.
  2. The scratch copy is `git -C <city> worktree add --detach
     <city>/.gc/worktrees/weforge-pin.<12 hex of the head> <the city's
     default-branch head>`, a copy of that name left by an earlier run being
     removed first. Its `.gc/site.toml` is the running city's with each
     `[[rig]]`'s `path` set to `<copy>/.gc/weforge-pin-rigs/<rig name>`, an
     empty directory it makes.
  3. It rewrites the `version` line of `[imports.weforge-method]` and
     `[imports.weforge-superpowers]` in `pack.toml`, and of each
     `[rigs.imports.weforge-method]`, `[rigs.imports.weforge-superpowers]`,
     `[defaults.rig.imports.weforge-method]` and
     `[defaults.rig.imports.weforge-superpowers]` in `city.toml`, to
     `sha:<head>`, by those tables' `version` lines alone, and refuses when
     the rewrite changes any other line.
  4. `gc --city <copy> import install`; `gc --city <copy> lint <copy>`; `gc
     --city <copy> doctor --check-timeout 5m --check
     weforge-method:formulas-win --check weforge-superpowers:formulas-win`.
     Every `gc` call in the copy runs with an explicit environment built as
     `src/process.rs` builds one, from which `GC_CITY`, `GC_CITY_PATH`,
     `GC_CITY_RUNTIME_DIR`, `GC_PACK_STATE_DIR`, `GC_RIG`, `GC_DIR`,
     `GC_SESSION_ID`, `GC_ALIAS`, `GC_STORE_SCOPE`, `BEADS_*` and every
     `GC_DOLT_*` are removed, so that nothing but `--city` names a city or a
     store; `HOME`, `PATH` and `GC_HOME` are kept, the pack cache being the
     machine's.
  5. It stops the copy's own store processes, the managed scope's
     `gc __gc-managed-dolt-scope-watchdog` whose command line names
     `<copy>`, then the `dolt sql-server` whose `--config` is under
     `<copy>/.gc/runtime/packs/dolt/`, with `SIGTERM`, and nothing else.
  6. The route changes when `git -C <checkout> diff --name-only <pin> <head>`
     names a path under `formulas/`, `assets/`, `doctor/` or `agents/` at the
     pack's root or under `methodologies/superpowers/`. Then, before the
     commit, it opens one task in the city's scope labelled `route-audit`,
     titled `weforge: route audit for the pin's move to weforge-method <12
     hex>`, whose description names those paths, the old and new pins and
     the gascity packs' pin, and mails as above with the case `route-audit`.
  7. In the copy, `git commit` of `pack.toml`, `city.toml` and `packs.lock`
     with the subject `Move the WeForge packs' pin to <12 hex>`; `weforge-forge
     --repo <copy> propose --head <commit> --base <base> --title <subject>
     --body-file <file>` and `weforge-forge --repo <copy> merge <id>`; in the
     running city, bring the checkout level to the merged commit and run `gc
     --city <city> import install`.
  8. `git -C <city> worktree remove --force <copy>` and the directory's
     removal; on every path out after step 2, failures included.

  The move's progress is kept in `$GC_PACK_STATE_DIR/pin.json` (the
  variable as gc sets it for an order and a pack command, else
  `<city>/.gc/runtime/packs/weforge-method/`), written whole by rename: the
  head being moved to, the city commit, the proposal's ID and the last step
  done. A run that finds a move unfinished resumes it before reading
  anything else: a proposal recorded and open is merged, never proposed
  again; a merge done brings the running checkout level; a checkout level
  runs the running city's `gc import install`; and only then is the file
  cleared. The pin reads level only with no unfinished move.
- **The records.** weforge-method: *What merged work leaves is removed by the
  step that confirms the merge*, amending ADR 0011; *The city's pin follows
  the pack by an order and never names a pack whose programs are not
  installed*, amending ADR 0019. weforge-commons: *Nothing is left behind
  when work merges*, amending its ADR 0020 (two verbs) and ADR 0013 (the ship
  moment). Each at its series' next free number at the build.
- **What `--discard` leaves.** `close build --discard` closes the convoy
  and leaves the part and its tasks open, printing that the part is the
  Mayor's: the decision recorded on the bead may give the part up or plan
  it again, and only its author knows which. `close hand --discard` keeps
  the clean-worktree rule, since a change no commit holds is not discarded
  by a decision about a branch. In both, an open proposal is withdrawn
  before anything is removed.
- **Part 6 is derived.** Its part, tasks and build inputs are made by `gc
  weforge-method derive` from Part 6 below at the Mayor's sling, so this
  plan makes no bead and commits no input for it.

## Parts, in order

Each part's work in its repository goes on a branch named below; for the
dispatched parts 1, 5 and 6 the dispatched path cuts each task's worktree
from the forge's default branch or from its blocker's head, and publish
proposes the part.

### Part 1: weforge-method, the programs

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 1.1 to 1.8 in that order,
`superpowers-build-from-convoy`, `nix flake check` at publish's preflight,
publish merging through the forge as Babbie, the Mayor slinging and touching
nothing until the merge. `artifact_root=docs/superpowers/builds/clean-close-programs/`.
Publish as it stands builds it, so its own build leaves what builds leave
today, which the sweep removes in part 4. Its order calls a program Babbie
does not have until part 3's deploy, and the pin stays where it is until
then. The part is done when the programs, the order, the commands, the two
checks and the two records are on `main`.

**Requirements**

1. `weforge-forge delete-ref <ref> --lease <commit>` removes one ref of the
   node's namespace on Radicle under a lease, and `weforge-forge branches`
   lists the namespace's branches but the default.
2. Every program prints the commit it was built from with `--version`, and
   `weforge-forge`'s help describes what it is now.
3. `hand` takes a directory at the worktree's path that holds nothing but a
   session's litter as absent, and prints the worktree's real path.
4. `close hand` removes a merged hand's session, worktree and directory,
   local branch and forge branch and brings the main checkout level, from
   outside the hand or inside it, and `--discard` does so for work that will
   never merge.
5. `close build` removes a merged build's delivery worktree, item worktrees
   and parked refs and working directory, closes the convoy and the part or
   records the merge on it, and brings the rig's checkout level, and
   `--discard` does so for a build given up.
6. `close sweep` removes and closes the same for work already merged, stops
   a removed rig's store processes, prunes the pack cache and writes the
   litter's exclusion, and `--dry-run` lists; the `left-behind` check runs
   the dry run.
7. `weforge-pin`, its `pin` order and its command bring the city's pin
   level or say why not, by the rule of the spec, and the `pin-level` check
   reads it.
8. Two records in this repository's series state the rule of the close and
   the pin's order.

#### Task 1.1: `delete-ref` and `branches` on the Radicle adapter, and the forge's help

**Covers:** 1, 2

**Files:**
- Modify: `src/forge.rs` (or the Radicle adapter behind the seam), `src/bin/forge.rs`, `tests/forge.rs`, `tests/fixtures/` if the double needs a new answer

**Brief:**

Two verbs of the forge contract on the Radicle adapter (the spec's "The
forge contract's two new verbs", as revised from the spike), beside
`push-ref`, and `weforge-forge`'s help re-poured (the finding on pilot
framing).

`delete-ref <ref> --lease <commit>`: `check_ref` the ref; the lease is
required and a full SHA, else `{"error": ...}` exit 1. Refuse with exit 1
`{"error": "the default branch is not deleted"}` for `refs/heads/<default
branch>` (the identity's default branch, as `default-branch` reads it) and
`{"error": "a patch's head is delete's"}` for any ref under
`refs/heads/patches/`. Read the ref in storage with `storage_ref` and
`stored`: absent prints `{"deleted": false}` and exits 0 with no push; a
commit other than the lease is `ForgeError::StaleLease(Some(held))`, printed
as `push-ref` prints it. Otherwise push `git push -o no-sync
--force-with-lease=<ref>:<lease> rad :<ref>` through the adapter's `push`,
then require `stored` to answer `None`, else `{"error": "push succeeded but
the forge still holds <ref>"}`; print `{"deleted": true, "announced":
<announce()>}`. A push git rejects, `(stale info)` among them, is read again
from storage before it is reported: storage holding another commit is
`StaleLease(Some(held))`, holding nothing `{"deleted": false}`, and holding
the lease still the push's own error, so that a ref moved between the read
and the push is refused as a stale lease.

`branches`: `git --git-dir <storage> for-each-ref --format='%(refname)
%(objectname)' refs/namespaces/<nid>/refs/heads/`, the namespace's prefix
stripped, `refs/heads/patches/` and the default branch left out, printed as
`{"branches": [{"name": "<name without refs/heads/>", "head": "<sha>"},
...]}` in the order git prints.

`src/bin/forge.rs`: add both verbs to the clap enum; the about line and the
file's head comment say `The WeForge pack's forge contract, with its Radicle
adapter.`, with no mention of the pilot. `tests/forge.rs`'s header comment
loses `gascity-pilot` likewise.

Tests in `tests/forge.rs`, against the double as the file's tests are:
`delete_ref_deletes_under_the_lease_and_reads_the_absence_back` (storage
answers the lease, then nothing after the push; the push's arguments are
exactly `push -o no-sync --force-with-lease=refs/heads/x:<lease> rad
:refs/heads/x`); `delete_ref_of_an_absent_ref_pushes_nothing`;
`delete_ref_refuses_a_stale_lease_with_what_the_forge_holds`;
`delete_ref_refuses_the_default_branch_and_a_patch_head`;
`delete_ref_requires_a_lease`; `delete_ref_fails_when_the_forge_still_holds_the_ref`;
`delete_ref_reads_a_lease_lost_during_the_push_as_stale` (storage answers
the lease, the push is rejected `(stale info)`, storage then answers another
commit: the stale-lease refusal with that commit);
`branches_lists_the_namespace_without_the_default_or_patches`;
`the_help_names_no_pilot` (the `--help` output holds neither `pilot` nor
`gascity-pilot`).

Verify: `cargo test --test forge`.

Commit: subject `Add delete-ref and branches to the forge contract's Radicle adapter, and describe the forge as it is`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write the two verbs and the help.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.2: every program prints the commit it was built from

**Covers:** 2

**Files:**
- Create: `src/version.rs`, `tests/version.rs`
- Modify: `src/lib.rs`, every `src/bin/*.rs` but `test_double.rs`, `flake.nix`, `tests/pack.rs` if it pins the flake's text

**Brief:**

The installed build says which commit it is, so that the pin can compare it
with the head (the spec's "What it compares"; Decisions "`weforge-forge
--version`"). `src/version.rs`: `pub const COMMIT: &str` from
`option_env!("WEFORGE_BUILD_COMMIT")`, `unknown` when unset or not 40
lowercase hex digits, through `pub fn commit_from(value: Option<&str>) ->
&str`, and `pub fn line(program: &str) -> String` giving `<program>
<commit>`. Each binary with a clap parser sets `version = COMMIT`, so that
clap prints `<name> <commit>` for `--version` and exits 0;
`weforge-merged-check`, which parses no arguments, prints `line` and exits 0
when its one argument is `--version`, and is otherwise unchanged. `flake.nix`: the package's derivation sets
`WEFORGE_BUILD_COMMIT = self.rev or "unknown";` in its environment, so that
`cargo build` inside it sees it; nothing else in the flake changes.

Tests: `tests/version.rs`, `every_program_prints_its_name_and_a_commit`
(runs each `CARGO_BIN_EXE_*` but the double with `--version`: exit 0, one
line, `<name> ` then 40 hex digits or `unknown`, whichever the build was
given); unit tests in `src/version.rs`, `commit_from_takes_forty_hex_digits_alone`
(`None`, an empty string, 39 digits, uppercase and `<sha>-dirty` give
`unknown`; 40 lowercase digits give themselves); and, in `tests/pack.rs`'s manner,
`the_flake_hands_the_build_its_commit` (the flake's text holds
`WEFORGE_BUILD_COMMIT = self.rev or "unknown"`).

Verify: `cargo test --test version --test pack`, then `nix build
.#weforge-method` from a clean commit and `result/bin/weforge-forge
--version` printing that commit.

Commit: subject `Make every program print the commit it was built from`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write `src/version.rs`, the binaries' `version` and the flake's line.**
- [ ] **Step 3: run the tests, clippy, fmt and the nix build**; expected: pass, the commit printed.
- [ ] **Step 4: commit.**

#### Task 1.3: the litter, and `hand` taking a directory of litter as absent

**Covers:** 3

**Files:**
- Create: `src/litter.rs`
- Modify: `src/lib.rs`, `src/hand.rs`, `commands/hand/help.md`, `tests/hand_command.rs`, `tests/hand.rs` if it pins the help

**Brief:**

A late write of Gas City's can never keep the next hand of a slug from
starting, and `hand` prints a path Nix takes (the spec's "`hand` changes
with it"; Decisions "The litter"). `src/litter.rs`: `pub const LITTER:
[&str; 4] = [".gc", ".claude", ".agents", ".codex"];` and `pub fn
only_litter(dir: &Path) -> std::io::Result<bool>`, true when every entry at
the directory's top is a name in `LITTER` (an empty directory included).

`src/hand.rs`, `ensure_worktree`: when the path exists and git does not list
it, and `only_litter` holds, remove the directory whole and make the
worktree as for an absent path, printing `worktree: <path> made` as now; any
other directory is still refused. `start`: the worktree's path is the real
path of the worktrees directory (`fs::canonicalize`, after `create_dir_all`
when it is missing) joined with `weforge-method.<slug>`, so that `worktree:`
prints the real path; `same_path` already compares real paths.
`commands/hand/help.md`: the reuse paragraph says a directory holding
nothing but a session's files (the four names) is taken as absent and
replaced, and the output section says the path is the real one; its first
paragraph names its inverse, `gc weforge-method close hand`, in one
sentence.

Tests in `tests/hand_command.rs`, in its style:
`a_directory_of_litter_is_taken_as_absent` (a directory at the path holding
`.gc/tmp/skill-catalog-x.b64` only: the worktree is made, exit 0);
`a_directory_with_other_files_is_still_refused` (it also holds `notes.md`:
exit 2, nothing removed); `the_worktree_path_printed_is_the_real_one` (the
rig's `worktrees` is a symlink to another directory: the printed path has no
symlink component and equals the canonical path); and a unit test in
`src/litter.rs`, `only_litter_reads_the_top_level_alone`.

Verify: `cargo test --test hand_command --test hand`.

Commit: subject `Take a directory holding only a session's files as absent in hand, and print the worktree's real path`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write `src/litter.rs` and the two changes to `hand`.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.4: `weforge-close hand`, its command and its help

**Covers:** 4

**Files:**
- Create: `src/close.rs` (and `src/close/hand.rs` where it helps), `src/bin/close.rs`, `commands/close/run.sh`, `commands/close/help.md`, `tests/close_hand.rs`
- Modify: `src/lib.rs`, `src/merged.rs` (the public `merged_commit`), `Cargo.toml` (the binary `weforge-close`), `tests/merged.rs` if its imports change, `README.md` and `docs/delivery.md` (the program lists)

**Brief:**

The program that removes what a hand's merged work left (the spec's "`close
hand`" and "`--discard`", as revised from the spike; Decisions on the
interface, the lines, what is merged, bringing a checkout level, the
look-again and a close from inside). This task makes the program with its
`hand` entry; `build` and `sweep` are accepted by the parser and print `not
yet` with exit 2 until Tasks 1.5 and 1.6.

`src/bin/close.rs` parses with clap as `src/bin/stop.rs` does, with the
three subcommands of the Decisions. `src/close.rs` holds `pub fn run(args:
Args, env: &Env) -> i32` and the shared pieces later entries use:
`say(line)`, the `Stop` of `src/hand.rs`, the bringing level of a checkout,
`remove_worktree(repo, path)` (`git -C <repo> worktree remove --force
<path>`, then removing what remains of the directory) and the forge calls.

`close hand <rig|city> <slug>`: resolve the repository, the worktree and the
alias with `hand::resolve_target` and the real worktrees directory as Task
1.3 makes it, so the two commands take the same arguments. Read the forge's
head with `weforge-forge --repo <repo> default-branch` and the branch's tip
with `git -C <repo> rev-parse --verify --quiet refs/heads/<slug>`. Unless
`--discard`: the work is merged when the tip is an ancestor of the head, or
when `--proposal <id>` reads merged at the tip by `merged::merged_commit`; a
branch with no commit past the head counts as merged; otherwise refuse,
exit 2, naming the tip and the head. When the local branch is gone, as
after a run that failed part-way, the proof is of the forge branch's tip
from `weforge-forge --repo <repo> branches`, by the same rule; with neither
branch there is nothing to prove. With or without `--discard`, a worktree
that is still there must show nothing in `git -C <worktree> status
--porcelain --untracked-files=no`, no change to any tracked file, and
nothing in `git -C <worktree> status --porcelain --untracked-files=all`
but untracked paths under `LITTER`; otherwise refuse, exit 2, naming what it
found. A refusal changes nothing.

Then, in order, each step skipping what is already gone (`gone:`), a failed
step printed and the later steps still run:

0. Under `--discard` with `--proposal <id>` whose state is `open`, withdraw
   it with `weforge-forge --repo <repo> delete <id>` (`removed: proposal`)
   before anything else is removed; a failed withdrawal is exit 1 with
   nothing else removed.
1. When `GC_ALIAS` equals the alias or `GC_SESSION_ID` the open session's
   id, detach as the Decisions say before anything else. Then close the open
   session under the alias (`hand::find_session`) with `gc --city <city>
   session close <alias>`: `closed: session <alias>`.
2. Remove the worktree (`removed: worktree <real path>`), then look again
   every 5 seconds for `WEFORGE_CLOSE_LOOK_AGAIN` seconds (default 150):
   `waiting: <path> for Gas City's last write`; a directory that comes back
   is first reported with its `returned:` line, then, holding nothing but
   litter, removed again (`removed: directory`); one
   holding anything else is left (`left: directory <path>: it holds <first
   entry>`).
3. Delete the local branch with `git -C <repo> branch -D <slug>` when its
   tip is the commit proved merged, or whatever its tip under `--discard`;
   any other tip is `left: branch`. Delete its remote-tracking refs, `git
   update-ref -d` of each `refs/remotes/*/<slug>`.
4. `weforge-forge --repo <repo> branches`; for an entry named `<slug>`,
   `delete-ref refs/heads/<slug> --lease <its head>` when that head is the
   commit proved merged or an ancestor of the default branch's head, or
   whatever it is under `--discard`; any other is `left: forge-branch`.
5. Bring the repository's main checkout level with the default branch's
   head, as the Decisions say; for `city` with `--repo` that is the given
   repository's main worktree, the first of `git worktree list`.

`commands/close/run.sh` is `#!/bin/sh` and `exec weforge-close "$@"`, as
`commands/hand/run.sh`. `commands/close/help.md` in `commands/hand/help.md`'s
form: the three entries' forms, what each removes, the proof, `--discard`
and the record it needs on the bead first, the lines, the exit status, and
that an item worktree's path carries a task ID, so the output is store
text. The README's list of the programs and `docs/delivery.md`'s two lists,
its first paragraph's and its verification's `command -v` line, gain
`weforge-close`, since `tests/pack.rs` requires every installed program
there; the counts of programs in both rise by one. Part 5 describes the
program; this task only names it.

Tests in `tests/close_hand.rs`, with a real repository made in a temporary
directory, a bare repository standing for the forge's default branch, and
the double answering `gc` and `weforge-forge` (linked as both):
`a_merged_hand_is_closed_whole` (session closed, worktree and directory
removed, local branch and its remote-tracking ref deleted, `delete-ref` with
the lease, checkout moved; the call order is close, then removals);
`a_hand_that_committed_nothing_closes`; `an_unmerged_commit_is_refused_and_nothing_changes`
(Review Focus 1); `a_dirty_worktree_is_refused`; `the_session_s_litter_is_not_dirt`;
`a_path_through_the_link_is_the_same_worktree` (Review Focus 2);
`a_late_write_of_litter_is_removed_again` and `a_late_write_of_anything_else_is_left`
(a thread writes into the path after removal, `WEFORGE_CLOSE_LOOK_AGAIN=2`;
Review Focus 4); `a_close_from_inside_detaches_first` (`GC_ALIAS` set to the
alias: the parent prints `detached: <pid>` and exits 0; the child's
`gc session close` call is logged only after the parent's exit; the call
log, read once the child's log says it ended, shows the session's close and
every later step; Review Focus 3; that the detached child survives Gas
City's own kill was the spike's run, and the drill's hand half repeats it); `a_forge_branch_at_another_tip_is_left`;
`a_second_run_finishes_what_the_first_left` (the double fails the forge's
delete once: exit 1 with every other step done; a second run, the local
branch gone, proves the forge branch's tip and deletes it, everything else
`gone:`); `a_tracked_change_under_a_litter_name_is_dirt`;
`discard_withdraws_an_open_proposal_before_removing_anything_and_removes_any_tip`;
`a_checkout_on_another_branch_is_left_with_its_reason` (Review Focus 5).

Verify: `cargo test --test close_hand --test merged --test hand_command`.

Commit: subject `Add weforge-close hand, which removes what a hand's merged work left, run as gc weforge-method close`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write the program, its `hand` entry, the command and its help.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.5: `weforge-close build`

**Covers:** 5

**Files:**
- Create: `tests/close_build.rs`, `tests/fixtures/close/` (the double's answers, reduced)
- Modify: `src/close.rs` (or `src/close/build.rs`), `commands/close/help.md` if Task 1.4's text needs it

**Brief:**

The entry the publish pointer runs as a build's last act (the spec's
"`close build`" and "`--discard`"). It reads the build root with `gc --city
<city> bd --rig <rig> show <root> --json` (the rig from `--rig` or the ID's
prefix, as `weforge-stop`), its `weforge.publish.helper_root`, and on the
helper root `weforge.forge.propose.id`, `weforge.publish.tested_commit`,
`weforge.publish.repository`, `weforge.publish.worktree`,
`weforge.publish.part`, `weforge.publish.convoy` and
`weforge.publish.artifact_root`; a missing record is a refusal, exit 2.
`weforge.publish.branch` is optional: only a build of the old publish
records one. Unless `--discard`, it reads `weforge-forge --repo <repository>
state <id>` and refuses, exit 2, unless `merged::merged_commit` gives the
merged commit. Under `--discard` only the build root is required: a build
given up before publish has no helper, and then the convoy is the build
root's `gc.input_convoy_id`, the part the parent of the convoy's first
member, the repository the rig's path, and every record the helper would
have given is skipped with `gone:`. Under `--discard` an open proposal is
withdrawn with `weforge-forge --repo <repository> delete <id>` before
anything is removed; a failed withdrawal is exit 1 with nothing removed.

Then, in order, each step skipping what is gone and a failure printed while
the later steps run:

1. Bring the repository's checkout level with the merged commit (under
   `--discard`, with the forge's head).
2. Remove the delivery worktree `weforge.publish.worktree` with
   `remove_worktree`, and the branch `weforge.publish.branch` where one is
   recorded, while its tip is the tested commit (any tip under
   `--discard`); another tip is `left: branch`.
3. For each member of the convoy, as `gc --city <city> convoy --rig <rig>
   status <convoy> --json` lists them (the `--rig` form is the one
   `weforge-stop` runs as `convoy --rig <rig> delete`; read the JSON's form in
   `cmd/gc/cmd_convoy.go` at v1.5.1, `cmdConvoyStatus`, and keep a reduced
   fixture), remove the
   worktree its `work_dir` records, whatever its tree holds, and `git
   update-ref -d` each ref under `refs/weforge/parked/<member id>/`.
4. When the artifact root is `weforge-build.<slug>.<n>` directly under the
   real path of `<repository>/worktrees`, remove it whole
   (`removed: working-directory`); when it is inside the checkout, `git -C
   <repository> clean -f -d -x -- <artifact root>`, which removes untracked
   files and nothing tracked (`removed: report <path>` for each it names
   with `-n` first).
5. Close the convoy with `gc --city <city> convoy --rig <rig> close
   <convoy>` when it is open. Then list the part's children, `gc --city
   <city> bd --rig <rig> list --parent <part> --all --json`: when none is
   open, close the part, `gc ... bd --rig <rig> close <part> --reason
   "Merged as <commit>"`; when one is, record the merge on it as the
   Decisions say (`recorded: part <id> weforge.close.merged_commit`) and
   leave it. Under `--discard` the convoy is closed and the part and its
   tasks are left (`left: part <id>: discarded work; the part is the
   Mayor's`), as the Decisions say.

Tests in `tests/close_build.rs`, a real repository in a temporary directory
with a delivery worktree, two item worktrees and a parked ref, and the
double answering `gc` and `weforge-forge`: `a_merged_build_leaves_nothing`;
`an_unmerged_build_is_refused_and_nothing_changes`; `a_part_with_an_open_task_records_the_merge_and_stays_open`;
`a_delivery_branch_at_another_tip_is_left`; `an_artifact_root_inside_the_checkout_loses_only_untracked_files`;
`an_item_worktree_with_uncommitted_files_is_removed`; `a_failed_step_does_not_stop_the_rest`
(exit 1); `a_second_run_reports_the_rest_as_gone` (exit 0); `discard_withdraws_the_proposal_and_leaves_the_part`;
`a_checkout_with_a_tracked_change_is_left` (Review Focus 5).

Verify: `cargo test --test close_build --test close_hand`.

Commit: subject `Add weforge-close build, which removes what a merged build left and closes its convoy and part`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the entry.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.6: `weforge-close sweep` and the `left-behind` check

**Covers:** 6

**Files:**
- Create: `doctor/left-behind/doctor.toml`, `doctor/left-behind/run.sh`, `doctor/left-behind/help.md`, `tests/close_sweep.rs`
- Modify: `src/close.rs` (or `src/close/sweep.rs`), `commands/close/help.md`, `tests/doctor.rs`

**Brief:**

The sweep for what is already on the machine, and a check that runs its dry
run (the spec's "`close sweep`" and "The check"; Decisions on the lines,
store processes and the litter's exclusion). It reads `gc --city <city> rig
list --json`, each rig's repository (`git worktree list --porcelain`,
`git for-each-ref refs/heads`), its store (`gc --city <city> bd --rig <rig>
list ... --json`), its worktrees directory (the real path of
`<rig>/worktrees`), the city's repository and its worktrees directory (the
real path of `<city>/.gc/worktrees`, which also holds worktrees of
repositories that are not rigs; such a worktree's repository is the one its
`.git` file names). Every forge read is `weforge-forge --repo <repo>
default-branch` and `branches`.

Its reads: the builds are each rig's beads from `gc --city <city> bd --rig
<rig> list --all --json -n 0 --metadata-field gc.kind=workflow` that record
`weforge.publish.helper_root`; a build's merge is confirmed when its helper
root records `gc.build.publish_status=published` and
`weforge.forge.merge.merged_commit`. Open work is `gc --city <city> bd
--rig <rig> list --json -n 0 --status open,in_progress,blocked` in each
scope, the city's with `gc --city <city> bd list ...`; a bead names a
worktree by its `work_dir`. Open sessions are `gc --city <city> session list
--json` with their `work_dir`.

It removes or closes, each by the step `close build` or `close hand` uses,
in this order:

- for every build whose merge is confirmed, what `close build` removes and
  closes: the item worktrees and their parked refs, whatever they hold; the
  delivery worktree, and the copies of it that an older publish renamed and
  kept, worktrees and branches named `publish-<helper root id>` with a
  suffix, with their branches; the working directory, or the untracked
  reports under an artifact root inside the checkout; the convoy and the
  part;
- an item worktree whose task is closed and whose part records a merge
  (`weforge.close.merged_commit`, or a close reason `Merged as <commit>`),
  where the build itself is no longer in the store;
- a convoy whose children are all closed, with Gas City's own `gc --city
  <city> convoy --rig <rig> check`, and a part that records a merge and has
  no open bead beneath it;
- a hand's worktree, `weforge-method.<slug>`, whose session is closed and
  whose branch is merged by `close hand`'s rule, with the branch;
- any other worktree under a worktrees root that is clean, whose head is an
  ancestor of the default branch's head, and that no open session or open
  bead names;
- a local branch that no worktree holds and whose tip is an ancestor of the
  forge's default branch's head;
- a branch on the forge whose tip is an ancestor of that head, listed with
  `weforge-forge branches` and removed with `delete-ref` under its head as
  the lease;
- a directory under a worktrees root that holds nothing but litter, and an
  empty one that no repository's `worktrees` link names;
- the store processes of a scope that is no longer the city's or a rig's,
  as the Decisions say;
- pack-cache clones that no city pins. The
pack cache is pruned with `gc --city <city> import prune --apply`, under its
own seven-day guard. It brings each rig's checkout level with its forge's
head, and writes the litter's exclusion into each rig's repository and the
city's. It never removes a worktree whose session is open (`gc --city <city>
session list --json`, `work_dir`), a worktree of an open task (`work_dir` on
an open bead), or anything holding a commit not on the default branch:
those are `left:`, with each untracked file in a rig's checkout it cannot
tie to a build (`left: report <path>: no build names it`). The item
worktrees of a build whose merge is confirmed are the one exception to the
rule on unmerged commits: a delivery rebased onto a moved target leaves
their own commits off the default branch, and the confirmed merge is their
proof. `--dry-run`
prints the `would-` lines and `untracked:` lines and changes nothing; with
`--dry-run` a checkout behind its forge prints `left: checkout <repo>:
behind <forge's head 12 hex>`.

`doctor/left-behind/run.sh`, in `doctor/formulas-win/run.sh`'s manner, runs
`weforge-close sweep --dry-run --city "$GC_CITY_PATH"`: exit 2 when it
printed a `would-remove:`, `would-close:` or `untracked:` line or failed,
exit 1 when it printed a `left:` line, 0 otherwise; first line of standard
output the count of each, the lines after it as details. `doctor.toml`'s
description: `Nothing merged is left behind in the city or a rig`.
`help.md` in `doctor/formulas-win/help.md`'s manner.

Tests in `tests/close_sweep.rs`, a city of two rig repositories in a
temporary directory and the double: `a_merged_build_s_leavings_are_removed`;
`an_item_worktree_of_a_closed_task_of_a_merged_part_is_removed`;
`a_merged_hand_s_worktree_and_branch_are_removed`; `a_forge_branch_on_the_default_is_deleted_and_another_left`
(Review Focus 1); `an_open_session_s_worktree_is_left`; `a_worktree_with_an_unmerged_commit_is_left`;
`a_directory_of_litter_and_an_unnamed_empty_one_are_removed`;
`a_removed_rig_s_store_processes_are_stopped_and_no_other`
(`.gc/scope-ownership.json` names a removed root; a fixture of the process
table, read through `/proc` or `ps`, behind a seam the test fills);
`the_exclusion_is_written_once`; `the_dry_run_changes_nothing`; and in
`tests/doctor.rs`'s manner, `the_left_behind_check_errors_warns_and_passes`.

Verify: `cargo test --test close_sweep --test doctor`.

Commit: subject `Add weforge-close sweep for what merged work already left, and the left-behind check that runs its dry run`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the sweep and the check.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.7: `weforge-pin`, the `pin` order, its command and the `pin-level` check

**Covers:** 7

**Files:**
- Create: `src/pin.rs`, `src/bin/pin.rs`, `orders/pin.toml`, `commands/pin/run.sh`, `commands/pin/help.md`, `doctor/pin-level/doctor.toml`, `doctor/pin-level/run.sh`, `doctor/pin-level/help.md`, `tests/pin.rs`
- Modify: `src/lib.rs`, `Cargo.toml` (the binary `weforge-pin`), `tests/order.rs`, `tests/doctor.rs`, `README.md` and `docs/delivery.md` (the program lists)

**Brief:**

The pin follows the pack by itself (the spec's "The pin follows the pack",
as revised from the spike; Decisions from "`weforge-pin`'s interface" to
"The pin's move"). One run: resume an unfinished move as the Decisions say;
read the three commits; then by the rule:

| The pin | The programs, installed to head | The run |
| --- | --- | --- |
| is the head | the same | does nothing: `level:` |
| is not the head | the same | moves the pin to the head |
| either | differ | waits |

A build that prints no commit differs. The pin therefore never names a pack
whose programs are not installed, and once they are installed it names the
head; every merge moves it, one that touched only documents or tests too.

Waiting: when no open `weforge-pin` task with case `waiting` exists, create
it (`gc --city <city> bd create` with the title, the label, the metadata
and a description naming the head, the installed commit and the differing
paths) and mail once; when one exists and the head moved, rewrite its
title, description and `weforge.pin.head` and mail nothing. An order's
override in `city.toml` that sets `PATH` is recorded on it as
`weforge.pin.overrides`. When the programs are level, the run moves the pin
where it is not the head and closes the waiting task with the reason
`Level at <12 hex>: <moved|already the head>`, unless an override still sets
a `PATH`, which leaves it open with `left: override <name> sets PATH`.

Moving: the eight steps of the Decisions, every `gc` call naming the copy
with `--city`. A failed check: stop the copy's processes, remove the copy,
create the `check-failed` task with the failing command's last 40 lines in
its description, mail once, print `failed:`, exit 0; a later run finding an
open `check-failed` task for the same head prints `held:` and does nothing.
The route audit's task opens before the commit, once per head. A failure of
step 7 after the commit stops with exit 1 and names what is done; the next
run starts again from step 1, and `gc --city <city> import install` in the
running city is never run before its checkout holds the merged commit.

`--check`: read the three commits and print, changing nothing, as the
Decisions say; `doctor/pin-level/run.sh` runs `weforge-pin --check --city
"$GC_CITY_PATH"` and exits with its status, and also exits 1 when `city.toml`
holds an `[[orders.overrides]]` whose `[orders.overrides.env]` sets `PATH`,
naming the order. `orders/pin.toml` as the Decisions say, with a comment in
`orders/wake-sweep.toml`'s manner saying the order takes no override.
`commands/pin/run.sh` is `exec weforge-pin "$@"`; `commands/pin/help.md` in
`commands/hand/help.md`'s form. The README's list of the programs and
`docs/delivery.md`'s two lists gain `weforge-pin`, as Task 1.4 did for
`weforge-close`.

Tests in `tests/pin.rs`, a city repository, an import checkout and a bare
repository for each forge in a temporary directory, and the double for `gc`,
`weforge-forge` and its `--version`: `a_level_pin_does_nothing`;
`a_pin_behind_with_level_programs_moves_through_the_copy` (the calls in the
eight steps' order; the copy's `site.toml` binds every rig to an empty
directory inside the copy; only the twelve `version` lines change; the copy
is gone at the end); `differing_programs_wait_with_one_task_and_one_mail`;
`a_moved_head_rewrites_the_task_and_mails_nothing`; `level_programs_close_the_waiting_task`;
`an_override_keeps_the_waiting_task_open`; `unknown_programs_wait`;
`a_failed_check_records_mails_once_and_holds_that_head`;
`a_route_change_opens_one_audit_before_the_commit` and `a_documents_only_move_opens_none`
(Review Focus 6); `an_import_checkout_that_cannot_move_blocks_the_run`
(Review Focus 5); `an_unfinished_move_is_resumed_and_never_proposed_twice`
(a `pin.json` with an open proposal: the run merges it and makes no
proposal); `an_unfinished_install_keeps_the_pin_from_reading_level` (a
`pin.json` past the merge: the run installs in the running city before
reading the commits); `the_installed_build_is_read_from_its_path_not_path`
(`WEFORGE_PIN_INSTALLED_FORGE` names one double and `PATH` another);
`the_check_warns_for_each_of_the_three_and_an_override`; and in
`tests/order.rs`'s manner, `the_pin_order_runs_the_pin_city_scoped`.

Verify: `cargo test --test pin --test order --test doctor`.

Commit: subject `Add weforge-pin and its order, which bring the city's pin level with the pack whenever its programs are installed, and the pin-level check`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write the program, the order, the command and the check.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.8: the two records

**Covers:** 8

**Files:**
- Create: two records in `docs/adr/`
- Modify: `docs/adr/0011-discarded-work-is-deleted-not-archived.md`, `docs/adr/0019-the-weforge-pack-is-the-method-in-the-city.md`

**Brief:**

Two records at the next free numbers in `docs/adr/`, in the series' form
(ADR 0024 and 0025 for the shape: Status Proposed, Context, Decision,
Consequences), naming no model or version (the spec's "The records";
Decisions "The records"). The first, *What merged work leaves is removed by
the step that confirms the merge*: the rule, the one program and its three
entries, the proof, `--discard` on a recorded decision, and the four pieces
upstream lacks and should have: a reclaim of the worktrees formulas make at
`<rig>/worktrees/`, a rig's removal that stops its scope's store processes,
a convoy's close that holds or is tried again when its last child closes,
and a session's own files kept out of its checkout's status, each named as
upstream's and retiring at the pin bump that brings upstream's own; it amends
ADR 0011, which gave the rule and no command. The second, *The city's pin
follows the pack by an order and never names a pack whose programs are not
installed*: the three commits, the rule's table, the scratch copy with its
rigs bound to empty directories, the waiting and failed tasks, and the route
audit; it amends ADR 0019's account of delivery. Each amended record gains
`Amended <date> by [ADR NNNN](<file>): <what>.` under its Status.

Verify: `cargo test --test links --test pack`, then `nix flake check`
detached with its log under `/var/mnt/scratch/clean-close/`.

Commit: subject `Record that the step that confirms a merge removes what the work left, and that the pin follows the pack by an order`.

- [ ] **Step 1: write the two records and the amendment lines.**
- [ ] **Step 2: run the tests and `nix flake check`**; expected: pass.
- [ ] **Step 3: commit.**

### Part 2: pentaxis93-nix-config, the input

Repository pentaxis93-nix-config, `rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`,
default branch `main`, branch `clean-close`. Not a rig: a hand the Mayor
starts with `gc weforge-method hand city clean-close --repo
/var/home/pentaxis93/src/pentaxis93-nix-config`, once part 1 has merged.
Done when the input names part 1's merged commit on `main`.

#### Task 2.1: the input

Edit the `rev` of the `weforge-method` input to part 1's merged commit and
`nix flake lock --update-input weforge-method`, as weforge-method's
`docs/delivery.md` step 1 says; deliver the change by the repository's own
procedure. Verify with the repository's checks. Report the commit to the
Mayor.

### Part 3: weforge-infra, the pin and the deploy

Repository weforge-infra, `rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`, default
branch `main`, rig `weforge-infra` (prefix `wi`), branch `clean-close`. A
hand. Done when Babbie runs part 1's programs.

#### Task 3.1: the pin

Edit the `rev` of the `pentaxis93-nix-config` input to part 2's commit and
`bin/nix flake lock --update-input pentaxis93-nix-config`; `tests/run
--check guest-babbie`; propose and merge by the repository's procedure, the
Mayor's form for a hand's branch.

#### Task 3.2: the deploy from a workstation

The deploy restarts Babbie, so it is the Mayor's proposal with a deadline
first, by the escalation's form. Then from Oreb or Mani, detached, `bin/deploy
--skip-checks .#metal-1`, as `docs/operations.md` describes. Verify on
Babbie: `command -v weforge-close weforge-pin` prints both paths and
`weforge-forge --version` prints part 1's merged commit. This is the part's
task after its merge, and the change's deploy phase closes with it.

### Part 4: weforge, the city: the pin's first move and the sweep's first run

Repository weforge, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, the city at
`~/cities/weforge`, default branch `main`. The Mayor's. Done when the pin
names part 1's merged commit or a later one, the `pin` order is listed, and
the sweep has run once with its listing recorded.

#### Task 4.1: the pin's first move

After part 3's deploy, run the installed program directly, `weforge-pin
--city ~/cities/weforge`, from the city once by hand: the pack at the old
pin has no `pin` command and no order yet, and both arrive with the pin it
moves. It prints `moved:`, or `waiting:` if part 1's head and the installed
programs differ, which then names the delivery still owed. Then `gc --city
~/cities/weforge order list` lists `pin`, `gc weforge-method pin --help`
prints its help, and `gc doctor --check weforge-method:pin-level` passes. The
order takes no override, and the city's `city.toml` needs no setting for it.

#### Task 4.2: the sweep's first run

`gc weforge-method close sweep --dry-run`, its output recorded on the
change's epic as a note in the city's scope (store text, since paths carry
task IDs); then `gc weforge-method close sweep`, and its output recorded the
same way. What it lists and cannot tie to a build, such as
`/var/mnt/worktrees/weforge-infra/summaries/`, the Mayor removes by hand on
its own reading, recording each. What it lists as unmerged and unowned, the
operator's earlier branches among it, is recorded on the change's epic for
the operator's decision. Then `gc doctor --check weforge-method:left-behind`.

### Part 5: weforge-method, the callers

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method`. Built by the dispatched path:
one convoy over Tasks 5.1 to 5.5,
`artifact_root=docs/superpowers/builds/clean-close-callers/`, slung after
part 4, on the pin part 4 moved. The prompts it replaces build it, so at its
merge the Mayor runs `gc weforge-method close build <its build root>` by
hand and records the output on the build root. Its programs are the
installed ones, so its merge is the first the order follows with no hand,
and that move opens the route audit, whose proving run is part 6. Done when
publish, the pointers, `ship`, the hand's prompt, the `radicle` skill, the
fragment, the help and the documents are on `main`.

**Requirements**

1. Publish's `push` proposes the stacked worktree's last head from a
   detached delivery worktree, rebases only there and only when the target
   moved, and keeps no copy; `open-pr` confirms and records the merge alone.
2. The pointers run `close build` as their last act on success and record
   what it printed.
3. `ship`, the hand's prompt and the `radicle` skill end a hand's work with
   `close hand`.
4. The Mayor's fragment carries the closure, the discard, the part left open
   for a later task, the pin's order, the sweep after a rig's removal and the
   check before a change's epic closes, and no longer moves the pin.
5. The `move-parts` help and the bridge order's comment describe the pack
   as it is, and a test keeps the pilot's name out of prompts and help.
6. The README, `docs/delivery.md` and the roadmap describe `weforge-close`,
   `weforge-pin`, `delete-ref` and `branches`, the pin's order and its rule.

#### Task 5.1: `push` proposes the stacked worktree's last head

**Covers:** 1

**Files:**
- Modify: `assets/workflows/publish/propose.md`, `tests/publish.rs`

**Brief:**

Re-pour `push` as the spec's "Publish, re-read" says. Keep: the forge
contract, the evidence's reading, check, hash and last commit at
`docs/evidence/<YYYY-MM>-<slug>.md` with its naming rule, the recovery of a
recorded proposal from `state`, every park and its command form, the mail,
the records of the tested commit, base and worktree, and the projects'
checks on the final tree. Replace the assembly: check the chain from the
items' records (every `work_dir` a worktree of the rig's repository, each
item's `weforge.worktree.base` the head of the item before it, the first
item's `stacked_on` empty, and the last head descending from the first base
with at least one commit per item; a break parks with the existing classes);
make the delivery worktree detached at the last item's head at
`<rig>/worktrees/publish-<helper root id>`, recorded as
`weforge.publish.worktree`, with no branch; only when the forge's default
branch is no longer the first item's base, `git rebase --onto <new head>
<first base>` inside the delivery worktree, a conflict parking; commit the
evidence last and run the checks there; a rebuild for a moved target or
changed evidence replaces the delivery worktree, removed with `git worktree
remove --force`, never renamed or kept. Remove: the cherry-pick and its
rules, `weforge.publish.item_commits` and every comparison with it, the
delivery branch and `weforge.publish.branch`, the preservation of an earlier
assembly by moving and renaming it, and the two paragraphs on
`one-proposal=same-session`. Name it by content; the file may have changed
since this plan.

Tests in `tests/publish.rs`, squashed text: `push_proposes_the_last_item_s_head_detached`;
`push_rebases_only_in_the_delivery_worktree_when_the_target_moved`;
`push_keeps_no_copy_and_no_branch` (the text holds no `cherry-pick`,
`item_commits`, `publish.branch`, `timestamp-suffixed` or `same-session`);
`push_keeps_its_parks_evidence_and_recovery` (the existing assertions on
those still pass); update any existing test that asserted the removed text.

Verify: `cargo test --test publish`.

Commit: subject `Propose the stacked worktree's last head in publish, and keep no assembled copy`.

- [ ] **Step 1: change the tests**; expected: fail.
- [ ] **Step 2: re-pour the prompt.**
- [ ] **Step 3: run the tests**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 5.2: the merge step confirms; the pointers close the build

**Covers:** 1, 2

**Files:**
- Modify: `assets/workflows/publish/merge.md`, `assets/workflows/build-base/publish.md`, `assets/workflows/build-from-review-base/publish.md`, `tests/publish.rs`

**Brief:**

`open-pr` loses two paragraphs: the closing of the part ("Check the
repository part's descendants...") and the removal of the delivery worktree
and branch ("After recording confirmed merge evidence, leave the delivery
worktree, then remove it..."), and its first paragraph no longer reads
`weforge.publish.branch` or says the step removes the worktree. It confirms
and records the merge as it does (the spec's "`open-pr`").

Each pointer gains one last act on its success path, after the helper's
records are copied and before its close: run `gc weforge-method close build
<build root>` and record its standard output on the build root as
`weforge.close.output` and its exit status as `weforge.close.status`; a
failure is recorded the same way and never changes the step's passing close
(the spec's "The pointers"). The pointer's wait on its helper stays as it is.

Tests in `tests/publish.rs`: `open_pr_closes_no_part_and_removes_no_worktree`;
`each_pointer_closes_its_build_last_and_records_the_output`;
`a_failed_close_does_not_fail_the_pointer`.

Verify: `cargo test --test publish`.

Commit: subject `Have the publish pointers close the build after a confirmed merge, and leave the merge step to confirm it`.

- [ ] **Step 1: change the tests**; expected: fail.
- [ ] **Step 2: edit the three prompts.**
- [ ] **Step 3: run the tests**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 5.3: `ship`, the hand's prompt and the `radicle` skill

**Covers:** 3

**Files:**
- Modify: `skills/ship/SKILL.md`, `agents/hand/prompt.template.md`, `skills/radicle/SKILL.md`, `tests/skills.rs`, `tests/hand.rs`

**Brief:**

`ship`'s last paragraph of "4. Deliver", which removes the worktree and the
branch by hand, becomes: once delivery is verified, or the run ended at the
merge, `gc weforge-method close hand <rig|city> <slug>` removes the hand's
session, worktree, local branch and forge branch; a hand that ships its own
work mails its outcome first, since the command ends the session it runs in;
the mail is its report, and the close's own output goes to the log the
Decisions name (the spec's "`ship`"). The hand's prompt gains, under "What you do
not do", one sentence: a hand that ships its own work ends with `gc
weforge-method close hand` after its mail; any other hand is closed by
whoever merges its work, and a hand removes nothing else of itself; and one
under its first section: the session works from `pwd -P`, since the path
Gas City starts it in may pass through a link. In the `radicle` skill,
the paragraph after `rad patch delete` keeps what it says of the patch's
head ref in storage; the paragraph after it, which removes the patch's
local branch and worktree with `git worktree remove` and `git branch -D`,
says instead that in a WeForge city a hand's patch decided against is
closed with `gc weforge-method close hand <rig|city> <slug> --proposal
<patch> --discard`, after the decision is recorded on its bead, which
withdraws the patch and removes its worktree and branches.

Tests: in `tests/skills.rs`, `ship_ends_with_close_hand_after_the_mail` and
`radicle_names_close_hand_discard`; in `tests/hand.rs`,
`the_hand_s_prompt_says_how_a_hand_ends_and_to_work_from_pwd_p`.

Verify: `cargo test --test skills --test hand --test links`.

Commit: subject `End a hand's work with close hand in ship, the hand's prompt and the radicle skill`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: edit the two skills and the prompt.**
- [ ] **Step 3: run the tests**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 5.4: the fragment carries the closure

**Covers:** 4

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`, `tests/fragment.rs`

**Brief:**

Add the closure above the part to the fragment once, in its voice, where
the closer reads it (the spec's "What the instructions say"): the form for
merging a hand's branch ends with `gc weforge-method close hand`; work that
will never merge is discarded by the Mayor's decision, recorded on the bead
in its words, then `--discard`; publish closes a merged part's convoy and
the part, and whoever closes the last task of a part left open, its merge
recorded on it, closes the part with `Merged as <commit>`; the pin follows
the pack by itself, a `weforge-pin` waiting task means the programs are
behind and the Mayor's part is the delivery procedure, and a `check-failed`
task means the pin is where it was; the `pin` order opens the route audit
for a pin move that changes the route; after `gc rig remove`, run `gc
weforge-method close sweep`; before a change's epic closes, `gc doctor
--check weforge-method:left-behind` reports nothing of the change. Rewrite
"Task closure alone is not part closure" to say this. Remove every sentence
that tells the Mayor to move the pin; in the route audit's section, a pin
move is the order's act and the other two acts stay the Mayor's.

Tests in `tests/fragment.rs`: `the_fragment_carries_the_closure` (each
phrase above); `the_fragment_no_longer_moves_the_pin`; the existing test
that asserts `all three are yours` (`tests/fragment.rs`, the route audit's
assertions) asserts instead that a pin move is the order's act and the
other two acts the Mayor's; the other existing tests still pass.

Verify: `cargo test --test fragment`.

Commit: subject `Write the closure above the part, the discard and the pin's order into the Mayor's fragment`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: edit the fragment.**
- [ ] **Step 3: run the tests**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 5.5: the help, the order's comment and the documents

**Covers:** 5, 6

**Files:**
- Modify: `commands/move-parts/help.md`, `orders/bridge.toml`, `orders/watchdog.toml`, `doctor/formulas-win/run.sh`, `tests/do_work.rs` (its header), `tests/fragment.rs` or a new `tests/framing.rs`, `README.md`, `docs/delivery.md`, `docs/roadmap.md`

**Brief:**

Re-pour as what the pack does now (the finding on pilot framing): the
`move-parts` help's first line, which names the pilot's change; the
comments that begin `gascity-pilot:` in `orders/bridge.toml` and
`orders/watchdog.toml`; the `(gascity-pilot)` in
`doctor/formulas-win/run.sh`'s head comment; and `tests/do_work.rs`'s
header. Extend the fragment test's rule against `gascity-pilot` to every
prompt under `assets/`, every `commands/*/help.md`, every `orders/*.toml`
and every file under `doctor/`, in one test,
`no_runtime_text_names_the_pilot`; at this task's start those files are the
only ones there that name it.

The README describes `weforge-close` and `weforge-pin`, which Tasks 1.4
and 1.7 only named among the programs, the forge contract's `delete-ref` and `branches`, the `pin`
order, the two checks, and how a rig is removed (`gc rig remove`, then `gc
weforge-method close sweep`). `docs/delivery.md`: its step 3 is replaced by
the order and its rule, with the programs' paths of the Decisions; its
verification reads `weforge-forge --version` against the merged commit, the
`pin` order in `gc order list` and the two checks; the program list names
thirteen. The roadmap's current capabilities gain the close, the pin's
order and the forge contract's `delete-ref` and `branches`.

Verify: `cargo test --test links --test pack --test fragment`, then `nix
flake check` detached with its log under `/var/mnt/scratch/clean-close/`.

Commit: subject `Describe the close and the pin's order in the README, the delivery procedure and the roadmap, and keep the pilot out of runtime text`.

- [ ] **Step 1: write the test**; expected: fail.
- [ ] **Step 2: edit the help, the comment and the documents.**
- [ ] **Step 3: run the tests and `nix flake check`**; expected: pass.
- [ ] **Step 4: commit.**

### Part 6: weforge-commons, the record and CONTRIBUTING

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, public,
default branch `main`, rig `weforge-commons` (prefix `wc`). Its beads and
build inputs are derived by `gc weforge-method derive
docs/superpowers/plans/2026-11-12-clean-close.md --part 6` from the merged
plan in weforge-method, and slung by the Mayor with derive's variables on the
pin that part 5's merge moved, as the route audit's proving run and the
drill's dispatched half, with no hand between the sling and the part's close.
It records in weforge-commons that nothing is left behind when work merges,
and brings CONTRIBUTING's ship moment to it. It is done when the record and
CONTRIBUTING's sentence are on weforge-commons' `main` and, read on the
machine, the build left nothing.

**Requirements**

1. A record in weforge-commons states that nothing is left behind when work
   merges: the step that confirms a merge removes what the work left, a
   dispatched part's or a hand's, in every repository a session works in; it
   amends the record of the forge contract's verbs with `delete-ref` and
   `branches`, and ADR 0013's ship moment.
2. CONTRIBUTING's ship moment says that the step that confirms a merge
   removes what the work left, and that whoever closes the last task of a
   part left open at its merge closes the part.

#### Task 6.1: the record and its amendments

**Covers:** 1

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, default
branch `main`. Write a record at the next free number in `docs/adr/`, in
the series' form (read the latest record for its shape), titled *Nothing is
left behind when work merges*. Its decision: the step that confirms a merge
removes what the work left, a dispatched part's or a hand's, in every
repository a session works in; it removes only what it can prove merged or
empty, lists what it leaves, and removes work that will never merge only on
a decision recorded on the work's bead. In the WeForge pack that step is the
program `weforge-close`, run by publish's pointers for a dispatched part and
by whoever merges a hand's work for a hand. The forge contract gains two
verbs: `delete-ref`, which removes one ref under a lease, and `branches`,
which lists the branches a caller could remove. Add to the record of the
forge contract's verbs (ADR 0020, *A project names its forge and the factory
reaches it through the forge contract*) and to ADR 0013, *WeForge's work
runs on its beads*, each the line `Amended <date> by [ADR NNNN](<file>):
<what>.` under its Status, and in ADR 0013's ship moment one sentence that
the ship ends with the close. Name no store ID; the change is `clean-close`.

Verify: the repository's checks as its `AGENTS.md` names them.

Commit: subject `Record that nothing is left behind when work merges, and amend the forge contract's verbs and the ship moment`.

#### Task 6.2: CONTRIBUTING's ship moment

**Covers:** 2

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, default
branch `main`. In `CONTRIBUTING.md`'s ship moment (the numbered step that
begins `**The ship**`), add one sentence: the step that confirms a merge
removes what the work left, its worktrees, branches and working files, by
the pack's `weforge-close`, which publish runs for a dispatched part and
whoever merges runs for a hand; and a second: a part left open at its merge
for a task no patch delivers, such as a deploy, records the merge, and
whoever closes that last task closes the part, with the merge in the
reason. Link the record Task 6.1 wrote. Change nothing else.

Verify: the repository's checks as its `AGENTS.md` names them.

Commit: subject `Say in CONTRIBUTING that the ship removes what the work left`.

### Part 7: weforge, the city's documents

Repository weforge, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, default branch
`main`, branch `clean-close-documents`. A hand the Mayor starts with `gc
weforge-method hand city clean-close-documents --repo ~/cities/weforge`
after part 6's merge, merged by the Mayor's form for a hand's branch, which
ends with `close hand`: the drill's hand half. Done when the two passages are
on `main` and the hand has left nothing.

#### Task 7.1: `AGENTS.md` and the README

`AGENTS.md`'s Sessions section gains how a hand ends: a hand that ships its
own work ends with `gc weforge-method close hand` after its mail, any other
is closed by whoever merges its work, and work that will never merge is
closed with `--discard` on the Mayor's recorded decision. The README's
passage on removing a rig is `gc rig remove <rig>`, then `gc weforge-method
close sweep`, which stops the removed scope's store processes and removes
what its work left. The hand commits on its branch, pushes it with `git push
-o no-sync rad refs/heads/clean-close-documents:refs/heads/clean-close-documents`,
and mails the Mayor.

#### Task 7.2: the merge and the hand's close (the Mayor)

The Mayor merges the branch by its form, ending with `gc weforge-method
close hand city clean-close-documents --repo ~/cities/weforge`, and reads:
`gc session list` names no open session of the alias; no worktree or
directory `weforge-method.clean-close-documents` under the city's worktrees
root; no local branch `clean-close-documents`; `weforge-forge --repo
~/cities/weforge branches` names none. It also records the late write from
`close hand`'s own lines: the time it ran, and its `returned:` line with the
time the directory came back and its newest file's write, or that no
`returned:` line came within the look-again.

## What each part needs before the sling

| Part | On the rig's `main` before the sling | `artifact_root` the Mayor passes |
| --- | --- | --- |
| 1, weforge-method | this plan's branch merged: the spec as revised, this plan, `docs/superpowers/builds/clean-close-programs/{requirements,implementation-plan,tasks}.md`, status `approved` | `docs/superpowers/builds/clean-close-programs/` |
| 5, weforge-method | the same merge, with `docs/superpowers/builds/clean-close-callers/{requirements,implementation-plan,tasks}.md`; part 4 done | `docs/superpowers/builds/clean-close-callers/` |
| 6, weforge-commons | nothing of the build: derive's inputs, outside the checkout; part 5 merged and its pin move done; the route audit read | derive's `var: artifact_root=`, `/var/mnt/worktrees/weforge-commons/weforge-build.clean-close.6/` |

Parts 1 and 5 are slung with the fragment as it stands at the sling; part 6
with derive's variables. Each convoy holds its part's tasks in plan order;
the Mayor makes the convoys of parts 1 and 5 at their sling.

## The beads, before the merge

This planning session creates parts 1 and 5 with their tasks in
weforge-method's scope, and part 3 with its tasks in weforge-infra's: each
part an epic labelled `clean-close` and `member:<repository>` at P1 with no
parent, each task a child with `--no-inherit-labels -l clean-close -p 1`, its
description the task's brief (for parts 1 and 5 with the Global Constraints
and the Decisions), and `bd dep add <later> <earlier>` in plan order. In the
city's scope it creates parts 2, 4 and 7 as children of the change's epic,
labelled `clean-close`, at P1, with their tasks as children, chained in plan
order within each part. Part 6 is derive's (Decisions).

| Part or task | Scope | Bead |
| --- | --- | --- |
| Part 1 | weforge-method | wm-z3esr |
| Task 1.1 | weforge-method | wm-z3esr.1 |
| Task 1.2 | weforge-method | wm-z3esr.2 |
| Task 1.3 | weforge-method | wm-z3esr.3 |
| Task 1.4 | weforge-method | wm-z3esr.4 |
| Task 1.5 | weforge-method | wm-z3esr.5 |
| Task 1.6 | weforge-method | wm-z3esr.6 |
| Task 1.7 | weforge-method | wm-z3esr.7 |
| Task 1.8 | weforge-method | wm-z3esr.8 |
| Part 2 | the city | wf-eiy5.5 |
| Task 2.1 | the city | wf-eiy5.5.1 |
| Part 3 | weforge-infra | wi-ts4u |
| Task 3.1 | weforge-infra | wi-ts4u.1 |
| Task 3.2 | weforge-infra | wi-ts4u.2 |
| Part 4 | the city | wf-eiy5.6 |
| Task 4.1 | the city | wf-eiy5.6.1 |
| Task 4.2 | the city | wf-eiy5.6.2 |
| Part 5 | weforge-method | wm-e74me |
| Task 5.1 | weforge-method | wm-e74me.1 |
| Task 5.2 | weforge-method | wm-e74me.2 |
| Task 5.3 | weforge-method | wm-e74me.3 |
| Task 5.4 | weforge-method | wm-e74me.4 |
| Task 5.5 | weforge-method | wm-e74me.5 |
| Part 7 | the city | wf-eiy5.7 |
| Task 7.1 | the city | wf-eiy5.7.1 |
| Task 7.2 | the city | wf-eiy5.7.2 |

## What each part waits on

| Part | Waits on |
| --- | --- |
| 1 | this plan merged |
| 2 | part 1 merged |
| 3 | part 2 merged; the deploy on the Mayor's proposal passing |
| 4 | part 3's deploy verified |
| 5 | part 4 |
| 6 | part 5 merged and the pin's move to it, with its route audit read |
| 7 | part 6 merged |

## The spec's completion condition, mapped

| The spec's condition | Evidence |
| --- | --- |
| The installed programs print their commit, and after part 5's merge the order moved the pin with no hand, installed and checked in the scratch copy, and opened the route audit | Task 3.2's `weforge-forge --version`; after part 5's merge, the `pin` order's run in `gc events` or its output, `moved:` and `opened: route-audit`, the city's `main` holding the pin commit, and the `route-audit` task in the city's scope |
| The dispatched half of the drill left nothing | Part 6's merge, then on the machine: no open task, convoy or part of `clean-close` in weforge-commons' scope; `git worktree list` in `~/src/weforge-commons` naming no tree of the build; no `weforge-build.clean-close.6` under `/var/mnt/worktrees/weforge-commons/`; no local branch of the build; `git status --porcelain` empty; the checkout at the merged commit; the route audit's task closed on the merge |
| The hand half left nothing | Task 7.2's reads |
| The sweep ran once and `left-behind` reports no merged work; the unmerged and unowned recorded for the operator | Task 4.2's notes on the change's epic and the check's output before the epic closes |
| The records, CONTRIBUTING's sentence and the arc's revision on their `main`s; the seven findings closed with their dispositions | Task 1.8 and Tasks 6.1 and 6.2 merged; the arc's record on weforge's `main` at `2a12c85`; the Mayor closes each finding with its disposition from the spec's table |

## Left to the builder

- When Gas City's last write into a closed session's directory comes: the
  source bounds it at about two and a half minutes, which sets `close
  hand`'s look-again; Task 7.2 records what happened.
- The convoy's member listing's JSON form, read from Gas City's source by
  Task 1.5.

## Left to the Mayor

- **The pointer's wait on a publisher's session.** Not built here. The
  smallest run that settles it, in the running city: in weforge-method's
  rig, a session of `gc.publisher` holding a claimed step of no build runs
  `gc session wait --on-beads <a fresh task> --sleep` from inside its step;
  close the task through the controller's store, then out of process; read
  that the session went asleep, how long the wake took, that it resumed its
  conversation with the nudge and that it closed its step. If it holds, the
  pointer's wait is a change of its own.
- **The GitHub adapter's plan** is revised before its proof run is slung, as
  the spec says: `delete-ref` and `branches` on the GitHub adapter, its
  edits to publish's prompts, the fragment and `ship` applied to the text
  part 5 leaves, and its step for the city's pin the order's.
- **The first live wait** is the GitHub adapter's own part, which alters the
  programs: the pin holds at its merge until its deploy.
- **The path override of 12 November** is loop-in-city's delivery task; the
  pin's program leaves it, and the `pin-level` check warns while it stands.
- **The restart's proposal** for part 3's deploy, by the escalation's form.
- **The operator's decision** on what the sweep lists as unmerged and
  unowned (Task 4.2).
- **Codex's trust of a directory** is the finding filed under the public
  steps, not this change's.

## The review's round

One outside review, by a fresh reader given only the spec, `docs/delivery.md`
and this plan, read only (`/var/mnt/scratch/clean-close/plan/review.md`). It
ran the upstream artifact validator on the build inputs and read the code.
Each point was checked against the code before it was taken.

Taken:

- The decomposition tables grouped two requirements in one row, which the
  validator refuses; each row now names one, and all six inputs pass.
- `tests/pack.rs` requires every installed program in the README and
  `docs/delivery.md`, so part 1 would have failed its preflight: Tasks 1.4
  and 1.7 add the two names there, and part 5 describes them.
- Destructive safety: `close hand` refuses any change to a tracked file,
  litter being untracked only; the proof after a part-way run reads the
  forge branch's tip; an open proposal is withdrawn before anything is
  removed under `--discard`, in both entries; the detached child waits for
  its parent's exit before it closes the session.
- `close build` takes the delivery branch as optional, since part 5's
  publish records none, and runs `--discard` on a build given up before
  publish from its root alone.
- `gc convoy` has `status`, not `show`; Task 1.5 reads its JSON from
  `cmdConvoyStatus`.
- The pin's move keeps its progress in `pin.json` and resumes it, so a
  failed install or merge never reads as level and a proposal is never made
  twice; the copy's `gc` calls run with every variable that could name
  another city or store removed; the copy's processes stopped are its
  managed scope's watchdog and server alone; the installed build is read
  from Babbie's system profile, which the supervisor's path joins (both
  resolve to the same build, read on 2026-11-12), and the refusal of an
  override on the order is gone, the `pin-level` check's warning standing.
- The pin mails as `controller`, the pack's order sender, which the double
  and Gas City accept; `weforge-pin` would be refused.
- The sweep's brief and the pin's carry their whole rule, the sweep's list
  and the pin's table, since a bead carries no spec; the sweep's reads are
  named; a store process is tied to its scope in both forms the spike saw;
  a confirmed build's item worktrees are removed whatever they hold, which
  the spec now says beside the rule on unmerged commits.
- The first pin move runs the installed `weforge-pin --city` directly, since
  the old pin's pack has no `pin` command.
- `gc session wait` needs `--note`, now in the spec's forms; the late
  write's timing is stated as the source's estimate, which the drill
  measures, from a `returned:` line `close hand` prints; the formulas'
  identity in the copy is stated as the one comparison and two checks the
  spike made; the isolation is stated with the environment it ran in.
- `--version` for the one program without clap, clap's own output, and a
  unit test in place of a claim about the test build's environment.
- The race between the lease's read and the push in `delete-ref`.
- CONTRIBUTING's sentence on the closer of a part's last task, the
  roadmap's two verbs, the upstream pieces' retirement in the record, the
  fragment test's obsolete assertion, and the `radicle` skill's two
  paragraphs kept apart.

Declined, with the reason:

- *`gc convoy` defines no `--rig`.* It does: `weforge-stop` runs `gc
  convoy --rig <rig> delete` on every stop (`src/stop.rs`).
- *The test against the pilot's name is broader than the spec.* It is the
  remedy of the finding the spec takes whole; the brief now names every file
  that holds the name, `orders/watchdog.toml` and the check's script among
  them.
- *The order's interval and timeout and the poll are guesses.* The spec's
  "Left to the builder" gives the order's interval to the builder; the plan
  states the basis of each and the city can change them by an override. The
  look-again is the source's estimate, settable, and the drill measures it.
- *`--discard` leaving the part is beyond the spec.* It is a decision within
  it, now stated with its reason under Decisions: whether a given-up part is
  closed or planned again is the recorded decision's author's.
