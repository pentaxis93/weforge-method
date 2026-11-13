# The definition: implementation plan

Date: 2026-11-13. Status: planned by its planning hand on 2026-11-13, for
the Mayor's review. Slug: `factory-definition`. Home: weforge-method, which
this change makes the factory's repository. The first work beneath the
capability `one-command-install`, planned from the approved spec
`docs/superpowers/specs/2026-11-13-factory-definition-design.md` in this
repository, as revised on 2026-11-13 from this plan's spike.

> **For agentic workers:** part 1 is a weforge-method rig part built by the
> dispatched path (`superpowers-build-from-convoy` over one convoy, slung by
> the Mayor) from the build inputs this plan commits. A task's brief is what
> its bead carries, with this plan's Global Constraints and Decisions, and
> nothing else of the plan is needed. Parts 2 to 6 are worked by hands and
> by the Mayor. Steps use checkbox (`- [ ]`) syntax.

**Goal:** WeForge's factory is one Nix flake in weforge-method with every
version exact, installed in an account as a Nix profile of its own; a city
is made from its template with Gas City's own command, on either provider
alone, and holds only its owner's choices; Babbie runs the factory from that
definition as an adopter would, and a merge to the factory's `main` reaches
Babbie by the `pin` order with no workstation, no restart of Babbie and no
hand.

**Architecture:** part 1 builds, in weforge-method, the flake's four
outputs: the factory (one environment), its parts, a machine module and the
checks. It pins Gas City, `bd`, Dolt, the harnesses and their tools once;
ships every pack a city imports as a directory, with Python bound in the
upstream copies; wraps `gc`, `bd`, Dolt and the harnesses; writes the
supervisor's unit, the account contract, WeForge's defaults, the Mayor's
agent with its channel, the template in a Claude and a Codex copy and the
example settings file; teaches the programs the settings file and one state
directory for each city; re-aims `weforge-pin` at the factory's profile; and
adds the checks, the documents and the records. Part 2 installs the factory
beside Babbie's tools and proves a scratch city on each provider alone.
Part 3 rewrites WeForge's city as the template plus its choices and cuts the
supervisor over at a seam. Parts 4 and 5 remove the factory from
pentaxis93-nix-config and the pin of it from weforge-infra, the last restart
of Babbie the factory causes. Part 6 accepts the two records in
weforge-commons.

