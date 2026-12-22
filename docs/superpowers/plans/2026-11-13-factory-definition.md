# The definition: implementation plan

Date: 2026-11-16. Status: planned by its planning hand on 2026-11-16, from
the spec the operator approved that day, through one review's round (The
review's round), for the Mayor's approval. Slug: `factory-definition`. Home:
weforge-method, which this feature makes the factory's repository. The first
work beneath the capability `one-command-install`, planned from the approved
spec `docs/superpowers/specs/2026-11-13-factory-definition-design.md` in this
repository. Amended on 2026-12-22 by `merged-is-running`, whose approved spec
(`docs/superpowers/specs/2026-12-22-merged-is-running-design.md`, section 1)
gives the reasons: the city's pin follows by itself until the cutover
(Decisions "The pin until the cutover"; Parts 18 to 20), the timer takes the
host's lock, the deploy of parts 9 and 10 may go by the restart deploy, and
Task 8.2 may start from that feature's listing.

> **For agentic workers:** parts 2 to 6 are weforge-method rig parts built by
> the dispatched path (`superpowers-build-from-convoy` over one convoy per
> part, slung by the Mayor) from the build inputs this plan commits. A task's
> brief is what its bead carries, with this plan's Global Constraints and
> Decisions; where a brief names an item of the Review Focus or a spike's
> point, the worker reads it in this plan in the repository and in the
> spike's log at the path the Global Constraints give. Every other part is
> worked by a hand or by the Mayor. Steps use checkbox (`- [ ]`) syntax.

**Goal:** WeForge's factory is one Nix flake in weforge-method with every
version exact, installed in an account as a Nix profile of its own. A city is
made from its template with Gas City's own command, on either provider alone,
and holds only its owner's choices. A released factory changes nothing
outside its own workspace without its owner's act: its merge, its passing of a
proposal at silence and its publishing of the stores are three lines of the
city's `weforge.toml`, each off without its line and held by the program that
performs the act. It upgrades at its owner's command alone, and the product
holds no deploy. Babbie runs the factory from that definition as an adopter
would, with its three lines set, and a merge to the factory's `main` reaches
Babbie by the operator's own timer with no workstation, no restart of Babbie
and no hand.

**Architecture:** five weforge-method parts build the flake's four outputs
(the factory, its parts, a machine module and the checks). Part 2 pins Gas
City, `bd`, Dolt, the harnesses and their tools once, wraps `gc`, gives the
definition one version and ships every pack as a directory. Part 3 gives the
pack's programs the city's settings file with its `[autonomy]` table, and
makes the merge, the passing of a proposal and the publishing of the stores
hold their cautious defaults. Part 4 moves the Mayor into the pack, writes
WeForge's defaults and the template, keeps the programs' state where Gas City
keeps a pack's, and adds the doctor checks. Part 5 builds the factory with its
unit, its account contract, the machine module and the account check, and
adds `weforge-upgrade`, which no order runs, beside clean close's
`weforge-pin`, whose order, command and check leave the pack. It also takes the deploy phase out of the Mayor's text and the card.
Part 6 adds the skill `weforge-method.loop`, says "feature" in every text the
pack ships, cuts what names Babbie or the operator, tests what the product is
free of, and writes the documents and records. Part 1, before them, gives
WeForge's city its three autonomy lines. Part 7 installs the factory beside
Babbie's tools and proves a scratch city on each provider alone. Part 8
rewrites the city as the template plus its choices and cuts the supervisor
over at a seam. Parts 9 and 10 take the factory out of pentaxis93-nix-config,
give the operator the timer by which Babbie follows `main`, and take the
factory's tools for the compute pool from the definition. Their delivery is a
deploy the Mayor files. Part 11 accepts the five records in weforge-commons
and points its CONTRIBUTING at the skill, parts 12 to 16 give the other
members the word, and part 17 records the measure. Parts 18 to 20 are the
bridge's: 18 gives this city a pin order of its own, 19 has the operator's
configuration name the programs' package, both before a commit that holds
part 5 is first delivered, and 20 takes the pin program out of the pack once
the cutover needs no way back to it.

**Tech Stack:** Gas City 1.5.1 with upstream's #7497, from source with Go
1.26.10; `bd` 1.3.2 and Dolt 2.6.2, the projects' release builds by SHA-256;
Claude Code and Codex from `numtide/llm-agents.nix`; nixpkgs `nixos-26.05`;
gascity-packs at `0b0d962`; Rust 1.98.1 in the pack's crate with its existing
dependencies and no new one (weforge-commons' ADR 0014); POSIX `sh` for
command shims, check scripts, the unit's starter and the timer; Nix flakes,
`nix-env` profiles, `nixosTest`; systemd user units and timers; Radicle 1.10.3.

**Spec:** `docs/superpowers/specs/2026-11-13-factory-definition-design.md`
(weforge-method).

## Global Constraints

Every dispatched task's brief includes these.

- Gas City 1.5.1+7497, `bd` 1.3.2 and Dolt 2.6.2 are what Babbie runs today,
  pinned in pentaxis93-nix-config (`modules/gascity/packages.nix`, with
  `gascity-7497.patch`, and `modules/beads/packages.nix`); this feature moves
  those pins into this repository unchanged. Gas City's source at v1.5.1 is
  at `/var/mnt/scratch/gascity-src/gascity` and gascity-packs' checkout is
  at `/var/mnt/scratch/gascity-packs-src` (read `0b0d962` with `git show` or
  `git archive`), both read only; nothing in this feature edits upstream or
  prepares a contribution. The spikes' logs are
  `/var/mnt/scratch/factory-definition/plan/results.md` (2026-11-13) and
  `/var/mnt/scratch/factory-definition/plan2/results.md` (2026-11-16).
- The principles bind every task: one definition cannot drift; a
  distribution supplies the minimum glue and users adapt to the system; the
  definition holds exactly what a city needs to run and nothing a person
  would have chosen; by default a released factory changes nothing outside
  its own workspace without its owner's act and takes no decision from its
  owner's silence; a cautious default is held by the program that performs
  the act; a city holds only its owner's choices; a word the industry already
  has is used and none is invented.
- **An autonomy setting is turned on by its line in the city's `weforge.toml`
  and by nothing else.** No environment variable, argument, order override
  or session's judgement turns one on, and a test of each program that holds
  one proves that a variable or an argument naming it changes nothing. An
  integration's setting (a ping file, a key file, the wake's quiet limit, the
  liaison's bound) is still overridden by its environment variable, for
  tests and for today's city.
- Until part 8's cutover the pack serves today's city, which imports it
  pinned through `packs.lock`, sets its integrations as order overrides in
  `city.toml` and holds its autonomy lines from part 1. Every task keeps
  that city working: an integration's environment variable wins over the
  settings file; nothing the city's `city.toml` names is renamed until part
  8 rewrites it; the programs know the Mayor by its template `mayor` and by
  `weforge-method.mayor` both.
- The template and the pack name no path under a home, no host, tailnet or
  secret's path, no machine's own layout, no forge and no provider outside
  the places Task 6.4 allows, no Radicle ID, no other WeForge repository and
  no person's address.
- Every bead, mail, patch, commit message, report and test fixture is public
  text: it names the feature by its slug, `factory-definition`, never by a
  store ID, and carries no credential, key or ping URL; a secret's path is
  not a secret.
- Every read and every write on a forge goes through `weforge-forge`.
- A decision about the pack is a record in weforge-method's series at the
  next free number in `docs/adr/` at the build, Proposed until a release
  contains it (ADR 0001), naming no model or version. A record another one
  changes gains `Amended <date> by [ADR NNNN](<file>): <what>.` under its
  Status, and a superseded one `Superseded <date> by [ADR NNNN](<file>).`
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows. No em-dashes in any text.
- weforge-method's `Checks:` line, which publish's preflight runs, is `nix
  flake check`. A task's own verification runs the smaller checks it names,
  each with `cargo clippy --all-targets -- -D warnings` and `cargo fmt
  --check` where it touches Rust, and `nix build .#<output>` or `nix build
  .#checks.x86_64-linux.<check>` where it touches Nix.
- On Babbie `cargo` is the compute pool's client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/factory-definition/target`. A tool call
  ends after ten minutes, so `nix flake check` and every VM check are started
  detached (`setsid -f nohup <command> < /dev/null >
  /var/mnt/scratch/factory-definition/<task>-check.log 2>&1`) and read from
  the log's end. One Nix command at a time; `free -m` first, stop below 1 GiB
  available. `/dev/kvm` is present on Babbie and the compute pool advertises
  `kvm` and `nixos-test`. Publish's preflight runs `nix flake check` in one
  step and detaches nothing, so no attribute of `checks` runs a VM or takes
  more than a few minutes: the account check is a package, run detached by
  its task and by the Mayor (Task 5.2).
- Programs start children as the pack's programs do (`src/process.rs`),
  with an explicit environment and `gc --city <city>` on every call, and name
  the rig in every store call.
- Tests run programs against the test double (`src/bin/test_double.rs`,
  answers mode), in `tests/stop.rs`'s and `tests/hand_command.rs`'s style;
  tests that need real git repositories or directories make them in a
  temporary directory. Prompt, skill, fragment and template tests read the
  text and assert phrases, in `tests/publish.rs`'s and `tests/fragment.rs`'s
  style. A Nix check that runs `gc` gives it `HOME`, `GC_HOME`,
  `XDG_RUNTIME_DIR`, `TMUX_TMPDIR` and `TMPDIR` under `$TMPDIR` and the three
  metrics opt-outs.
- The build runs on `main` as it stands at the sling. A brief that changes a
  file names its change by content, and the task applies it to the text it
  finds; several tasks edit the Mayor's fragment, each the passages it
  names.
- Historical records under `docs/evidence/`, `docs/superpowers/` and
  accepted records under `docs/adr/` keep their words; only the documents a
  task names are rewritten.
- A part's blockers form one chain: each task is blocked by the one before
  it alone.

## Review Focus

Inputs the spec implies that no task's tests exercise by themselves; each
line's test is added to the task that owns it.

1. **A city made in the order the spike found.** `gc init --from` over a
   directory holding only the `factory` link makes a city that lints and,
   with no settings file and no integration, starts: the supervisor loads it
   with no error. Over no link it fails. Both provider copies (Tasks 4.2,
   5.2).
2. **No declaration expands what a city need not set.** No MCP declaration,
   prompt or order of the pack expands a variable or a template value that a
   city made from the template does not define; the liaison's channel today
   does, and a city without its variable does not start (the second spike).
   (Tasks 3.1, 4.1, 5.2.)
3. **The autonomy lines are the file's alone.** For each of the three, with
   no file, with a file holding no `[autonomy]` table, and with an invalid
   file, the act is refused, and an environment variable, an argument or an
   order's override that names the setting turns nothing on (Tasks 3.1 to
   3.4).
4. **Nothing configured is not a fault.** With no settings file, `escalate`
   records a proposal that waits and says so, the watchdog reports no failure
   for an unset ping and passes nothing, and the wake reads no Healthchecks
   and reports no failure for it (Tasks 3.1, 3.2).