**Tech Stack:** Gas City 1.5.1 with upstream's #7497, from source with Go
1.26.10; `bd` 1.3.2 and Dolt 2.6.2, the projects' release builds by SHA-256;
Claude Code and Codex from `numtide/llm-agents.nix`; nixpkgs `nixos-26.05`;
gascity-packs at `0b0d962`; Rust 1.98.1 in the pack's crate with its existing
dependencies and no new one (weforge-commons' ADR 0014); POSIX `sh` for
command shims, check scripts and wrappers; Nix flakes, `nix-env` profiles,
`nixosTest`; systemd user units; Radicle 1.10.3.

**Spec:** `docs/superpowers/specs/2026-11-13-factory-definition-design.md`
(weforge-method).

## Global Constraints

Every dispatched task's brief includes these.

- Gas City 1.5.1+7497, `bd` 1.3.2 and Dolt 2.6.2 are what Babbie runs today,
  pinned in pentaxis93-nix-config (`modules/gascity/packages.nix`, with
  `gascity-7497.patch`, and `modules/beads/packages.nix`); this change moves
  those pins into this repository unchanged. Gas City's source at v1.5.1 is
  at `/var/mnt/scratch/gascity-src/gascity` and gascity-packs' at
  `/var/mnt/scratch/gascity-packs-src`, read only; nothing in this change
  edits upstream or prepares a contribution. The spike's log is
  `/var/mnt/scratch/factory-definition/plan/results.md`, with the forms that
  worked under `spike/kept/` beside it.
- The principles bind every task: one definition cannot drift; a
  distribution supplies the minimum glue and users adapt to the system; the
  definition holds exactly what a city needs to run and nothing a person
  would have chosen; a city holds only its owner's choices.
- Until part 3's cutover the pack serves today's city, which imports it
  pinned through `packs.lock`. Every task keeps that city working: an
  environment variable an order's override sets still wins over the
  settings file; a program finding no settings file reads its environment as
  today; state kept where it was is carried to its new place once; nothing
  the city's `city.toml` names is renamed. The interim `weforge-pin` of
  clean close keeps running until the cutover (Decisions, "Clean close's
  interim pin").
- The template and the pack name no path under a home, no host, tailnet or
  secret's path, no forge and no provider outside the places Task 1.9 allows.
- Every bead, mail, patch, commit message, report and test fixture is public
  text: it names the change by its slug, `factory-definition`, never by a
  store ID, and carries no credential, key or ping URL; a secret's path is
  not a secret.
- Every read and every write on a forge goes through `weforge-forge`.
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
  --check` where it touches Rust, and `nix build .#<output>` or `nix build
  .#checks.x86_64-linux.<check>` where it touches Nix.
- On Babbie `cargo` is the compute-pool client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/factory-definition/target`. A tool call
  ends after ten minutes, so `nix flake check` and every VM check are started
  detached (`setsid -f nohup nix flake check < /dev/null >
  /var/mnt/scratch/factory-definition/<task>-check.log 2>&1`) and read from
  the log's end. One Nix command at a time; `free -m` first, stop below 1 GiB
  available. `/dev/kvm` is present on Babbie and the compute pool advertises
  `kvm` and `nixos-test`.
- Programs start children as the pack's programs do (`src/process.rs`), with
  an explicit environment and `gc --city <city>` on every call, and name the
  rig in every store call.
- Tests run programs against the test double (`src/bin/test_double.rs`,
  answers mode), in `tests/stop.rs`'s and `tests/hand_command.rs`'s style;
  tests that need real git repositories or directories make them in a
  temporary directory. Prompt, skill, fragment and template tests read the
  text and assert phrases, in `tests/publish.rs`'s and `tests/fragment.rs`'s
  style. A Nix check that runs `gc` gives it `HOME`, `GC_HOME`,
  `XDG_RUNTIME_DIR`, `TMUX_TMPDIR` and `TMPDIR` under `$TMPDIR` and the three
  metrics opt-outs.
- The build runs on `main` as it stands at the sling, with clean close's
  parts 1 and 5 merged. A brief that changes a file names its change by
  content, and the task applies it to the text it finds.
- Historical records under `docs/evidence/` and `docs/superpowers/` keep
  their words; only the documents a task names are rewritten.
- A part's blockers form one chain: each task is blocked by the one before
  it alone.

## Review Focus

Inputs the spec implies that no task's tests exercise by themselves; each
line's test is added to the task that owns it.

1. **A city made in the order the spike found.** `gc init --from` over a
   directory holding only the `factory` link makes a city that lints; over
   no link it fails; both provider copies (Tasks 1.8, 1.12).
2. **A fragment that loses to the city's own.** A setting in the owner's
   `overrides.toml` wins over WeForge's defaults, and the same setting in
   `city.toml` does not; the template's comments say where an override goes
   (Task 1.8).
3. **Python by name.** No shipped file under `packs/` calls `python3` by
   name after the build's rewrite, and the gascity pack's gate runs with the
   definition's Python and PyYAML in a check whose `PATH` holds no Python
   (Task 1.4).
4. **A session's environment across a restart.** The unit's `ExecStart`
   runs the supervisor through the account's login shell; a session started
   after a restart of the unit, with the tmux server kept, finds the
   factory's `gc` (Tasks 1.11, 1.12; part 3's cutover sets the live tmux
   server's environment).
5. **A switch with a build in flight.** An open workflow in any rig of any
   registered city makes the run wait and record the wait; a hand's session
   or the Mayor's does not (Task 1.13).
6. **Two cities, one switch.** With two registered cities, one run checks a
   scratch copy of each and switches once, under one lock; a failed check in
   either switches nothing (Task 1.13).
7. **The supervisor restarted by its own order.** A switch that changes the
   wrapped `gc` restarts the unit from inside the `pin` order's run; the
   run survives it and soft-reloads every city; a switch that does not
   change `gc` restarts nothing (Task 1.13).
8. **The channel is the Mayor's alone.** In the template city the channel is
   projected into `.gc/agents/mayor/` and nowhere else, and no `.mcp.json`
   is written at the city's root with a server in it (Tasks 1.7, 1.12).

---

## What the spike settled

Run on 2026-11-13, 17:18Z to 17:50Z, from Babbie, by this plan's session;
the log, item by item with each command and its result, is
`/var/mnt/scratch/factory-definition/plan/results.md`, the traces under
`spike/trace/` beside it, and the template, defaults and Mayor's agent that
worked under `spike/kept/`. Every `gc` call ran under `env -i` with `HOME`,
`GC_HOME`, `XDG_RUNTIME_DIR` and `TMUX_TMPDIR` inside the spike, traced for
every exec and connection; the spike's own supervisor ran in the foreground
on port 18372 beside the live one on 8372. Nothing registered with the live
supervisor, no session of the running city was touched, the live store and
supervisor processes were the same at the end, and every scratch process and
directory was removed. Where a result contradicted the spec, the spec was
revised in one statement on this branch.

- **`gc init --from` (run).** Works once the city's directory holds the
  `factory` link; with no link it copies, then fails on the absent
  fragment. Needs a global Dolt identity. `--from` excludes `--provider`.
  **Settled:** Decisions "Making a city".
- **What the copied files hold (run).** A fragment refuses `[[agent]]`; the
  Mayor's agent comes from a pack, `scope = "city"`, its named session
  `name = "mayor"`, `template = "<binding>.mayor"` from the fragment. The
  fragment beats `city.toml`; a later fragment beats it. `[defaults]` is
  read from `city.toml` alone; `gc rig add` writes four versionless imports;
  one re-exporting import renames every role. **Settled:** Decisions "The
  template", "WeForge's defaults".
- **Every pack by path (run).** Bundled core and `bd` take lock entries;
  the gascity pack at `0b0d962` is not the binary's bundle (`3b3b89f`). With
  all seven imports as paths: no network, `0 remote import(s)`, a
  `packs.lock` holding only `schema = 1`. `DO_NOT_TRACK=1` and
  `DOLT_DISABLE_EVENT_FLUSH=1` stop `bd`'s and Dolt's metrics. **Settled:**
  Decisions "The packs", "The wrappers".
- **A session across a switch (run).** Skills are links through the
  city's link: an open session reads the new text at once; the prompt is
  fixed at start; a new skill is linked only at the session's next start; a
  soft reload restarts nothing. **Settled:** the seam as the spec has it.
- **Python (read).** Reached by first line and by name in the gascity, the
  superpowers and the `bd` packs. **Settled:** Decisions "The packs".
- **A scratch city beside the live one (run).** Own `GC_HOME`, port in
  `supervisor.toml`, runtime, tmux and temporary directories, the
  supervisor in the foreground; a platform supervisor refuses another
  `HOME`. A preserved restart kept the Mayor's session. **Settled:** part 2.
- **The account's toolchain (run).** Sessions run through the account's
  login shell; the unit must start the supervisor through it; a tmux server
  keeps its first environment. **Settled:** Decisions "The unit"; part 3's
  cutover.
- **The channel (run).** Projected to `<work dir>/.mcp.json` or
  `<work dir>/.codex/config.toml`; at the city's root it conflicts with the
  provider's default agent and the city does not start; in the Mayor's own
  work directory it is the Mayor's alone. **Settled:** Decisions "The
  Mayor".

## Decisions this plan makes

Within the spec and its "Left to the builder", settled here so that every
brief can carry them.

- **The repository's layout.** The pack stays at the repository's root (ADR
  0018) and the Superpowers integration at `methodologies/superpowers/`.
  The definition's own sources are `nix/` (one expression per output part:
  `gascity.nix` with `gascity-7497.patch`, `beads.nix`, `tools.nix`,
  `packs.nix`, `template.nix`, `factory.nix`, `module.nix`, `checks/`) and
  `factory/` (the template's one source, the defaults, the example settings
  file, the manifest and the unit's text). `flake.nix` stays at the root.
- **The installed factory** is one store path, the `factory` output, laid
  out so that a city's `factory` link names everything by a fixed relative
  path:
  - `bin/`: the wrapped `gc`, `bd` and `dolt`; `claude` and `codex`; `gh`;
    `rad`, `radicle-node` and `git-remote-rad`; `git`, `jq`, `tmux`; and
    the pack's programs. No language runtime.
  - `packs/weforge-method`, `packs/weforge-superpowers`, `packs/gascity`
    (gascity-packs' `gascity`, `roles/` inside it), `packs/superpowers`,
    `packs/core`, `packs/bd`.
  - `template/claude`, `template/codex`.
  - `defaults/city.toml`, `defaults/claude.toml`, `defaults/codex.toml`.
  - `weforge.example.toml`.
  - `share/weforge-factory/manifest.toml`, `share/weforge-factory/release.toml`.
  - `share/systemd/user/weforge-factory.service`.
- **The names other changes rely on** are the spec's table, unchanged: the
  profile `~/.local/state/nix/profiles/weforge-factory`, the unit
  `weforge-factory.service`, the link `factory`, the settings file
  `weforge.toml`, its example `factory/weforge.example.toml`, the version in
  the root `Cargo.toml`, the tags `releases/X.Y.Z` and `releases/X.Y.Z-rc.N`.
- **The version.** The root `Cargo.toml`'s `version` is the definition's;
  `flake.nix` reads it with `(builtins.fromTOML (builtins.readFile
  ./Cargo.toml)).package.version` and repeats it nowhere. Every program
  prints `<name> <commit> <version>` for `--version`, keeping clean close's
  second word, so that its interim pin reads the commit where it did.
  `release.toml` holds `version`, `revision` (`self.rev or "unknown"`),
  `gascity = "1.5.1+7497"` and `gascity_packs = "<40 hex>"`. The wrapped
  `gc` answers `gc version` with upstream's line unchanged, then the line
  `weforge-factory <version> <revision>`; nothing in Gas City parses `gc
  version` (read: only `dolt version` and `bd version` are parsed).
- **The wrappers.** `gc`, `bd` and `dolt` are wrapped with
  `--set-default` of `GC_DISABLE_USAGE_METRICS=1`, `DO_NOT_TRACK=1` and
  `DOLT_DISABLE_EVENT_FLUSH=1`, so that an adopter's own setting wins. `gc`
  also gets `--set GC_SUPERVISOR_SYSTEMD_UNIT weforge-factory.service`,
  `--set GC_SUPERVISOR_SYSTEMD_SCOPE user` and `--suffix PATH` of
  util-linux, procps and lsof's `bin`, after the account's own. `claude` is
  wrapped with `--set DISABLE_AUTOUPDATER 1`; `codex` with what its own
  documentation names for turning off its update check, by environment or
  argument and never by a write to `~/.codex`, which the task reads from the
  pinned Codex and states.
- **The packs.** The `packs` part copies, from this repository, the pack's
  `pack.toml` and its convention directories (`agents`, `assets`,
  `commands`, `doctor`, `formulas`, `orders`, `skills`, `template-fragments`)
  and nothing else, and the Superpowers integration's likewise; from the
  `gascity-packs` flake input (`flake = false`, at `0b0d962`) its `gascity`
  and `superpowers` directories; and from Gas City's source (the same
  `fetchFromGitHub` the `gc` build uses) `internal/bootstrap/packs/core` and
  `examples/bd`, without `*.go` and `BUILD.bazel`. In the upstream copies
  only, every `python3` that is a first line (`#!/usr/bin/env python3`) or a
  command word (at a line's start or after whitespace, `(`, `|`, `;`, `&`,
  `` ` `` or `$(`, and in `command -v python3`) becomes the store path of
  `python3.withPackages (p: [ p.pyyaml ])`'s `bin/python3`; the check
  `python-bound` fails on any `python3` left that is a command word in a
  shipped file outside comments. upstream.toml's recorded copies are
  checked against the `gascity-packs` input instead of a pack cache.
- **Making a city.** `mkdir <city>`, `ln -s
  ~/.local/state/nix/profiles/weforge-factory <city>/factory`, then `gc init
  --from <city>/factory/template/<claude|codex> <city>`. The account needs
  a Dolt identity first: `dolt config --global --add user.name` and
  `user.email`, the person's, which the README asks for from git's.
- **The template** (one source, `factory/template/`, the build composes the
  two copies from it and `factory/providers/<provider>.toml`):
  - `city.toml`: `include = ["factory/defaults/city.toml",
    "factory/defaults/<provider>.toml", "routes.toml", "overrides.toml"]`;
    `[workspace] provider`; `[providers.<provider>]` with `base`,
    `ready_delay_ms = 0` and `option_defaults` (model, effort); and
    `[defaults.rig.imports]` with the four imports `gc`
    (`./factory/packs/gascity/roles`), `superpowers`
    (`./factory/packs/superpowers`), `weforge-method`
    (`./factory/packs/weforge-method`) and `weforge-superpowers`
    (`./factory/packs/weforge-superpowers`), with no version. No
    `[orders]`, no `[session]`, no patch: those are the defaults' or the
    owner's fragment's.
  - `pack.toml`: `[pack] name = "city"`, `schema = 2`, and the imports
    `core`, `bd`, `gc` (`./factory/packs/gascity`), `superpowers`,
    `weforge-method`, `weforge-superpowers`, each `./factory/packs/<dir>`
    with no version.
  - `overrides.toml`: comments only, saying that what the owner sets here
    wins over WeForge's defaults and that `[orders]` is WeForge's and set
    through `weforge.toml`.
  - `routes.toml` and `capacity.toml` as city capacity's change makes them,
    the provider's rows alone.
  - `.gitignore`: `.gc/`, `.beads/*`, `!.beads/identity.toml`, `/factory`,
    `/packs.lock`, `/.mcp.json`, `/.codex/`.
- **WeForge's defaults.** `defaults/city.toml`, provider-free: the named
  session `mayor` (`template = "weforge-method.mayor"`, `mode = "always"`);
  the whole `[orders]` table, today's city's (`skip =
  ["dolt-remotes-patrol"]`, the escalation recipients and targets, the three
  health orders at `2m`, the watchdog's `4m` timeout) with no `env` that
  names a path; `[beads.policies.order_tracking] delete_after_close = "6h"`;
  `[session] nudge_poll_interval = "10s"`; the dog's patch. Each with
  today's comment carried. `defaults/<provider>.toml`: the Mayor's patch on
  that provider (model, effort, and for Claude the context advisory with its
  two tiers) and the roles' starting values for a city on that provider
  alone. A city's both-provider rows, Remote Control and the like are its
  owner's, in `overrides.toml`.
- **The Mayor.** The WeForge pack gains `agents/mayor/`: `agent.toml` with
  its description, `scope = "city"` and `work_dir = ".gc/agents/mayor"`;
  `prompt.template.md`, today's city's prompt with its WeForge-city facts
  removed, whose section on the city names `{{ .CityRoot }}`, the scope's
  prefix `{{ .IssuePrefix }}` and the rigs by `gc rig list`, then `{{
  templateFirst . "city-facts" "city-facts-none" }}` (a city defines
  `city-facts` in its own `template-fragments/`), then the methodology's
  line by `{{ templateFirst . "weforge-methodology" "weforge-methodology-none" }}`,
  defined by the Superpowers integration as its continuation formula, since
  the WeForge pack names no methodology (ADR 0022), then the fragment
  `weforge-method-mayor` as today; and `mcp/weforge-channel.toml` (`name`,
  `description`, `command = "weforge-channel"`, `args = ["serve"]`, no
  `env`). The channel reads its ping file from the settings file.
- **The settings file.** `<city>/weforge.toml`, read by `src/settings.rs`'s
  `pub fn load(city: &Path) -> Settings`, absent file meaning every field
  absent and an unreadable or invalid one an error the program reports:
  `[watchdog] city_ping` (path), `[channel] escalation_ping` (path), `[wake]
  quiet` (duration) and `checks_key` (path), `[bridge] push` (scope names,
  the value `WEFORGE_BRIDGE_PUSH` takes today), `[pin] follow` (a flake
  reference of a branch, Decisions "The pin"). Each program reads its
  variable first and the file second. With neither, the integration is off:
  nothing pings, the bridge publishes nothing, the wake reads no
  Healthchecks, the watchdog and the wake report no failure for what is not
  set.
- **The programs' state.** One directory for each city,
  `$XDG_STATE_HOME/weforge/cities/<workspace name>-<first 12 hex of the
  SHA-256 of the city's real path>/` (`~/.local/state` when the variable is
  unset), from `src/state.rs`'s `pub fn city_dir(city: &Path, env: &Env) ->
  PathBuf`, the workspace name read from `.gc/site.toml`. The watchdog and
  the wake keep their files there. Where the file is absent and
  `GC_PACK_STATE_DIR` holds one of the same name, it is copied once, then
  read from the new place. The account contract lists the directory.
- **The unit.** `share/systemd/user/weforge-factory.service`: `ExecStart`
  runs `/bin/sh -c 'exec "$SHELL" -lc "exec env PATH=<profile>/bin:\$PATH
  <profile>/bin/gc supervisor run"'`, with `<profile>` the profile's path by
  `%h/.local/state/nix/profiles/weforge-factory` and `/bin/sh` the
  definition's `sh` by store path; `KillMode=process`, `OOMPolicy=continue`,
  `Restart=on-failure`, `RestartSec=5s`, `RestartPreventExitStatus=3`,
  `Environment=GC_SUPERVISOR_LOG_TEE=0` and
  `GC_SUPERVISOR_PRESERVE_SESSIONS_ON_SIGNAL=1`,
  `WantedBy=default.target`. The account links it with `systemctl --user
  link`, so that the link names the profile and never one generation.
- **The account contract**, `factory/manifest.toml`, shipped as
  `share/weforge-factory/manifest.toml`: one `[[entry]]` per thing an
  install places outside the store, with `path` (with `~` for the home),
  `kind` (`profile`, `link`, `file`, `directory`, `setting`), `made_by`
  (`install`, `gc`, `the bridge`, `the programs`, `the person`, `dolt`,
  `bd`), `removed_by` (`uninstall` or `the person`) and `why`. Entries: the
  profile; the unit's link in `~/.config/systemd/user/`; its enablement link
  under `default.target.wants/`; lingering (`setting`, `the person` on a
  trial, `install` on a machine); `~/.gc` (Gas City's home);
  `~/.local/share/weforge/beads/` (the bridge's hubs);
  `~/.local/state/weforge/` (the programs' state); `~/.dolt/` (the person's
  Dolt identity and Dolt's caches); `~/.cache/beads/`; and how the person's
  shell finds `bin/` (`setting`, `the person`). `~/.claude` and `~/.codex`
  are listed with `removed_by = "the person"` as the harnesses' own.
- **The machine module**, `nixosModules.default`, option
  `weforge.factory.accounts = [ "<user>" ]`: for each account, an activation
  step run as the user, `nix-env --profile
  ~/.local/state/nix/profiles/weforge-factory --set <factory>`; the unit
  linked into the user's systemd search path by `systemd.user.services`
  loading the shipped file, enabled; lingering on (`users.users.<u>.linger
  = true`); the factory's `bin` on that user's `PATH`. It applies the
  contract and nothing else.
- **The pin, re-aimed.** `weforge-pin` keeps its interface, `[--check]
  [--city <path>]`, and gains `--rollback` and `--target <revision>`. Its
  rule:
  1. **One lock for the account:** `flock` on
     `$XDG_STATE_HOME/weforge/pin.lock`; a run that cannot take it prints
     `busy:` and exits 0.
  2. **Target:** with `--target`, that revision; otherwise the head of the
     branch the city's `weforge.toml` names in `[pin] follow`, read with
     `nix flake metadata --refresh --json <follow>` (`revision`). With
     neither, the run prints `level: no target` and does nothing: an
     adopter follows releases by the light install's command.
  3. **Installed:** `revision` in the profile's
     `share/weforge-factory/release.toml`. Equal to the target: `level:`.
  4. **Build:** `nix build --no-link --print-out-paths
     '<follow without ref>?rev=<target>#factory'`. A failed build is the
     waiting case `build`.
  5. **Check:** for each city in `$GC_HOME/cities.toml` (`~/.gc` unless
     set), a scratch copy as clean close's (a detached worktree of the city
     at its default branch's head, `.gc/site.toml` with every rig bound to
     an empty directory inside the copy, every `gc` call with clean close's
     cleaned environment), whose `factory` link names the built store path;
     `gc --city <copy> lint <copy>` and `gc --city <copy> doctor
     --check-timeout 5m --check weforge-method:formulas-win --check
     weforge-superpowers:formulas-win --check weforge-method:factory-remainder`;
     the copy's store processes stopped and the copy removed on every path
     out. A failure: clean close's `check-failed` task in that city's scope
     and one mail to its Mayor; nothing switches; the revision is held while
     the task is open.
  6. **Route audit:** the route changes when `git diff --name-only
     <installed> <target>` in the factory's repository, fetched into the
     run's own bare cache
     `$XDG_STATE_HOME/weforge/pin-repo.git` from `<follow>`, names a path
     under `formulas/`, `assets/`, `doctor/`, `agents/` or
     `methodologies/superpowers/`, or names `nix/gascity.nix`, or changes
     `flake.lock`'s `gascity-packs` entry. Then one `route-audit` task opens
     in each city's scope
     before the switch, as clean close's opens it, naming the old and new
     revisions.
  7. **Seam:** no dispatched build in flight in any registered city: no
     bead `gc.kind=workflow` with status `open`, `in_progress` or `blocked`
     in any rig's scope (`gc --city <city> bd --rig <rig> list --json -n 0
     --metadata-field gc.kind=workflow --status open,in_progress,blocked`).
     A hand's session and the Mayor's are not builds. Otherwise the waiting
     case `seam`, naming the cities and rigs that hold it.
  8. **Switch:** `nix-env --profile <profile> --set <path>`; `nix-env
     --profile <profile> --delete-generations +2`; when the wrapped `gc`'s
     store path changed, `systemctl --user daemon-reload` and `systemctl
     --user restart weforge-factory.service`, then wait up to 120 seconds
     for `gc supervisor status` to answer; for each city `gc --city <city>
     reload --soft`; close any waiting task with `Switched to <12 hex>`.
     Print `switched: <12 hex>..<12 hex>`.
  9. **Waiting** is clean close's waiting task, one per account in the city
     whose order ran, labelled `weforge-pin`, with `weforge.pin.case` one of
     `build`, `seam`, `check-failed`, `weforge.pin.target` and
     `weforge.pin.since`, and its title `weforge: a switch to the factory at
     <12 hex> waits for <a build that works|a seam|a check that passes>`;
     created once with one mail, rewritten and not mailed again when the
     target moves.

  `--rollback` takes the lock, waits for the seam as step 7, runs `nix-env
  --profile <profile> --rollback`, then step 8's restart and reloads, and
  prints `rolled-back: <12 hex>..<12 hex>`. `--check` changes nothing and
  exits 0 when the installed revision is the target or there is no target, 1
  when it is behind, naming the case of any waiting task, and 2 when it
  cannot read them; the `pin-level` check runs it. Exit 0 done or level; 1 a
  command failed; 2 refused. The `pin` order keeps clean close's form.
- **Clean close's interim pin** compares the pin, the head and the
  installed programs, fast-forwards the import checkout, rewrites the
  `version` lines of `pack.toml` and `city.toml` and commits to the city's
  `main`; that half retires in Task 1.13, with its tests. Its scratch-copy
  check, its route-audit task, its waiting task, its failed-check task and
  its mail carry over to the switch, as above. Between part 1's merge and
  part 3's cutover the interim pin, installed on Babbie from
  pentaxis93-nix-config, still runs: it reads the installed programs behind
  the head and waits, which is right, since the factory's programs reach
  the city only at the cutover; its waiting task says so.
- **What a city's switch reads afterwards** is the spike's: existing
  skills at once, the prompt at the session's next start, new skills at the
  next start. The fragment says this where it tells the Mayor how to make a
  seam.
- **The remainder check**, `doctor/factory-remainder/`, run by `gc doctor
  --check weforge-method:factory-remainder`: it reads `city.toml` and
  `pack.toml` and compares, for the city's workspace provider, the lines
  that are WeForge's (the `include` list's first two entries, the
  `[defaults.rig.imports]` sources, the `pack.toml` imports' sources) with
  the installed template's copy; it never reads a rig, an override, a
  provider table, a capacity row or a line an owner added. Exit 1 naming
  each line that differs; 0 otherwise. It rewrites nothing.
- **The test of what the template is free of**, `tests/template_free.rs`,
  over `factory/`, `agents/`, `assets/`, `commands/*/help.md`, `doctor/`,
  `formulas/`, `orders/`, `skills/`, `template-fragments/` and
  `methodologies/superpowers/`: it fails on an absolute path under `/home/`,
  `/var/home/`, `/Users/` or `/root/`; `/run/secrets`; the names `babbie`,
  `metal-1`, `compute-1`, `oreb`, `mani` and `.ts.net`; and the words
  `claude`, `codex`, `opus`, `sonnet`, `haiku`, `fable`, `gpt-` and `sol`
  as a provider's or model's name, outside `factory/providers/`,
  `factory/defaults/claude.toml`, `factory/defaults/codex.toml`, the
  capacity table's rows and an allow list in the test of each other line
  that names a provider for a reason it states (a skill directory's name
  such as `.claude/skills`, a harness's flag in a hand's prompt).
- **The records** in weforge-method's series: *The WeForge pack is
  installed with the factory it runs on, and a city imports it by path*,
  amending ADR 0019's account of delivery and clean close's pin record; and
  *A city's optional integrations are set in its own settings file*.

## Parts, in order

Each part's work in its repository goes on a branch named below; for the
dispatched part 1 the dispatched path cuts each task's worktree from the
forge's default branch or from its blocker's head, and publish proposes the
part.

**Before part 1.** The machine-wide Beads session hooks and the
machine-wide Superpowers plugin are removed from pentaxis93-nix-config and
delivered to Babbie by another hand and the Mayor, under this slug; every
part below assumes it done.

### Part 1: weforge-method, the factory

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 1.1 to 1.16 in that order,
`superpowers-build-from-convoy`, `nix flake check` at publish's preflight,
publish merging through the forge as Babbie, the Mayor slinging and touching
nothing until the merge.
`artifact_root=docs/superpowers/builds/factory-definition-factory/`. Its
programs reach the city at part 3's cutover and not before; the interim pin
waits meanwhile. The part is done when the flake's four outputs, the
template, the defaults, the Mayor's agent, the programs' changes, the
re-aimed pin, the checks, the documents and the two records are on `main`.

**Requirements**

1. The flake pins Gas City with its patch, `bd` and Dolt once, as parts of
   their own, and checks that each reports its pinned version.
2. The flake pins the harnesses, both forges' tools and what `gc` and the
   checks call, and wraps `gc`, `bd`, Dolt and the harnesses with the
   lifecycle's delegation, the metrics' opt-outs and the harnesses'
   auto-update off.
3. The definition has one version, the root `Cargo.toml`'s, which every
   program and the wrapped `gc` report with the revision.
4. Every pack a city imports is a directory of the factory, with every
   `python3` in the upstream copies bound to the definition's Python.
5. The pack's programs read the city's `weforge.toml`, with an environment
   variable first and every integration off without either, and the factory
   ships the example.
6. The watchdog and the wake keep their state in one directory for each
   city, outside the city and the store, carried once from where it was.
7. The Mayor's agent, prompt and channel are the pack's, the channel
   projected into the Mayor's own working directory for either harness.
8. WeForge's defaults are fragments of the factory, and the template has a
   Claude copy and a Codex copy from one source, each making a city with
   `gc init --from` that lints.
9. A test fails on a path, host, secret's path, forge or provider in the
   template, the defaults or the pack's text outside the allowed places.
10. A doctor check names each of a city's copied lines that is WeForge's and
    differs from the installed template's copy for its provider.
11. The factory ships the supervisor's unit, starting the supervisor through
    the account's login shell, and the account contract.
12. A machine module gives a named account the factory and applies the
    contract, and a VM check proves both copies of the template under it.
13. `weforge-pin` switches the account's profile to the target revision
    after checking a scratch copy of every registered city, only at a seam,
    and retires clean close's pin-specific half.
14. `weforge-pin --rollback` undoes a switch under the same seam, the
    route audit and `pin-level` read the factory's revision, and the
    capacity route's proof reads its pins from the factory.
15. The Mayor's fragment says how a seam is made for a switch, and the
    pack's text describes the factory as it is.
16. The README carries the account's install steps, `docs/delivery.md` and
    the roadmap describe the factory's delivery, and two records state the
    decisions.

#### Task 1.1: Gas City, `bd` and Dolt pinned once in the flake

**Covers:** 1

**Files:**
- Create: `nix/gascity.nix`, `nix/gascity-7497.patch`
- Modify: `nix/beads.nix`, `flake.nix`, `tests/pack.rs` if it pins the flake's text

**Brief:**

Move Gas City's build into this repository unchanged (the spec's "What the
definition holds"; Decisions "The repository's layout"). `nix/gascity.nix`
is pentaxis93-nix-config's `modules/gascity/packages.nix` as it stands
(read it at `~/src/pentaxis93-nix-config/modules/gascity/packages.nix`):
Go 1.26.10 by URL and hash, `fetchFromGitHub` of `v1.5.1` with its hash,
`gascity-7497.patch` (copied byte for byte), the vendor hash, `CGO_ENABLED=0`,
the release's ldflags and its `checkPhase`, `version = "1.5.1+7497"`,
exposing `gc` and the source as `src` for Task 1.4. `nix/beads.nix` keeps
its `bd` and `dolt` as they are and takes the comment of nix-config's
`modules/beads/packages.nix`, so that the two pins are one. `flake.nix`
imports both, exposes `packages.x86_64-linux.gc-unwrapped`, `bd` and `dolt`,
and adds `checks.x86_64-linux.pins`: in a `runCommand` with `HOME` under
`$TMPDIR`, `gc version` is exactly `1.5.1+7497`, `bd version` begins `bd
version 1.3.2 ` and `dolt version` begins `dolt version 2.6.2`, as
nix-config's `beads-pins` and `gascity-pins` checks have it. Write the pins
by system (`system = "x86_64-linux"` in one place, every per-system
attribute keyed by it) so that a second system is added pins.

Verify: `nix build .#gc-unwrapped .#bd .#dolt` and `nix build
.#checks.x86_64-linux.pins`.

Commit: subject `Pin Gas City with its patch, bd and Dolt once in the flake`.

- [ ] **Step 1: write the check**; expected: fails to evaluate.
- [ ] **Step 2: move the expressions and wire the outputs.**
- [ ] **Step 3: build the parts and the check**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.2: the tools, the harnesses and the wrappers

**Covers:** 2

**Files:**
- Create: `nix/tools.nix`
- Modify: `flake.nix`, `flake.lock`, `src/forge.rs` (the fallback directories), `tests/forge.rs`

**Brief:**

Everything a city's sessions and checks call by name, pinned once, and the
wrappers (the spec's "How `gc` is shipped" and "What is on a session's
`PATH`"; Decisions "The wrappers"). Inputs: `llm-agents` (`github:numtide/llm-agents.nix`,
locked; `inputs.nixpkgs.follows` only if its own README allows it, else
not). `nix/tools.nix` returns: `gc` (the Task 1.1 build wrapped with
`makeWrapper` as Decisions "The wrappers" says, and answering `gc version`
and `gc --version` with upstream's output then `weforge-factory <version>
<revision>`, the two values passed in by Task 1.3, until then `0.1.0` and
`self.rev or "unknown"`); `bd` and `dolt` wrapped with the three opt-outs;
`claude` (llm-agents' `claude-code`) wrapped with `DISABLE_AUTOUPDATER=1`;
`codex` wrapped with the update check off as the Decisions say, the means
read from the pinned Codex's own help or documentation and named in the
expression's comment; `gh`, `radicle-node` (which provides `rad`,
`radicle-node` and `git-remote-rad`), `git`, `jq` and `tmux` from nixpkgs;
`python` (`python3.withPackages (p: [ p.pyyaml ])`), not for `bin/`. Expose
each as `packages.x86_64-linux.<name>`. Extend `checks.x86_64-linux.pins`:
`claude --version` and `codex --version` print the llm-agents versions the
lock fixes, read from the packages' `version` attributes; the wrapped `gc
version`'s first line is `1.5.1+7497` and its second `weforge-factory `
then the version and the revision; under the wrapped `bd`, `bd metrics`
reads `OFF`; `gc`'s environment, printed by a wrapped `gc` stand-in built
the same way (`env` in place of the binary), holds the unit's name and the
user scope and ends `PATH` with util-linux, procps and lsof.

`src/forge.rs`: the fallback search directories for `rad` gain
`<home>/.local/state/nix/profiles/weforge-factory/bin` first, after
`WEFORGE_NIX_PROFILE_BINS` as now; test in `tests/forge.rs`,
`the_factory_profile_is_searched_first`.

Verify: `nix build .#gc .#bd .#dolt .#claude .#codex .#gh .#radicle-node
.#checks.x86_64-linux.pins`, `cargo test --test forge`.

Commit: subject `Pin the harnesses and the tools they call, and wrap gc, bd, Dolt and the harnesses`.

- [ ] **Step 1: write the checks and the test**; expected: fail.
- [ ] **Step 2: write `nix/tools.nix`, the inputs and the fallback.**
- [ ] **Step 3: build and test**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.3: one version, read from `Cargo.toml`

**Covers:** 3

**Files:**
- Modify: `flake.nix`, `nix/tools.nix`, `src/version.rs`, `tests/version.rs`, `tests/pack.rs`

**Brief:**

The definition's one version (the spec's "One version"; Decisions "The
version"). `flake.nix` reads `version` from the root `Cargo.toml` and uses
it for the programs' derivation, the wrapped `gc`'s line and Task 1.11's
`release.toml`; no other `version = "0.1.0"` remains in the flake.
`src/version.rs`, as clean close made it, gains `pub const VERSION: &str =
env!("CARGO_PKG_VERSION")` and its `line(program)` prints `<program>
<commit> <version>`; each clap binary's `version` is `<commit> <version>`, so
clap prints the same. Update `tests/version.rs`: `every_program_prints_its_name_a_commit_and_the_version`
(one line, the name, 40 hex or `unknown`, then `CARGO_PKG_VERSION`); in
`tests/pack.rs`, `the_flake_reads_the_version_from_cargo_toml` (the flake's
text holds `builtins.fromTOML (builtins.readFile ./Cargo.toml)` and no
literal version for the package).

Verify: `cargo test --test version --test pack`; `nix build .#weforge-method`
and `result/bin/weforge-forge --version`.

Commit: subject `Read the definition's one version from the root Cargo.toml and print it beside each program's commit`.

- [ ] **Step 1: change the tests**; expected: fail.
- [ ] **Step 2: write the flake's read and the version line.**
- [ ] **Step 3: test and build**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.4: the packs as an output, with Python bound

**Covers:** 4

**Files:**
- Create: `nix/packs.nix`
- Modify: `flake.nix`, `flake.lock`, `tests/upstream.rs`, `docs/delivery.md` (the pin bump's paragraph on upstream's copies)

**Brief:**

Every pack a city imports, as directories of one store path (the spec's
"The flake", as revised; Decisions "The packs"). Input `gascity-packs`:
`github:gastownhall/gascity-packs/0b0d96250f661a1e4f22bd9c89227dcbe58e4adc`,
`flake = false`. `nix/packs.nix` builds `packs` with the six directories of
Decisions "The installed factory", the copies and the rewrite of `python3`
the Decisions name, and exposes it as `packages.x86_64-linux.packs`. Add
`checks.x86_64-linux.python-bound`: (a) no file under `packs/` holds
`python3` as a command word outside a comment, by the Decisions' pattern; (b)
in a `runCommand` whose `PATH` is coreutils, `gc`, `bd` and `jq` alone,
`packs/gascity/assets/scripts/validate_build_artifact.py --schema
gc.build.requirements.v1 --path <this plan's part 1 requirements.md>` exits
0, run as its first line has it, and `build-artifact-valid.sh`'s Python
reads its JSON. `tests/upstream.rs` compares the recorded copies with the
`gascity-packs` input's files where it compared them with a pack cache:
read its current source, and point it at `GASCITY_PACKS_SRC`, which the
flake's `programs` check sets to the input's path and a developer sets to
a checkout; a test that finds the variable unset says so and is skipped.
`docs/delivery.md`'s paragraph on a pin bump of gascity-packs names the
flake input.

Verify: `nix build .#packs .#checks.x86_64-linux.python-bound`, `cargo test
--test upstream`.

Commit: subject `Ship every pack a city imports as a directory of the factory, with Python bound in upstream's copies`.

- [ ] **Step 1: write the check and change the test**; expected: fail.
- [ ] **Step 2: write `nix/packs.nix` and the input.**
- [ ] **Step 3: build, check and test**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.5: the settings file and its example

**Covers:** 5

**Files:**
- Create: `src/settings.rs`, `factory/weforge.example.toml`, `tests/settings.rs`
- Modify: `src/lib.rs`, `src/watchdog.rs`, `src/channel/` (where it reads its ping), `src/wake.rs`, `src/bridge.rs`, `tests/watchdog.rs`, `tests/wake.rs`, `tests/bridge.rs`, `tests/channel_send.rs` as each needs

**Brief:**

The pack's optional integrations read from the city's own file, so that the
`[orders]` table is the definition's (the spec's "The settings file";
Decisions "The settings file"). `src/settings.rs`: `Settings` with the
fields the Decisions list, `load(city)` with `toml`, and for each program a
`resolve` that takes the environment variable first (`WEFORGE_WATCHDOG_CITY_PING`,
`WEFORGE_CHANNEL_ESCALATION_PING`, `WEFORGE_WAKE_QUIET`,
`WEFORGE_WAKE_CHECKS_KEY`, `WEFORGE_BRIDGE_PUSH`) and the file second. The
city is the one each program already resolves (`GC_CITY_PATH` or `--city`).
Each program, where it reads its variable today, reads `resolve`; with
neither set it does what it does today with the variable unset, and the
watchdog and the wake print no failure for an integration that is not set.
`factory/weforge.example.toml`: every table and key, commented out, with
placeholder values (`/path/to/...`) and a sentence each on what it turns on;
its first lines say it is the installed version's example, reached through
the `factory` link, and is copied to `weforge.toml` at the city's root to be
used. Task 1.11 installs it.

Tests in `tests/settings.rs`: `an_absent_file_sets_nothing`;
`the_variable_wins_over_the_file`; `an_invalid_file_is_an_error_named`;
`the_example_parses_and_sets_nothing` (the example, every line commented,
loads as absent); and in each program's tests one test that the file alone
turns its integration on and one that neither leaves it off with no
failure reported.

Verify: `cargo test --test settings --test watchdog --test wake --test bridge --test channel_send`.

Commit: subject `Read the pack's optional integrations from the city's weforge.toml, and ship its example`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write `src/settings.rs`, the programs' reads and the example.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.6: one state directory for each city

**Covers:** 6

**Files:**
- Create: `src/state.rs`, `tests/state.rs`
- Modify: `src/lib.rs`, `src/watchdog.rs`, `src/wake.rs`, `tests/watchdog.rs`, `tests/wake.rs`

**Brief:**

The programs' state survives every switch (the spec's "The programs'
state"; the finding that the pack's state directory moves at every pin
move, taken whole; Decisions "The programs' state"). `src/state.rs`:
`city_dir(city, env)` as the Decisions give it, made with
`create_dir_all`; `carry(dir, name, env)`: when `<dir>/<name>` is absent and
`$GC_PACK_STATE_DIR/<name>` exists, copy it there once. The watchdog and the
wake keep their files under `city_dir`, calling `carry` first, and no
longer refuse when `GC_PACK_STATE_DIR` is unset. Tests:
`the_directory_is_named_by_the_workspace_and_the_real_path` (two links to
one city give one directory); `xdg_state_home_is_honoured`;
`old_state_is_carried_once_and_then_left`; and in the two programs' tests,
that their state is read back from the new place after `GC_PACK_STATE_DIR`
changes, which is what a pin move did.

Verify: `cargo test --test state --test watchdog --test wake`.

Commit: subject `Keep the watchdog's and the wake's state in one directory for each city, carried once from the pack's`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write `src/state.rs` and the two programs' change.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.7: the Mayor in the pack, its prompt and its channel

**Covers:** 7

**Files:**
- Create: `agents/mayor/agent.toml`, `agents/mayor/prompt.template.md`, `agents/mayor/mcp/weforge-channel.toml`, `methodologies/superpowers/template-fragments/weforge-methodology.template.md`, `tests/mayor.rs`
- Modify: `src/channel/` (the ping from the settings file, if Task 1.5 left it), `tests/fragment.rs` if it pins the fragment's caller

**Brief:**

The Mayor arrives from the definition (the spec's "The Mayor's prompt" and
"The Mayor's channel", as revised; Decisions "The Mayor"). Copy the city's
prompt from `~/cities/weforge/agents/mayor/prompt.template.md` at the build,
remove every WeForge-city fact (Babbie, metal-1, compute-1, the workstations,
`/var/home/...` and `/var/mnt/...` paths, the four rigs by name, the
repository IDs that are the city's), and write the section on the city from
Gas City's data and commands as the Decisions say, so that the same prompt
serves any city; keep Gas City's `mayor-slash-note` blocks and the
`weforge-method-mayor` fragment's call as they are. The Superpowers
integration's `weforge-methodology` fragment says the methodology's
continuation formula is `superpowers-build-from-convoy` in the sentence the
city's prompt uses today. `agent.toml` and the channel's file as the
Decisions give them.

Tests in `tests/mayor.rs`: `the_mayor_is_city_scoped_in_its_own_directory`;
`the_prompt_names_no_city_s_facts` (no host, path, rig name or repository
ID of WeForge's city); `the_prompt_takes_the_city_from_gas_city` (it holds
`.CityRoot`, `.IssuePrefix`, `gc rig list` and both `templateFirst` calls);
`the_channel_is_the_mayor_s_and_carries_no_secret_path` (the file parses,
`name` matches its stem, no `env`); `the_methodology_line_is_the_integration_s`.
Task 1.12's VM check renders the prompt with `gc prime` and reads the
projection.

Verify: `cargo test --test mayor --test fragment --test links`.

Commit: subject `Give the WeForge pack the Mayor's agent, its prompt and its channel, in a directory of its own`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the agent, the prompt, the channel and the fragment.**
- [ ] **Step 3: test**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.8: WeForge's defaults and the template's two copies

**Covers:** 8

**Files:**
- Create: `factory/template/{city.toml,pack.toml,overrides.toml,routes.toml,capacity.toml,.gitignore}`, `factory/providers/{claude,codex}.toml`, `factory/defaults/{city,claude,codex}.toml`, `nix/template.nix`, `tests/template.rs`
- Modify: `flake.nix`

**Brief:**

The template and the defaults (the spec's "The template and the city", as
revised; Decisions "The template", "WeForge's defaults", "Making a city").
Write the files as the Decisions give them, the defaults' values and
comments taken from `~/cities/weforge/city.toml` at the build, provider
lines only in `factory/providers/` and `factory/defaults/<provider>.toml`.
`routes.toml` and `capacity.toml` are city capacity's forms with one
provider's rows; read `src/capacity/table.rs` and `src/capacity/routes.rs`
for them. `nix/template.nix` composes `template/claude` and
`template/codex`, each `factory/template/` with its provider's lines put
in, and exposes `packages.x86_64-linux.template` and the defaults as
`defaults`. Add `checks.x86_64-linux.template`: for each copy, in a
`runCommand` with the Global Constraints' environment and a Dolt identity,
make a stand-in factory directory linking `packs`, `template` and
`defaults`, then `mkdir city && ln -s <factory> city/factory && gc init
--from city/factory/template/<p> --skip-provider-readiness --no-start
city`, then `gc --city city lint city` and `gc --city city import check`
(`0 remote import(s)`), and `packs.lock` holds no entry; `gc init` with no
link fails; `gc --city city config show` holds the named session `mayor`,
the `[orders]` table and no `[[agent]]` the city wrote; and a `[session]`
set in `overrides.toml` wins over the defaults' while one in `city.toml`
does not (Review Focus 1, 2). Stop any store process the check started
before it ends.

Tests in `tests/template.rs`: `the_copies_differ_only_in_the_provider_s_lines`;
`city_toml_holds_no_orders_session_or_patch`; `every_import_is_a_path_with_no_version`;
`the_gitignore_names_the_link_the_lock_and_the_projections`;
`the_overrides_file_says_where_an_override_goes`.

Verify: `cargo test --test template`, `nix build .#checks.x86_64-linux.template`.

Commit: subject `Add WeForge's defaults and the template a city is made from, in a Claude and a Codex copy`.

- [ ] **Step 1: write the tests and the check**; expected: fail.
- [ ] **Step 2: write the template, the defaults and `nix/template.nix`.**
- [ ] **Step 3: test and check**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.9: what the template is free of

**Covers:** 9

**Files:**
- Create: `tests/template_free.rs`
- Modify: whatever the test finds in the pack's text: at least `template-fragments/weforge-method-mayor.template.md` (its sentence on the ping files under `/run/secrets/pings/`)

**Brief:**

The city upgrade's one-path test is the model (the spec's "How the
template stays free of each thing"; Decisions "The test of what the
template is free of"). Write the test over the Decisions' files with the
Decisions' patterns, each failure naming the file, the line and the pattern.
Run it on the tree and fix each line it finds in the pack's text in its own
voice, as what the pack does now: the fragment's ping files become "the
files the city's settings file names"; a provider named where any harness is
meant becomes the general word; where a name is right (a harness's own
directory or flag), add it to the test's allow list with its reason. Change
no record under `docs/`.

Verify: `cargo test --test template_free --test fragment --test skills --test publish`.

Commit: subject `Test that the template, the defaults and the pack's text name no path, host, secret's path, forge or provider`.

- [ ] **Step 1: write the test**; expected: fail, naming the lines.
- [ ] **Step 2: fix the text and write the allow list.**
- [ ] **Step 3: test**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.10: the doctor check of the copied remainder

**Covers:** 10

**Files:**
- Create: `doctor/factory-remainder/{doctor.toml,run.sh,help.md}`, and the check's reader as a mode of an existing program or `src/remainder.rs` with `src/bin/remainder.rs` (`weforge-remainder`) if no program fits
- Modify: `tests/doctor.rs`, `README.md` and `docs/delivery.md` (the program list, if a program is added), `Cargo.toml` if so

**Brief:**

The city's copied lines that are WeForge's are named when they differ from
the installed template (the spec's "Whatever Gas City cannot layer";
Decisions "The remainder check"). The reader takes the city's path, reads
`city.toml`'s workspace provider, and compares the Decisions' lines with
`<city>/factory/template/<provider>/`'s, by TOML value, not text. `run.sh`
in `doctor/formulas-win/run.sh`'s manner: exit 1 with the first line the
count and one line per difference (`differs: <file> <key>: <city's> is not
<template's>`), 0 otherwise; with no `factory` link, exit 1 naming it.
`doctor.toml`'s description: `The city's copied lines that are WeForge's
match the installed template`.

Tests in `tests/doctor.rs`'s manner: `a_city_made_from_the_template_passes`;
`a_changed_import_source_is_named`; `a_rig_an_override_and_a_second_provider_s_rows_are_never_named`;
`the_codex_copy_is_read_for_a_codex_city`; `no_link_is_named`.

Verify: `cargo test --test doctor`.

Commit: subject `Add the factory-remainder check, which names a city's copied lines that differ from the installed template`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the reader and the check.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.11: the supervisor's unit, the account contract and the factory

**Covers:** 11

**Files:**
- Create: `factory/weforge-factory.service.in`, `factory/manifest.toml`, `nix/factory.nix`, `tests/factory.rs`
- Modify: `flake.nix`

**Brief:**

The one environment an account installs (the spec's "The flake", "The
supervisor's unit", "The account contract"; Decisions "The installed
factory", "The unit", "The account contract", "The version"). The unit's
text with its `ExecStart` and settings as the Decisions give them, the
store path of `sh` substituted at build. The manifest's entries as the
Decisions list them. `nix/factory.nix` builds `factory`: `bin/` (Task 1.2's
tools and the programs, by `symlinkJoin`, with no Python), `packs/`,
`template/`, `defaults/`, `weforge.example.toml`, `share/weforge-factory/manifest.toml`,
`share/weforge-factory/release.toml` and `share/systemd/user/weforge-factory.service`.
Expose it as `packages.x86_64-linux.factory` and `default`, keeping
`weforge-method` as the programs' package. Add `checks.x86_64-linux.factory`:
the layout is the Decisions'; `bin/` holds no `python3`, `python`, `node`,
`cargo` or `go`; `release.toml`'s version is `Cargo.toml`'s; the unit file
parses with `systemd-analyze verify --user` where the sandbox allows it and
otherwise holds each setting by text; the unit's name does not begin
`gascity-supervisor`.

Tests in `tests/factory.rs`: `the_unit_starts_the_supervisor_through_the_login_shell`;
`the_unit_keeps_babbie_s_settings` (each of the Decisions' settings);
`the_manifest_lists_every_entry_and_how_it_is_removed`;
`the_manifest_says_what_the_harnesses_keep`.

Verify: `cargo test --test factory`, `nix build .#factory .#checks.x86_64-linux.factory`.

Commit: subject `Build the factory as one environment, with the supervisor's unit and the account contract`.

- [ ] **Step 1: write the tests and the check**; expected: fail.
- [ ] **Step 2: write the unit, the manifest and `nix/factory.nix`.**
- [ ] **Step 3: test and build**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.12: the machine module and the VM check

**Covers:** 12

**Files:**
- Create: `nix/module.nix`, `nix/checks/account.nix`
- Modify: `flake.nix`

**Brief:**

The machine module, thin, and the check that proves the account's form
(the spec's "The checks", fourth item; Decisions "The machine module").
`nixosModules.default` as the Decisions give it. `checks.x86_64-linux.account`,
a `nixosTest` of one machine with one account `adopter` given the factory by
the module: the profile is at its path with one generation; the unit is
active under its own name and `~/.config/systemd/user/` holds no unit `gc`
wrote; `gc supervisor status` answers; for each copy, a city is made as
Decisions "Making a city" says, under a Dolt identity, with `gc init
--skip-provider-readiness`, and registered; `gc doctor --check
weforge-method:factory-remainder` passes and `gc --city <city> lint <city>`
passes; `gc prime mayor` renders the Mayor's prompt with the city's path in
it; `gc mcp list --agent mayor` names `<city>/.gc/agents/mayor/` and the
channel, and no `.mcp.json` at the city's root holds a server (Review Focus
8); after `systemctl --user restart weforge-factory.service` a session
started anew finds `gc` in the factory's `bin` (`gc session new` of a
stand-in provider whose command prints `command -v gc` into a file; Review
Focus 4); and the account holds what the manifest lists and nothing else
under its home but the cities, compared by listing (`find ~ -maxdepth 3`)
against the manifest's paths. The harnesses are never logged in; the
provider's readiness is skipped. Allow the check its time: give it
`meta.timeout` of 3600 and run it detached.

Verify: `nix build .#checks.x86_64-linux.account`, detached, with its log
under `/var/mnt/scratch/factory-definition/`.

Commit: subject `Add the machine module and the check that an account given the factory makes a city from each copy of the template`.

- [ ] **Step 1: write the module and the check**; expected: the check fails before the module applies the contract.
- [ ] **Step 2: complete the module.**
- [ ] **Step 3: run the check**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.13: `weforge-pin` re-aimed: the switch

**Covers:** 13

**Files:**
- Modify: `src/pin.rs`, `src/bin/pin.rs`, `commands/pin/help.md`, `tests/pin.rs`, `tests/order.rs` if the order's text changes

**Brief:**

The pin becomes the installed revision of the factory, and one program
switches it for the account (the spec's "The upgrade, the pin and a
release"; Decisions "The pin, re-aimed" steps 1 to 9 and "Clean close's
interim pin"). Rewrite the run as the Decisions' steps. Remove: the three
commits and their comparison, `PROGRAM_PATHS`, the import checkout's
fast-forward, the rewrite of `version` lines, the commit, proposal and merge
in the city, `pin.json`'s resumption of those, and every test of them. Keep
and re-aim: the scratch copy, its cleaned environment, its rigs bound to
empty directories and its processes stopped; the waiting task, now with the
cases `build`, `seam` and `check-failed`; the failed-check task and its
hold; the mail as `controller` with its dedup key; the route audit. Every
outside call (`nix`, `nix-env`, `systemctl`, `flock`, `git`, `gc`) goes
through the process seam the tests fill with the double. A switch restarts
the unit only when the wrapped `gc`'s store path changed (read with
`readlink -f <profile>/bin/gc` before and `<path>/bin/gc` after); the run
is a child of the supervisor, which the unit's `KillMode=process` leaves
running across the restart, and it then waits for `gc supervisor status`
and soft-reloads each city. `commands/pin/help.md` describes the run,
`--target`, `--rollback` and `--check`.

Tests in `tests/pin.rs`, with a temporary profile directory, a stand-in
`cities.toml` of two cities and the double: `no_target_is_level`;
`a_target_equal_to_the_installed_revision_is_level`;
`a_new_target_is_built_checked_in_each_city_and_switched_once` (calls in the
steps' order; one `nix-env --set`; one soft reload per city);
`a_failed_build_waits_with_one_task_and_one_mail`;
`a_build_in_flight_in_any_city_waits` and `a_hand_or_the_mayor_does_not_hold_the_switch`
(Review Focus 5); `a_failed_check_in_either_city_switches_nothing` (Review
Focus 6); `a_held_target_is_not_tried_again_while_its_task_is_open`;
`the_lock_is_the_account_s` (a second run while one holds it prints
`busy:`); `a_changed_gc_restarts_the_unit_and_an_unchanged_one_does_not`
(Review Focus 7); `older_generations_are_deleted_and_two_kept`;
`a_moved_target_rewrites_the_waiting_task_and_mails_nothing`;
`a_switch_closes_the_waiting_task`.

Verify: `cargo test --test pin --test order`.

Commit: subject `Re-aim weforge-pin at the factory's profile: check every registered city, then switch once at a seam`.

- [ ] **Step 1: rewrite the tests**; expected: fail.
- [ ] **Step 2: rewrite the run.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.14: the rollback, the route audit and `pin-level`, and capacity's pins

**Covers:** 14

**Files:**
- Modify: `src/pin.rs`, `doctor/pin-level/{run.sh,help.md}`, `src/capacity/routes.rs`, `tests/pin.rs`, `tests/doctor.rs`, `tests/capacity_route.rs`

**Brief:**

The rest of the pin's surface, and the one program that read the old pin
(Decisions "The pin, re-aimed": `--rollback`, step 6 and `--check`).
`--rollback` as the Decisions say. The route audit by step 6, its paths
read in the run's own bare cache, never the rig's checkout. `--check` and
`doctor/pin-level/run.sh` read the installed revision against the target.
`src/capacity/routes.rs`'s `pins` reads `pack.toml`'s import `version`s,
which a city made from the template no longer has: it reads the factory's
`release.toml` through the city's `factory` link (`revision` as
weforge-method's pin, `gascity_packs` as gascity-packs'), and falls back to
the old reading for a city with no link, so that today's city keeps its
proof records until the cutover.

Tests: `rollback_waits_for_the_seam_then_rolls_back_and_reloads`;
`a_route_change_opens_one_audit_in_each_city_before_the_switch` and
`a_documents_only_change_opens_none`; `a_moved_gascity_packs_input_is_a_route_change`;
`the_check_reads_the_installed_revision_against_the_target`; in
`tests/capacity_route.rs`, `the_pins_are_read_from_the_factory_through_the_link`
and `a_city_with_no_link_reads_pack_toml_as_before`.

Verify: `cargo test --test pin --test doctor --test capacity_route`.

Commit: subject `Add the pin's rollback, read the route audit and pin-level from the factory's revision, and read capacity's pins through the link`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the rollback, the audit's read, the check and capacity's read.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.15: the fragment's seam and the factory in the pack's words

**Covers:** 15

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`, `tests/fragment.rs`, `agents/hand/prompt.template.md` and `commands/*/help.md` where they describe the pin or the pack's delivery

**Brief:**

The Mayor makes the seam a switch needs (the spec's "A build in flight";
the passage the Mayor settled). Add to the fragment, where it speaks of the
pin's order, in its voice: the `pin` order switches the account's factory
to the head of the branch the city's settings file follows, only when no
dispatched build is in flight in any registered city; a waiting task with
the case `seam` says a switch waits, for which revision and since when;
the Mayor judges how soon it matters, a routine merge waiting for a natural
seam or riding with the next, a fix the city needs worth making one; to
make one it pauses lifting: it slings no next part and starts no new line's
build in any rig, recording the hold on each line it holds with the pin as
its reason, as city capacity's hold is recorded; a running build is never
stopped for it; once the order switches, or the Mayor runs `gc
weforge-method pin` itself, it lifts the holds; after a switch an open
session has the new text of what it already had and gets the new prompt and
new skills at its next start; a switch that breaks a city is undone with
`gc weforge-method pin --rollback`, which waits for the same seam. Remove
every sentence that says the pin moves by a version in `pack.toml` or a
commit to the city's `main`. Tests in `tests/fragment.rs`:
`the_fragment_makes_a_seam_for_the_switch` (each phrase above);
`the_fragment_no_longer_moves_a_version_pin`.

Verify: `cargo test --test fragment --test hand --test template_free`.

Commit: subject `Tell the Mayor how to make a seam for the factory's switch, and describe the pin as it is`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: edit the fragment and the text.**
- [ ] **Step 3: test**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.16: the README, the delivery document, the roadmap and the records

**Covers:** 16

**Files:**
- Create: two records in `docs/adr/`
- Modify: `README.md`, `docs/delivery.md`, `docs/roadmap.md`, `AGENTS.md` (its description of the repository), `docs/adr/0019-the-weforge-pack-is-the-method-in-the-city.md`, clean close's pin record

**Brief:**

The documents say how the factory reaches a machine (the spec's Babbie's
move, step 2, and "The records"; ADR 0025 of weforge-commons' consequences).
The README says what the repository is now, the factory's one definition,
and carries the account's install steps by hand, which the light install
automates later: the Dolt identity; `nix build` of `factory` from a
revision of the repository by its HTTPS address on WeForge's seed (named as
a placeholder `<the factory's address>` beside the Radicle ID, since the
address an adopter is given is the installer's); `nix-env --profile
~/.local/state/nix/profiles/weforge-factory --set <path>`; `systemctl
--user link <profile>/share/systemd/user/weforge-factory.service`, `enable`
and `start`; lingering; the shell's `PATH`; making a city as the Decisions
say; the settings file from the example; the metrics' default off and how to
turn them on; upgrading with `gc weforge-method pin --target <revision>`
and rolling back with `--rollback`; the manifest as the uninstall's list.
It claims only what the checks run: x86-64 Linux, and a city on either
provider's copy made and checked, with no claim that a change is delivered
on Codex alone. `docs/delivery.md` is rewritten as the factory's delivery:
a merge to `main` reaches Babbie by the `pin` order, the switch and its
seam, the rollback, what restarts Babbie and what no longer does, the
program list (every installed program, as `tests/pack.rs` requires), and
its verification. The roadmap's current capabilities gain the factory, the
template and the switch. `AGENTS.md`'s first paragraph names the definition.
The two records of Decisions "The records", each amending as it says.

Verify: `cargo test --test links --test pack`, then `nix flake check`
detached with its log under `/var/mnt/scratch/factory-definition/`.

Commit: subject `Describe the factory, its install and its delivery, and record that the pack is installed with the factory and a city's integrations are its own`.

- [ ] **Step 1: write the documents and the records.**
- [ ] **Step 2: run the tests and `nix flake check`**; expected: pass.
- [ ] **Step 3: commit.**

### Part 2: Babbie, the install beside and the scratch cities

On Babbie, in the operator's account. The Mayor, with a hand it starts
with `gc weforge-method hand city factory-definition-babbie --repo
~/src/weforge-method`, once part 1 has merged. Nothing of the running city
changes. Done when the factory is installed beside the system's tools, a
scratch city on each provider alone came up and was removed, and the
account holds what the manifest lists.

#### Task 2.1: the install beside

By the README's steps, without the unit's `enable` and `start` and without
the `PATH` line: `nix build` of `factory` at part 1's merged commit, from
the seed's HTTPS address; `nix-env --profile
~/.local/state/nix/profiles/weforge-factory --set <path>`; `systemctl
--user link` of the unit, which stays inactive. Read: the profile has one
generation; `<profile>/bin/gc version` prints `1.5.1+7497` and the
factory's line with part 1's commit; `command -v gc` in a new login shell
is still the system's; `systemctl --user is-active gascity.service` is
`active`. Record each on the part, as the steps that the light install
starts from.

#### Task 2.2: the store's two collections keep the generations

Read Babbie's two collections, the weekly one and the one past half the
store's volume (weforge-infra's `os/guest/babbie` and nix-config's `nix.gc`
settings), and confirm each leaves both the current and the previous
generation of a profile under `~/.local/state/nix/profiles/`: the profile's
generations are roots (`nix-store --gc --print-roots | grep
weforge-factory`), and neither collection deletes generations of a profile
outside `/nix/var/nix/profiles` (read the commands they run). Make a second
generation of the same path to see two, then delete it. Record what was
read; if either collection would delete the previous generation, stop and
report to the Mayor, since the rollback rests on it.

#### Task 2.3: a scratch city on each provider alone

For each of Claude and Codex: under a Gas City home of its own,
`/var/mnt/scratch/factory-definition/babbie/<provider>/gchome` with
`supervisor.toml` setting a free port, and its own `XDG_RUNTIME_DIR`,
`TMUX_TMPDIR` and `TMPDIR` there, the real `HOME` so that the harness's
login is the operator's: make the city by Decisions "Making a city" from
that provider's copy, with `--no-start`; write its entry into that home's
`cities.toml` by hand (`[[cities]]`, `path`, `name`), never with `gc
register`, which tries to start a platform supervisor and with the real
`HOME` would drive the account's units; then start `<profile>/bin/gc
supervisor run` in the foreground through the account's login shell,
detached, with that home. Read: the Mayor's session starts, on that provider, in
`.gc/agents/mayor`; it answers a mail sent to `mayor` (`gc mail send mayor
-s 'factory-definition scratch' -m 'Reply with the city path.'`, then `gc
session peek mayor`); its channel is projected for that harness; `gc
doctor` passes. Then stop the supervisor and the city's tmux server and
store processes, and remove the city and its home. Record each read; the
Mayor's answer quoted.

#### Task 2.4: the account as the manifest says

List the account's home against the manifest (`find ~ -maxdepth 3` before
Task 2.1 and after Task 2.3, compared), and record that what was added is
the manifest's entries and nothing else, or name what else.

### Part 3: weforge, the city: its files and the cutover

Repository weforge, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, the city at
`~/cities/weforge`, default branch `main`, branch `factory-definition`. The
Mayor's. Task 3.1's files are written by a hand the Mayor starts with `gc
weforge-method hand city factory-definition --repo ~/cities/weforge`, since
the Mayor writes no code; Tasks 3.2 to 3.5 are the Mayor's. After part 2.
Done when the city runs from the installed factory under its unit, its
repository holds no `packs.lock` and no hand-written `.mcp.json`, and the
first switch and proving run are recorded.

#### Task 3.1: the city's files as the template plus WeForge's choices

On the branch, made from the installed template's Claude copy, with
WeForge's choices put back: `city.toml` (the include list, the Claude
provider and Codex's beside it with their models, `[defaults.rig.imports]`
and the four rigs with `default_branch`, `prefix` where today's has one and
the four path imports `gc rig add` would write, with each `[[rigs.patches]]`
kept); `pack.toml` the template's, every import a path and no
`[[named_session]]`, which the defaults carry; `overrides.toml` (the roles on Codex at their efforts, the Mayor's
`args` for Remote Control on `weforge-method.mayor`, the dog's model, and
every other patch of today's `city.toml` that is not the defaults'); no
`[orders]`; `weforge.toml` (the watchdog's and the channel's ping files, the
Healthchecks key's file, the bridge's push scopes, the wake's quiet limit,
`[pin] follow` = the factory's seed address on `main`), from today's
`[orders]` overrides and `.mcp.json`; `capacity.toml` and `routes.toml` with
the Codex rows; `template-fragments/city-facts.template.md` defining
`city-facts`: Babbie, metal-1, compute-1, the workstations and the scratch
archive, from today's prompt and `city.toml`'s head comment; `.gitignore`
the template's; removed: `packs.lock`, `.mcp.json`, `agents/mayor/`. The
README's recreation steps, which Gas City 1.5.1 refuses (the finding of the
city's README), are replaced by making a city from the template as the
factory's README says, then these choices; `AGENTS.md` says the city is the
template plus WeForge's choices and where each lives. The hand commits,
pushes with `git push -o no-sync rad
refs/heads/factory-definition:refs/heads/factory-definition`, and mails the
Mayor.

#### Task 3.2: the resolved configuration, before and after

In two scratch copies of the city (clean close's form: a detached worktree
under `.gc/worktrees/`, rigs bound to empty directories, every `gc` call
with the cleaned environment), one at `main` and one at the branch with a
`factory` link to the profile: `gc --city <copy> config show` in each,
normalized (sorted tables, the copy's path replaced by `<city>`), and
`diff`. Equal but for the differences named in advance: the packs'
sources (every import's `source` and `version`); the settings that moved to
`weforge.toml` (the `env` of the orders' overrides); the Mayor's agent (its
qualified name, prompt path, `scope` and `work_dir`, and the named
session's `template`); and the channel's declaration. Any other difference
stops the part and is fixed on the branch. Then `gc --city <copy> prime
mayor` in each, and read that the new prompt holds the city's facts. Record
the diff on the part.

#### Task 3.3: the cutover, at a seam

The Mayor makes a seam as the fragment says: holds the next sling of every
line, waits until no workflow is open in any rig, and records the holds.
Then, in this order, recording each with its time: `gc session list` saved;
`ln -s ~/.local/state/nix/profiles/weforge-factory ~/cities/weforge/factory`,
which the new files' `.gitignore` names; `systemctl --user stop
gascity.service`, so that the old supervisor never loads the new files;
merge the branch by the Mayor's form for a hand's branch, which needs no
supervisor; `systemctl --user enable --now weforge-factory.service`; wait
for `gc supervisor status`; read the new
supervisor's `PATH` from `/proc/<its pid>/environ` and set it as the city's
tmux server's global `PATH` (`tmux -L weforge set-environment -g PATH
<it>`), so that a session started after the cutover has the factory's
tools; `systemctl --user mask gascity.service`; `gc --city ~/cities/weforge
reload --soft`. The way back, ready before the first step: `systemctl
--user stop weforge-factory.service && systemctl --user unmask
gascity.service && systemctl --user start gascity.service`, and the merge's
revert.

#### Task 3.4: the cutover read

`gc session list` names every session the saved list did, each with the
same process; `gc doctor` passes, with `weforge-method:factory-remainder`
and `weforge-method:pin-level`; `gc order list` names `pin`; a session
started after the cutover runs the factory's `gc` (`command -v gc` in it);
`weforge-pin --check` reads level; the Mayor's channel answers on its
escalation path. Then lift the holds. Record each on the part.

#### Task 3.5: the first switch and the proving run

The first merge to weforge-method's `main` after the cutover that changes
a program, whichever change carries it, is watched: the `pin` order builds
it, checks a scratch copy, opens the route audit where the route changed,
and switches at the next seam with no restart of Babbie, no workstation and
no hand; `weforge-forge --version` from the profile prints the merged
commit. The next dispatched part slung after that switch merges through the
loop with no hand between the sling and the part's close; it is the route
audit's proving run. Record both on the change's epic as the completion's
evidence.

### Part 4: pentaxis93-nix-config, the removals

Repository pentaxis93-nix-config, `rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`,
default branch `main`, branch `factory-definition-removals`. Not a rig: a
hand the Mayor starts with `gc weforge-method hand city
factory-definition-removals --repo ~/src/pentaxis93-nix-config`, after part
3. Done when the branch is merged by the repository's own procedure.

#### Task 4.1: the factory's modules leave

Remove `modules/beads.nix`, `modules/beads/`, `modules/gascity.nix`,
`modules/gascity/`, `modules/weforge-method.nix`, the `weforge-method`
input and its lock entry, the `beads-pins` and `gascity-pins` checks, and
the harness pins (`llm-agents`'s `claude-code` and `codex` in
`modules/terminal.nix`, with the input when nothing else uses it). Read
first which hosts take the harnesses from these pins: on Babbie the
factory's profile now supplies them; for any other host, record on the part
what it loses and leave that host's lines until the Mayor decides. Add the
factory's `bin` to the operator's `PATH` on Babbie
(`~/.local/state/nix/profiles/weforge-factory/bin`), the manifest's shell
entry, as the operator's own setting. The README and `AGENTS.md` say what
the repository now is: the operator's machines, with no part of the
factory. Run the repository's checks; propose and merge by its own
procedure; report the commit to the Mayor.

### Part 5: weforge-infra, the pool's input, the guest's check and the deploy

Repository weforge-infra, `rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`, default
branch `main`, rig `weforge-infra` (prefix `wi`), branch
`factory-definition`. A hand, after part 4. Done when Babbie runs part 4's
configuration.

#### Task 5.1: the pool's input and the guest's check

The compute pool takes `bd` and Dolt from the definition: a
`weforge-method` input (`git+https://seed.weforge.build/z2LuffJQq988nTwt4xePkdaD8kpYE.git?ref=main&rev=<part 1's or a later merged commit>`)
and its `packages.x86_64-linux.bd` and `dolt` in place of what the pool
takes today. The `pentaxis93-nix-config` input moves to part 4's commit.
The guest's check (`tests/run --check guest-babbie`) reads the new
arrangement: no `gascity.service` in the system, no Gas City, `bd` or pack
module, and the factory nowhere in the system's closure. Propose and merge
by the repository's procedure, the Mayor's form for a hand's branch.

#### Task 5.2: the deploy from a workstation

The deploy restarts Babbie, so it is the Mayor's proposal with a deadline
first, by the escalation's form; it may ride with any other deploy. Then
from Oreb or Mani, detached, `bin/deploy --skip-checks .#metal-1`, as
`docs/operations.md` describes. Verify on Babbie: the factory's unit came
up by itself at the boot and the old one is absent; `gc session list`
answers; `command -v gc` is the factory's; `systemctl --user unmask
gascity.service` removes the mask, now of no unit. This is the last restart
of Babbie the factory causes, and the change's deploy phase closes with it.

### Part 6: weforge-commons, the records

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, default
branch `main`, rig `weforge-commons` (prefix `wc`), branch
`factory-definition-records`. A hand, after part 5. Done when the records
are Accepted on `main`.

#### Task 6.1: the two records accepted, and their index

The records *WeForge's repositories are arranged by offer, and the factory
is one repository* and *The definition carries the packs and is installed
in an account, and a city holds only its owner's choices* become Accepted,
each renumbered to the next free numbers if city capacity's record merged
at one of theirs first, with every link to them in this repository brought
level. The second's Context sentence that a city may include files that
carry agents is corrected by the spike: a fragment carries named sessions,
patches and whole sections, and an agent arrives in a pack. ADRs 0017 and
0019 each gain one line under their Status naming the second record as the
one that carried out their consequences. The README's index lists both.
Run the repository's checks; propose and merge by the Mayor's form for a
hand's branch.

## What each part needs before the sling

| Part | On the rig's `main` before the sling | `artifact_root` the Mayor passes |
| --- | --- | --- |
| 1, weforge-method | this plan's branch merged: the spec as revised, this plan, `docs/superpowers/builds/factory-definition-factory/{requirements,implementation-plan,tasks}.md`, status `approved`; clean close's parts 1 and 5 merged | `docs/superpowers/builds/factory-definition-factory/` |

Part 1 is slung with the fragment as it stands at the sling. Its convoy
holds Tasks 1.1 to 1.16 in plan order; the Mayor makes it at the sling.

## The beads

The beads are made once the review's round is taken, from the plan as it
then stands: part 1 with its sixteen tasks in weforge-method's scope as an
epic labelled `factory-definition` and `member:weforge-method` at P1 with no
parent, each task a child with `--no-inherit-labels -l factory-definition
-p 1`, its description the task's brief with the Global Constraints and the
Decisions, chained by `bd dep add <later> <earlier>` in plan order; part 5
with its two tasks in weforge-infra's scope the same way, Task 5.2 also
labelled `deploy`; parts 2, 3, 4 and 6 in the city's scope as children of
the change's epic, labelled `factory-definition` and
`member:<repository>`, at P1, their tasks children chained in plan order.
Part 6's repository is a rig, so it may be made by `gc weforge-method
derive --part 6` instead, and slung or worked by a hand as the Mayor
chooses.

## What each part waits on

| Part | Waits on |
| --- | --- |
| Before 1 | the removal of the machine-wide hooks and plugin, delivered and verified |
| 1 | this plan merged; clean close's parts 1 and 5 merged |
| 2 | part 1 merged |
| 3 | part 2 done; a seam |
| 4 | part 3's cutover read |
| 5 | part 4 merged; the deploy on the Mayor's proposal passing |
| 6 | part 5's deploy verified |

## The spec's completion condition, mapped

| The spec's condition | Evidence |
| --- | --- |
| Babbie's city runs its tools, programs and packs from one installed revision, in the operator's account, and the city's repository holds no `packs.lock` | Task 3.4's reads; part 3's merge |
| The resolved configuration matched across the cutover but for the named differences, and the sessions running at the cutover survived | Task 3.2's diff; Task 3.4's session list |
| A merge to the factory's `main` that changes a program reached Babbie by the `pin` order alone | Task 3.5's first switch |
| A dispatched part then merged through the loop with no hand | Task 3.5's proving run |
| A scratch city came up on Claude alone and on Codex alone, its Mayor answered, and each was removed leaving the account as the manifest says | Tasks 2.3 and 2.4 |
| pentaxis93-nix-config holds no factory module, and weforge-infra pins the factory through nothing else | Parts 4 and 5 merged; Task 5.2's reads |
| The checks pass, and the two records are on weforge-commons' `main` | Part 1's preflight; Task 6.1 merged |

## Left to the builder

- The means by which the pinned Codex's update check is turned off, read
  from that Codex (Task 1.2).
- Whether the remainder check is a program of its own or a mode of one
  that exists (Task 1.10).
- Where `systemd-analyze verify` runs in the sandbox (Task 1.11).

## Left to the Mayor

- **The interim pin's wait.** From part 1's merge to the cutover the
  interim pin waits, since the factory's programs reach the city only then;
  a fix the city needs meanwhile goes by the old road (nix-config's input,
  weforge-infra's pin and a deploy), which stays until part 4.
- **The hand for the city's files** in part 3, since the Mayor writes no
  code; the cutover is the Mayor's.
- **The first switch and the proving run** depend on the next merge to
  weforge-method after the cutover and the next dispatched part (Task 3.5).
- **A host other than Babbie that loses its harnesses** in part 4.
- **The restart's proposal** for part 5's deploy, by the escalation's form.
- **The record numbers** in weforge-commons, renumbered in part 6 if city
  capacity's record merged first.
- **The light install's and the release's brainstorms** take what the spec's
  Left to the Mayor names, with the spike's two additions: the Dolt identity
  an account needs before its first city, and that order runs write into
  `$TMPDIR`.