5. **A build stopped at its proposal.** A refused merge parks the build with
   the reason `operator-merge`; after the owner's fast-forward or merge commit
   of the tested head, the resumed `open-pr` finds the merge and closes the
   part; a rebase parks it again (Task 3.3; the second spike's point 3).
6. **A switch beside a build.** An open build in any rig of any registered
   city makes the upgrade wait and record the wait; a build stopped at its
   proposal for the operator's merge, a hand's session and the Mayor's do not
   (Task 5.4).
7. **Two cities, one switch.** With two registered cities whose `factory`
   link names the profile and a third whose link does not, one run checks a
   scratch copy of the two, switches once under one lock, and never checks or
   counts the third; a failed check in either switches nothing (Tasks 5.3,
   5.4).
8. **The restart is the upgrade's last act.** The soft reloads, the waiting
   task's close and the `switched:` line come before `systemctl --user
   restart weforge-factory.service`, which runs only when the unwrapped Gas
   City or the unit changed; the command outlives it from a shell, a timer and
   a session (Task 5.4; the second spike's point 2).
9. **What a resumed build reads after a switch.** A step whose prompt is
   read from a file, as `open-pr`'s is, reads the newer generation's text and
   check; a step whose prompt was inlined at the sling keeps the older text.
   The route audit reads both (Task 5.5's route rule; the second spike's
   point 4).
10. **Python by name, and a gate's tools.** No shipped file under `packs/`
    calls `python3` by name after the build's rewrite, the gascity pack's
    gate runs with the definition's Python and PyYAML in a check whose `PATH`
    holds no Python, and every shipped gate finds `bash` and its tools in the
    `PATH` Gas City gives a check
    (Tasks 2.4, 5.1).
11. **A session's environment across a restart.** The unit runs the
    supervisor through the account's login shell; a session started after a
    restart of the unit, with the tmux server kept, finds the factory's `gc`
    (Tasks 5.1, 5.2; part 8's cutover sets the live tmux server's
    environment).
12. **The Mayor and the charter across the cutover.** The pack's Mayor
    prompt opens with the charter's slot and renders nothing above Gas City's
    template when no pack defines `mayor-charter`; the city keeps the import
    of its owner's pack as a path; the Mayor is pinned before the old unit
    stops and hands off afterwards to start in its own directory (Tasks 4.1,
    5.2, 8.1 to 8.4).
13. **The lines before the programs.** WeForge's city holds its three lines
    before any program that reads them runs on Babbie (The order).
14. **The pin while the bridge stands.** With part 5 in the pack, the
    installed factory's `bin/` holds no `weforge-pin` and no shipped order,
    command or check names it, while the programs' package still holds it and
    its tests still pass; a run given `--city` alone, with no `GC_CITY`,
    merges the city's commit, begun and resumed; and a city with no `factory`
    link reports no waiting upgrade (Tasks 3.3, 5.1, 5.2, 5.5).

---

## What the spikes settled

Two spikes ran from Babbie in scratch cities on the city's pins, each under a
Gas City home, supervisor and port of its own, and touched nothing of the
running city. Each item names its result as run or read.

### The first spike, 2026-11-13

Its log is `/var/mnt/scratch/factory-definition/plan/results.md`, with the
forms that worked under `spike/kept/`.

- **`gc init --from` (run).** Works once the city's directory holds the
  `factory` link; with no link it copies, then fails on the absent fragment.
  It needs a global Dolt identity. `--from` excludes `--provider`.
  **Settled:** Decisions "Making a city".
- **What the copied files hold (run).** A fragment refuses `[[agent]]`; the
  Mayor's agent comes from a pack, `scope = "city"`. The fragment beats
  `city.toml`, and a later fragment beats it. `[defaults]` is read from
  `city.toml` alone; `gc rig add` writes four versionless imports; one
  re-exporting import renames every role. **Settled:** Decisions "The
  template", "WeForge's defaults".
- **Every pack by path (run).** The bundled core and `bd` take lock entries;
  the gascity pack at `0b0d962` is not the binary's bundle. With all imports
  as paths: no network, no remote import, a `packs.lock` holding only
  `schema = 1`. `DO_NOT_TRACK=1` and `DOLT_DISABLE_EVENT_FLUSH=1` stop `bd`'s
  and Dolt's metrics. **Settled:** Decisions "The packs", "The wrappers".
- **A session across a switch (run).** An open session reads the new text of
  every skill and file it has at once, through the link; its prompt is fixed
  at its start, and a new skill is linked at its next start; a soft reload
  restarts nothing. **Settled:** the seam.
- **Python (read).** Reached by first line and by name in the gascity, the
  superpowers and the `bd` packs. **Settled:** Decisions "The packs".
- **A scratch city beside the live one (run).** Its own `GC_HOME`, port,
  runtime, tmux and temporary directories, the supervisor in the foreground;
  a platform supervisor refuses another `HOME`. **Settled:** part 7.
- **The account's toolchain (run).** Sessions run through the account's
  login shell; the unit must start the supervisor through it; a tmux server
  keeps its first environment. **Settled:** Decisions "The unit"; part 8's
  cutover.
- **The channel (run).** Projected to `<work dir>/.mcp.json` or
  `<work dir>/.codex/config.toml`; at the city's root it conflicts with   the provider's default agent and the city does not start; in the Mayor's own
  work directory it is the Mayor's alone. **Settled:** Decisions "The
  Mayor".

### The second spike, 2026-11-16

It settles the seven points the spec leaves to the builder, before any task
that rests on them. Its log is `/var/mnt/scratch/factory-definition/plan2/results.md`.

1. **Babbie's Radicle node gives Nix the factory's `main` (run).** The
   repository's storage, `$(rad path)/storage/<rid>`, holds the canonical
   `refs/heads/main` that Radicle sets from the delegates' signed references
   (one delegate, Babbie's node, threshold 1). After `rad sync --fetch`, `nix
   flake metadata 'git+file://<storage>?ref=main'` locked it, and the
   programs built from `...&rev=<it>` reported that commit. **Settled:**
   Decisions "The timer".
2. **A command that restarts the unit outlives the restart (run).** Run from
   a shell, from a user timer's service and from inside the unit's own cgroup
   (a supervisor started by the unit starts its tmux server there), a probe
   restarted a scratch unit with `KillMode=process` and was alive after it.
   What ends such a command is its session's own restart, which a soft reload
   that accepts the drift first prevents. **Settled:** Decisions "The
   upgrade", step 8.
3. **A refused merge parks, an owner's merge is found, a rebase is not (run,
   and read).** `publish`'s `open-pr` parks on exit 3, as the city's record
   of 2026-11-15 shows for `target-moved`. In a scratch Radicle repository,
   after the target moved, an owner's merge commit of the tested head made
   the patch merged at that head, and `weforge-merged-check` passed. A rebase
   left the patch open, and a second merge was refused. **Settled:**
   Decisions "The merge".
4. **A build resumed after a switch runs from the newer pack (run).** Gas
   City recorded `open-pr`'s check path and its prompt file (8,250 bytes,
   over the 4 KiB inline limit) through the city's `factory` link; after the
   profile moved, both read the newer generation. Prompts of 4 KiB or less
   are inlined at the sling and keep the older text. **Settled:** Decisions
   "The upgrade", the route rule.
5. **Gas City's state directory for a pack holds still (run).** An exec
   order of the WeForge pack was given
   `GC_PACK_STATE_DIR=<city>/.gc/runtime/packs/weforge-method` under both
   generations, since Gas City names it after the pack directory's last
   element. **Settled:** Decisions "The programs' state": the programs keep
   to it, and the account contract has no entry for it.
6. **The upgrade's own root survives the collections, and a rollback by it
   works (run, and read).** Babbie's two collections run as root on root's
   profiles; the weekly one deletes generations older than seven days of
   those profiles alone, and the one at half the store deletes none. A
   profile's generations are roots wherever it lives. With an indirect root
   on the previous generation's path, deleting old generations left that
   path alive, and `nix-env --set` to it rolled back. **Settled:** Decisions
   "The upgrade", the rollback.
7. **The template name of a session whose agent arrives from a pack
   (run).** The Mayor's session carried `template weforge-method.mayor`,
   `alias mayor`, `GC_TEMPLATE=weforge-method.mayor` and `GC_ALIAS=mayor`,
   in `<city>/.gc/agents/mayor`. **Settled:** Decisions "The Mayor".

Beside them the spike found that a city made with nothing configured does not
start: the liaison's MCP declaration expands `{{
.WEFORGE_CHANNEL_ESCALATION_PING }}`, and a city that sets no such variable
fails at every start. Task 3.1 takes it.

## Decisions this plan makes

Within the spec and its "Left to the builder", settled here so that every
brief can carry them.

- **The repository's layout.** The pack stays at the repository's root (ADR
  0018) and the Superpowers integration at `methodologies/superpowers/`. The
  definition's own sources are `nix/` (one expression per output part:
  `gascity.nix` with `gascity-7497.patch`, `beads.nix`, `tools.nix`,
  `packs.nix`, `template.nix`, `factory.nix`, `module.nix`, `checks/`) and
  `factory/` (the template's one source, the providers' lines, the defaults,
  the example settings file, the manifest and the unit's text). `flake.nix`
  stays at the root.
- **The installed factory** is one store path, the `factory` output, laid
  out so that a city's `factory` link names everything by a fixed relative
  path:
  - `bin/`: the wrapped `gc`; `bd` and `dolt`; `claude` and `codex`; `gh`;
    `rad`, `radicle-node` and `git-remote-rad`; `git`, `jq`, `tmux`; the
    pack's programs; and **the checks' toolset**: `bash`, coreutils,
    findutils, diffutils, gnugrep, gnused, gawk, `curl`, util-linux, procps
    and lsof. Gas City runs a step's check with only the directories where
    it finds `gc`, `bd`, `dolt` and `jq` and `/usr/local/bin:/usr/bin:/bin`
    (`internal/convergence/condition.go`, `conditionPATH`); the upstream
    gates are `bash` scripts that call coreutils, the programs call `curl`,
    and on NixOS `/bin` holds `sh` alone and `/usr/bin` `env` alone. These
    are a shell's tools and no project's toolchain. No language runtime:
    no Python, Node, Go or Rust.
  - `packs/weforge-method`, `packs/weforge-superpowers`, `packs/gascity`
    (gascity-packs' `gascity`, `roles/` inside it), `packs/superpowers`,
    `packs/core`, `packs/bd`.
  - `template/claude`, `template/codex`.
  - `defaults/city.toml`, `defaults/claude.toml`, `defaults/codex.toml`.
  - `weforge.example.toml`.
  - `share/weforge-factory/manifest.toml`, `share/weforge-factory/release.toml`.
  - `share/systemd/user/weforge-factory.service` and
    `libexec/weforge-supervisor`, its starter.
- **The names other features rely on** are the spec's table, unchanged: the
  profile `~/.local/state/nix/profiles/weforge-factory`, the unit
  `weforge-factory.service`, the link `factory`, the settings file
  `weforge.toml`, its example `factory/weforge.example.toml`, the table
  `[autonomy]` with `merge = "factory"`, `proposal_deadline = "<duration>"`
  and `publish_stores = ["<scope>"]`, the slots `mayor-charter`,
  `strategy-tool`, `city-facts` and `weforge-methodology`, the commands `gc
  weforge-method autonomy` and `gc weforge-method upgrade` with `--rollback`,
  the skill `weforge-method.loop`, the version in the root `Cargo.toml`, the
  tags `releases/X.Y.Z` and `releases/X.Y.Z-rc.N`.
- **The version.** The root `Cargo.toml`'s `version` is the definition's;
  `flake.nix` reads it with `(builtins.fromTOML (builtins.readFile
  ./Cargo.toml)).package.version` and repeats it nowhere. Every program
  prints `<name> <commit> <version>` for `--version`. `release.toml` holds
  `version`, `revision` (`self.rev or "unknown"`), `gascity = "1.5.1+7497"`,
  `gascity_packs = "<40 hex>"`, `gc` (the store path of the unwrapped Gas
  City) and `unit` (the SHA-256 of the unit's text), the last two for the
  upgrade's decision to restart. The wrapped `gc` answers `gc version` with
  upstream's line unchanged, then the line `weforge-factory <version>
  <revision>`; nothing in Gas City parses `gc version`.
- **The wrappers.** `gc` is a `sh` wrapper the definition writes, its first
  line the definition's `sh` by store path, which execs the unwrapped Gas
  City. It sets, only where unset, `GC_DISABLE_USAGE_METRICS=1`,
  `DO_NOT_TRACK=1` and `DOLT_DISABLE_EVENT_FLUSH=1`, so that an adopter's own
  setting wins, and appends util-linux's, procps' and lsof's `bin` to `PATH`,
  after the account's own. **The delegation is set for the account's own Gas
  City home alone:** where `GC_HOME` is unset, or names the same directory
  as `$HOME/.gc` (compared after resolving both), the wrapper sets
  `GC_SUPERVISOR_SYSTEMD_UNIT=weforge-factory.service` and
  `GC_SUPERVISOR_SYSTEMD_SCOPE=user`; under any other home it unsets both, so
  that a scratch city's start can drive no unit of the account, NixOS's
  system-wide variable of today included. `bd` and `dolt` are not wrapped: a
  wrapper would rename the `dolt sql-server` process that `bd` and Gas City
  look for. The wrapper, and the unit, also set `WEFORGE_PYTHON`, only where
  unset, to the definition's Python with PyYAML, by which `weforge-derive`
  runs upstream's bead script, falling back to `python3`; the Python is on
  no `PATH`. They inherit the opt-outs from the wrapped `gc` that starts them
  and from the unit's environment, which the supervisor's sessions inherit,
  and the README tells a person how to set them in their own shell. `dolt
  version`'s call to GitHub, the finding filed under the slug in
  weforge-method's scope, is closed by an environment setting where the
  pinned Dolt has one, set by the `gc` wrapper and the unit beside the
  opt-outs; Task 2.2 reads the pinned Dolt's source for it and records what
  it found on the finding. `claude` is wrapped with `--set
  DISABLE_AUTOUPDATER 1`; `codex` with what its own documentation names for
  turning off its update check, by environment or argument and never by a
  write to `~/.codex`. A harness wrapper keeps `argv0` (`makeWrapper`'s
  `exec -a`), which Gas City's liveness reads.
- **The packs.** The `packs` part copies, from this repository, the pack's
  `pack.toml` and its convention directories (`agents`, `assets`,
  `commands`, `doctor`, `formulas`, `orders`, `skills`,
  `template-fragments`) and nothing else, and the Superpowers integration's
  likewise; from the `gascity-packs` flake input (`flake = false`, at
  `0b0d962`) its `gascity` and `superpowers` directories; and from Gas
  City's source (the same `fetchFromGitHub` the `gc` build uses)
  `internal/bootstrap/packs/core` and `examples/bd`, without `*.go` and
  `BUILD.bazel`. In the upstream copies only, every `python3` that is a first
  line (`#!/usr/bin/env python3`) or a command word (at a line's start or
  after whitespace, `(`, `|`, `;`, `&`, `` ` `` or `$(`, and in `command -v
  python3`) becomes the store path of `python3.withPackages (p: [ p.pyyaml
  ])`'s `bin/python3`; the check `python-bound` fails on any `python3` left
  that is a command word in a shipped file outside comments.
  `upstream.toml`'s recorded copies are checked against the `gascity-packs`
  input instead of a pack cache.
- **Making a city.** `mkdir <city>`, `ln -s
  ~/.local/state/nix/profiles/weforge-factory <city>/factory`, then `gc init
  --from <city>/factory/template/<claude|codex> <city>`. The account needs a
  Dolt identity first: `dolt config --global --add user.name` and
  `user.email`, the person's, which the README asks for from git's. A city
  need not be a git repository.
- **The template** (one source, `factory/template/`; the build composes the
  two copies from it and `factory/providers/<provider>.toml`):
  - `city.toml`: `include = ["factory/defaults/city.toml",
    "factory/defaults/<provider>.toml", "routes.toml", "overrides.toml"]`;
    `[workspace] provider`; `[providers.<provider>]` with `base`,
    `ready_delay_ms = 0` and `option_defaults` (model, effort); and
    `[defaults.rig.imports]` with the four imports `gc`
    (`./factory/packs/gascity/roles`), `superpowers`
    (`./factory/packs/superpowers`), `weforge-method`
    (`./factory/packs/weforge-method`) and `weforge-superpowers`
    (`./factory/packs/weforge-superpowers`), with no version. No `[orders]`,
    no `[session]`, no patch and no named session: those are the defaults' or
    the owner's fragment's.
  - `pack.toml`: `[pack] name = "city"`, `schema = 2`, and the imports
    `core`, `bd`, `gc` (`./factory/packs/gascity`), `superpowers`,
    `weforge-method`, `weforge-superpowers`, each `./factory/packs/<dir>`
    with no version, and a comment saying that an owner's own pack is
    imported here beside them, by path.
  - `overrides.toml`: comments only, saying that what the owner sets here
    wins over WeForge's defaults and over the routes, that a role a route
    moves is set through `capacity.toml` and the route tool and never here,
    that the factory supplies `[orders]` defaults and a measured owner override
    restates the full affected table, and that integrations and autonomy are set
    in `weforge.toml`, whose example is `factory/weforge.example.toml`.
  - `template-fragments/README.md`: one paragraph, saying that the city's
    own facts for the Mayor go in a file here that defines `city-facts`.
  - `routes.toml` and `capacity.toml` as city capacity's programs make them,
    the provider's rows alone. `routes.toml` is at the city's root, the file
    `city.toml` includes, which a scratch copy without `.gc/` still holds;
    `capacity.toml`'s `dir` is `.gc/weforge-capacity`, relative to the city,
    and holds the route tool's and the meter's state (`routes.json`,
    `routes.lock`, `readings.jsonl`). The route tool writes `routes.toml` at
    the city's root and its state in `dir` (Task 4.2).
  - `.gitignore`: `.gc/`, `.beads/*`, `!.beads/identity.toml`,
    `.beads/proxieddb/`, `.beads-credential-key`, `.dolt/`, `.dolt-backup/`,
    `*.db`, `*.gate.lock*`, `.claude/`, `.agents/`, `/.config/`, `/.cache/`,
    `/factory`, `/packs.lock`, `/.mcp.json`, `/.codex/`: what Gas City, `bd`
    and Dolt write at a city's root, and the factory's. `weforge.toml` is not
    ignored: it holds paths and lines, never a secret.
- **WeForge's defaults.** `defaults/city.toml`, provider-free: the named
  sessions `mayor` (`template = "weforge-method.mayor"`) and `liaison`
  (`template = "weforge-method.liaison"`), each `mode = "always"`; the whole
  `[orders]` table, today's city's (`skip = ["dolt-remotes-patrol"]`, the
  escalation recipients and targets, the three health orders at `2m`, the
  watchdog's `4m` timeout), with no `env` that names a path or turns on a
  setting; `[beads.policies.order_tracking] delete_after_close = "6h"`;
  the `order-tracking-sweep` override at `5m`, and
  `[orders] max_dispatches_per_tick = 8`. `[daemon]` has
  `patrol_interval = "60s"`, `nudge_dispatcher = "supervisor"`,
  `wisp_gc_interval = "1h"`, and `wisp_ttl = "24h"`. `[session]` has
  `nudge_poll_interval = "30s"` for fallback polling. These are the
  store-efficiency settings observed in the running city at `4a20337`.
  Verify the local order mix fits the cadence and dispatch budget. Allow
  measured owner overrides. Gas City replaces these tables at a fragment
  boundary. Restate the complete effective `[daemon]`, `[session]`, or
  `[orders]` table when a city overrides one of its values. Preserve the
  collector's scope and recovery interval. Keep the template's Dolt log default and put a measurement-backed
  warning-level override in the consuming city's existing store settings.
  A pinned upstream default may supply a value when the effective check
  proves the same behavior. `defaults/<provider>.toml`: the Mayor's patch on that
  provider (model, effort, and for Claude the context advisory with its two
  tiers), the liaison's, the dog's, and the roles' starting values for a city
  on that provider alone. A patch names its agent as `gc config show` does,
  with its binding: `weforge-method.mayor`, `weforge-method.liaison`, as
  today's city already patches the liaison. A role a route moves is the city's `capacity.toml` and
  `routes.toml`, which come after; Remote Control and the like are the
  owner's, in `overrides.toml`.
- **The Mayor.** The WeForge pack gains `agents/mayor/`: `agent.toml` with
  its description, `scope = "city"` and `work_dir = ".gc/agents/mayor"`;
  `prompt.template.md`; and `mcp/weforge-channel.toml` (`name`,
  `description`, `command = "weforge-channel"`, `args = ["serve"]`, no
  `env`). The prompt's first line is the charter's slot:

  ```
  {{- with templateFirst . "mayor-charter" }}{{ . }}{{ "\n\n" }}{{- end -}}
  ```

  A pack the city imports that defines `mayor-charter` opens the prompt with
  the charter and one blank line; with none, the prompt begins at the first
  line of Gas City's template, with nothing above it. A template comment
  beside the line, `{{- /* ... */ -}}`, says what it is and that it stays
  above the copy of Gas City's template. Below them is Gas City's Mayor
  template as today's city's prompt carries it, with the WeForge city's facts
  removed. Its section on the city names `{{ .CityRoot }}`, says that the
  city's scope and prefix are `workspace_prefix` in `{{ .CityRoot
  }}/.gc/site.toml` and its rigs those of `gc rig list` (no template field
  carries a city-scoped agent's prefix: `.IssuePrefix` renders empty), then
  `{{ templateFirst . "city-facts" }}`, which renders nothing when the city
  defines none, then the methodology's line by `{{ templateFirst .
  "weforge-methodology" }}`, defined by the Superpowers integration as its
  continuation formula, then the fragment `weforge-method-mayor`. The
  `strategy-tool` slot is `personal-pack`'s, inside the fragment, and this
  feature writes none of it. **The prompt shadows a file of Gas City's,**
  `cmd/gc/prompts/mayor.md`, so the copy is recorded as `upstream.toml`
  records gascity-packs' copies, in a second file, `upstream-gascity.toml`,
  naming the file, Gas City's tag, its pristine SHA-256 and the pack's
  additions, and `tests/upstream.rs` checks it against Gas City's source at
  `GASCITY_SRC`, which the flake's `programs` check sets to `nix/gascity.nix`'s
  `src` (Task 4.1). **The programs know the Mayor** by its session's
  alias `mayor` first, then by a template that is `mayor` or ends `.mayor`
  (the second spike's point 7): the channel's `is_mayor` reads `GC_ALIAS`
  and `GC_TEMPLATE`, and the watchdog's lookup reads `alias` and `template`
  in `gc session list --json`. **No MCP declaration of the pack expands a
  variable:** the liaison's becomes `agents/liaison/mcp/weforge-channel.toml`
  with no `[env]`, and the channel reads its ping file from the settings
  file.
- **The settings file.** `<city>/weforge.toml`, read by `src/settings.rs`'s
  `pub fn load(city: &Path) -> Result<Settings, SettingsError>`. An absent
  file is every setting absent. A table or a key the installed factory does
  not know, a value of the wrong type, a `proposal_deadline` under 24 hours,
  or a file that does not parse is an error naming the file, the table and
  the key; under it no autonomy setting is on and no integration is read
  from the file, and each program that reads the file says so on standard
  error. The tables and keys:

  ```toml
  [autonomy]
  merge = "factory"            # the only value; the factory merges its own reviewed proposal
  proposal_deadline = "72h"    # a duration of 24h or more; silence passes a proposal then
  publish_stores = ["<scope>"] # scopes whose stores the bridge publishes to their forge

  [watchdog]
  city_ping = "/path/to/a/ping/file"    # the dead-man's check; WEFORGE_WATCHDOG_CITY_PING overrides
  liaison_bound = "15m"                 # WEFORGE_WATCHDOG_LIAISON_BOUND overrides

  [channel]
  escalation_ping = "/path/to/a/ping/file" # WEFORGE_CHANNEL_ESCALATION_PING overrides

  [wake]
  quiet = "15m"                         # WEFORGE_WAKE_QUIET overrides
  checks_key = "/path/to/a/key/file"    # WEFORGE_WAKE_CHECKS_KEY overrides
  ```

  A duration is a whole number followed by `m`, `h` or `d`. The city is the
  one each program already resolves: `--city`, then `GC_CITY`, then, for a
  doctor check, `GC_CITY_PATH`. `src/settings.rs` also gives
  `pub fn integration(env: &Env, variable: &str, from_file: Option<&T>) ->
  Option<T>`, the variable first and the file second, and `Autonomy`'s three
  fields, which read the file alone.
- **The autonomy command and the settings check.** One program,
  `weforge-settings` (`src/bin/settings.rs`), has two verbs. `weforge-settings
  autonomy [--city <path>]` prints one line for each setting the installed
  factory knows, in the table's order: `merge: on`, `merge: off (the
  operator merges each proposal)`, `proposal_deadline: 72h`,
  `proposal_deadline: off (every proposal waits for the operator)`,
  `publish_stores: <scope>, ...`, `publish_stores: off (no store is
  published)`, then `file: <path>` or `file: none`; under an invalid file it
  prints each setting `off`, then `error: <the error>`, and exits 1.
  `weforge-settings check [--city <path>]` exits 0 for a valid or absent
  file and 1 for an invalid one, naming each error. `gc weforge-method
  autonomy` runs the first verb (`commands/autonomy/`); the doctor check
  `settings-valid` runs the second and reports an invalid file as an error.
  Three more verbs serve the doctor's checks of Task 4.4, each `[--city
  <path>]`, exit 0 with nothing found and 1 with the count on the first line
  and one line per finding: `remainder` (`differs: <file> <key>: <city's> is
  not <template's>`, reading the city's `[workspace] provider` and
  `<city>/factory/template/<provider>/`, or `no factory link` alone),
  `template-names` (`uncalled: <name> defined in <file>`) and `feature-type`
  (`feature: <scope> <bead id>`, from `gc --city <city> bd list` in the
  city's scope and each rig's).
- **The merge.** `weforge-forge merge <id>` gains `--city <path>` and learns
  its city from it or from `GC_CITY`. Before any forge call, in the
  contract's layer and not an adapter's, it reads the city's settings: with
  no city, an unreadable or invalid file, or no `merge = "factory"` line, it
  prints `{"refused": "operator-merge", "detail": "<why>"}` and exits 3, the
  detail saying that the proposal waits to be merged by the operator and why.
  `publish`'s `open-pr` parks on that refusal as on any other; its mail's
  subject says that the proposal waits for the operator's merge, and the
  helper root keeps `weforge.forge.merge.refused=operator-merge`, by which the
  upgrade knows a build stopped at its proposal. When the operator has merged
  the tested head, by a fast-forward or a merge commit, the Mayor resumes
  `open-pr` in place and the step's recovery path finds the merge (the second
  spike's point 3). After a rebase or a squash the step parks again, and the
  Mayor stops the build with `gc weforge-method stop` and closes the part by
  hand, naming the operator's merge. The `ship` and `radicle` skills merge by
  `weforge-forge --repo <worktree> merge <patch>` in place of a push with
  git; a refusal `operator-merge` ends their run at the proposal, reported as
  waiting for the operator's merge.
- **A proposal's deadline.** With `proposal_deadline`, `escalate` gives a
  proposal the line's duration, the Mayor may shorten it to no less than 24
  hours with a reason, the operator's decision may set one in minutes as
  today, and the watchdog passes it at silence. Without the line, `escalate`
  records every proposal with `weforge.escalation.waits=true`, whatever it
  was asked, answers `deadline: none (this city sets no proposal_deadline;
  the proposal waits for the operator)`, and refuses nothing for it; the
  watchdog passes none and reminds every 72 hours. The tool's description,
  the rendered message and the reminders say that silence is consent only
  where the line is set.
- **The channel with nothing configured.** With no escalation ping file,
  `escalate` records the proposal in the store as today and answers
  `delivery: recorded`, pinging nothing; where a liaison runs it is mailed to
  the liaison as today. The watchdog skips a check whose ping file is not set
  and reports no failure for it, and the wake reads no Healthchecks without a
  key file.
- **The bridge.** It publishes the scopes `[autonomy] publish_stores` names
  and no others; its `--push` argument and `WEFORGE_BRIDGE_PUSH` go. Every
  scope still syncs to its own hub on the machine. A hub's first commit is
  made under the person's own git identity; where `git config user.email`
  is unset it is made as `WeForge beads bridge <beads-bridge@localhost.invalid>`.
- **The programs' state.** The pack's programs keep their state in Gas
  City's own directory for the pack, `<city>/.gc/runtime/packs/weforge-method`,
  which holds still across generations (the second spike's point 5). An
  order is given it as `GC_PACK_STATE_DIR`; any other program computes it
  from its city with `src/state.rs`'s `pub fn city_dir(city: &Path) ->
  PathBuf`. A build's evidence is written at
  `<city>/.gc/runtime/packs/weforge-method/evidence/<slug>/publish-<helper
  root id>/evidence.md`, and `weforge-evidence-check` requires an absolute
  path under that directory's `evidence/`. The account contract has no entry
  for the programs' state.
- **The upgrade's own state** is the account's, `$XDG_STATE_HOME/weforge-method/.upgrade/`
  (`~/.local/state` when unset), beside the liaison's notebooks in
  `weforge-method/<city>/`, named with a dot so that no city's name is
  it: `lock`, `candidate` (the target's out-link while
  it is checked) and `previous` (an indirect root on the previous
  generation's store path). The account contract lists
  `~/.local/state/weforge-method/`.
- **The unit.** `share/systemd/user/weforge-factory.service`:
  `ExecStart=%h/.local/state/nix/profiles/weforge-factory/libexec/weforge-supervisor`,
  a `sh` script the factory ships, so that no quoting passes through
  systemd's parser: `exec "$SHELL" -lc 'exec env -u BEADS_DIR -u
  BEADS_DOLT_SERVER_MODE -u BEADS_DOLT_SERVER_PORT PATH="$1/bin:$PATH"
  "$1/bin/gc" supervisor run' sh "$profile"`, with `$profile` the profile's
  path from `$HOME` and its first line the definition's `sh` by store path;
  `$SHELL` falls back to the account's entry in the password database.
  `KillMode=process`, `OOMPolicy=continue`, `Restart=on-failure`,
  `RestartSec=5s`, `RestartPreventExitStatus=3`,
  `Environment=GC_SUPERVISOR_LOG_TEE=0`,
  `GC_SUPERVISOR_PRESERVE_SESSIONS_ON_SIGNAL=1`,
  `GC_DISABLE_USAGE_METRICS=1`, `DO_NOT_TRACK=1`,
  `DOLT_DISABLE_EVENT_FLUSH=1` and Dolt's version-check setting if Task 2.2
  finds one, `WantedBy=default.target`. The account links the profile's file
  with `systemctl --user link`.
- **The account contract**, `factory/manifest.toml`, shipped as
  `share/weforge-factory/manifest.toml`: one `[[entry]]` per thing an install
  places outside the store, with `path` (with `~` for the home), `kind`
  (`profile`, `link`, `file`, `directory`, `setting`), `made_by` (`install`,
  `gc`, `the bridge`, `the programs`, `the person`, `dolt`, `bd`, `nix`),
  `removed_by` (`uninstall` or `the person`) and `why`. Entries: the profile;
  the unit's link in `~/.config/systemd/user/`; its enablement link under
  `default.target.wants/`; lingering (`setting`, `the person` on a trial,
  `install` on a machine); `~/.gc` (Gas City's home);
  `~/.local/share/weforge/beads/` (the bridge's hubs);
  `~/.local/state/weforge-method/` (the upgrade's state and each city's
  liaison notebook); `~/.dolt/` (the person's Dolt identity and Dolt's
  caches); `~/.cache/beads/`; and how the person's shell finds `bin/`
  (`setting`, `the person`). `~/.claude` and `~/.codex` (the harnesses'
  own), and `~/.nix-defexpr` and `~/.cache/nix` (Nix's own), are listed with
  `removed_by = "the person"`.
- **The machine module**, `nixosModules.default`, option
  `weforge.factory.accounts = [ "<user>" ]`: for each account, an activation
  step run as the user that sets the profile to `<factory>` only when the
  profile does not exist, so that it never undoes an upgrade; the unit linked
  into the user's systemd search path, enabled; lingering on
  (`users.users.<u>.linger = true`); the factory's `bin` on that user's
  `PATH`. It applies the contract and nothing else.
- **The pin until the cutover.** Clean close's `weforge-pin` is the bridge of
  a city that still imports the pack pinned through `packs.lock`, and the one
  such city is WeForge's, until part 8. So part 5 takes out of the pack what
  a city of the factory's would be given, `orders/pin.toml`, `commands/pin/`
  and `doctor/pin-level/`, and keeps the program: `src/pin.rs`,
  `src/bin/pin.rs`, `tests/pin.rs`, `PROGRAM_PATHS` and the label
  `weforge-pin`. The program stays in the flake's package `weforge-method`,
  the pack's programs, and is left out of the installed factory. WeForge's
  city runs it from an order of its own files, with the check and the Mayor's
  passage beside it (part 18). The surfaces go in Task 5.1, with the first
  factory that leaves the program out, so that no build of the factory ships
  an order whose program it lacks. The program names its state by the city
  (`src/state.rs`'s `city_dir`), so nothing of it moves, and Gas City reads a
  city's own orders last, so that the city's `pin` stands in the pack's place
  while both exist. A text that names the command names `weforge-pin --check`.
  The cutover ends the order and the check, and part 20 takes the program out
  of the repository once the way back no longer needs it.
- **The upgrade.** `weforge-upgrade`, run as `gc weforge-method upgrade`, is
  written beside clean close's `weforge-pin`, and the two share the making of
  a scratch copy of a city. Its interface: `weforge-upgrade <revision>`,
  `weforge-upgrade --rollback`, `weforge-upgrade --check`.
  `<revision>` is a flake reference that names a revision (`rev=` or a full
  commit), such as `git+file://<storage>?ref=main&rev=<sha>`, or the store
  path of a built factory, whose `release.toml` names its revision and which
  skips step 4's build; one that names neither is refused, since the command
  is given the revision to move to. A release's tag is resolved to its
  revision, after its signature is verified, by the release's feature; until
  then the command is given a revision by someone who chose it. Every child
  the program starts has the profile's `bin`,
  `~/.local/state/nix/profiles/weforge-factory/bin`, ahead of its `PATH`, so
  that it runs the same from a timer's bare environment as from a session.
  It takes no city, since the upgrade is the account's: it reads the
  account's Gas City home from `GC_HOME`, or `~/.gc` when unset, and
  ignores a `--city` the pack's command shim passes. No order runs it, no file names a
  target, and nothing in the product looks for a newer version. Its rule:
  1. **One lock for the account:** `flock` on
     `<state>/lock`; a run that cannot take it prints `busy:` and exits 0.
  2. **The cities:** each city in `$GC_HOME/cities.toml` (`~/.gc` unless
     set) whose `factory` link resolves to the profile's path. A city with no
     such link is not the factory's and is neither checked nor counted. No
     profile: refused, `no factory installed`, exit 2.
  3. **Installed and target:** the installed revision is `revision` in the
     profile's `share/weforge-factory/release.toml`. A target held by an open
     `check-failed` or `rolled-back` task is not tried. Equal to the target:
     `level:`, and an open waiting task is closed with `Upgraded to <12 hex>`.
  4. **Build:** `nix build --out-link <state>/candidate --print-out-paths
     '<revision>#factory'`, so that the candidate is a root while it is
     checked. A failed build is the waiting case `build`.
  5. **Check:** for each city, a scratch copy: a detached worktree of the
     city at its default branch's head when the city is a git repository
     with nothing uncommitted, otherwise a copy of its files without `.gc/`,
     `.beads/`, `.dolt/` and `factory`; its `.gc/site.toml` with every rig
     bound to an empty directory inside the copy; its `factory` link naming
     the candidate; every `gc` call with clean close's cleaned environment
     and run as `<candidate>/bin/gc`. `gc --city <copy> lint <copy>`, `gc
     --city <copy> doctor --check-timeout 5m --check
     weforge-method:formulas-win --check weforge-superpowers:formulas-win`,
     the doctor's verdict read, not a script's code, and
     `<candidate>/bin/weforge-settings check --city <copy>`, so that a target
     that cannot read the city's settings file, a rollback past a line a newer
     factory added among them, is refused before the switch. The copy's store
     processes are stopped and the copy removed on every path out. A failure:
     a `check-failed` task in that city's scope and one mail to its Mayor;
     nothing switches; the revision is held while the task is open.
  6. **Route audit:** the route changes when a file differs between the
     installed generation's tree and the candidate's under
     `packs/<pack>/formulas/`, `assets/`, `doctor/` or `agents/` of any pack,
     `packs/weforge-superpowers/template-fragments/` or `defaults/`, or when
     `release.toml`'s `gascity` or `gascity_packs` differs. Then one
     `route-audit` task opens in each city's scope before the switch, naming
     the two revisions and the changed paths, unless an open `route-audit`
     task already names that target.
  7. **Seam:** no dispatched build in flight in any of the cities: no bead
     `gc.kind=workflow` with status `open`, `in_progress` or `blocked` in any
     rig's scope (`gc --city <city> bd --rig <rig> list --json -n 0
     --include-ephemeral --metadata-field gc.kind=workflow --status
     open,in_progress,blocked`), except a build stopped at its proposal: a
     publish helper root (a workflow with `weforge.publish.caller_root`) that
     holds `weforge.forge.merge.refused=operator-merge` with its `open-pr`
     iteration blocked, and the build root that root's
     `weforge.publish.caller_root` names; the query returns both, and both
     are excepted. A hand's session and the Mayor's are
     not builds. Otherwise the waiting case `seam`, naming the cities, rigs
     and workflow roots that hold it.
  8. **Switch:** `nix-env --profile <profile> --set <candidate>`; the root
     `<state>/previous` moved to the generation the switch left (`nix-store
     --add-root <state>/previous --indirect --realise <its path>`);
     `nix-env --profile <profile> --delete-generations +2`; for each city
     `gc --city <city> reload --soft`, so that no session restarts for the
     new configuration; any waiting task closed with `Upgraded to <12 hex>`;
     `switched: <12 hex>..<12 hex>` printed; the candidate link removed. Then,
     as the run's last act and only when `release.toml`'s `gc` or `unit`
     differs between the two generations: `systemctl --user daemon-reload`,
     `systemctl --user restart weforge-factory.service`, a wait of at most two
     minutes for `gc supervisor status`, and `restarted: weforge-factory.service`
     or `restart: <the failure>` printed. A session's own command survives the
     restart because the soft reloads came first (the second spike's point
     2).
  9. **Waiting** is one task for the account, in the scope of the first
     city, labelled `weforge-upgrade`, with `weforge.upgrade.case` one of
     `build`, `seam`, `check-failed`, `rolled-back`, `weforge.upgrade.target`
     (the whole reference the run was given, so that the Mayor can run it
     again), `weforge.upgrade.checked` (set once every city's check passed
     for that target, so that a run that finds the target and a passed check
     goes straight to the seam) and `weforge.upgrade.since`, and its title `weforge: an upgrade of the
     factory to <12 hex> waits for <a build that works|a seam|a check that
     passes|the rollback's cause>`; created once with one mail, rewritten and
     not mailed again when the target moves. Running the command again tries
     again.

  `--rollback` takes the lock, waits for the seam as step 7, switches to the
  profile's previous generation, or to `<state>/previous`'s path where the
  profile no longer lists it, runs step 8's reloads and restart, opens the
  `rolled-back` task holding the revision it left, and prints `rolled-back:
  <12 hex>..<12 hex>`. `--check` changes nothing: exit 0 when no waiting
  task is open, 1 when one is (naming its case, target and since), 2 when it
  cannot read them; the doctor check `upgrade-waits` runs it, and passes
  without running it in a city that has no `factory` link. Exit 0 done,
  level, busy or waiting recorded; 1 a command failed; 2 refused.
- **What a city's switch reads afterwards** is the spikes': an open session
  has the new text of every skill and file it already had at once, and the
  new prompt and new skills at its next start; a resumed build reads the new
  text of a prompt read from a file and its check, and keeps a prompt that
  was inlined at its sling. The fragment says this where it tells the Mayor
  how to make a seam, and the route audit reads both forms.
- **The timer** is the operator's, in pentaxis93-nix-config:
  `weforge-follow.timer`, a user timer every ten minutes, and
  `weforge-follow.service`, which runs `rad sync --fetch
  rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, reads `rev=$(git -C "$(rad
  path)/storage/z2LuffJQq988nTwt4xePkdaD8kpYE" rev-parse refs/heads/main)`,
  and runs `~/.local/state/nix/profiles/weforge-factory/bin/weforge-upgrade
  "git+file://$(rad path)/storage/z2LuffJQq988nTwt4xePkdaD8kpYE?ref=main&rev=$rev"`.
  **The upgrade runs under the host's lock for heavy work,** since it builds:
  the service starts it as `flock <the host's lock> weforge-upgrade ...`, once
  and around the whole command, with no timeout on the lock and
  `TimeoutStartSec=infinity`, so that a queue on the host is a wait and never
  a failure. The sync and the reading of `rev` come before the lock. systemd
  starts no second run of a service that is still running, so no two runs
  wait. The upgrade itself is the product's and knows no lock of this host's.
  A systemd user service inherits no login shell's `PATH`, so the service's
  `PATH` is given by store path: Radicle's tools, git, Nix, systemd,
  util-linux and coreutils; the upgrade puts the profile's `bin` ahead for its
  own children. A failed sync still upgrades to what the storage holds. The
  product holds none of it.
- **The remainder check**, `doctor/factory-remainder/`: it reads `city.toml`
  and `pack.toml` and compares, for the city's workspace provider, the lines
  that are WeForge's (the `include` list's first two entries, the
  `[defaults.rig.imports]` sources, the template's six `pack.toml` imports'
  sources) with the installed template's copy, by TOML value; it never reads
  a rig, an override, a provider table, a capacity row, an import the owner
  added or any other line an owner added. It informs and never holds an
  upgrade: exit 1, a warning, naming each line that differs; 0 otherwise. It
  rewrites nothing.
- **The template-names check**, `doctor/template-names/`: it lists the
  template names the city's own `template-fragments/` and those of every pack
  it imports beside the factory's packs define, and the names that the
  installed factory's prompts and fragments call (`template "<name>"` and
  `templateFirst . "<name>"`), and warns, exit 1, naming each defined name
  that nothing calls. It learns a slot a later feature adds from the text
  that calls it.
- **The feature-type check**, `doctor/feature-type/`: it warns, exit 1, when
  the city's scope or any rig's holds a bead of type `feature`, naming each,
  and says that a feature's record is an epic.
- **The deploy phase leaves the product.** The fragment loses the phase
  `deploy`, the `deploy` label, the duty to close a deploy's phase bead and
  its example of a deploy task left open beneath a part; the card loses its
  `deploy` stage, row and counts in what it prints and in `--json`; the
  capacity program reads no `phase:deploy` bead, and one changes nothing it
  prints.
- **The word.** "Feature" for the unit of work in every text the pack and
  the Superpowers integration ship, and in the programs' output and help.
  The retired term is held out by a closed list of the phrases in which
  "change" was the term, which Task 6.3 compiles from the tree and its test
  names, among them `change-opened`, `change-closed` and `--change`, the
  three public names of `personal-pack` that held it. The ordinary word stays.
- **The records** in weforge-method's series, at the next free numbers at the
  build: *The WeForge pack is installed with the factory it runs on, and a
  city imports it by path*, amending ADR 0019; *A city's integrations and its
  autonomy are set in its own settings file, and the program that performs an
  act holds its cautious default*, amending ADRs 0020 and 0021; and *The
  factory is upgraded at its owner's command*, superseding ADR 0031 for a
  city of the factory's and saying that a city still pinned through
  `packs.lock` keeps that record's rule, with the order in its own files,
  until its cutover.

## The order

**This city holds its three `[autonomy]` lines in `weforge.toml` before any
program that reads them reaches Babbie.** Otherwise every build stops at its
merge, `escalate` records every proposal as one that waits, and the bridge
stops publishing. The programs that read the lines are built in part 3; they
reach Babbie at the cutover of part 8, or earlier by any delivery of a
weforge-method commit that holds part 3. Part 1 therefore merges the lines on
the city's `main` before part 3 merges; part 2 reads no settings and does not
wait for it. The programs of today read no `weforge.toml`, so the file
changes nothing until then. Part 1 also writes the channel's ping file into
the file, since part 3's channel declarations expand no variable and its
channel reads the file.

**Until the cutover** the city runs the pack pinned and the programs of
Babbie's system, and clean close's `pin` order keeps the two level, whichever
parts have merged. After a merge that changes a program it waits until that
merge's programs are delivered, by the procedure of the day, and then moves
the pin; nobody moves it by hand. `docs/delivery.md` holds that procedure, and
from part 6 on in a dated section, "Until the cutover", until part 8.

**Two things stand before the first delivery of a commit that holds part 5,**
and neither before its merge. Part 5 takes the pin's order, command and check
out of the pack, and it makes the factory the flake's default package, which
is the package Babbie's system takes today. So, first, this city has the
order, the check and the Mayor's passage in its own files, and the order has
been seen to run from there (part 18). Second, the operator's configuration
names the package of the pack's programs (part 19): without that the system
would lose `weforge-pin` and take the whole factory in its place. The delivery
is a task in the city's scope labelled `deploy`, and both parts block it. Any
delivery made after part 5 has merged is that task or comes after it. Two
reads stand in that task beside the procedure's own. Before the deploy, the
candidate: weforge-infra locks the operator's configuration at part 19's merge
or later, since it gives that configuration this repository's revision by an
override of its own, and the candidate system of Babbie holds `weforge-pin` in
its `sw/bin` and in the directory of tools its supervisor's unit is given.
After it, `gc order history pin` shows a run that began after the
pin moved to a commit without the pack's order, which can only be the city's.

## Parts, in order

The spec's seven parts are built as seventeen here, and parts 18 to 20 keep
and then end the bridge to the city of today: its part 1, the
factory, as parts 2 to 6, so that a failure in one never holds the tasks of
another and each review and proposal stays readable; its part 3's first item,
the autonomy lines, as part 1, by The order; its part 7 as one part for each
member; and the measure of its completion condition as part 17. Each part's
work in its repository goes on the branch named below; for the dispatched
parts 2 to 6 the dispatched path cuts each task's worktree from the forge's
default branch or from its blocker's head, and publish proposes the part.

| This plan | The spec |
| --- | --- |
| 1 | part 3, the autonomy lines |
| 2 to 6 | part 1 |
| 7 | part 2 |
| 8 | part 3 |
| 9 | part 4 |
| 10 | part 5 |
| 11 | part 6 |
| 12 to 16 | part 7 |
| 17 | the completion's third and fourth conditions |
| 18 to 20 | "Babbie's move": the pin that follows until the cutover, and its end |

**Before part 2.** The machine-wide Beads session hooks and the machine-wide
Superpowers plugin are removed from pentaxis93-nix-config, delivered to
Babbie and verified, under this slug. Their merge in pentaxis93-nix-config
is `7c0eb2d`; the verification is the city's task that removes the session
hooks, closed by the Mayor.

### Part 1: weforge, the city's autonomy lines

Repository weforge, the city, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, at
`~/cities/weforge`, default branch `main`, branch
`factory-definition-autonomy`. Not a rig: a hand the Mayor starts with `gc
weforge-method hand city factory-definition-autonomy --repo
~/cities/weforge`. Done when the city's `main` holds the file below.

#### Task 1.1: the three lines in `weforge.toml`

Write `weforge.toml` at the city's root, holding exactly:

```toml
# What this city's factory does beyond its own workspace without the
# operator. Each line is the operator's choice; without it the factory
# does the cautious thing. The installed factory's example, with every
# setting it knows, is factory/weforge.example.toml once the city is made
# from the template.
[autonomy]
merge = "factory"
proposal_deadline = "72h"
publish_stores = ["<the scopes>"]

[channel]
escalation_ping = "<the ping file>"
```

with `<the scopes>` the scope names the `bridge` order's override in
`city.toml` gives `WEFORGE_BRIDGE_PUSH` at the time, one string each, and
`<the ping file>` the path the city's `.mcp.json` and the liaison's patch
give `WEFORGE_CHANNEL_ESCALATION_PING`, a path and never its contents, both
read by the hand. Nothing else of the city changes; the integrations stay order
overrides until part 8. Read that `gc --city ~/cities/weforge config show`
is the same before and after. Commit with the subject `Set this city's
autonomy in weforge.toml, ahead of the programs that read it`, merge by the
Mayor's form for a hand's branch, and mail the Mayor the merge commit.

### Part 2: weforge-method, the flake

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 2.1 to 2.4 in that order,
`superpowers-build-from-convoy`, `nix flake check` at publish's preflight,
publish merging through the forge, the Mayor slinging and touching nothing
until the merge. `artifact_root=docs/superpowers/builds/factory-definition-flake/`.
Nothing of it reaches the city before part 8's cutover. The part is done when
the pins, the wrappers, the one version and the packs are on `main`.

**Requirements**

1. The flake pins Gas City with its patch, `bd` and Dolt once, as parts of
   their own, and checks that each reports its pinned version.
2. The flake pins the harnesses, both forges' tools and what `gc` and the
   checks call, and wraps `gc` with the metrics' opt-outs and with the
   lifecycle's delegation under the account's own Gas City home alone, and
   the harnesses with their auto-update off.
3. The definition has one version, the root `Cargo.toml`'s, which every
   program and the wrapped `gc` report with the revision.
4. Every pack a city imports is a directory of the factory, with every
   `python3` in the upstream copies bound to the definition's Python.

#### Task 2.1: Gas City, `bd` and Dolt pinned once in the flake

**Covers:** 1

**Files:**
- Create: `nix/gascity.nix`, `nix/gascity-7497.patch`
- Modify: `nix/beads.nix`, `flake.nix`, `tests/pack.rs` if it pins the flake's text

**Brief:**

Move Gas City's build into this repository unchanged (the spec's "What the
definition holds"; Decisions "The repository's layout"). `nix/gascity.nix`
is pentaxis93-nix-config's `modules/gascity/packages.nix` as it stands (read
it at `~/src/pentaxis93-nix-config/modules/gascity/packages.nix`): Go 1.26.10
by URL and hash, `fetchFromGitHub` of `v1.5.1` with its hash,
`gascity-7497.patch` copied byte for byte, the vendor hash,
`CGO_ENABLED=0`, the release's ldflags and its `checkPhase`, `version =
"1.5.1+7497"`, exposing `gc` and the source as `src` for Task 2.4.
`nix/beads.nix` keeps its `bd` and `dolt` as they are and takes the comment
of nix-config's `modules/beads/packages.nix`, so that the two pins are one.
`flake.nix` imports both, exposes `packages.x86_64-linux.gc-unwrapped`, `bd`
and `dolt`, and adds `checks.x86_64-linux.pins`: in a `runCommand` with
`HOME` under `$TMPDIR`, `gc version` is exactly `1.5.1+7497`, `bd version`
begins `bd version 1.3.2 ` and `dolt version` begins `dolt version 2.6.2`,
as nix-config's two pin checks have it. Write the pins by system (`system =
"x86_64-linux"` in one place, every per-system attribute keyed by it) so that
a second system is added pins and not a redesign.

Verify: `nix build .#gc-unwrapped .#bd .#dolt` and `nix build
.#checks.x86_64-linux.pins`.

Commit: subject `Pin Gas City with its patch, bd and Dolt once in the flake`.

- [ ] **Step 1: write the check**; expected: fails to evaluate.
- [ ] **Step 2: move the expressions and wire the outputs.**
- [ ] **Step 3: build the parts and the check**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.2: the tools, the harnesses and the wrappers

**Covers:** 2

**Files:**
- Create: `nix/tools.nix`, `nix/gc-wrapper.sh`
- Modify: `flake.nix`, `flake.lock`, `src/forge.rs` (the fallback directories), `tests/forge.rs`

**Brief:**

Everything a city's sessions and checks call by name, pinned once, and the
wrappers (the spec's "How `gc` is shipped" and "What is on a session's
`PATH`"; Decisions "The wrappers"). Input: `llm-agents`
(`github:numtide/llm-agents.nix`, locked; `inputs.nixpkgs.follows` only if its
own README allows it). `nix/tools.nix` returns: `gc`, the wrapper
`nix/gc-wrapper.sh` substituted with the store paths of `sh`, the unwrapped
Gas City, util-linux, procps and lsof, answering `gc version` and `gc
--version` with upstream's output then `weforge-factory <version>
<revision>` (the two values passed in by Task 2.3; until then `0.1.0` and
`self.rev or "unknown"`); `bd` and `dolt` unwrapped; `claude` (llm-agents'
`claude-code`) wrapped with `DISABLE_AUTOUPDATER=1`; `codex` wrapped with its
update check off, the means read from the pinned Codex's own help or
documentation and named in the expression's comment; `gh`, `radicle-node`
(which provides `rad`, `radicle-node` and `git-remote-rad`), `git`, `jq` and
`tmux` from nixpkgs; the checks' toolset of Decisions "The installed
factory" (`bash`, coreutils, findutils, diffutils, gnugrep, gnused, gawk,
`curl`, util-linux, procps, lsof) from nixpkgs, as one `toolset` package;
`python` (`python3.withPackages (p: [ p.pyyaml ])`), not for `bin/`, whose
store path the wrapper sets as `WEFORGE_PYTHON` where unset. Expose each as
`packages.x86_64-linux.<name>`.

Read in the pinned Dolt's source (Dolt 2.6.2, the release `nix/beads.nix`
fetches; its source by tag on GitHub, read only) which call `dolt version`
makes to GitHub and whether an environment variable turns it off. Where one
does, set it with the opt-outs in the wrapper (only where unset) and name it
in the expression's comment; where none does, set nothing. Either way record
what was read as a comment on the finding filed under the slug in this
rig's scope that `gc init` reaches GitHub through `dolt version`, and close it
when the variable closes it.

Extend `checks.x86_64-linux.pins`: `claude --version` and `codex --version` print the llm-agents versions the lock fixes, read from the packages'
`version` attributes; `rad --version` prints the version of nixpkgs'
`radicle-node`, read from its `version` attribute; the wrapped `gc version`'s first line is `1.5.1+7497`
and its second `weforge-factory ` then the version and the revision; `bd
metrics` run under the wrapped `gc`'s environment reads `OFF`; and a stand-in
built from the same wrapper with `env` in place of the binary shows, with
`HOME=$TMPDIR/h` and `GC_HOME` unset, the unit's name and the user scope,
the opt-outs and `WEFORGE_PYTHON`, and `PATH` ending with util-linux, procps and lsof; with
`GC_HOME=$TMPDIR/other`, neither delegation variable, even when
`GC_SUPERVISOR_SYSTEMD_UNIT=gascity.service` was set before; and with
`GC_HOME=$HOME/.gc` the delegation again.

`src/forge.rs`: the fallback search directories for `rad` gain
`<home>/.local/state/nix/profiles/weforge-factory/bin` first, after
`WEFORGE_NIX_PROFILE_BINS` as now; test in `tests/forge.rs`,
`the_factory_profile_is_searched_first`.

Verify: `nix build .#gc .#bd .#dolt .#claude .#codex .#gh .#radicle-node
.#checks.x86_64-linux.pins`, `cargo test --test forge`.

Commit: subject `Pin the harnesses and the tools they call, and wrap gc with the delegation for the account's own home alone`.

- [ ] **Step 1: write the checks and the test**; expected: fail.
- [ ] **Step 2: read Dolt's version check; write `nix/tools.nix`, the wrapper, the input and the fallback.**
- [ ] **Step 3: build and test**; expected: pass.
- [ ] **Step 4: comment on the finding; commit.**

#### Task 2.3: one version, read from `Cargo.toml`

**Covers:** 3

**Files:**
- Modify: `flake.nix`, `nix/tools.nix`, `src/version.rs`, `src/bin/*.rs` (each clap `version`), `tests/version.rs`, `tests/pack.rs`

**Brief:**

The definition's one version (the spec's "One version"; Decisions "The
version"). `flake.nix` reads `version` from the root `Cargo.toml` and uses it
for the programs' derivation, the wrapped `gc`'s line and Task 5.1's
`release.toml`; no other `version = "0.1.0"` remains in the flake.
`src/version.rs` gains `pub const VERSION: &str = env!("CARGO_PKG_VERSION")`
and its `line(program)` prints `<program> <commit> <version>`; each clap
binary's `version` is `<commit> <version>`, so clap prints the same. Tests:
in `tests/version.rs`, `every_program_prints_its_name_a_commit_and_the_version`
(one line, the name, 40 hex or `unknown`, then `CARGO_PKG_VERSION`); in
`tests/pack.rs`, `the_flake_reads_the_version_from_cargo_toml` (the flake's
text holds `builtins.fromTOML (builtins.readFile ./Cargo.toml)` and no
literal version for the package).

Verify: `cargo test --test version --test pack`; `nix build
.#weforge-method` and `result/bin/weforge-forge --version`.

Commit: subject `Read the definition's one version from the root Cargo.toml and print it beside each program's commit`.

- [ ] **Step 1: change the tests**; expected: fail.
- [ ] **Step 2: write the flake's read and the version line.**
- [ ] **Step 3: test and build**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.4: the packs as an output, with Python bound

**Covers:** 4

**Files:**
- Create: `nix/packs.nix`
- Modify: `flake.nix`, `flake.lock`, `tests/upstream.rs`, `src/derive.rs` (the Python it runs upstream's script with), `tests/derive.rs`, `docs/delivery.md` (the bump of gascity-packs)

**Brief:**

Every pack a city imports, as directories of one store path (the spec's "The
flake"; Decisions "The packs"). Input `gascity-packs`:
`github:gastownhall/gascity-packs/0b0d96250f661a1e4f22bd9c89227dcbe58e4adc`,
`flake = false`. `nix/packs.nix` builds `packs` with the six directories of
Decisions "The installed factory", the copies and the rewrite of `python3`
the Decisions name, and exposes it as `packages.x86_64-linux.packs`. Add
`checks.x86_64-linux.python-bound`: (a) no file under the output holds
`python3` as a command word outside a comment, by the Decisions' pattern;
(b) in a `runCommand` whose `PATH` is the directories of `gc`, `bd`, `dolt`
and `jq` and Task 2.2's toolset, and no Python, as Gas City gives a step's
check,
`gascity/assets/scripts/validate_build_artifact.py --schema
gc.build.requirements.v1 --path
docs/superpowers/builds/factory-definition-flake/requirements.md` exits 0, run
as its first line has it, and `build-artifact-valid.sh`'s Python reads its
JSON. `tests/upstream.rs` gains a test,
`each_recorded_digest_is_the_input_s_file`: for every `[[copies]]` entry of
`upstream.toml`, the SHA-256 of its `upstream_path` in `GASCITY_PACKS_SRC`
equals the record's `sha256`; the flake's `programs` check sets the variable
to the input's path, a developer to a checkout, and a run that finds it unset
says so and skips. Its existing tests, which undo each copy's change and
compare digests, stay. `docs/delivery.md`'s steps for a bump of gascity-packs
read the digests from the flake input in place of a pack cache.
`src/derive.rs` runs `create_beads_from_tasks.py` with `WEFORGE_PYTHON`
where set and `python3` otherwise; test in `tests/derive.rs`,
`derive_runs_upstream_s_script_with_weforge_python`.

Verify: `nix build .#packs .#checks.x86_64-linux.python-bound`, `cargo test
--test upstream --test derive`.

Commit: subject `Ship every pack a city imports as a directory of the factory, with Python bound in upstream's copies`.

- [ ] **Step 1: write the check and change the test**; expected: fail.
- [ ] **Step 2: write `nix/packs.nix` and the input.**
- [ ] **Step 3: build, check and test**; expected: pass.
- [ ] **Step 4: commit.**

### Part 3: weforge-method, the settings file and the factory's autonomy

Repository weforge-method, rig `weforge-method`, as part 2. Built by the
dispatched path: one convoy over Tasks 3.1 to 3.5 in that order, slung after
part 2's merge and after part 1's, as part 2.
`artifact_root=docs/superpowers/builds/factory-definition-autonomy/`. The
part is done when the settings file, the three autonomy settings held by
their programs, the channel with nothing configured, the skills' merge and
the `autonomy` command are on `main`.

**Requirements**

1. The pack's programs read the city's `weforge.toml`: its integrations, with
   an environment variable first and every integration off without either,
   and its `[autonomy]` table, which nothing but the file sets; an unknown
   line is an error under which no autonomy setting is on; the factory ships
   the example; and no MCP declaration of the pack expands a variable.
2. With no settings file a proposal is recorded and stands in the briefing,
   nothing pings, and nothing is reported as a fault for an integration not
   configured; without `proposal_deadline` every proposal waits and the
   watchdog passes none.
3. Without `merge = "factory"`, `weforge-forge merge` refuses with
   `operator-merge`, and a build parks at its reviewed proposal and resumes to
   its close once the operator has merged it.
4. The bridge publishes the scopes `publish_stores` names and no others, and
   makes a hub's first commit under the person's own git identity.
5. The `ship` and `radicle` skills merge through `weforge-forge merge`, `gc
   weforge-method autonomy` prints the city's settings, and the Mayor's
   fragment and the hand's prompt say what the settings are and that no
   session edits them.

#### Task 3.1: the settings file, its example, and channels that expand nothing

**Covers:** 1

**Files:**
- Create: `src/settings.rs`, `src/bin/settings.rs`, `factory/weforge.example.toml`, `doctor/settings-valid/{doctor.toml,run.sh,help.md}`, `tests/settings.rs`
- Modify: `src/lib.rs`, `Cargo.toml` (the binary), `tests/version.rs` (its program list), `src/watchdog.rs`, `src/channel/` (where it reads its ping), `src/wake.rs`, `agents/liaison/mcp/weforge-channel.template.toml` (renamed `weforge-channel.toml`), `tests/watchdog.rs`, `tests/wake.rs`, `tests/channel_send.rs`, `tests/channel_mcp.rs`, `tests/liaison.rs`, `tests/doctor.rs`, `README.md` and `docs/delivery.md` (the program list)

**Brief:**

The pack's integrations and the city's autonomy read from the city's own
file, so that the `[orders]` table is the definition's and the defaults are
the programs' (the spec's "The settings file" and "The factory's autonomy";
Decisions "The settings file", "The autonomy command and the settings
check"). `src/settings.rs`: `Settings` with the Decisions' tables and keys,
`load(city)` with `toml` refusing unknown tables and keys
(`deny_unknown_fields`), the duration form and the 24-hour floor, and
`integration` for each program's variable then the file. The watchdog
(`WEFORGE_WATCHDOG_CITY_PING`, `WEFORGE_WATCHDOG_LIAISON_BOUND`), the
channel (`WEFORGE_CHANNEL_ESCALATION_PING`, in its MCP server and its
`escalate` command) and the wake (`WEFORGE_WAKE_QUIET`,
`WEFORGE_WAKE_CHECKS_KEY`) read their integrations by `integration` where
they read the variable today. A program under an invalid file says so on
standard error once per run and reads no integration from the file.
`src/bin/settings.rs` is `weforge-settings` with the verb `check` (the
`autonomy` verb is Task 3.5's). `doctor/settings-valid/` runs
`weforge-settings check --city "$GC_CITY_PATH"` in
`doctor/formulas-win/run.sh`'s manner: exit 0 valid or absent; exit 2, an
error, naming each error. The liaison's MCP declaration loses its `[env]`
and its template form, since the channel now reads its ping file itself; a
city that sets no variable starts (Review Focus 2).
`factory/weforge.example.toml`: every table and key, commented out, with
placeholder values (`/path/to/...`) and a sentence each on what it turns on;
its first lines say it is the installed version's example, reached through
the `factory` link, that it is copied to `weforge.toml` at the city's root to
be used, that each `[autonomy]` line is off without it, and that the file
holds paths and never a secret. Task 5.1 installs it.

Tests in `tests/settings.rs`: `an_absent_file_sets_nothing`;
`the_variable_wins_over_the_file_for_an_integration`;
`no_variable_sets_an_autonomy_setting` (each of the three, with variables
named like the integrations' set); `an_unknown_table_or_key_is_an_error_named`;
`a_deadline_under_24_hours_is_an_error`; `an_invalid_file_turns_no_setting_on`;
`the_example_parses_and_sets_nothing` (every line commented, it loads as
absent); `the_example_shows_every_key_the_factory_knows` (each key of
`Settings` appears in it); in each program's tests one test that the file
alone turns its integration on and one that neither leaves it off;
`tests/liaison.rs` holds that the liaison's declaration has no `env` and no
template form; `tests/doctor.rs`, `settings_valid_reports_an_invalid_file_as_an_error`.

Verify: `cargo test --test settings --test watchdog --test wake --test channel_send --test channel_mcp --test liaison --test doctor --test pack --test version`.

Commit: subject `Read the city's integrations and autonomy from weforge.toml, ship its example, and expand no variable in the liaison's channel`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write `src/settings.rs`, the programs' reads, the check and the example.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 3.2: a proposal with nothing configured, and the deadline's line

**Covers:** 2

**Files:**
- Modify: `src/channel/mod.rs`, `src/channel/mcp.rs`, `src/channel/message.rs`, `src/bin/channel.rs`, `src/watchdog.rs`, `commands/escalate/help.md`, `tests/channel_send.rs`, `tests/channel_mcp.rs`, `tests/channel_message.rs`, `tests/channel_command.rs`, `tests/watchdog.rs`, `tests/watchdog_lifecycle.rs`

**Brief:**

Silence is consent only where the city's line says so, and an unconfigured
channel records instead of failing (the spec's "The settings file", its last
paragraph, and "A proposal's deadline"; Decisions "A proposal's deadline",
"The channel with nothing configured"). `send` reads the city's
`proposal_deadline`: with it, the deadline rules are today's with the line's
duration in place of 72 hours; without it, or under an invalid file, the
proposal is recorded with `waits` true whatever was asked, the receipt's
deadline is none, and the command prints `deadline: none (this city sets no
proposal_deadline; the proposal waits for the operator)`; the MCP tool's
answer says the same. With no ping file, the proposal is recorded and the
receipt's delivery is `recorded`, printed `delivery: recorded`; a liaison
that runs is still mailed as today. The tool's description, the rendered
proposal and the reminders say that silence is consent, and when, only
where the line is set, and otherwise that the proposal waits for the
operator. The watchdog, without the line, passes no proposal and reminds
each every 72 hours as it reminds one that waits; with no ping file it
skips the check it pings and reports no failure for it. `escalate`'s help
gives its example with the settings file and no path of a machine.

Tests: `without_the_line_every_proposal_waits_and_says_so` (with
`--deadline-hours 24`, `waits` is recorded and the answer says why);
`with_the_line_the_deadline_is_the_line_s`; `the_mayor_shortens_to_no_less_than_24_hours`;
`with_no_ping_file_a_proposal_is_recorded_and_nothing_pings` (command and
tool); `the_description_says_silence_is_consent_only_with_the_line`;
`the_watchdog_passes_none_without_the_line` (its clock moved past any
deadline); `the_watchdog_reports_no_failure_for_an_unset_ping`;
`a_variable_naming_a_deadline_changes_nothing`.

Verify: `cargo test --test channel_send --test channel_mcp --test channel_message --test channel_command --test watchdog --test watchdog_lifecycle`.

Commit: subject `Record a proposal with nothing configured, and let one pass at silence only where the city sets proposal_deadline`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: change `send`, the tool, the message, the watchdog and the help.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 3.3: the merge held by `weforge-forge`, and the build that stops at its proposal

**Covers:** 3

**Files:**
- Modify: `src/bin/forge.rs`, `src/forge.rs` if the refusal's JSON needs it, `src/pin.rs`, `tests/pin.rs`, `assets/workflows/publish/merge.md`, `assets/workflows/publish/preflight.md`, `assets/workflows/publish/propose.md`, `template-fragments/weforge-method-mayor.template.md` (the park's passage and the sentence that no step waits for the operator), `tests/forge.rs`, `tests/publish.rs`, `tests/fragment.rs`

**Brief:**

The factory stops at its reviewed proposal unless its owner set the line
(the spec's "The factory's autonomy", "The merge"; Decisions "The merge"; the
second spike's point 3). In `src/bin/forge.rs`, the `merge` verb gains
`--city`, resolves the city from it or `GC_CITY`, loads its settings, and
without `merge = "factory"` (or with no city, or an unreadable or invalid
file) prints `{"refused": "operator-merge", "detail": "<why>"}` and exits 3
before any adapter is called. `src/pin.rs`, which merges the city's own commit
through the program, passes `--city <city>` in both places it does so, a fresh
move and a resumed one, since a run by hand may have no `GC_CITY`. `merge.md`: a refusal `operator-merge` takes
the park handler as every refusal does, keeps
`weforge.forge.merge.refused=operator-merge` on the helper root, and its mail's
subject says that the proposal of `<slug>` waits for the operator's merge,
with the proposal in the body; after the operator's merge, a resume finds
the merged proposal through the recovery path as for any merge; the sentence
"Delivery runs without waiting for the operator" becomes what holds in every
city: the merge waits for the operator unless the city's `[autonomy]` sets
`merge = "factory"`. `preflight.md` and `propose.md` lose "autonomously,
without waiting for the operator" in the same way. The fragment's passage on
a park adds: a park whose reason is `operator-merge` is a build stopped at its
proposal; the briefing names the feature, the part and the proposal that
wait; when the operator has merged the tested head, resume `open-pr` in
place; after a rebase or a squash, stop the build with `gc weforge-method
stop <build root>` and close the part by hand with `Merged by the operator
as <commit>`. The fragment's sentence "No step waits for the operator"
becomes: what waits for the operator, and what does not, is what the city's
`[autonomy]` lines say, and nothing else waits for the operator.

Tests in `tests/forge.rs`: `merge_is_refused_without_the_line` (no file, a
file with no table, an invalid file, no city), `merge_runs_with_the_line`,
`a_variable_or_argument_naming_the_merge_changes_nothing`,
`the_refusal_comes_before_any_forge_call` (the double logs no `rad` or `git`
call); in `tests/pin.rs`, `a_move_names_its_city_to_the_merge` and
`a_resumed_move_names_its_city_to_the_merge` (no `GC_CITY` in either's
environment); in `tests/publish.rs`, `the_merge_step_parks_on_operator_merge` and
`no_step_says_delivery_runs_without_the_operator`; in `tests/fragment.rs`,
`the_fragment_names_a_build_stopped_at_its_proposal` and
`what_waits_for_the_operator_is_the_city_s_lines`.

Verify: `cargo test --test forge --test pin --test publish --test fragment`.

Commit: subject `Refuse the merge without the city's merge line, and park the build at its reviewed proposal for the operator`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: change the forge program, the three step prompts and the fragment.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 3.4: the stores published by the line alone

**Covers:** 4

**Files:**
- Modify: `src/bridge.rs`, `src/bin/bridge.rs`, `src/bin/test_double.rs` (its copy of the commit identity), `orders/bridge.toml` (its comment), `tests/bridge.rs`, `tests/bridge_dolt.rs`

**Brief:**

The bridge publishes only what its owner named (the spec's "The stores";
Decisions "The bridge"). The scopes it publishes are `[autonomy]
publish_stores`, read from the file alone; the `--push` argument and
`WEFORGE_BRIDGE_PUSH` go; under an invalid file it publishes none and says
so; every scope still syncs to its own hub. The hub's first commit drops the
`-c user.name`/`-c user.email` of the operator's address: it commits under
the person's git identity, and where `git config user.email` is unset in the
bridge's environment it passes `-c user.name=WeForge beads bridge -c
user.email=beads-bridge@localhost.invalid`. The order's comment names the
settings file.

Tests: `no_line_publishes_no_store`; `the_named_scopes_are_published`;
`the_variable_and_the_argument_publish_nothing`;
`an_invalid_file_publishes_nothing_and_says_so`;
`the_first_commit_is_the_person_s` and `with_no_identity_the_first_commit_is_the_bridge_s`.

Verify: `cargo test --test bridge --test bridge_dolt`.

Commit: subject `Publish the stores the city's publish_stores names and no others, under the person's own git identity`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: change the bridge.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 3.5: the skills' merge, the `autonomy` command and the Mayor's account of the table

**Covers:** 5

**Files:**
- Create: `commands/autonomy/{help.md,run.sh}`
- Modify: `src/bin/settings.rs` (the `autonomy` verb), `skills/ship/SKILL.md`, `skills/radicle/SKILL.md`, `template-fragments/weforge-method-mayor.template.md`, `agents/hand/prompt.template.md`, `tests/settings.rs`, `tests/skills.rs`, `tests/fragment.rs`, `tests/hand.rs`, `README.md` (the command list)

**Brief:**

Every path of the product to a merge goes through the program, and the owner
sees the table (the spec's "The merge", its last paragraph, and "The table is
its owner's alone to write"; Decisions "The autonomy command and the settings
check", "The merge"). `weforge-settings autonomy` prints the Decisions'
lines; `commands/autonomy/run.sh` runs it with the city; its help describes
each setting, where it is set, and that only the file sets it. `ship`'s and
`radicle`'s merge become `weforge-forge --repo <worktree> merge <patch>`,
with the target moved or a refusal handled as today and `operator-merge`
ending the run at the proposal, reported as waiting for the operator's
merge; no push to a default branch remains in either skill. The fragment
gains a section, "The factory's autonomy": the three settings, that the
programs hold them whatever the Mayor intends, that no session of the city
edits the `[autonomy]` table, which is the operator's alone, and that the
Mayor reads `gc weforge-method autonomy` at every start and gives its lines
in the briefing after the card, so that a line that changed is seen. The
hand's prompt gains the sentence that no hand edits the city's `[autonomy]`
table.

Tests: `the_autonomy_command_prints_each_setting_and_the_file`
(absent, set, invalid); in `tests/skills.rs`,
`ship_and_radicle_merge_through_the_forge_program` (each names `weforge-forge`
and `merge`, and neither holds a `git push` to `refs/heads/$TARGET` or the
default branch); in `tests/fragment.rs`, `the_fragment_reads_the_autonomy_at_every_start`
and `no_session_edits_the_autonomy_table`; in `tests/hand.rs`,
`a_hand_edits_no_autonomy_line`.

Verify: `cargo test --test settings --test skills --test fragment --test hand --test pack`.

Commit: subject `Merge through weforge-forge in ship and radicle, and give the Mayor the city's autonomy at every start`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the verb and the command; edit the skills, the fragment and the prompt.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

### Part 4: weforge-method, the city's side

Repository weforge-method, rig `weforge-method`, as part 2. Built by the
dispatched path: one convoy over Tasks 4.1 to 4.4 in that order, slung after
part 3's merge, as part 2.
`artifact_root=docs/superpowers/builds/factory-definition-city/`. The part is
done when the Mayor's agent, the defaults and the template, the programs'
state and the three doctor checks are on `main`.

**Requirements**

1. The Mayor's agent, prompt and channel are the pack's: the prompt opens
   with the charter's slot, takes the city from Gas City and its facts from
   the `city-facts` slot, the channel is projected into the Mayor's own
   working directory for either harness, and the programs know the Mayor by
   its alias and by either template.
2. WeForge's defaults are fragments of the factory, and the template has a
   Claude copy and a Codex copy from one source, each making a city with `gc
   init --from` that lints and starts with nothing configured.
3. The programs keep their state in Gas City's own directory for the pack,
   and a build's evidence is written there.
4. Doctor checks name a city's copied lines that differ from the installed
   template's, a template name that no prompt calls, and a bead typed
   `feature`.

#### Task 4.1: the Mayor in the pack, its prompt and its channel

**Covers:** 1

**Files:**
- Create: `agents/mayor/agent.toml`, `agents/mayor/prompt.template.md`, `agents/mayor/mcp/weforge-channel.toml`, `methodologies/superpowers/template-fragments/weforge-methodology.template.md`, `tests/mayor.rs`
- Create also: `upstream-gascity.toml`
- Modify: `src/channel/mcp.rs` (`is_mayor`), `src/watchdog.rs` (the Mayor's session), `src/channel/message.rs` (the line that says where to attach to the Mayor), `flake.nix` (`GASCITY_SRC` in the `programs` check), `tests/channel_mcp.rs`, `tests/watchdog.rs`, `tests/channel_message.rs`, `tests/superpowers_pack.rs` (the integration's own fragment beside its recorded copy), `tests/upstream.rs`, `tests/fragment.rs` if it pins the fragment's caller

**Brief:**

The Mayor arrives from the definition (the spec's "The Mayor's prompt" and
"The Mayor's channel"; Decisions "The Mayor"; the second spike's point 7).
Copy the city's prompt from `~/cities/weforge/agents/mayor/prompt.template.md`
at the build; open it with the charter's slot and its comment as the
Decisions give them, in place of the city's own charter lines; remove every
fact of WeForge's city (its hosts and workstations, paths under a home or
`/var/mnt`, the four rigs by name, its repository IDs and the repository
that holds its charter) and every rule that is the city's own, the rule for a
deploy among them; and write the section on the city from Gas City's data
and commands, then the `city-facts` and `weforge-methodology` slots, as the
Decisions say, so that the same prompt serves any city; keep Gas City's
`mayor-slash-note` blocks and the `weforge-method-mayor` fragment's call as
they are. The Superpowers integration's `weforge-methodology` fragment says
that the methodology's continuation formula is `superpowers-build-from-convoy`,
in the sentence the city's prompt uses today. `agent.toml` and the channel's
file as the Decisions give them. The channel's `is_mayor` accepts `GC_ALIAS`
`mayor`, or `GC_TEMPLATE` equal to `mayor` or ending `.mayor`; the watchdog
finds the Mayor's session by `alias == "mayor"`, then by the same rule on
`template`. The message that tells the operator where to attach to the
Mayor says `gc session attach mayor` and names no machine. Record the
prompt's copy of Gas City's `cmd/gc/prompts/mayor.md` in
`upstream-gascity.toml` as Decisions "The Mayor" says, and check it in
`tests/upstream.rs` against `GASCITY_SRC`, skipped with a message when the
variable is unset. `tests/superpowers_pack.rs`'s
`the_packs_fragments_are_recorded_copies` holds the integration's
recorded copies as today and allows its own `weforge-methodology` fragment by
name, beside them.

Tests in `tests/mayor.rs`: `the_mayor_is_city_scoped_in_its_own_directory`;
`the_prompt_opens_with_the_charter_s_slot` (its first line is the Decisions'
line exactly, the next is the template comment, and the file defines no
`mayor-charter-none`); `the_prompt_names_no_city_s_facts` (no host, path,
rig name, repository ID or rule of WeForge's city);
`the_prompt_takes_the_city_from_gas_city` (it holds `.CityRoot`,
`site.toml`'s `workspace_prefix`, `gc rig list` and the `city-facts` and
`weforge-methodology` calls, and not `.IssuePrefix`);
`the_channel_is_the_mayor_s_and_expands_nothing` (the file parses, `name`
matches its stem, no `env`, no template form);
`the_methodology_line_is_the_integration_s`; in `tests/channel_mcp.rs`,
`escalate_is_listed_for_the_mayor_by_alias_or_either_template` and
`escalate_is_not_listed_for_another_session`; in `tests/watchdog.rs`,
`the_mayor_is_found_by_its_alias_and_by_either_template`; in
`tests/channel_message.rs`, `the_attach_line_names_no_machine`. Task 5.2's
account check renders the prompt with `gc prime`, with a charter and without
one.

Verify: `cargo test --test mayor --test channel_mcp --test watchdog --test channel_message --test fragment --test links --test superpowers_pack --test upstream`.

Commit: subject `Give the WeForge pack the Mayor's agent, its prompt with its slots, and its channel in a directory of its own`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the agent, the prompt, the channel and the fragment.**
- [ ] **Step 3: test**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.2: WeForge's defaults and the template's two copies

**Covers:** 2

**Files:**
- Create: `factory/template/{city.toml,pack.toml,overrides.toml,routes.toml,capacity.toml,.gitignore,template-fragments/README.md}`, `factory/providers/{claude,codex}.toml`, `factory/defaults/{city,claude,codex}.toml`, `nix/template.nix`, `tests/template.rs`
- Modify: `flake.nix`, `src/capacity/routes.rs` (where it writes `routes.toml`), `tests/capacity_route.rs`

**Brief:**

The template and the defaults (the spec's "The template and the city";
Decisions "The template", "WeForge's defaults", "Making a city"). Write the
files as the Decisions give them, the defaults' values and comments taken
from `~/cities/weforge/city.toml` at the build and said without the machine,
provider lines only in `factory/providers/` and `factory/defaults/<provider>.toml`.
Use the measured daemon, fallback nudge, sweep, and dispatch values in
"WeForge's defaults." Resolve those settings in both template copies.
`routes.toml` and `capacity.toml` are city capacity's forms with one
provider's rows, `capacity.toml`'s `dir` the relative `.gc/weforge-capacity`;
read `src/capacity/table.rs` and `src/capacity/routes.rs` for them. The
route tool writes `routes.toml` at the city's root, the file `city.toml`
includes, and keeps `routes.json` and `routes.lock` in `dir`. `nix/template.nix` composes `template/claude` and `template/codex`,
each `factory/template/` with its provider's lines put in, and exposes
`packages.x86_64-linux.template` and the defaults as `defaults`. Add
`checks.x86_64-linux.template`: for each copy, in a `runCommand` with the
Global Constraints' environment and a Dolt identity, make a stand-in factory
directory linking `packs`, `template` and `defaults`, then `mkdir city && ln
-s <factory> city/factory && gc init --from city/factory/template/<p>
--skip-provider-readiness --no-start city`, then `gc --city city lint city`
and `gc --city city import check` (no remote import), and `packs.lock` holds
no entry; `gc init` with no link fails; `gc --city city config show` holds
the named sessions `mayor` and `liaison`, the `[orders]` table and no
`[[agent]]` the city wrote, and no MCP server with an unexpanded or empty
`env`; the Mayor and the liaison resolve to the provider's model, effort and
patches the defaults give (`option_defaults`, and for Claude the advisory),
and one role of the routes file to its row; and a `[session]` set in `overrides.toml` wins over the defaults'
while one in `city.toml` does not (Review Focus 1, 2). Check the effective
daemon, session, sweep, and dispatch settings in both copies, then exercise
a differing owner override with its full table. Verify the changed setting
and its sibling values, including the dispatch route and collector settings.
Use the actual clock-driven order mix and ticks per hour to verify capacity, including bursts. Document the sweep's recovery
bound. Stop any store process the check started before it ends.

Tests in `tests/template.rs`: `the_copies_differ_only_in_the_provider_s_lines`;
`city_toml_holds_no_orders_session_patch_or_named_session`;
`every_import_is_a_path_with_no_version`;
`the_gitignore_names_the_link_the_lock_and_the_projections_and_not_the_settings_file`;
`the_overrides_file_says_where_an_override_and_a_setting_go`;
`the_defaults_turn_no_setting_on` (no `env` in `[orders]` names a path or a
variable of the settings file); `the_patches_name_the_agents_by_their_bindings`;
`each_copy_s_capacity_table_loads` (`table::load` accepts it); in
`tests/capacity_route.rs`, `the_route_tool_rewrites_the_file_city_toml_includes`.

Verify: `cargo test --test template --test capacity_route --test capacity_table`, `nix build .#checks.x86_64-linux.template`.

Commit: subject `Add WeForge's defaults and the template a city is made from, in a Claude and a Codex copy`.

- [ ] **Step 1: write the tests and the check**; expected: fail.
- [ ] **Step 2: write the template, the defaults and `nix/template.nix`.**
- [ ] **Step 3: test and check**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.3: the programs' state and a build's evidence in Gas City's directory for the pack

**Covers:** 3

**Files:**
- Modify: `src/state.rs`, `tests/state.rs` (both made by the wake's fixes of
  2026-11-16, with `city_dir` and its test), `src/evidence.rs`, `src/bin/evidence_check.rs`, `assets/workflows/publish/write-evidence.md`, `assets/workflows/publish/propose.md` (where it names the evidence's place), `tests/evidence.rs`, `tests/publish.rs`

**Brief:**

The programs' state holds still across generations, and a build's evidence
leaves no machine's layout in the pack (the spec's "The programs' state";
the finding that the state directory moved at every pin move, closed by the
path import; Decisions "The programs' state"; the second spike's point 5).
`src/state.rs` has `city_dir(city)`, `<city>/.gc/runtime/packs/weforge-method`,
the place Gas City gives an order as `GC_PACK_STATE_DIR` once the pack is
imported by its path; the watchdog, the wake and the pin already keep their
state there. Add `evidence_dir(city, slug, helper_root)`. `write-evidence.md` writes the
evidence at `evidence_dir`'s `evidence.md`, the Decisions' path, making the
directory when absent, in place of a scratch directory of a machine.
`weforge-evidence-check` refuses a path that is not absolute or not under
`<city>/.gc/runtime/packs/weforge-method/evidence/`, the city from `--city` or
`GC_CITY`, and names the place in its refusal.

Tests: `the_state_directory_is_gas_city_s_for_the_pack` is written;
`evidence_outside_the_pack_s_evidence_directory_is_refused`;
`evidence_in_it_passes`; in `tests/publish.rs`,
`write_evidence_names_the_pack_s_state_directory_and_no_machine_s_path`.

Verify: `cargo test --test state --test evidence --test publish`.

Commit: subject `Write a build's evidence in Gas City's own state directory for the pack, which holds still across generations`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write `src/state.rs`, the check's rule and the step's text.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 4.4: the doctor's three checks of a city

**Covers:** 4

**Files:**
- Create: `doctor/factory-remainder/{doctor.toml,run.sh,help.md}`, `doctor/template-names/{doctor.toml,run.sh,help.md}`, `doctor/feature-type/{doctor.toml,run.sh,help.md}`, and the three verbs of `weforge-settings` they run, as Decisions "The autonomy command and the settings check" gives them
- Modify: `src/bin/settings.rs`, `tests/doctor.rs`, `README.md` (the check list)

**Brief:**

What Gas City cannot layer is reported, never rewritten (the spec's "The
template and the city": the doctor check of the copied remainder, the check
of a template name that nothing calls, and the store's `feature` type;
Decisions "The remainder check", "The template-names check", "The
feature-type check"). Each `run.sh` in `doctor/formulas-win/run.sh`'s
manner, exit 1 a warning with the first line the count and one line per
finding, 0 otherwise. `factory-remainder`: `differs: <file> <key>: <city's>
is not <template's>`, and with no `factory` link exit 1 naming it.
`template-names`: `uncalled: <name> defined in <file>`. `feature-type`:
`feature: <scope> <bead id>` with the line `A feature's record is an epic; a
bead of type feature is work the ready list hands out.` Descriptions in
`doctor.toml`: `The city's copied lines that are WeForge's match the
installed template`; `Every template the city and its packs define is called
by a prompt`; `No scope holds a bead of type feature`.

Tests in `tests/doctor.rs`'s manner: `a_city_made_from_the_template_passes_the_remainder`;
`a_changed_import_source_is_named`;
`a_rig_an_override_an_owner_s_import_and_a_second_provider_s_rows_are_never_named`;
`the_codex_copy_is_read_for_a_codex_city`; `no_link_is_named`;
`a_misspelt_city_facts_is_named_uncalled`; `a_defined_slot_that_a_prompt_calls_passes`;
`a_feature_typed_bead_is_named_and_an_epic_is_not`;
`each_difference_is_a_warning_and_never_an_error`.

Verify: `cargo test --test doctor`.

Commit: subject `Add the doctor's checks of a city's copied lines, of a template nothing calls, and of a bead typed feature`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the readers and the checks.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

### Part 5: weforge-method, the factory and its upgrade

Repository weforge-method, rig `weforge-method`, as part 2. Built by the
dispatched path: one convoy over Tasks 5.1 to 5.6 in that order, slung after
part 4's merge, as part 2.
`artifact_root=docs/superpowers/builds/factory-definition-upgrade/`. The
account check of Task 5.2 is an output outside `nix flake check`, run
detached by its task and by the Mayor before this part's sling is closed,
never at publish's preflight. The part merges when it is ready; its first
delivery to Babbie waits on parts 18 and 19 (The order). The part is done when the factory, the unit,
the account contract, the machine module, the account check, the upgrade
with its rollback and its check, and the Mayor's text and card without a
deploy phase are on `main`.

**Requirements**

1. The factory ships the supervisor's unit, starting the supervisor through
   the account's login shell, and the account contract. The pack ships no pin
   order, command or check, and the program `weforge-pin` stays in the
   programs' package and out of the installed factory.
2. A machine module gives a named account the factory and applies the
   contract, and an account check proves both copies of the template under
   it.
3. `weforge-upgrade`, run by `gc weforge-method upgrade` and by no order,
   switches the account's profile to the revision it is given, after checking
   a scratch copy of every city of the factory's with the target's own
   programs, only at a seam, and restarts the unit as its last act.
4. `gc weforge-method upgrade --rollback` undoes an upgrade under the same
   seam from the program's own root, the route audit opens once per target,
   `upgrade-waits` reports an upgrade that waits and passes in a city with no
   `factory` link, every program that reads the city's pin reads it from the factory, and the account check proves one upgrade
   and its rollback.
5. The Mayor's fragment and the card know three phases and no deploy, and
   the fragment tells the Mayor how to make a seam for an upgrade.

#### Task 5.1: the supervisor's unit, the account contract and the factory

**Covers:** 1

**Files:**
- Create: `factory/weforge-factory.service.in`, `factory/weforge-supervisor.in`, `factory/manifest.toml`, `nix/factory.nix`, `tests/factory.rs`
- Delete: `orders/pin.toml`, `commands/pin/`, `doctor/pin-level/`
- Modify: `flake.nix`, `tests/pack.rs`, `tests/pin.rs`, `tests/order.rs`, `README.md`, `docs/delivery.md`, `docs/reference.md`, `docs/roadmap.md`, `commands/policy/help.md`

**Brief:**

The one environment an account installs (the spec's "The flake", "The
supervisor's unit", "The account contract"; Decisions "The installed
factory", "The unit", "The account contract", "The version"). The unit's
text with its `ExecStart` and settings as the Decisions give them, and
`libexec/weforge-supervisor`, the starter, the store path of `sh` on its
first line; `release.toml` with the Decisions' fields, `gc` and `unit` among
them. The manifest's entries as the Decisions list them. `nix/factory.nix`
builds `factory`: `bin/` (Task 2.2's tools and the programs but
`weforge-pin`, by `symlinkJoin`, with no Python), `packs/`, `template/`, `defaults/`,
`weforge.example.toml`, `share/weforge-factory/manifest.toml`,
`share/weforge-factory/release.toml` and
`share/systemd/user/weforge-factory.service`. Expose it as
`packages.x86_64-linux.factory` and `default`, keeping `weforge-method` as
the programs' package, with every program in it; the `programs` check, which
takes `default` today, takes `weforge-method`. Add
`checks.x86_64-linux.factory`: the layout is the
Decisions'; `bin/` holds no `python3`, `python`, `node`, `cargo` or `go`, and
no `weforge-pin`, which the package `weforge-method` does hold (Decisions "The
pin until the cutover");
`release.toml`'s version is `Cargo.toml`'s; the unit file holds each setting
by text, and parses with `systemd-analyze verify --user` where the sandbox
allows it; the unit's name does not begin `gascity-supervisor`; and every
`check_path` script of every shipped formula, and every script those call,
is started under `env -i PATH=<the directories of gc, bd, dolt and jq in
bin/>:/usr/local/bin:/usr/bin:/bin`, as Gas City starts a step's check, in a
sandbox with no `bash` of the host's, and reaches its own verdict or usage
error and never a `not found` (Review Focus 10).

**The pin leaves the pack and stays a program** (Decisions "The pin until the
cutover"). `orders/pin.toml`, `commands/pin/` and `doctor/pin-level/` go, and
nothing of `src/pin.rs` does. `tests/order.rs` loses the test of that order.
`tests/pin.rs` runs the program itself where it ran the command's script, and
its two tests of the check's script hold what `weforge-pin --check` gives: its
lines, and its status, which an order's override of `PATH` does not change;
the script's own verdict goes with the script, to the city (part 18).
`tests/pack.rs` asserts that the `programs` check overrides the package
`weforge-method`, where it asserts the default today. Each text that names the
order, the command or the check says what holds now: `docs/delivery.md`'s
opening, its step on the pin, its benchmark's resume and its Verification,
`docs/reference.md`, `docs/roadmap.md`, `commands/policy/help.md` and the
README's lists. They name `weforge-pin --check` in place of `gc
weforge-method pin --check`, and say that a city still pinned through
`packs.lock` runs the program from an order of its own. `docs/delivery.md`'s
procedure gains one sentence at its first step: a commit that holds this part
is delivered to Babbie only once the city's own `pin` order has been seen to
run and the operator's configuration that Babbie is built from names the
package `weforge-method`.

Tests in `tests/factory.rs`:
`the_starter_runs_the_supervisor_through_the_login_shell_with_the_factory_first`
(run with a stand-in `$SHELL` and `gc` that print their arguments and
`PATH`); `the_starter_drops_the_old_store_variables`;
`the_unit_keeps_the_running_unit_s_settings` (each of the Decisions'
settings); `the_manifest_lists_every_entry_and_how_it_is_removed`;
`the_manifest_says_what_the_harnesses_and_nix_keep`;
`the_manifest_lists_no_programs_state`; in `tests/pack.rs`,
`the_pack_ships_no_pin_order_command_or_check` (nothing under `orders/`,
`commands/` or `doctor/`, of the pack or the integration, names `weforge-pin`).

Verify: `cargo test --test factory --test pack --test pin --test order --test doctor --test links`, `nix build .#factory .#checks.x86_64-linux.factory`.

Commit: subject `Build the factory as one environment, with the supervisor's unit and the account contract, and take the pin's order, command and check out of the pack`.

- [ ] **Step 1: write the tests and the check**; expected: fail.
- [ ] **Step 2: remove the pin's order, command and check, and edit the tests and documents that name them.**
- [ ] **Step 3: write the unit, the starter, the manifest and `nix/factory.nix`.**
- [ ] **Step 4: test and build**; expected: pass.
- [ ] **Step 5: commit.**

#### Task 5.2: the machine module and the account check

**Covers:** 2

**Files:**
- Create: `nix/module.nix`, `nix/checks/account.nix`
- Modify: `flake.nix`

**Brief:**

The machine module, thin, and the check that proves the account's form (the
spec's "The checks", the virtual machine's item; Decisions "The machine
module"). `nixosModules.default` as the Decisions give it. The check is
`packages.x86_64-linux.account-check`, a `nixosTest`, and not an attribute of
`checks`, so that `nix flake check` at publish's preflight never runs it:
this task runs it detached, and the Mayor runs it detached before part 5's
sling closes, recording the log's end on the part. One machine, one account
`adopter` given the factory by the module:

- the profile is at its path with one generation; the unit is active under
  its own name, `systemctl --user show -p ExecStart` names the starter, and
  `~/.config/systemd/user/` holds no unit `gc` wrote; `gc supervisor status`
  answers;
- for each copy, a city is made as Decisions "Making a city" says, under a
  Dolt identity, with `gc init --skip-provider-readiness`, with no settings
  file and no integration, and registered; the city starts, and its
  supervisor's log holds no failure of a declaration or an order for want of
  a setting (Review Focus 1, 2); the city has a
  `template-fragments/city-facts.template.md` defining `city-facts`; `gc
  --city <city> lint <city>` passes; `gc doctor` reports
  `weforge-method:factory-remainder`, `template-names`, `feature-type` and
  `settings-valid` passed; `gc weforge-method autonomy` prints the three
  settings off; and nothing of the pin's bridge is there: `weforge-pin` is not
  in the factory's `bin`, `gc order list` names no `pin`, and no doctor check
  is `pin-level` (Review Focus 14);
- `gc prime mayor` renders the Mayor's prompt with the city's path, its
  prefix and the city-facts text in it; in the Claude copy's city, which
  imports a stand-in pack whose fragment defines `mayor-charter` as one line,
  the prompt opens with that line and one blank line, and in the Codex copy's
  city, which imports none, it begins at the first line of Gas City's
  template with nothing above it (Review Focus 12);
- `gc mcp list --agent mayor` names `<city>/.gc/agents/mayor/` and the
  channel, no `.mcp.json` at the city's root holds a server, and an MCP
  `tools/list` exchange with `weforge-channel serve` under
  `GC_ALIAS=mayor GC_TEMPLATE=weforge-method.mayor` names `escalate`;
  `escalate` with no ping file records a proposal that waits and answers
  `delivery: recorded`;
- `weforge-forge merge` with no settings file prints the refusal
  `operator-merge`, and the bridge order run with no settings file publishes
  nothing;
- a tmux server for the city is started from an environment without the
  factory's `bin`, the unit is restarted, the server's global `PATH` is set
  as part 8's cutover sets it, and a session started anew finds `gc` in the
  factory's `bin` (`gc session new` of a stand-in provider whose command
  prints `command -v gc` into a file; Review Focus 11);

- the account holds what the manifest lists and nothing else under its home
  but the cities, compared by listing (`find ~ -maxdepth 3`) against the
  manifest's paths.

The harnesses are never logged in; the provider's readiness is skipped. Give
the test `meta.timeout` of 3600.

Verify: `nix build .#account-check`, detached, with its log under
`/var/mnt/scratch/factory-definition/`.

Task 5.5 adds the check's last item, an upgrade and its rollback, once the
upgrade exists.

Commit: subject `Add the machine module and the account check that an account given the factory makes a city from each copy of the template`.

- [ ] **Step 1: write the module and the check**; expected: the check fails before the module applies the contract.
- [ ] **Step 2: complete the module.**
- [ ] **Step 3: run the check**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 5.3: `weforge-upgrade` beside `weforge-pin`: the target, the build, the check and the wait

**Covers:** 3

**Files:**
- Create: `src/scratch_city.rs` (out of `src/pin.rs`), `src/upgrade.rs`, `src/bin/upgrade.rs`, `commands/upgrade/{help.md,run.sh}`, `tests/upgrade.rs`
- Modify: `src/lib.rs`, `src/pin.rs`, `Cargo.toml` (the new binary), `tests/version.rs` (its program list), `tests/order.rs`, `README.md` and `docs/delivery.md` (the program list)

**Brief:**

The factory's installed revision takes the pin's place in the product, and
one program upgrades it for the account at its owner's command (the spec's
"The upgrade and a release"; Decisions "The upgrade", the interface and steps
1 to 5 and 9, and "The pin until the cutover"). This task writes the run up to the seam: the lock, the cities, the
installed revision and the target in both of its forms, the build, the
check in every city, the failed-check task and its hold, and the waiting
task with its cases `build` and `check-failed` and its `checked` mark; a run
whose checks pass ends here with `checked:` for now, and Task 5.4 adds the
seam and the switch. **The two programs share the scratch copy and nothing
else.** Move out of `src/pin.rs` into `src/scratch_city.rs`, with no change of
behaviour, the detached worktree and its removal, the copy's cleaned
environment, its `site.toml` with every rig bound to an empty directory, and
the stopping of its processes; `src/pin.rs` calls them there, and
`tests/pin.rs` passes with no change. The upgrade calls
the same functions, with two things of its own: a copy made from a city's
files when the city is no git repository or holds uncommitted changes, and a
check run with the candidate's own `gc` and `weforge-settings`. It takes
nothing else of the pin's: not the three commits and their comparison, the
import checkout's fast-forward, the rewrite of `version` lines, the commit,
proposal and merge in a city, or `pin.json`. It mails as `controller` with a
dedup key, as the pin does.
Every outside call (`nix`, `nix-env`, `nix-store`, `flock`, `git`, `gc`) goes
through the process seam the tests fill with the double, with the profile's
`bin` ahead of `PATH`. `commands/upgrade/help.md` describes the run, the
revision it is given, `--rollback` and `--check`, says that nothing runs it
but its owner, and that what follows a branch is the owner's own timer.

Tests in `tests/upgrade.rs`, with a temporary profile and state directory,
a stand-in `cities.toml` of three cities (two whose link names the profile,
one whose link does not) and the double: `a_revision_is_required`;
`a_store_path_of_a_built_factory_is_taken_without_a_build`;
`no_factory_installed_is_refused`;
`a_target_equal_to_the_installed_revision_is_level_and_closes_a_waiting_task`;
`a_city_without_the_link_is_neither_checked_nor_counted`;
`a_city_that_is_not_a_repository_is_checked_from_its_files`;
`the_check_runs_the_candidate_s_gc_and_reads_the_city_s_settings_with_the_candidate_s_program`;
`each_city_is_checked_once_under_one_lock` (Review Focus 7);
`a_failed_build_waits_with_one_task_and_one_mail`;
`a_failed_check_in_either_city_holds_the_revision_and_mails_its_mayor`;
`a_held_target_is_not_tried_again_while_its_task_is_open`;
`the_lock_is_the_account_s`; `the_waiting_task_holds_the_whole_reference`;
`children_run_with_the_profile_s_bin_first`;
in `tests/order.rs`, `no_order_of_any_shipped_pack_runs_the_upgrade` (no
`exec` in any order under the pack, the integration or the shipped upstream
packs names `weforge-upgrade` or `upgrade`), which holds from the start and
stays held.

Verify: `cargo test --test upgrade --test pin --test order --test pack --test version`.

Commit: subject `Add weforge-upgrade, which builds the revision its owner gives and checks every city of the factory's`.

- [ ] **Step 1: move the scratch copy into `src/scratch_city.rs`**; expected: `cargo test --test pin` passes with no test changed.
- [ ] **Step 2: write the tests**; expected: fail.
- [ ] **Step 3: write the run up to the seam and its command.**
- [ ] **Step 4: test, clippy and fmt**; expected: pass.
- [ ] **Step 5: commit.**

#### Task 5.4: the upgrade's seam, its switch and its restart

**Covers:** 3

**Files:**
- Modify: `src/upgrade.rs`, `tests/upgrade.rs`

**Brief:**

The switch is made only at a seam, and the supervisor's restart is the run's
last act (the spec's "A build in flight"; Decisions "The upgrade", steps 6
to 8; the second spike's points 2 and 4). Step 7's seam, with its exception
for a build stopped at its proposal, which excepts the helper root and the
build root it names; the waiting case `seam`, naming the cities, rigs and
workflow roots that hold it; a run that finds the waiting task's target with
its `checked` mark goes straight to the seam. Step 8's switch exactly: the
profile set, the program's root moved to the generation the switch left, the
generations older than the previous deleted, one soft reload per city, any
waiting task closed, `switched:` printed, the candidate link removed, and
only then, when `release.toml`'s `gc` or `unit` changed, `systemctl --user
daemon-reload` and `systemctl --user restart weforge-factory.service`, the
wait for `gc supervisor status`, and `restarted:` or `restart:` printed. Step
6's route audit is Task 5.5's; leave its call in place, opening nothing yet.

Tests: `the_seam_names_the_workflow_roots_that_hold_it`;
`a_build_stopped_at_its_proposal_for_the_operator_does_not_hold_the_seam`
(a store in which both its helper root and its build root are open);
`a_build_in_flight_in_any_city_waits` and `a_hand_or_the_mayor_does_not_hold_the_upgrade`
(Review Focus 6); `a_checked_target_goes_straight_to_the_seam`;
`a_new_target_is_built_checked_in_each_city_and_switched_once` (calls in the
steps' order; one `nix-env --set`; one soft reload per city; Review Focus 7);
`a_changed_gc_or_unit_restarts_the_unit_last_and_an_unchanged_one_does_not`
(the `systemctl --user restart` call is the last the double logs before the
status wait, after the reloads, the task's close and the `switched:` line;
Review Focus 8); `older_generations_are_deleted_and_two_kept`;
`the_previous_generation_is_held_by_the_program_s_root`;
`a_moved_target_rewrites_the_waiting_task_and_mails_nothing`.

Verify: `cargo test --test upgrade`.

Commit: subject `Switch the factory only at a seam that a build stopped at its proposal does not hold, and restart the unit as the upgrade's last act`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the seam, the switch and the restart.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 5.5: the rollback, the route audit, `upgrade-waits`, capacity's pins, and the account check's upgrade

**Covers:** 4

**Files:**
- Create: `doctor/upgrade-waits/{doctor.toml,run.sh,help.md}`
- Modify: `src/upgrade.rs`, `src/capacity/routes.rs`, `src/benchmark/reading.rs`, `nix/checks/account.nix`, `tests/upgrade.rs`, `tests/doctor.rs`, `tests/capacity_route.rs`, `tests/benchmark_reading.rs`, `tests/packet.rs`

**Brief:**

The rest of the upgrade's surface, the other programs that read the pin,
and the account check's proof of an upgrade (Decisions "The upgrade":
`--rollback`, step 6 and `--check`; the second spike's point 6).
`--rollback` as the Decisions say, from the profile's previous generation or
the program's own root where the profile no longer lists it, with the
`rolled-back` task that holds the revision it left. The route audit by step
6, by comparing the two generations' trees, opened once per target, its
description naming the two revisions, the changed paths, and that a resumed
build reads the new text of a step's file-read prompt and its check and
keeps a prompt inlined at its sling. `--check` and
`doctor/upgrade-waits/run.sh` report an open waiting task as a warning naming
its case, target and since; in a city with no `factory` link the script
passes, says that the city runs no installed factory, and runs nothing, since
part 7 installs the profile beside WeForge's city before that city is the
factory's. One function reads `release.toml`, the one Task 5.3 wrote, and
every reader below calls it. `src/capacity/routes.rs`'s `pins` reads the
factory's `release.toml` through the city's `factory` link (`revision` as
weforge-method's pin, `gascity_packs` as gascity-packs'), and falls back to
`pack.toml`'s import `version`s for a city with no link, stripping a `sha:`
prefix, the form today's city's `pack.toml` holds.
`src/benchmark/reading.rs`'s `pack_pin`, by which the benchmark tells one
deploy side from another and the packet builder names the pack a city runs,
does the same: the factory's `revision` through the link, else `packs.lock`,
since after the cutover there is no `packs.lock` and each would read
`unknown` for good. The account check of Task
5.2 gains its last item: one upgrade, run as `gc weforge-method upgrade
<the store path of a second build of the factory that differs in a pack's
text>` from a session of the city, given to the machine as a store path,
since the machine fetches nothing: the run switches, the profile names the
second, no waiting task stays open, the sessions of the first step are the
same processes, and the run printed `switched:` before it ended; then
`--rollback` returns the profile to the first. Run the account check
detached and record its log's end.

Tests: `rollback_waits_for_the_seam_then_rolls_back_and_reloads`;
`rollback_uses_the_program_s_root_when_the_profile_lost_the_generation`;
`a_rolled_back_revision_is_not_switched_to_again`;
`a_waiting_run_does_not_open_the_audit_again`;
`a_change_to_the_defaults_is_a_route_change` and `a_documents_only_change_opens_none`;
`a_moved_gascity_packs_or_gas_city_is_a_route_change`;
`the_audit_says_what_a_resumed_build_reads`;
`upgrade_waits_names_the_case_target_and_since`;
`upgrade_waits_passes_in_a_city_with_no_factory_link`; in
`tests/capacity_route.rs`,
`the_pins_are_read_from_the_factory_through_the_link` and
`a_city_with_no_link_reads_pack_toml_with_its_sha_prefix`, which holds what is
there; in `tests/benchmark_reading.rs`,
`the_deploy_side_names_the_factory_s_revision_through_the_link`; in
`tests/packet.rs`, `the_pack_commit_is_the_factory_s_in_a_city_with_the_link`.

Verify: `cargo test --test upgrade --test doctor --test capacity_route --test benchmark_reading --test packet`, then `nix build .#account-check`, detached, with its log under `/var/mnt/scratch/factory-definition/`.

Commit: subject `Add the upgrade's rollback from its own root, the route audit by the generations' trees, upgrade-waits, every reader of the pin through the link, and the account check's upgrade`.

- [ ] **Step 1: write the tests and the check's item**; expected: fail.
- [ ] **Step 2: write the rollback, the audit's read, the check and capacity's read.**
- [ ] **Step 3: test, clippy, fmt and the account check**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 5.6: three phases, no deploy, and the seam for an upgrade

**Covers:** 5

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`, `src/capacity/card.rs`, `src/capacity/pipeline.rs`, `commands/capacity/help.md`, `tests/fragment.rs`, `tests/capacity_card.rs`, `tests/capacity_pipeline.rs`

**Brief:**

A feature has three phases and ends at the merge; the factory's upgrade
waits for a seam the Mayor makes (the spec's "A feature and its phases" and
"A build in flight"; Decisions "The deploy phase leaves the product", "What a
city's switch reads afterwards"). The fragment: the phases are brainstorm,
plan and build, each blocked by the one before; the `deploy` label, the
deploy phase bead's progress and close, "A part with a task still open, such
as a deploy task, is left open" and "How many lines are in plan, build and
deploy" lose the deploy. Both of the pin's passages go: the paragraph that the pin
follows the pack by itself, and the sentence under Standing proofs that a pin
move is the order's act. WeForge's city, whose pin still follows, says both in
its own Mayor's prompt until its cutover (part 18). Three more places speak of
the pin and are said for the switch in its place: that a proven pair stays
proven across pin moves, with the operator's reason beside it; the audit's
"the paths and the pins" that it names; and the passage on what restarts a
standing session, "within about 30 seconds of the pin's move". The tests that
hold those words follow, `the_fragment_carries_the_closure`,
`the_fragment_no_longer_moves_the_pin` and `standing_proofs_replace_the_new_route`
among them; the acts that make a route new become a formula the
city has never run, an upgrade or a cutover that changes a formula, a step's
prompt, a check or a worker role, whose audit the upgrade opens for its own
switches and the Mayor for a cutover, and a change to the table. The pin's
paragraph is replaced by the upgrade's: a
`weforge-upgrade` waiting task says that an upgrade waits, for which revision
and since when, and in which case; the Mayor judges how soon it matters, a
routine upgrade waiting for a natural seam and a fix the city needs worth
making one; to make one it pauses lifting, slinging no next part and starting
no new line's build in any rig, recording on each line it holds
`weforge.capacity.hold` set to `upgrade: <12 hex>`; a running build is never
stopped for it, and a build stopped at its proposal for the operator does not
hold the seam; the Mayor then runs `gc weforge-method upgrade` with the
revision the waiting task names, and lifts the holds; the Room line says that
the city is paused for an upgrade while the holds stand; the target is the
one its owner or the owner's timer asked for, so the Mayor completes an
upgrade and never begins one; after a switch an open session has the new
text of what it already had and gets the new prompt and new skills at its
next start, and a resumed build reads a file-read prompt's new text; an
upgrade that breaks the city is undone with `gc weforge-method upgrade
--rollback`, which waits for the same seam and holds the revision it left
until the Mayor closes its `rolled-back` task; the route audit an upgrade
opens is the Mayor's as any other act's. The card prints three stages, no
deploy row and no deploy counts in its text or `--json`, shows a held
line's reason where the line is in build, and reads no `phase:deploy` bead.

Tests: in `tests/fragment.rs`, `the_fragment_knows_three_phases_and_no_deploy`,
`the_fragment_makes_a_seam_for_an_upgrade` (each phrase above) and
`the_fragment_names_no_pin_order`; in `tests/capacity_card.rs`,
`the_card_prints_three_stages_and_no_deploy_row` and
`a_phase_deploy_bead_changes_nothing_the_card_prints` (text and `--json`);
`a_held_line_shows_its_reason_in_build`.

Verify: `cargo test --test fragment --test capacity_card --test capacity_pipeline`.

Commit: subject `Give a feature three phases and no deploy in the Mayor's text and the card, and tell the Mayor how to make a seam for an upgrade`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: edit the fragment, the card and the pipeline.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

### Part 6: weforge-method, the word, the loop and the documents

Repository weforge-method, rig `weforge-method`, as part 2. Built by the
dispatched path: one convoy over Tasks 6.1 to 6.5 in that order, slung after
part 5's merge, as part 2.
`artifact_root=docs/superpowers/builds/factory-definition-word/`. The part is
done when the skill `weforge-method.loop`, the prompts that cite it, the
cuts, the word, the two tests of what the product is free of, the documents
and the three records are on `main`.

**Requirements**

1. The pack holds the skill `weforge-method.loop`, which describes how the
   work runs in any city, and the Mayor's fragment, the hand's prompt and the
   liaison's prompt cite it and state the rules they cited a record for.
2. The pack's text and its programs' strings name no machine, no person and
   no scratch layout, and say what a released factory does as it does it.
3. "Feature" is the term for the unit of work in every text the pack ships
   and its programs print, and a test fails when the retired term returns.
4. A test fails on a path, host, secret's path, machine's layout, provider,
   Radicle ID, other WeForge repository or person's address in the
   template, the defaults, the pack's text or its programs' strings, outside
   the places it allows by name.
5. The README carries the account's install steps and the autonomy settings,
   `docs/delivery.md` describes the install and the upgrade command, the
   roadmap and `AGENTS.md` describe the factory, and three records state the
   decisions.

#### Task 6.1: the skill `weforge-method.loop`, and the prompts that cite it

**Covers:** 1

**Files:**
- Create: `skills/loop/SKILL.md`, `tests/loop.rs`
- Modify: `template-fragments/weforge-method-mayor.template.md`, `agents/hand/prompt.template.md` and its `agents/hand-codex/prompt.template.md` entry, `agents/liaison/prompt.template.md`, `skills/README.md`, `tests/fragment.rs`, `tests/hand.rs`, `tests/liaison.rs`, `tests/skills.rs`

**Brief:**

A session of any city reads how the work runs from the installed factory
(the spec's "The loop's own account"). `skills/loop/SKILL.md`, materialized
as `weforge-method.loop`, its description saying when to use it (reading,
finding, claiming, filing, closing or syncing a feature's work, or making its
epic, phase beads, parts or tasks). It holds what any city follows, taken
from weforge-commons' `CONTRIBUTING.md` at the build (read it at
`~/src/weforge-commons/CONTRIBUTING.md`, its sections "How WeForge is
planned", "One home per change", "A change's parts" and the slug) and said in
the new word, with the city as the placeholder `<city>` and no Radicle ID,
no WeForge repository and no machine: what a feature is, its three phases
and their beads, its epic, parts and tasks, the priorities, who closes what
and on what evidence, how work is found, claimed, filed and synced, the slug,
and once, that a feature's record is an epic and the store's bead type
`feature` is something else. WeForge's own arrangements (its homes and
members, designing from the commons, issues, continuous integration, where
decisions are recorded) stay in the commons and are not copied. The
fragment's "The loop's shape is in weforge-commons' CONTRIBUTING..." and its
sentence that the phase duties state the loop ahead of a merge go; the
fragment, the hand's prompt and the liaison's prompt cite
`weforge-method.loop` where they cited CONTRIBUTING. The fragment's and the
liaison's citations of a commons record by Radicle ID, for the three doors
and for a proposal's passing, state the rule in place of the citation.

Tests in `tests/loop.rs`: `the_skill_names_three_phases_and_no_deploy`;
`the_skill_names_no_repository_radicle_id_or_machine`;
`the_skill_says_a_feature_s_record_is_an_epic`; in the prompts' tests,
`<prompt>_cites_the_loop_skill_and_no_radicle_id`. Render both hand
bindings with the city, rig, and work context in a fixture and verify the
hook claim comes first and the loop skill is present. Preserve the current
shared prompt source when the Codex entry is a symlink. The runtime
rehearsal uses both normal launch paths.

Verify: `cargo test --test loop --test fragment --test hand --test liaison --test skills`.

Commit: subject `Add the skill weforge-method.loop, and cite it from the Mayor's, the hand's and the liaison's text`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the skill; edit the three texts.**
- [ ] **Step 3: test**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 6.2: the cuts, and what a released factory does said as it does it

**Covers:** 2

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`, `orders/watchdog.toml`, `orders/wake-sweep.toml`, `src/bin/channel.rs` (the long help), `src/upgrade.rs` if any string names a machine, `src/pin.rs` (its line on an override of `PATH`), `tests/pin.rs` if it pins that line, `tests/fragment.rs`

**Brief:**

What names Babbie or the operator goes or is said without them (the spec's
"What is cut or said without the machine"). The fragment loses its rule for
the Mayor's first week under the handoff, and its passage on the ping files
under a secrets directory becomes: the files the city's `weforge.toml` names
for the channel are the channel's alone, which the Mayor never reads, prints
or passes anywhere. The comments of the watchdog's and the wake's orders,
and the example in `weforge-channel escalate`'s help, name the settings file
in place of a path of a machine. Read every string the programs print for a
machine's or a person's name and say it without them, `weforge-pin`'s among
them: it stays in the repository until part 20, and Task 6.4's test reads its
strings like any other program's. Tests in
`tests/fragment.rs`: `the_fragment_has_no_first_week_rule` and
`the_ping_files_are_the_settings_file_s`.

Verify: `cargo test --test fragment --test channel_command --test order --test pin`.

Commit: subject `Cut what names the operator's machine from the Mayor's text, the orders' comments and the programs' help`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: edit the text.**
- [ ] **Step 3: test**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 6.3: the word

**Covers:** 3

**Files:**
- Create: `tests/retired_word.rs`
- Modify: every text the test finds under `agents/`, `assets/`, `commands/*/help.md`, `doctor/`, `formulas/`, `orders/`, `skills/`, `template-fragments/`, `factory/`, `methodologies/superpowers/` (but its `docs/`), and the string literals of `src/` that the programs print; `methodologies/superpowers/upstream.toml` with the recorded copies it holds; `tests/*` that assert the old phrases

**Brief:**

One word names the unit of work in every text a session or an adopter acts
on (the spec's "The word"; Decisions "The word"). Read the shipped text and
the programs' strings for "change" used as the term: a change's epic, slug,
brief, parts, phases, home, spec or plan; "a change in flight"; "the change"
meaning the unit; `change-opened`, `change-closed` and `--change`. Write
"feature" there, in each sentence's own grammar, and keep the ordinary word
where it is the ordinary word (a change to a file). `tests/retired_word.rs`
holds the closed list of the phrases in which the word was the term, each as
a case-insensitive pattern with word boundaries, compiled from what was
found, and fails, naming file, line and phrase, on any in the shipped text or
in a string literal of `src/` outside `#[cfg(test)]`. Records under
`docs/adr/`, specs, plans and evidence are not read and not changed. The
Superpowers integration's recorded copies end with an appended paragraph
that names the term ("read the change slug from the task bead's label"), held
both in each copy and in its record's `appended_text`, which
`tests/upstream.rs` requires to be one paragraph for all: change the copies
and the records' `copy_text` and `appended_text` in step, and leave the
pristine digests as they are, since upstream's files do not change.

Verify: `cargo test`, the whole suite, since phrases asserted by other tests
move, `cargo test --test upstream --test superpowers_pack` among them.

Commit: subject `Say feature for the unit of work in every text the pack ships and its programs print, and test that the retired term stays out`.

- [ ] **Step 1: write the test**; expected: fail, naming the lines.
- [ ] **Step 2: change the text and the strings.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 6.4: what the product is free of

**Covers:** 4

**Files:**
- Create: `tests/product_free.rs`
- Modify: whatever the test finds in the pack's text or the programs' strings

**Brief:**

The city upgrade's one-path test is the model (the spec's "How the product
stays free of each thing"). `tests/product_free.rs` reads `factory/`,
`agents/`, `assets/`, `commands/*/help.md`, `doctor/`, `formulas/`,
`orders/`, `skills/`, `template-fragments/` and `methodologies/superpowers/`
(but its `docs/`), and the string literals of `src/` outside
`#[cfg(test)]`. It fails, naming file, line and pattern, on: an absolute
path under `/home/`, `/var/home/`, `/Users/` or `/root/`; `/run/secrets`; a
machine's own layout, `/var/mnt/`; the names `babbie`, `metal-1`,
`compute-1`, `oreb`, `mani` and `.ts.net`, each as a whole word; the words
`claude`, `codex`, `opus`, `sonnet`, `haiku`, `fable`, `gpt-` and `sol` as a
provider's or model's name, as whole words; a Radicle ID (`rad:z` followed
by base58); the names of WeForge's other repositories (`weforge-commons`,
`weforge-infra`, `weforge-internal`, `weforge-explorer`,
`pentaxis93-nix-config`, `pentaxis93-babbie-ops`, `gazette-works`,
`weforge-docket`); and a person's address (`@` in a mail address that is not
`@localhost.invalid`). It allows by name, each with its reason in the test:
`factory/providers/`, `factory/defaults/claude.toml`,
`factory/defaults/codex.toml` and the capacity table's rows for the
providers' names; `src/capacity/`, whose readers read each provider's own
files and whose table names each provider's models; a harness's own
directory, by the pattern `\.(claude|codex|agents)\b` used as a directory
name, which `src/litter.rs`, `commands/hand/help.md`,
`commands/close/help.md` and `doctor/left-behind/help.md` name as the
directories a session leaves; a harness's own setting, such as
`CLAUDE_CODE_DISABLE_AUTO_MEMORY` in `agents/liaison/agent.toml`, line by
line with its reason; Gas City's `mayor-slash-note-claude` block in the
Mayor's prompt; `doctor/models-current/help.md`, which a capacity check must
name; `skills/README.md`'s table of how each harness reaches a skill; and
`skills/PROVENANCE.md`, the provenance record of the pack's skills. Run
it on the tree and fix each line it finds in the text's own voice; change no
record under `docs/`. Cover both rendered hand paths for inherited machine
paths, contribution links, or delivery guidance unusable by the configured
forge. Keep host-specific instructions in the city or rig checkout. The
bridge's program, `src/pin.rs`, needs no line of the allow list: its strings
name no machine after Task 6.2, and the system's program path it reads,
`/run/current-system/sw/bin`, is no pattern of the test.

Verify: `cargo test --test product_free --test fragment --test skills --test publish --test retired_word`.

Commit: subject `Test that the pack, its programs' strings, the template and the defaults name no path, host, secret's path, provider, repository or person`.

- [ ] **Step 1: write the test**; expected: fail, naming the lines.
- [ ] **Step 2: fix the text and write the allow list.**
- [ ] **Step 3: test**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 6.5: the README, the delivery document, the roadmap and the records

**Covers:** 5

**Files:**
- Create: three records in `docs/adr/`
- Modify: `README.md`, `docs/delivery.md`, `docs/roadmap.md`, `AGENTS.md`, `tests/pack.rs` (its reading of the pin's record and the README's links), `docs/adr/0019-the-weforge-pack-is-the-method-in-the-city.md`, `docs/adr/0020-the-bridge-mirrors-a-scope-s-hub-to-its-forge.md`, `docs/adr/0021-the-mayor-s-interface-is-an-mcp-server-in-the-pack-and-healthchecks-is-its-first-carrier.md`, `docs/adr/0031-the-city-s-pin-follows-the-pack-by-an-order-and-never-names-a-pack-whose-programs-are-not-installed.md`

**Brief:**

The documents say what the factory is and how an account installs and
upgrades it (the spec's "Babbie's move", step 2, "The records" and "What is
said as a released factory does it"; Decisions "The records"). The README says what the repository is now, the factory's one definition,
links the skill `weforge-method.loop`'s file for a person who wants to read
how the work runs, and carries
the account's install steps by hand, which the light install automates later:
the Dolt identity; `nix build` of `factory` from a revision of the repository
(the address named as a placeholder, `<the factory's address>`, since the
address an adopter is given is the installer's); `nix-env --profile
~/.local/state/nix/profiles/weforge-factory --set <path>`; `systemctl --user
link <profile>/share/systemd/user/weforge-factory.service`, `enable` and
`start`; lingering; the shell's `PATH`; making a city as the Decisions say;
on Codex, that the person trusts the city's directory in Codex, which is the
person's act like a login; the settings file from the example, each
autonomy setting and its default off, `gc weforge-method autonomy`, and that
the line holds every path the product has to the act and not a session that
runs the forge's tools itself, so an owner who wants a branch unwritable
protects it on the forge; the metrics' default off in the factory's own
processes, how to turn them on, and how a person sets `DO_NOT_TRACK=1` and
`DOLT_DISABLE_EVENT_FLUSH=1` for `bd` and Dolt run from their own shell;
upgrading with `gc weforge-method upgrade <revision>`, rolling back with
`--rollback`, and that nothing upgrades the factory but its owner's command;
the manifest as the uninstall's list. It claims only what the checks run:
x86-64 Linux, and a city on either provider's copy made and checked, with no
claim that a feature is delivered on Codex alone. `docs/delivery.md` is
rewritten as the factory's delivery: its target is an account's installed
profile; the install, the upgrade command, its check, seam, switch and
restart, the rollback, the program list (every program of the package, as
`tests/pack.rs` requires, saying of `weforge-pin` that the installed factory
leaves it out) and its verification; it holds nothing of Babbie
but a first, dated section, "Until the cutover", which says that until part
8 of `factory-definition` WeForge's city runs the pack pinned and its programs
as installed by the procedure of the day, which the section keeps from the
present document, and that the city's own `pin` order moves the pin once the
installed programs are the head's, read by `weforge-pin --check`. The section
on readings and deploys names both proofs that a benchmark may resume: in a
city pinned through `packs.lock`, `weforge-pin --check`'s `level:`; in a city
of the factory's, that `gc supervisor status` answers, that the installed
`release.toml` names the revision last asked for, and `gc weforge-method
upgrade --check` with status 0. The
roadmap's current capabilities gain the factory, the template, the settings
and the upgrade, and lose the pin's order. `AGENTS.md`'s first
paragraph names the definition, and its delivery line names the document.
The three records of Decisions "The records", each amending or superseding
as it says, at the next free numbers. The third says where the rule it
supersedes still holds, and until when.

Verify: `cargo test --test links --test pack --test product_free --test retired_word`, then `nix flake check` detached with its log under `/var/mnt/scratch/factory-definition/`.

Commit: subject `Describe the factory, its install, its autonomy and its upgrade, and record that the pack is installed with the factory, a city's settings are its own, and the factory upgrades at its owner's command`.

- [ ] **Step 1: write the documents and the records.**
- [ ] **Step 2: run the tests and `nix flake check`**; expected: pass.
- [ ] **Step 3: commit.**

### Part 7: Babbie, the install beside, the cutover's rehearsal and the scratch cities

On Babbie, in the operator's account. The Mayor, with a hand it starts with
`gc weforge-method hand weforge-method factory-definition-babbie`, once part
6 has merged. Nothing of the running city changes. Done when the account
check passed on part 6's merge, the factory is installed beside the system's
tools, the cutover's sequence was rehearsed in a scratch city, a scratch city
on each provider alone came up, its Mayor answered, and it was removed, and
the account holds what the manifest lists.

#### Task 7.1: the account check on part 6's merge

Part 6 rewrites text the account check proves (the fragment, the prompts,
the factory's files). Run `nix build .#account-check` at part 6's merged
commit, detached, with its log under `/var/mnt/scratch/factory-definition/`,
and record the log's end on the part. A failure stops the part and goes to
the Mayor.

#### Task 7.2: the install beside

By the README's steps, without the unit's `enable` and `start` and without
the `PATH` line: `nix build` of `factory` at part 6's merged commit from the
storage of Babbie's Radicle node (`git+file://$(rad
path)/storage/z2LuffJQq988nTwt4xePkdaD8kpYE?ref=main&rev=<commit>`); `nix-env
--profile ~/.local/state/nix/profiles/weforge-factory --set <path>`;
`systemctl --user link` of the unit, which stays inactive. Read: `find ~
-maxdepth 3` saved before the first step; the profile has one generation;
`<profile>/bin/gc version` prints `1.5.1+7497` and the factory's line with
the commit; `command -v gc` in a new login shell is still the system's;
`systemctl --user is-active gascity.service` is `active`; `readlink
~/.config/systemd/user/weforge-factory.service` names the profile's path and
not a store path (if it names a store path, link a fixed file the install
writes and report it to the Mayor); `systemctl --user show -p ExecStart
weforge-factory.service` names the starter; `nix-store --gc --print-roots |
grep weforge-factory` names the generation. Record each on the part, as the
steps the light install starts from.

#### Task 7.3: the cutover's rehearsal

In the scratch rehearsal, start the controller on the selected release and
deliver a real nudge to a freshly started session using the supervisor
route. Read the resulting turn and delivery evidence. The cold start
exercises the daemon settings that a reload cannot activate.

Part 8's cutover rests on a soft reload that follows the new supervisor's
start, and on pinning the named sessions first; rehearse it so that the
cutover states a fact. Under a Gas City home of its own, as the spikes ran
theirs (`/var/mnt/scratch/factory-definition/babbie/rehearsal/`, its own
`HOME`, `GC_HOME`, `XDG_RUNTIME_DIR`, `TMUX_TMPDIR` and `TMPDIR`, a free
port, the stand-in harness of the spikes as the provider's command), make a
city in today's form: the Mayor a city agent of its own with the template
`mayor`, the liaison's named session in `city.toml` with an `env` patch, the
WeForge pack imported from a copy at the commit WeForge's city is pinned at
that day, the city's own `pin`
order and check as part 18 wrote them, and one running hand. Start a supervisor of the system's Gas City in the
foreground and let the Mayor, the liaison and the hand become active. Then,
as Task 8.3 does: save the session list; pin the Mayor and the liaison;
stop the supervisor; bring the pin to rest; rewrite the city's files to the template's form plus
the same choices, with a `factory` link to the installed profile; start
`<profile>/bin/gc supervisor run` in the foreground; run `gc reload --soft`
at once. Read: which sessions kept their processes; whether any was
restarted before the reload could run, and which; what the pins held; and,
after the unpins, whether a pinned session restarts. Then rehearse the way
back from the last step: the city runs under the system's Gas City on its old
files, `gc order show pin` names the city's own order, and a run of it begins.
Record the reads on the
part, and report to the Mayor any session that did not survive, with the
step that lost it, before part 8 is started. Stop and remove the rehearsal's
city, home and processes.

#### Task 7.4: a scratch city on each provider alone

For each of Claude and Codex: under a Gas City home of its own,
`/var/mnt/scratch/factory-definition/babbie/<provider>/gchome` with
`supervisor.toml` setting a free port, and its own `XDG_RUNTIME_DIR`,
`TMUX_TMPDIR` and `TMPDIR` there, the real `HOME` so that the harness's
login is the operator's: make the city `fd-scratch-<provider>` by Decisions
"Making a city" from that provider's copy, with `--no-start` and no settings
file; write its entry into that home's `cities.toml` by hand, never with `gc
register`; then start `<profile>/bin/gc supervisor run` in the foreground
through the account's login shell, detached, with that home. The wrapped `gc`
sets no delegation under that home, and `systemctl --user show -p MainPID
gascity.service` is the same before and after. Read: the city starts with
nothing configured; the Mayor's session starts, on that provider, in
`.gc/agents/mayor`; it answers a mail sent to `mayor` (`gc mail send mayor -s
'factory-definition scratch' -m 'Reply with the city path.'`, then `gc
session peek mayor`); its channel is projected for that harness; `gc doctor`
passes; `gc weforge-method autonomy` prints the three settings off. On Codex,
read whether Codex trusts the Mayor's directory, as the finding that the
city's plain Codex pool never starts a turn in an untrusted directory
records, and what the person's act is that trusts it; the README's sentence
of Task 6.5 is that act. Then stop the supervisor and the city's tmux server
and store processes, and remove the city, its home, its liaison's notebook
under `~/.local/state/weforge-method/fd-scratch-<provider>/` and any hub its
bridge made. Record each read; the Mayor's answer quoted.

#### Task 7.5: the account as the manifest says

List the account's home again (`find ~ -maxdepth 3`) and compare it with
Task 7.2's listing: record that what was added is the manifest's entries and
nothing else, or name what else.

### Part 8: weforge, the city: its files and the cutover

Repository weforge, the city, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, at
`~/cities/weforge`, default branch `main`, branch `factory-definition`. The
Mayor's. Task 8.1's files are written by a hand the Mayor starts with `gc
weforge-method hand city factory-definition --repo ~/cities/weforge`, since
the Mayor writes no code; Tasks 8.2 to 8.5 are the Mayor's. After part 7.
Done when the city runs from the installed factory under its unit, its
repository holds no `packs.lock` and no hand-written `.mcp.json`, its open
deploy phase beads are closed, and the cutover's reads are recorded.

#### Task 8.1: the city's files as the template plus WeForge's choices

On the branch, made from the installed template's Claude copy, with
WeForge's choices put back: `city.toml` (the include list, the Claude
provider and Codex's beside it with their models, `[defaults.rig.imports]`
and the four rigs with `default_branch`, `prefix` where today's has one and
the four path imports `gc rig add` would write, each `[[rigs.patches]]`
kept); `pack.toml` the template's, every import a path and no
`[[named_session]]`, which the defaults carry, and beside the template's
lines the city's own import of its owner's pack, `weforge-internal`, which
carries the Mayor's charter (its `source` the absolute path of the pack's
directory, `pack/` in the checkout today's `file://` source names, with no
version, written by hand, since `gc import add` records a directory inside a
git repository as a `file://` source with a pin); the roles on Codex at
their efforts as rows of `capacity.toml` and the `routes.toml` that `gc
weforge-method route` renders from them, never in `overrides.toml`;
`overrides.toml` holding the choices that are not routes (the Mayor's `args`
for Remote Control on `weforge-method.mayor` and the liaison's on
`weforge-method.liaison`, each patch naming its agent with its binding as
Decisions "WeForge's defaults" says, the dog's model, and every other patch of
today's `city.toml` that is neither the defaults' nor a route); `[orders]`
inherits the default table unless a measured override needs its own full
table; `weforge.toml` with part 1's `[autonomy]` lines kept and the
integrations from today's `[orders]` overrides and `.mcp.json` added
(`[watchdog] city_ping` and `liaison_bound`, `[channel] escalation_ping`,
`[wake] quiet` and `checks_key`); `template-fragments/city-facts.template.md`
defining `city-facts`: Babbie, metal-1, compute-1, the workstations, the
scratch archive, and the rule for a deploy as the city's prompt states it
today, with the operator's standing decision that a deploy is on demand, its
own task in the city's scope labelled `deploy`, which the Mayor files when
merged work needs a machine to change, names by slug the features it carries,
runs, and gives in the briefing while it waits; `.gitignore` the
template's, which keeps today's entries; removed: `packs.lock`, `.mcp.json`,
the pin's order and check that part 18 wrote (`orders/pin.toml` and
`doctor/pin-level/`), and `agents/mayor/`, the city's copy of the prompt and
the pin's passage with it, since the pack's prompt
opens with the charter's slot and the charter stays in the pack the city
imports. The word "feature" for the unit of work in the city's own files.
The README's recreation steps, which Gas City 1.5.1 refuses (the finding
filed under the slug), are replaced by making a city from the template as the
factory's README says, then these choices, and the README says how Babbie is
delivered to: the factory by the operator's timer from Babbie's Radicle
node, and the system by weforge-infra's restart deploy, or from a workstation
where that repository's guide asks for one. `AGENTS.md` says the
city is the template plus WeForge's choices and where each lives, the
charter in the pack the city imports. Keep this host's heavy-check rule in
its own instructions, say there that an upgrade run by hand is heavy work,
since it builds, and prove both hand providers receive it through their
normal checkout. Where measurements require a different default, carry the
complete affected table in `overrides.toml`, comparing changed and inherited values after
resolution. No sentence of the charter is copied
into the city's files. The hand commits, pushes with `git push -o no-sync
rad refs/heads/factory-definition:refs/heads/factory-definition`, and mails
the Mayor.

#### Task 8.2: the resolved configuration, before and after

In two scratch copies of the city (clean close's form: a detached worktree
under `.gc/worktrees/`, rigs bound to empty directories, every `gc` call with
the cleaned environment), one at `main` and one at the branch with a
`factory` link to the profile, each run with its own revision's `gc`: `gc
--city <copy> config show` in each, normalized (sorted tables, the copy's
path replaced by `<city>`), and `diff`. Where `merged-is-running`'s command
`gc weforge-method effect` is installed by then, its listing for the branch,
with `--factory` naming the profile, may be the first reading of the
difference; every proof this task names is still made, and by hand where the
command is not there. Equal but for the differences named
in advance: the packs' sources (every import's `source` and `version`); the
settings that moved to `weforge.toml` (the `env` of the orders' overrides);
the Mayor's agent (its qualified name, prompt path, `scope` and `work_dir`,
and the named session's `template`, `mayor` becoming
`weforge-method.mayor`); the liaison's named session, now the defaults'; the
city's own `pin` order and `pin-level` check, which end; and
the channel's declarations. Each role resolves to the same provider, model
and effort as today. Any other difference stops the part and is fixed on the
branch. Then list, per session, which fields of its configuration
fingerprint differ between the copies (its command, the environment Gas
City fingerprints, `GC_TEMPLATE` among it, its MCP servers, its overlay
directory, pre-start and copied files), since the new supervisor restarts
each such session unless the drift is accepted; name every session so
listed in the cutover's record. Then `gc --city <copy> prime mayor` in each,
and read that both prompts open with the charter and the new one holds the
city's facts; the record says that the charter opens each and quotes none of
it. In the branch's copy, `gc weforge-method autonomy` prints the three lines
on. Record the diff on the part.

#### Task 8.3: the cutover, at a seam

The Mayor makes a seam as the fragment says: holds the next sling of every
line, waits until no build is open in any rig, and records the holds. Every
`gc` in these steps is `<profile>/bin/gc`, with `<profile>` the profile's
path, never the session's own, whose environment still names the old unit.
The way back is written out and read once before the first step.

Before the first step, `weforge-pin --check --city ~/cities/weforge` prints
`level:`, or what it waits for is known and no delivery is under way, and the
branch is level with the city's `main`, whose import versions each move of the
pin rewrites.

1. `gc session list` saved, with which named sessions are pinned already; `tmux -L weforge show-environment -g` saved.
2. `gc session pin mayor` and `gc session pin liaison`, and each other
   configured named session Task 8.2 lists, where step 1 did not find it
   pinned, so that the new supervisor does
   not restart them for their changed configuration; the Mayor runs these
   steps, and the liaison is the operator's conversation. Task 7.3's
   rehearsal says what the pins hold.
3. Wait until no `weforge-pin` runs (`pgrep -x weforge-pin` finds none), just
   after a run has ended, since the next is ten minutes away; then `systemctl
   --user stop gascity.service`, so that the old supervisor never loads the new
   files. It ends its orders' processes with it and starts none again.
4. **The pin comes to rest,** with nothing left that could run it beside you.
   Where `pin.json` stands in the pack's state directory of the city, a move
   is unfinished: `weforge-pin --city ~/cities/weforge` finishes it. If a run
   was cut after all, a moment lies between its proposal and that file: read the
   city's open proposals for one titled `Move the WeForge packs' pin to ...`,
   withdraw it, and remove a scratch copy it left with `git -C
   ~/cities/weforge worktree remove --force
   .gc/worktrees/weforge-pin.<12 hex>`. Close an open task labelled
   `weforge-pin` whose `weforge.pin.case` is `waiting` or `check-failed`, with
   the reason `The cutover ends the pin (factory-definition)`; a route audit it
   opened stays the Mayor's. Where the city's `main` moved, bring the branch
   level again. Then `ln -s ~/.local/state/nix/profiles/weforge-factory
   ~/cities/weforge/factory`, which the new files' `.gitignore` names.
5. Merge the branch by the Mayor's form for a hand's branch, which needs no
   supervisor, then `git -C ~/cities/weforge merge --ff-only <merged
   commit>`, since the city reads its checkout. The new files hold no `pin`
   order and no `pin-level` check.
6. Set the tmux server's global `PATH` to `<profile>/bin` followed by the
   saved `PATH` with the old supervisor's path directory removed (`tmux -L
   weforge set-environment -g PATH <it>`), before any session can be
   started.
7. `systemctl --user enable --now weforge-factory.service`; wait for `gc
   supervisor status`.
8. At once, `gc --city ~/cities/weforge reload --soft`, recording its
   `accepted config drift on N session(s)` and any `config drift detected`
   event, so that no session restarts for the new configuration.
9. `systemctl --user mask gascity.service`.

The way back undoes the steps that were done, from the last. It reads first how
far a step that failed had come: a merge on the forge with the checkout not yet
level, or a unit enabled and not running, is undone for the half that happened.
In order: `systemctl
--user unmask gascity.service` after step 9; `systemctl --user disable --now
weforge-factory.service` after step 7; the tmux server's saved environment
restored after step 6; the merge reverted, and the checkout brought level with
the revert, after step 5; the `factory` link removed after step 4, since the
old files know nothing of it and an upgrade would count the city as the
factory's by it. Then `systemctl --user start gascity.service`, and `gc reload
--soft` at once. Read that the supervisor answers, that the reload was accepted,
that each session of step 1's list is there, and that the city's `pin` order
runs again. Only then unpin what step 2 pinned, and nothing else. The
reverted files bring back the `pin` order, its check and the Mayor's passage,
and the program they run is in Babbie's system until parts 9 and 10 are
deployed, and in the repository until part 20. A
session the cutover restarted loses its conversation; the liaison's notebook
and the Mayor's memory are outside the city and stay.

#### Task 8.4: the cutover read, and its route audit

`gc session list` names every session the saved list did, each with the same
process; `gc doctor` passes, with `factory-remainder`, `template-names`,
`feature-type`, `settings-valid` and `upgrade-waits`; `gc order list` names
no `pin` order and `gc doctor` no `pin-level` check; a session started after
the cutover runs the factory's `gc`
(`command -v gc` in it); `gc weforge-method autonomy` prints the three lines
on; the Mayor's channel answers on its escalation path; `command -v gc claude
codex bd` in a new session and in the operator's own shell, and which still
finds the system's until part 9's delivery, since NixOS's `gc` and its
system-wide `GC_SUPERVISOR_SYSTEMD_UNIT=gascity.service` stay until then.
Then, since Claude keys a session's memory by its working directory, copy
the Mayor's memory, `~/.claude/projects/<the key of the city's root>/memory/`,
to the key of `.gc/agents/mayor`, leaving the old in place. Then the Mayor
hands off (`gc handoff`), so that its next incarnation starts fresh in
`.gc/agents/mayor`, its memory with it; unpin what Task 8.3 pinned; the new incarnation's working directory, channel and memory read, its
briefing given with its standing rules, and its prompt opening with the
charter.
Then open the cutover's route audit: one `route-audit` task in the city's
scope naming the city's old pin of weforge-method and the installed
revision, since the cutover moved the city's pack across parts 2 to 6, whose
formulas' prompts, checks and agents changed, and no program opened it. Then
lift the holds. Record each on the part, saying of the charter only that it
opens the prompt.

#### Task 8.5: deploys as the city's own items

The Mayor closes each open deploy phase bead in the city's scope with the
reason `A feature has three phases and ends at the merge; a deploy is its own
task in the city's scope (factory-definition)`, and files, for any merged
work that still needs a machine to change, one task labelled `deploy` naming
the features it carries by slug. Record the beads closed on the part by
their features' slugs.

### Part 9: pentaxis93-nix-config, the removals and the timer

Repository pentaxis93-nix-config, `rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`,
default branch `main`, branch `factory-definition-removals`. Not a rig: a
hand the Mayor starts with `gc weforge-method hand city
factory-definition-removals --repo ~/src/pentaxis93-nix-config`, after part
8's cutover read. Its base is `main`
at `7c0eb2d` or later, which already removed the machine-wide Beads session
hooks and Superpowers plugin. Done when the branch is merged by the
repository's own procedure; its delivery is the deploy of part 10.

#### Task 9.1: the factory's modules leave, and the timer arrives

Remove `modules/beads.nix`, `modules/beads/`, `modules/gascity.nix`,
`modules/gascity/`, `modules/weforge-method.nix`, the `weforge-method`
input and its lock entry, the two pin checks, and the harness pins
(`llm-agents`' `claude-code` and `codex` in `modules/terminal.nix`, with the
input when nothing else uses it). Read first which hosts take the harnesses
from these pins: on Babbie the factory's profile now supplies them; for any
other host, record on the part what it loses and leave that host's lines
until the Mayor decides. With `modules/gascity.nix` go the system-wide
`GC_SUPERVISOR_SYSTEMD_UNIT` and `GC_SUPERVISOR_SYSTEMD_SCOPE` and the old
unit; confirm nothing else names them, the flake's exported modules, the
host's imports and the assertions of the VM check among what is read.
`modules/song-release.nix`, which stays, takes `gc`, `bd` and Dolt from the
same input and option today. It takes them from the account's installed
factory instead, by the profile's `bin` on its unit's `PATH` and its
command's, since it writes to the stores the factory's own `bd` keeps and a
second `bd` beside it could differ. Its own check gets a stand-in profile.
Add, for Babbie's operator account,
the factory's `bin` on the `PATH`
(`~/.local/state/nix/profiles/weforge-factory/bin`), the manifest's shell
entry, and the timer of Decisions "The timer" (`systemd.user.timers` and
`systemd.user.services` through the repository's home configuration, every
ten minutes, the service's `PATH` by store path: Radicle's tools, git, Nix,
systemd, util-linux and coreutils). The service holds the host's lock for
heavy work, `/var/mnt/scratch/heavy-run.lock`, around the upgrade alone, with
no timeout on the lock and `TimeoutStartSec=infinity`. The repository's VM
check gains: the timer is active,
and its service, with only that `PATH` and a stand-in profile whose
`weforge-upgrade` records its arguments and environment, runs it with a
`git+file://` reference to the storage and the revision; while another
process holds the lock the stand-in has not run and the service has not
failed, a second start of the timer starts no second run, and once the lock
is released the stand-in runs once. The
README and `AGENTS.md` say what the repository now is, the operator's
machines with no part of the factory, and how Babbie follows the factory's
`main`; "feature" for the unit of work in its instructions. Run the
repository's checks; propose and merge by its own procedure; report the
commit to the Mayor.

### Part 10: weforge-infra, the pool's input and the guest's check

Repository weforge-infra, `rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`, default
branch `main`, rig `weforge-infra` (prefix `wi`), branch
`factory-definition`. A hand the Mayor starts with `gc weforge-method hand
weforge-infra factory-definition`, after part 9. Done when the branch is merged.
The restart of Babbie that delivers parts 9 and 10 is a deploy the Mayor
files and runs (Left to the Mayor), and it ends the pinning of this
repository's programs in Babbie's system.

#### Task 10.1: the pool's input and the guest's check

The compute pool takes `bd` and Dolt from the definition: a `weforge-method`
input (`git+https://seed.weforge.build/z2LuffJQq988nTwt4xePkdaD8kpYE.git?ref=main&rev=<part
6's or a later merged commit>`) and its `packages.x86_64-linux.bd` and
`dolt` in place of what the pool takes today. That input stands by itself:
the `follows` through `pentaxis93-nix-config` goes, and so does the override
of that input's own `weforge-method`, which part 9 has removed. The
`pentaxis93-nix-config` input moves to part 9's commit. The reference machine
takes the pack through the same input and keeps it. The pool is on its own
host, which the deploy of Babbie's does not reach: read whether `bd` and Dolt
are the same store paths there as before, and where they are not, tell the
Mayor that `compute-1`'s own deploy is owed. The guest's check (`tests/run --check
guest-babbie`) reads the new arrangement: no `gascity.service` in the
system, no Gas City, `bd` or pack module, the factory nowhere in the
system's closure, and the operator's timer declared. "Feature" for the unit
of work in the repository's instructions. Propose and merge by the
repository's procedure, the Mayor's form for a hand's branch.

### Part 11: weforge-commons, the records and the loop's account

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, default
branch `main`, rig `weforge-commons` (prefix `wc`), on the branch
`factory-definition`, which holds the spec and the five proposed records. A
hand the Mayor starts with `gc weforge-method hand weforge-commons
factory-definition`, which takes up that branch, after part 6, whose skill
it points to. Done when the records are
Accepted on `main` and CONTRIBUTING points to the skill.

#### Task 11.1: the five records accepted, and their index

Records 0024, 0025, 0029, 0030 and 0031 become Accepted, each renumbered to
the next free numbers if another branch merged at one of theirs first, with
every link to them in this repository brought level. Each record they amend
gains its `Amended <date> by [ADR NNNN](<file>): <what>.` line under its
Status: 0003, 0005, 0008 and 0026 by 0029; 0026 by 0030; 0015, 0016 and 0018
by 0031. ADRs 0017 and 0019 each gain one line under their Status naming
0025 as the record that carried out their consequences. The README's index
lists the five. Run the repository's checks.

#### Task 11.2: CONTRIBUTING for WeForge's own arrangements, pointed at the skill

`CONTRIBUTING.md` keeps WeForge's own arrangements (its homes and members,
the designing of a feature from the commons, issues, continuous integration
and where decisions are recorded) and points to the pack's skill
`weforge-method.loop` as the home of the reusable loop. Remove the loop text
from `CONTRIBUTING.md`. Keep WeForge's contribution and
forge arrangements here. City and rig checkouts carry their machine-specific
instructions. Remove the deploy phase from the WeForge arrangements. "Feature" for the unit of work in
`CONTRIBUTING.md`, `AGENTS.md` and the README. The sentence that a
session's `BEADS_ACTOR` is its name says that it holds for the city's
sessions (the finding filed under the slug in this rig's scope). Run the
repository's checks; propose the branch, records and text together, and
merge by the Mayor's form for a hand's branch.

### Part 12: weforge-explorer, the word

Repository weforge-explorer, rig `weforge-explorer` (prefix `wx`), branch
`factory-definition`. A hand the Mayor starts with `gc weforge-method hand
weforge-explorer factory-definition`. Parts 12 to 16 each take a hand of
their own, since a hand works in one checkout, and the Mayor may charge the
five at once.

#### Task 12.1: the word in its instructions

"Feature" for the unit of work in the line or two of `AGENTS.md` and any
other instruction file that gives it; the ordinary word stays. One small
patch, merged by the repository's procedure.

### Part 13: weforge, the Hub's repository, the word

Repository weforge, `rad:zyT4ocmuv2yx1aT2B9CQVwtVoFzr`, the Hub's command
and seed services, branch `factory-definition-word-hub`, by `gc
weforge-method hand city factory-definition-word-hub --repo ~/src/weforge`.
Not a rig; its part is in the
city's scope, labelled `member:weforge-hub`, the name the structure's record
gives the repository, since the city's own repository is also called
`weforge` and its parts carry `member:weforge`.

#### Task 13.1: the word in its instructions

As Task 12.1.

### Part 14: weforge-internal, the word

Repository weforge-internal, `rad:z3dAKigw9d31yebBYECBqDH7nDHEc`, branch
`factory-definition-word-internal`, by `gc weforge-method hand city factory-definition-word-internal --repo ~/src/weforge-internal`. Not a
rig.

#### Task 14.1: the word in its instructions

As Task 12.1.

### Part 15: gazette-works, the word

Repository gazette-works, `rad:z3uwKPq1r8VKRzdvFBNmyJbBouZUW`, branch
`factory-definition-word-gazette`, by `gc weforge-method hand city factory-definition-word-gazette --repo ~/src/gazette-works`. Not a
rig.

#### Task 15.1: the word in its instructions

As Task 12.1.

### Part 16: weforge-docket, the word

Repository weforge-docket, `rad:z4De6Hp2tRvKbzFq85uyybQucNnii`, branch
`factory-definition-word-docket`, by `gc weforge-method hand city factory-definition-word-docket --repo ~/src/weforge-docket`. Not a
rig.

#### Task 16.1: the word in its instructions

As Task 12.1.

### Part 17: Babbie, the measure

On Babbie. The Mayor's, after the deploy that delivers parts 9 and 10 is
verified. Done when both reads below are recorded on the feature's epic.

#### Task 17.1: the first upgrade by the timer, and the proving run

The first merge to weforge-method's `main` after the deploy that changes a
program, whichever feature carries it, is watched: the operator's timer
reads it from Babbie's Radicle node, the upgrade builds it, checks a scratch
copy of the city, opens the route audit where the route changed, and
switches at the next seam with no restart of Babbie, no workstation and no
hand; `<profile>/bin/weforge-forge --version` prints the merged commit. The
next dispatched part slung after that switch, in the city with its autonomy
lines set, merges through the loop with no hand between the sling and the
part's close; it is the proving run of the open route audits. Record both on
the feature's epic as the completion's evidence.

### Part 18: weforge, the city: its pin's order, until the cutover

Repository weforge, the city, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, at
`~/cities/weforge`, default branch `main`, branch `factory-definition-pin`. A
hand the Mayor starts with `gc weforge-method hand city
factory-definition-pin --repo ~/cities/weforge`. It waits on this amendment's
merge and may run at any time after it, before or after part 5 merges. Done
when the city's own `pin` order has run from the city's files and its lines
are recorded on the task. It blocks the first delivery of a commit that holds
part 5 (The order).

#### Task 18.1: the order, the check and the Mayor's passage in the city's files

Three things the pack gives this city today are the bridge's, and part 5
takes them out of the pack (Decisions "The pin until the cutover"). Write them
in the city's own files, from the pack's as they stand at the city's pin:

- `orders/pin.toml`: the pack's `[order]` table unchanged (`scope = "city"`,
  `no_work_gate = true`, `trigger = "cooldown"`, `interval = "10m"`, `timeout
  = "20m"`, `exec = 'weforge-pin'`, its description), under a comment that
  says it is this city's own, that it ends at the cutover of
  `factory-definition`, and, as the pack's says, that it takes no override of
  its environment or `PATH`, since the program reads the installed build from
  its own path.
- `doctor/pin-level/`: the pack's `doctor.toml` and `run.sh` unchanged, and
  its `help.md` with the account of a run that `commands/pin/help.md` holds
  (what is compared, when it waits, the move, the output and the exit
  status), since that command leaves the pack. The help names `weforge-pin
  [--check] --city <city>` and not the pack's command. Gas City names the
  check `weforge:pin-level`, after the city's own pack.
- In `agents/mayor/prompt.template.md`, in the section on the city, where it
  says that a merge to weforge-method's `main` reaches the city only when the
  pin moves, one paragraph in the Mayor's terms: until the cutover the pin
  follows by itself; the city's own `pin` order moves it to the pack's head
  within ten minutes of the programs being level; its calls on the Mayor are
  the city's tasks labelled `weforge-pin` and the route audit; a waiting task
  means that the programs are behind, and the Mayor's part is the delivery by
  weforge-method's `docs/delivery.md`; a check-failed task means that the pin
  is where it was; the order opens the route audit for a move that changes the
  route, and a proven pair stays proven across it; `weforge-pin --check --city
  <city>` says where the pin stands. Until part 5 is in the city's pack the
  fragment says the same, and nothing contradicts.

The three name nothing the city's files do not already carry. Before the
patch, in a scratch copy of the city, `gc --city <copy> lint <copy>` passes,
`gc --city <copy> order show pin` names the copy's own `orders/pin.toml` as
its source, and `gc --city <copy> order list` holds one `pin`. Commit with the
subject `Hold the pin's order, its check and the Mayor's passage in this
city's own files, until the cutover`, and merge by the Mayor's form for a
hand's branch. Whoever merges brings the running checkout level and asks for
`gc reload --soft`, and records its answer and the time. Then, in the running
city: `gc order show pin` names `~/cities/weforge/orders/pin.toml`; `gc order
history pin` shows a run that began after that reload, whose tracking bead has
closed as completed; `weforge-pin --check
--city ~/cities/weforge` prints `level:` or names what it waits for; and `gc
doctor --check weforge:pin-level` answers, with a warning where the program's
status is 0 and an order's override sets `PATH`. Gas City's history names no
source, so this shows the city's order by the reload and by the rule that a
city's own order wins; the first delivery that holds part 5 shows it by itself
(The order). Record each on the task.

### Part 19: pentaxis93-nix-config, the programs' package by name

Repository pentaxis93-nix-config, `rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`,
default branch `main`, branch `factory-definition-package`. Not a rig: a hand
the Mayor starts with `gc weforge-method hand city factory-definition-package
--repo ~/src/pentaxis93-nix-config`. It waits on this amendment's merge and
may run at any time after it, before or after part 5 merges. Done when the
branch is merged by the repository's own procedure. It blocks the first
delivery of a commit that holds part 5 (The order).

#### Task 19.1: the package named, and a check that it holds the pin

`modules/weforge-method.nix` takes `packages.default`, which is the pack's
programs until part 5 and the whole factory from then on. It takes
`packages.weforge-method` in its place, which the flake exposes today as the
same package and keeps. Its comment says why the package is named: the default
is the installed factory, which holds no `weforge-pin`, and Babbie's system
gives the city its programs until the cutover. Read every other use of the
input in the repository for `default`. The repository's checks gain one line
where they already read the installed programs: `weforge-pin` is on the
system's path. With the input where it is, the system's store path is the same
before and after (`nix eval` of the host's `system.build.toplevel.drvPath`,
under the host's lock for heavy work where it builds anything). weforge-infra
locks this repository at a commit of its own, so the merge reaches Babbie's
system only with that lock's next move, which the delivery's task reads (The
order). Commit with
the subject `Take the pack's programs by their package's name, since the
flake's default becomes the installed factory`.

### Part 20: weforge-method, the pin program's end

Repository weforge-method, rig `weforge-method`. A hand the Mayor starts with
`gc weforge-method hand weforge-method factory-definition-pin-end`, after the
deploy of parts 9 and 10 is verified. Until then the cutover's way back needs
the program. Done when the branch is merged and the operator's timer has
switched to it.

#### Task 20.1: the program and its section removed

Remove `src/pin.rs`, `src/bin/pin.rs`, `tests/pin.rs`, the binary in
`Cargo.toml`, its line in `src/lib.rs` and in `tests/version.rs`, the lines
that leave it out of the factory in `nix/factory.nix` with the check's, and
its name in the README's and `docs/delivery.md`'s program lists.
`src/scratch_city.rs` stays, the upgrade's. `src/packet/miss.rs` uses
`PROGRAM_PATHS` to tell whether a fix reaches a program: the constant moves
there with its comment and keeps its paths. `docs/delivery.md` loses its dated
section "Until the cutover". The record that supersedes ADR 0031 gains one
dated line under its Status: WeForge's city was cut over, and the rule it kept
in its own files has ended. Read first that no other city runs the program:
the reference machine's city, which is made by hand from a pinned pack, has no
`pin` order of its own. Read the repository for the names
`weforge-pin` and `pin-level` and leave them in records, specs, plans and
evidence alone. Run `nix flake check` under the host's lock. Commit with the
subject `Remove weforge-pin, which no city runs since the cutover`, and merge
by the Mayor's form for a hand's branch.

## What each part needs before the sling

| Part | On the rig's `main` before the sling | `artifact_root` the Mayor passes |
| --- | --- | --- |
| 2, weforge-method | this plan's branch merged: the spec, this plan, `docs/superpowers/builds/factory-definition-flake/{requirements,implementation-plan,tasks}.md`, status `approved` | `docs/superpowers/builds/factory-definition-flake/` |
| 3, weforge-method | the same merge, with `docs/superpowers/builds/factory-definition-autonomy/`; part 2 merged; part 1 merged in the city | `docs/superpowers/builds/factory-definition-autonomy/` |
| 4, weforge-method | the same merge, with `docs/superpowers/builds/factory-definition-city/`; part 3 merged | `docs/superpowers/builds/factory-definition-city/` |
| 5, weforge-method | the same merge, with `docs/superpowers/builds/factory-definition-upgrade/`; part 4 merged | `docs/superpowers/builds/factory-definition-upgrade/` |
| 6, weforge-method | the same merge, with `docs/superpowers/builds/factory-definition-word/`; part 5 merged | `docs/superpowers/builds/factory-definition-word/` |

Each part is slung with the fragment as it stands at its sling. Each convoy
holds its part's tasks in plan order; the Mayor makes it at the sling.

## What each part waits on

| Part | Waits on |
| --- | --- |
| 1 | this plan merged; it merges before part 3 does |
| 2 | this plan merged; the removal of the machine-wide hooks and plugin verified |
| 3 | part 2 merged; part 1 merged |
| 4 | part 3 merged |
| 5 | part 4 merged |
| 6 | part 5 merged |
| 7 | part 6 merged; part 5's account check passed |
| 8 | part 7 done; for the cutover, a seam and the operator's word that their decision of 2026-12-20 on Babbie's programs lasts until it, which the liaison brings to them (`merged-is-running`, For the operator, 1) |
| 9 | part 8's cutover read |
| 10 | part 9 merged |
| The deploy of parts 9 and 10 | parts 9 and 10 merged; by the restart deploy, also its mended confirmation deployed (Left to the Mayor) |
| 11 | part 6 merged |
| 12 to 16 | this plan merged |
| 17 | the deploy of parts 9 and 10 verified; part 8 done |
| 18, 19 | this plan's amendment of 2026-12-22 merged |
| The first delivery of a commit that holds part 5 | parts 18 and 19 done; part 5 merged |
| 20 | the deploy of parts 9 and 10 verified |

`personal-pack`'s first part needs the Mayor's prompt in the pack and the
template for its checks, which are part 4's; its order beside this feature
is the Mayor's.

## The route audits

A route audit opens at each move of the city's pack that changes a formula, a
step's prompt, a check or a worker role.

- **Parts 2 to 6 before the cutover.** Each changes the programs, so the
  `pin` order waits until they are delivered, and opens the audit when it then
  moves the pin (The order). Parts 3, 4, 5 and 6 change the route: `publish`'s
  step prompts and checks, the agents, the doctor's checks and the defaults. A
  part that is not delivered before the cutover opens none of its own.
- **The cutover**, Task 8.4: the city's pack moves at once from its pin to
  the installed revision, across whatever of parts 2 to 6 no delivery
  brought. The Mayor opens one `route-audit` task for it, since neither the old pin program, stopped with
  the old unit, nor the upgrade, which opens audits for its own switches,
  does.
- **The first upgrade by the timer**, Task 17.1: `weforge-upgrade` opens one
  in the city's scope when its generations' trees differ on the route.
- **A delivery between part 2 and the cutover**, made by the procedure of the
  day: the `pin` order opens the audit as today, the pack's order until part 5
  is delivered and the city's own from part 18 on.

The proving run of each is the next dispatched part slung alone after it;
part 17 records the first after the timer's upgrade.

## The beads

Made after the review's round, from the plan as it then stands, by this
plan's session on 2026-11-16. Each part is an epic labelled
`factory-definition` and `member:<repository>` at P1, with
`weforge.plan.part` its number, its description the part's prose and
requirements; each task a child with `--no-inherit-labels -l
factory-definition -p 1`, its description the task's brief, for parts 2 to 6
with the Global Constraints and the Decisions; `bd dep add <later>
<earlier>` chains each part's tasks in plan order. Parts 2 to 6 are in
weforge-method's scope, part 10 in weforge-infra's, part 11 in
weforge-commons' and part 12 in weforge-explorer's, with no parent; parts 1,
7, 8, 9 and 13 to 17, of no rig, are children of the feature's epic in the
city's scope. No convoy is made and nothing is slung.

The old plan's open parts and tasks, in every scope, were closed by this
plan's session with the reason that the amendment of 2026-11-16 replaced
them, and their `weforge.plan.part` was unset, so that a part of this plan
is the only one `derive` finds by its number.

Parts 18 to 20, the task of the first delivery that holds part 5, and the task
of the operator's word were made on 2026-12-22 by `merged-is-running`'s hand,
in the same form. Parts 18 and 19 block that delivery, and the operator's word
blocks Task 8.3. That the delivery also waits on part 5, and part 20 on the
deploy of parts 9 and 10, lies across two scopes and stands in their
descriptions.

| Part or task | Scope | Bead |
| --- | --- | --- |
| Part 1 | the city | wf-akhz.10 |
| Task 1.1 | the city | wf-akhz.10.1 |
| Part 2 | weforge-method | wm-u9ipi |
| Task 2.1 | weforge-method | wm-u9ipi.1 |
| Task 2.2 | weforge-method | wm-u9ipi.2 |
| Task 2.3 | weforge-method | wm-u9ipi.3 |
| Task 2.4 | weforge-method | wm-u9ipi.4 |
| Part 3 | weforge-method | wm-h8h7q |
| Task 3.1 | weforge-method | wm-h8h7q.1 |
| Task 3.2 | weforge-method | wm-h8h7q.2 |
| Task 3.3 | weforge-method | wm-h8h7q.3 |
| Task 3.4 | weforge-method | wm-h8h7q.4 |
| Task 3.5 | weforge-method | wm-h8h7q.5 |
| Part 4 | weforge-method | wm-qmcnj |
| Task 4.1 | weforge-method | wm-qmcnj.1 |
| Task 4.2 | weforge-method | wm-qmcnj.2 |
| Task 4.3 | weforge-method | wm-qmcnj.3 |
| Task 4.4 | weforge-method | wm-qmcnj.4 |
| Part 5 | weforge-method | wm-0x6yv |
| Task 5.1 | weforge-method | wm-0x6yv.1 |
| Task 5.2 | weforge-method | wm-0x6yv.2 |
| Task 5.3 | weforge-method | wm-0x6yv.3 |
| Task 5.4 | weforge-method | wm-0x6yv.4 |
| Task 5.5 | weforge-method | wm-0x6yv.5 |
| Task 5.6 | weforge-method | wm-0x6yv.6 |
| Part 6 | weforge-method | wm-fbkff |
| Task 6.1 | weforge-method | wm-fbkff.1 |
| Task 6.2 | weforge-method | wm-fbkff.2 |
| Task 6.3 | weforge-method | wm-fbkff.3 |
| Task 6.4 | weforge-method | wm-fbkff.4 |
| Task 6.5 | weforge-method | wm-fbkff.5 |
| Part 7 | the city | wf-akhz.11 |
| Task 7.1 | the city | wf-akhz.11.1 |
| Task 7.2 | the city | wf-akhz.11.2 |
| Task 7.3 | the city | wf-akhz.11.3 |
| Task 7.4 | the city | wf-akhz.11.4 |
| Task 7.5 | the city | wf-akhz.11.5 |
| Part 8 | the city | wf-akhz.12 |
| Task 8.1 | the city | wf-akhz.12.1 |
| Task 8.2 | the city | wf-akhz.12.2 |
| Task 8.3 | the city | wf-akhz.12.3 |
| Task 8.4 | the city | wf-akhz.12.4 |
| Task 8.5 | the city | wf-akhz.12.5 |
| Part 9 | the city | wf-akhz.13 |
| Task 9.1 | the city | wf-akhz.13.1 |
| Part 10 | weforge-infra | wi-hb0h |
| Task 10.1 | weforge-infra | wi-hb0h.1 |
| Part 11 | weforge-commons | wc-egxvn |
| Task 11.1 | weforge-commons | wc-egxvn.1 |
| Task 11.2 | weforge-commons | wc-egxvn.2 |
| Part 12 | weforge-explorer | wx-a90 |
| Task 12.1 | weforge-explorer | wx-a90.1 |
| Part 13 | the city | wf-akhz.14 |
| Task 13.1 | the city | wf-akhz.14.1 |
| Part 14 | the city | wf-akhz.15 |
| Task 14.1 | the city | wf-akhz.15.1 |
| Part 15 | the city | wf-akhz.16 |
| Task 15.1 | the city | wf-akhz.16.1 |
| Part 16 | the city | wf-akhz.17 |
| Task 16.1 | the city | wf-akhz.17.1 |
| Part 17 | the city | wf-akhz.18 |
| Task 17.1 | the city | wf-akhz.18.1 |
| Part 18 | the city | wf-akhz.21 |
| Task 18.1 | the city | wf-akhz.21.1 |
| Part 19 | the city | wf-akhz.22 |
| Task 19.1 | the city | wf-akhz.22.1 |
| The first delivery of a commit that holds part 5 | the city | wf-akhz.23 |
| The operator's word before the cutover | the city | wf-akhz.24 |
| Part 20 | weforge-method | wm-5k3dri |
| Task 20.1 | weforge-method | wm-5k3dri.1 |

## The spec's completion condition, mapped

| The spec's condition | Evidence |
| --- | --- |
| Babbie's city runs its tools, programs and packs from one installed revision, in the operator's account, and the city's repository holds no `packs.lock` | Task 8.4's reads; Task 8.1's merge |
| The resolved configuration matched across the cutover but for the named differences, and the sessions running at the cutover survived | Task 8.2's diff; Task 8.4's session list |
| A merge to the factory's `main` that changes a program reached Babbie by the operator's timer alone | Task 17.1's first upgrade |
| A dispatched part then merged through the loop, with the autonomy lines set, with no hand | Task 17.1's proving run |
| The checks show that with no settings file the merge is refused, no proposal passes and no store is published | Tasks 3.1 to 3.4's tests in the preflight; Task 5.2's account check |
| A scratch city came up on Claude alone and on Codex alone, its Mayor answered, and each was removed leaving the account as the manifest says | Tasks 7.4 and 7.5 |
| pentaxis93-nix-config holds no factory module, and weforge-infra pins the factory through nothing else | Parts 9 and 10 merged; the deploy's reads |
| The checks pass, the test of what the product is free of among them | The preflights of parts 2 to 6 and the account check |
| The five records are on weforge-commons' `main` | Task 11.1 merged |

## Left to the builder

- The means by which the pinned Codex's update check is turned off, read
  from that Codex, and whether the pinned Dolt has a setting that stops
  `dolt version`'s call (Task 2.2).
- Where `systemd-analyze verify` runs in the sandbox (Task 5.1).
- The closed list of retired phrases, compiled from the tree (Task 6.3).

## Left to the Mayor

- **The order** of this feature beside the others, beyond what each part
  waits on; and that part 1 merges before part 3 does.
- **Delivery until the cutover.** From part 2's merge to part 8's cutover
  the city runs the pack pinned and its programs as installed. A merge the
  city needs meanwhile is delivered by the procedure of the day, kept as
  `docs/delivery.md`'s dated section, only once the city holds its autonomy
  lines, and the city's pin follows by its order. **The first delivery of a
  commit that holds part 5** is a task of its own in the city's scope, labelled
  `deploy`, blocked by parts 18 and 19 (The order). Part 8's hand removes the
  dated sections in the city's documents, and part 20 the one in this
  repository.
- **The account check before part 5's sling closes.** `nix build
  .#account-check`, detached, its log's end recorded on part 5 (Task 5.2).
- **The hand for the city's files** in parts 1 and 8, since the Mayor writes
  no code; the cutover is the Mayor's.
- **The deploy that delivers parts 9 and 10.** It restarts Babbie, so it is a
  task in the city's scope labelled `deploy`, naming this feature and any
  other whose work it carries, run on demand under the operator's standing
  decision, as weforge-infra's `docs/operations.md` describes. It may be the
  restart deploy from Babbie once two things hold: the confirmation that knows
  the factory's unit is deployed (`change-path`'s, its own task in the city's
  scope), since the one built first looks for the unit the cutover masks and
  would roll the deploy back; and the deploy carries no path that repository
  protects. Otherwise it is made from a workstation, detached, with `bin/deploy
  --skip-checks .#metal-1`. Between the cutover and this deploy the Mayor runs
  the upgrade by hand, under the host's lock for heavy work. Its reads on
  Babbie: the factory's unit came up by itself at the boot and the old one is
  absent; `gc session list` answers; `command -v gc` is the factory's; the
  operator's timer is active and its last run reached `level:`; `systemctl
  --user unmask gascity.service` removes the mask, now of no unit. It is the
  last restart of Babbie the factory causes.
- **The cutover's route audit** (Task 8.4) and the proving runs.
- **A host other than Babbie that loses its harnesses** in part 9.
- **The record numbers** in weforge-commons and in weforge-method's series,
  renumbered where another branch merged at one first.
- **`ship`'s delivery step.** The skill still runs a project's own delivery
  procedure after a merge, where the project names one. A hand runs it, at a
  person's or the Mayor's charge; whether a released factory's hand may
  deliver without its owner's act is the capability `factory-policy`'s, or a
  later autonomy setting's.
- **What the spec leaves to the Mayor beside this plan's parts:** the
  feature `owner-merge`, a gate of the factory release, filed under this
  slug; the release's signature check, filed with the release's feature, by
  which a release's tag is resolved to a revision; the amendment of the open
  briefs and plans of the features in flight, which write "feature" and give
  the work three phases; the delivery of a feature on Codex alone, named as a
  gate of the release; and the structure's other moves.
- **The checks' toolset in `bin/`.** The spec lists what `gc` and the checks
  call as tmux, jq, git, `flock`, `pgrep`, `lsof` and Python; Gas City gives
  a step's check no `PATH` but the directories of four tools and the
  system's `/bin`, so the plan adds `bash` and the shell's tools (Decisions
  "The installed factory"). The spec may say so in one statement.
- **For the light install's and the release's brainstorms:** what the spec's
  Left to the Mayor names, with what the spikes found: the Dolt identity an
  account needs before its first city; that order runs write into `$TMPDIR`;
  that a Codex city's directories must be trusted in the person's own Codex
  configuration, which the definition never writes; and that `nix build` of
  the factory from the storage of a Radicle node needs a node.

## The review's round

One outside review, by a fresh reader given the spec, this plan, its build
inputs, both spikes' logs and the code, read only
(`/var/mnt/scratch/factory-definition/plan2/review.md`). It ran the upstream
validator on the inputs, which passed, and checked the plan's test names
against the crate's. Twenty-six findings, two blocking; both were checked
against Gas City's source and the machine before they were taken
(`internal/convergence/condition.go`'s `SafePATH` and `conditionPATH`;
Babbie's `/bin` and `/usr/bin`; the gascity pack's gates' first lines; the
chain of part 5 and the upgrade's interface).

Taken:

1. A step's check gets only the directories of four tools and the system's
   `/bin`, and the upstream gates are `bash`: `bin/` holds the checks'
   toolset, Task 2.4's check runs with that `PATH`, and Task 5.1's check
   starts every shipped gate under it (Decisions "The installed factory";
   Review Focus 10; Left to the Mayor, for the spec's list).
2. The account check used an upgrade not yet built and a target the
   interface refused: its upgrade and rollback move to Task 5.5, and the
   upgrade takes the store path of a built factory as a target.
3. The cutover pinned the Mayor alone: every configured named session Task
   8.2 lists is pinned, and Task 7.3 rehearses the sequence first.
4. The Mayor's and the liaison's patches name their agents with their
   binding, and Task 4.2's check reads what they resolve to.
5. The Mayor's memory is keyed by its working directory: Task 8.4 copies it
   to the new key before the handoff.
6. The routes fragment and the capacity table's `dir`: the fragment at the
   city's root, the state in a relative `dir`, and a test that the route tool
   rewrites the file the city includes.
7. Task 4.1's new fragment and `tests/superpowers_pack.rs`.
8. Task 6.3's rename and the digest-pinned copies of `upstream.toml`.
9. Task 6.4's allow list: `src/capacity/`, the harness directories by
   pattern, a harness's own setting, `skills/README.md`.
10. `weforge-derive` and Python: `WEFORGE_PYTHON`, set by the wrapper and the
    unit.
11. The timer's `PATH`, and the upgrade's own children with the profile's
    `bin` first.
12. The Mayor's prompt recorded as a copy of Gas City's, and checked.
13. `tests/version.rs` in Tasks 3.1 and 5.3, and `tests/pack.rs` in Task 6.5.
14. Task 2.4's test of the recorded digests against the input, as a new test.
15. The README's link to the skill; the spec's filings under Left to the
    Mayor; a release's tag resolved by the release's feature.
16. The account check again on part 6's merge (Task 7.1).
17. The settings program's three doctor verbs, with their output.
18. The seam excepts both the helper root and the build root.
19. The waiting task keeps the whole reference.
20. A waiting target whose check passed goes straight to the seam.
21. The upgrade's state directory, `.upgrade`, can be no city's name.
22. The scratch cities are named, and their notebooks and hubs removed.
23. `rad --version` in the pins check; each part's own user stories in its
    requirements.
24. The header says where a brief's references to the Review Focus and the
    spikes are read.
25. Both of the fragment's pin passages, and who opens an audit now.
26. The upgrade's task split in two; one statement of part 1's order.

Declined: none. Two were taken in another form than the review proposed: 6,
where the review left the choice open and the route tool's write is split
between the root and `dir`; and 2, where the target's second form is a store
path rather than a test-only flag.

Beside the review, the planning session added `[channel] escalation_ping` to
part 1's file, since today's city gives the liaison's channel its ping file
through a variable that part 3's declaration no longer expands.

### The amendment of 2026-12-22

One review of the amendment by `merged-is-running`, by `gpt-6.2-sol` at high
effort in Codex (its own record shows the model), read-only against this
repository, the city, the operator's configuration, weforge-infra and Gas
City's source. Fifteen findings, each checked against the files first.

Taken:

1. The pin's own merges name their city, where the rule arrives (Task 3.3),
   for a fresh move and a resumed one. That the procedure moves
   weforge-infra's own input is change-path's Part 2, which rewrites that step.
2. What shows that the city's own order runs, and that the delivery's
   candidate holds the named package (The order; Tasks 18.1 and 19.1).
3. change-path's plan says what its acceptance reads once the command is gone,
   and Task 6.5 names what lets a benchmark resume after the cutover.
4. The pin's order, command and check leave in Task 5.1, with the first
   factory, so that Task 5.2's cities never hold an order whose program is
   missing, and the account check says so.
5. The pin comes to rest after the old supervisor has stopped, when nothing
   else can run it (Task 8.3).
6. The way back undoes the steps that were done, and unpins only what the
   cutover pinned; Task 7.3 rehearses it, from the city as it is that day.
7. `song-release`, the modules' other readers, both edges of weforge-infra's
   input and the pool's own host (Tasks 9.1 and 10.1).
8. Part 20's claim is about WeForge's city, after a look at the reference
   machine's.
9. The tests that break: the `programs` check's text, the pin's harness and
   its two script tests (Task 5.1), and the fragment's (Task 5.6). Beside
   them, the benchmark's and the packet builder's reading of the pin, which
   the review did not name (Task 5.5).
10. Tests that hold what is there are marked so.

Not taken here:

- That the restart deploy's confirmation proves both units is the mended
  confirmation's own work, and the workstation's road stands without it.
- That a reading can name a later commit than the one deployed was weighed in
  `merged-is-running`'s third review and declined, since both commits ask for
  the same system.
- A second, short reading by the same model found the first round's answers
  short in the cutover's stop, its way back, the proof of the city's order and
  what lets a benchmark resume; each is mended above. That Task 5.2's cities
  still render the pin's passage, until Task 5.6 removes it, stays: no build
  between the two is delivered.
- That public text names commits of private repositories was weighed in its
  second review: a hash opens nothing, and the planning store carries them.
