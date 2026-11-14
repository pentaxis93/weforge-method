# The definition: implementation plan

Date: 2026-11-13. Status: planned by its planning hand on 2026-11-13,
through one outside review's round (The review's round), for the Mayor's
approval. Slug: `factory-definition`. Home: weforge-method, which
this change makes the factory's repository. The first work beneath the
capability `one-command-install`, planned from the approved spec
`docs/superpowers/specs/2026-11-13-factory-definition-design.md` in this
repository, as revised on 2026-11-13 from this plan's spike.

> **For agentic workers:** parts 1 to 3 are weforge-method rig parts built by the
> dispatched path (`superpowers-build-from-convoy` over one convoy, slung by
> the Mayor) from the build inputs this plan commits. A task's brief is what
> its bead carries, with this plan's Global Constraints and Decisions, and
> nothing else of the plan is needed. Parts 4 to 8 are worked by hands and
> by the Mayor. Steps use checkbox (`- [ ]`) syntax.

**Goal:** WeForge's factory is one Nix flake in weforge-method with every
version exact, installed in an account as a Nix profile of its own; a city
is made from its template with Gas City's own command, on either provider
alone, and holds only its owner's choices; Babbie runs the factory from that
definition as an adopter would, and a merge to the factory's `main` reaches
Babbie by the `pin` order with no workstation, no restart of Babbie and no
hand.

**Architecture:** parts 1 to 3 build, in weforge-method, the flake's four
outputs: the factory (one environment), its parts, a machine module and the
checks. It pins Gas City, `bd`, Dolt, the harnesses and their tools once;
ships every pack a city imports as a directory, with Python bound in the
upstream copies; wraps `gc`, `bd`, Dolt and the harnesses; writes the
supervisor's unit, the account contract, WeForge's defaults, the Mayor's
agent with its channel, the template in a Claude and a Codex copy and the
example settings file; teaches the programs the settings file and one state
directory for each city; re-aims `weforge-pin` at the factory's profile; and
adds the checks, the documents and the records. Part 4 installs the factory
beside Babbie's tools and proves a scratch city on each provider alone.
Part 5 rewrites WeForge's city as the template plus its choices and cuts the
supervisor over at a seam. Parts 6 and 7 remove the factory from
pentaxis93-nix-config and the pin of it from weforge-infra, the last restart
of Babbie the factory causes. Part 8 accepts the two records in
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
- Until part 5's cutover the pack serves today's city, which imports it
  pinned through `packs.lock`. Every task keeps that city working: an
  environment variable an order's override sets still wins over the
  settings file; a program finding no settings file reads its environment as
  today; state kept where it was is carried to its new place once; nothing
  the city's `city.toml` names is renamed. The interim `weforge-pin` of
  clean close keeps running until the cutover (Decisions, "Clean close's
  interim pin").
- The template and the pack name no path under a home, no host, tailnet or
  secret's path, no forge and no provider outside the places Task 2.5 allows.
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
  `kvm` and `nixos-test`. Publish's preflight runs `nix flake check` in one
  step and detaches nothing, so no attribute of `checks` may run a VM or
  take more than a few minutes: the account check is a package, run
  detached by its task and by the Mayor (Task 3.2).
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
   no link it fails; both provider copies (Tasks 2.4, 3.2).
2. **A fragment that loses to the city's own.** A setting in the owner's
   `overrides.toml` wins over WeForge's defaults, and the same setting in
   `city.toml` does not; the template's comments say where an override goes
   (Task 2.4).
3. **Python by name.** No shipped file under `packs/` calls `python3` by
   name after the build's rewrite, and the gascity pack's gate runs with the
   definition's Python and PyYAML in a check whose `PATH` holds no Python
   (Task 1.4).
4. **A session's environment across a restart.** The unit's `ExecStart`
   runs the supervisor through the account's login shell; a session started
   after a restart of the unit, with the tmux server kept, finds the
   factory's `gc` (Tasks 3.1, 3.2; part 5's cutover sets the live tmux
   server's environment).
5. **A switch with a build in flight.** An open workflow in any rig of any
   registered city makes the run wait and record the wait; a hand's session
   or the Mayor's does not (Task 3.3).
6. **Two cities, one switch.** With two registered cities, one run checks a
   scratch copy of each and switches once, under one lock; a failed check in
   either switches nothing (Task 3.3).
7. **The supervisor restarted by its own order.** Gas City kills an
   order's process group about two seconds after its supervisor begins to
   stop, so the run does everything first (reloads, the task's close, its
   line) and schedules the restart outside itself as its last act, only
   when the unwrapped Gas City or the unit changed; a level run closes a
   waiting task a killed run left (Tasks 3.3, 3.2).
8. **The channel is the Mayor's alone.** In the template city the channel is
   projected into `.gc/agents/mayor/` and nowhere else, no `.mcp.json` is
   written at the city's root with a server in it, and the channel offers
   `escalate` to the Mayor under its new template (Tasks 2.3, 3.2).
9. **The Mayor across the cutover.** The Mayor is pinned before the old
   unit stops and the soft reload is the first act of the new supervisor,
   so the Mayor, whose template and servers change, is not restarted in the
   middle of the cutover; it hands off afterwards to start in its new
   directory (Tasks 5.2, 5.3, 5.4).
10. **The charter across the cutover.** The pack's prompt opens with the
    charter's slot and renders nothing above Gas City's template when no
    pack defines `mayor-charter`; the city keeps the import of the private
    pack that defines it, as a path, so that the Mayor's prompt opens with
    the charter after the cutover as before, whichever of this change and
    `personal-pack` builds first (Tasks 2.3, 3.2, 5.1, 5.2, 5.4).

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
  `HOME`. A preserved restart kept the Mayor's session. **Settled:** part 4.
- **The account's toolchain (run).** Sessions run through the account's
  login shell; the unit must start the supervisor through it; a tmux server
  keeps its first environment. **Settled:** Decisions "The unit"; part 5's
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
  - `bin/`: the wrapped `gc`; `bd` and `dolt`; `claude` and `codex`; `gh`;
    `rad`, `radicle-node` and `git-remote-rad`; `git`, `jq`, `tmux`; and
    the pack's programs. No language runtime.
  - `packs/weforge-method`, `packs/weforge-superpowers`, `packs/gascity`
    (gascity-packs' `gascity`, `roles/` inside it), `packs/superpowers`,
    `packs/core`, `packs/bd`.
  - `template/claude`, `template/codex`.
  - `defaults/city.toml`, `defaults/claude.toml`, `defaults/codex.toml`.
  - `weforge.example.toml`.
  - `share/weforge-factory/manifest.toml`, `share/weforge-factory/release.toml`.
  - `share/systemd/user/weforge-factory.service` and
    `libexec/weforge-supervisor`, its starter.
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
  `gascity = "1.5.1+7497"`, `gascity_packs = "<40 hex>"`, `gc` (the store
  path of the unwrapped Gas City) and `unit` (the SHA-256 of the unit's
  text), the last two for the pin's decision to restart. The wrapped `gc`
  answers `gc version` with upstream's line unchanged, then the line
  `weforge-factory <version> <revision>`; nothing in Gas City parses `gc
  version` (read: only `dolt version` and `bd version` are parsed).
- **The wrappers.** `gc` is wrapped with `--set-default` of
  `GC_DISABLE_USAGE_METRICS=1`, `DO_NOT_TRACK=1` and
  `DOLT_DISABLE_EVENT_FLUSH=1`, so that an adopter's own setting wins, and
  with `--set GC_SUPERVISOR_SYSTEMD_UNIT weforge-factory.service`, `--set
  GC_SUPERVISOR_SYSTEMD_SCOPE user` and `--suffix PATH` of util-linux, procps
  and lsof's `bin`, after the account's own. `bd` and `dolt` are not
  wrapped: a wrapper would rename the `dolt sql-server` process that `bd`
  and Gas City look for, which the spike did not run; they inherit the
  opt-outs from the wrapped `gc` that starts them and from the unit's
  environment, which the supervisor's sessions inherit, and the README tells
  a person how to set them in their own shell. `claude` is wrapped with
  `--set DISABLE_AUTOUPDATER 1`; `codex` with what its own documentation
  names for turning off its update check, by environment or argument and
  never by a write to `~/.codex`, which the task reads from the pinned Codex
  and states. A harness wrapper keeps `argv0` (`makeWrapper`'s `exec -a`),
  which Gas City's liveness reads.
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
  `user.email`, the person's, which the README asks for from git's. A city
  need not be a git repository.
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
    wins over WeForge's defaults and over the routes, that a role a route
    moves is set through `capacity.toml` and the route tool and never here,
    and that `[orders]` is WeForge's and set through `weforge.toml`.
  - `routes.toml` and `capacity.toml` as city capacity's change makes them,
    the provider's rows alone.
  - `.gitignore`: `.gc/`, `.beads/*`, `!.beads/identity.toml`,
    `.beads/proxieddb/`, `.beads-credential-key`, `.dolt/`, `.dolt-backup/`,
    `*.db`, `*.gate.lock*`, `.claude/`, `.agents/`, `/.config/`, `/.cache/`,
    `/factory`, `/packs.lock`, `/.mcp.json`, `/.codex/`: the live city's
    entries, which name what Gas City, `bd` and Dolt write at a city's root,
    and the factory's.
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
  alone. A role a route moves is the city's `capacity.toml` and
  `routes.toml`, which come after; Remote Control and the like are the
  owner's, in `overrides.toml`.
- **The Mayor.** The WeForge pack gains `agents/mayor/`: `agent.toml` with
  its description, `scope = "city"` and `work_dir = ".gc/agents/mayor"`;
  `prompt.template.md`; and `mcp/weforge-channel.toml` (`name`,
  `description`, `command = "weforge-channel"`, `args = ["serve"]`, no
  `env`). The prompt's first line is the charter's slot (personal-pack's
  spec, "The Mayor's prompt"):

  ```
  {{- with templateFirst . "mayor-charter" }}{{ . }}{{ "\n\n" }}{{- end -}}
  ```

  A pack the city imports that defines `mayor-charter` opens the prompt
  with the charter and one blank line; with none, the prompt begins at the
  first line of Gas City's template, with nothing above it. A template
  comment beside the line, `{{- /* ... */ -}}`, says what it is and that it
  stays above the copy of Gas City's template, which is made again at every
  bump of Gas City's pin. Below them is today's city's prompt with its
  WeForge-city facts removed and without the city's own charter lines, a
  call of two names and the empty `mayor-charter-none` that is the second.
  Its section on the city names `{{ .CityRoot }}`, says that the city's
  scope and prefix are `workspace_prefix` in `{{ .CityRoot
  }}/.gc/site.toml` and its rigs those of `gc rig list` (no template field
  carries a city-scoped agent's prefix: `.IssuePrefix` renders empty), then
  `{{ templateFirst . "city-facts" "city-facts-none" }}` (a city defines
  `city-facts` in its own `template-fragments/`, which Gas City loads for an
  imported pack's agent, `cmd/gc/prompt.go:174`), then the methodology's line
  by `{{ templateFirst . "weforge-methodology" "weforge-methodology-none" }}`,
  defined by the Superpowers integration as its continuation formula, since
  the WeForge pack names no methodology (ADR 0022) and a city-scoped agent
  sees every pack's fragments, then the fragment `weforge-method-mayor` as
  today. The channel reads its ping file from the settings file. The
  Mayor's session keeps the name
  `mayor`, but its template becomes `weforge-method.mayor` (`GC_TEMPLATE`, a
  session's `template`), so the channel's `escalate` tool and the
  watchdog's lookup of the Mayor, which compare the template with `mayor`
  today (`src/channel/mcp.rs`, `is_mayor`; `src/watchdog.rs`, the Mayor's
  session), accept a template whose last dot-separated element is `mayor`,
  and the watchdog finds the Mayor's session by its alias `mayor` first.
  Both old and new forms work until the cutover.
- **The settings file.** `<city>/weforge.toml`, read by `src/settings.rs`'s
  `pub fn load(city: &Path) -> Result<Settings, String>`, an absent file
  meaning every field absent and an unreadable or invalid one an error the
  program reports: `[watchdog] city_ping` (path), `[channel] escalation_ping`
  (path), `[wake] quiet` (duration) and `checks_key` (path), `[bridge]
  push` (scope names, the value `WEFORGE_BRIDGE_PUSH` takes today). Each
  program reads its variable first and the file second. With neither, the
  integration is off: nothing pings, the bridge publishes nothing, the wake
  reads no Healthchecks, the watchdog and the wake report no failure for
  what is not set.
- **The account's factory settings.** What the pin follows is the
  account's, not a city's, since one switch moves every city:
  `$XDG_CONFIG_HOME/weforge/factory.toml` (`~/.config` when unset), `[pin]
  follow`, a flake reference of a branch, written by the person (or the
  install) and listed in the manifest. Absent, the pin has no target.
- **The programs' state.** One directory for each city,
  `$XDG_STATE_HOME/weforge/cities/<workspace name>-<first 12 hex of the
  SHA-256 of the city's real path>/` (`~/.local/state` when the variable is
  unset), from `src/state.rs`'s `pub fn city_dir(city: &Path, env: &Env) ->
  Result<PathBuf, String>`, the workspace name read from `.gc/site.toml`
  and the digest by `sha256sum` through the process seam, as `src/wake.rs`
  takes one, since the crate has no hash dependency and takes none. The
  watchdog and the wake keep their files there. Where the file is absent
  and `GC_PACK_STATE_DIR` holds one of the same name, it is copied once,
  then read from the new place. The account contract lists the directory.
- **The unit.** `share/systemd/user/weforge-factory.service`:
  `ExecStart=%h/.local/state/nix/profiles/weforge-factory/libexec/weforge-supervisor`,
  a `sh` script the factory ships, so that no quoting passes through
  systemd's parser: `exec "$SHELL" -lc 'exec env -u BEADS_DIR -u
  BEADS_DOLT_SERVER_MODE -u BEADS_DOLT_SERVER_PORT PATH="$1/bin:$PATH"
  "$1/bin/gc" supervisor run' sh "$profile"`, with `$profile` the profile's
  path from `$HOME` and `/bin/sh`'s place taken by the definition's `sh` on
  the first line by store path; `$SHELL` falling back to the account's
  entry in the password database when unset. `KillMode=process`,
  `OOMPolicy=continue`, `Restart=on-failure`, `RestartSec=5s`,
  `RestartPreventExitStatus=3`, `Environment=GC_SUPERVISOR_LOG_TEE=0`,
  `GC_SUPERVISOR_PRESERVE_SESSIONS_ON_SIGNAL=1`,
  `GC_DISABLE_USAGE_METRICS=1`, `DO_NOT_TRACK=1` and
  `DOLT_DISABLE_EVENT_FLUSH=1`, `WantedBy=default.target`. The account
  links the profile's file with `systemctl --user link`; part 4 reads what
  the link names.
- **The account contract**, `factory/manifest.toml`, shipped as
  `share/weforge-factory/manifest.toml`: one `[[entry]]` per thing an
  install places outside the store, with `path` (with `~` for the home),
  `kind` (`profile`, `link`, `file`, `directory`, `setting`), `made_by`
  (`install`, `gc`, `the bridge`, `the programs`, `the person`, `dolt`,
  `bd`, `nix`), `removed_by` (`uninstall` or `the person`) and `why`.
  Entries: the profile; the unit's link in `~/.config/systemd/user/`; its
  enablement link under `default.target.wants/`; lingering (`setting`, `the
  person` on a trial, `install` on a machine); `~/.config/weforge/` (the
  account's factory settings); `~/.gc` (Gas City's home);
  `~/.local/share/weforge/beads/` (the bridge's hubs);
  `~/.local/state/weforge/` (the programs' state, the pin's lock, cache and
  candidate link); `~/.dolt/` (the person's Dolt identity and Dolt's
  caches); `~/.cache/beads/`; and how the person's shell finds `bin/`
  (`setting`, `the person`). `~/.claude` and `~/.codex` (the harnesses'
  own), and `~/.nix-defexpr` and `~/.cache/nix` (Nix's own), are listed
  with `removed_by = "the person"`.
- **The machine module**, `nixosModules.default`, option
  `weforge.factory.accounts = [ "<user>" ]`: for each account, an activation
  step run as the user that sets the profile to `<factory>` only when the
  profile does not exist, so that it never undoes a switch the pin made;
  the unit linked into the user's systemd search path by
  `systemd.user.services` loading the shipped file, enabled; lingering on
  (`users.users.<u>.linger = true`); the factory's `bin` on that user's
  `PATH`. It applies the contract and nothing else.
- **The pin, re-aimed.** `weforge-pin` keeps its interface, `[--check]
  [--city <path>]`, and gains `--rollback` and `--target <revision>`. Its
  rule:
  1. **One lock for the account:** `flock` on
     `$XDG_STATE_HOME/weforge/pin.lock`; a run that cannot take it prints
     `busy:` and exits 0.
  2. **Target:** with `--target`, that revision; otherwise the head of the
     branch the account's `factory.toml` names in `[pin] follow`, read with
     `nix flake metadata --refresh --json <follow>` (`revision`). With
     neither, the run prints `level: no target` and does nothing: an
     adopter follows releases by the light install's command. A target held
     by an open `rolled-back` or `check-failed` task is not tried.
  3. **Installed:** `revision` in the profile's
     `share/weforge-factory/release.toml`. No profile: `level: no factory
     installed`, which is today's city's case until the cutover. Equal to
     the target: `level:`, and an open waiting task is closed with
     `Switched to <12 hex>`, since a run that switched may not have lived to
     close it.
  4. **Build:** `nix build --out-link $XDG_STATE_HOME/weforge/pin-candidate
     --print-out-paths '<follow without ref>?rev=<target>#factory'`, so that
     the candidate is a root of the store's collection while it is checked;
     the link is removed after the switch or the failure. A failed build is
     the waiting case `build`.
  5. **Check:** for each city in `$GC_HOME/cities.toml` (`~/.gc` unless
     set), a scratch copy: a detached worktree of the city at its default
     branch's head when the city is a git repository with nothing
     uncommitted, otherwise a copy of the city's files without `.gc/`,
     `.beads/`, `.dolt/` and `factory`; its `.gc/site.toml` with every rig
     bound to an empty directory inside the copy; every `gc` call with clean
     close's cleaned environment and run as `<candidate>/bin/gc`, the
     target's own; the copy's `factory` link naming the candidate. `gc
     --city <copy> lint <copy>` and `gc --city <copy> doctor
     --check-timeout 5m --check weforge-method:formulas-win --check
     weforge-superpowers:formulas-win`, the doctor's verdict read, not a
     script's code; the copy's store processes stopped and the copy removed
     on every path out. A failure: clean close's `check-failed` task in that
     city's scope and one mail to its Mayor; nothing switches; the revision
     is held while the task is open.
  6. **Route audit:** the route changes when `git diff --name-only
     <installed> <target>` in the factory's repository, fetched into the
     run's own bare cache `$XDG_STATE_HOME/weforge/pin-repo.git` from
     `<follow>`, names a path under `formulas/`, `assets/`, `doctor/`,
     `agents/`, `methodologies/superpowers/`, `factory/defaults/` or
     `factory/providers/`, or names `nix/gascity.nix`, or changes
     `flake.lock`'s `gascity-packs` entry. Then one `route-audit` task opens
     in each city's scope, as clean close's opens it, naming the old and new
     revisions, unless an open `route-audit` task already names that
     target; a waiting run does not open it again.
  7. **Seam:** no dispatched build in flight in any registered city: no
     bead `gc.kind=workflow` with status `open`, `in_progress` or `blocked`
     in any rig's scope (`gc --city <city> bd --rig <rig> list --json -n 0
     --include-ephemeral --metadata-field gc.kind=workflow --status
     open,in_progress,blocked`). A hand's session and the Mayor's are not
     builds. Otherwise the waiting case `seam`, naming the cities, rigs and
     workflow roots that hold it, so that the Mayor can judge a stale root.
  8. **Switch:** `nix-env --profile <profile> --set <candidate>`; `nix-env
     --profile <profile> --delete-generations +2`; for each city `gc --city
     <city> reload --soft`, so that no session restarts for the new
     configuration; close any waiting task with `Switched to <12 hex>`;
     print `switched: <12 hex>..<12 hex>`; remove the candidate link. Then,
     as the run's last act and only when `release.toml`'s `gc` or `unit`
     differs between the old and the new generation, schedule the unit's
     restart outside the order's process group and cgroup: `systemctl
     --user daemon-reload` and `systemd-run --user --on-active=5s
     --unit=weforge-factory-restart systemctl --user restart
     weforge-factory.service`, and print `restart: scheduled`. Gas City
     cancels an order's process group about two seconds after its supervisor
     begins to stop (`cmd/gc/order_dispatch.go`), so nothing may follow the
     restart in the run. The restarted supervisor loads the new
     configuration, whose drift the soft reload already accepted.
  9. **Waiting** is clean close's waiting task, one for the account, kept in
     the scope of the first city in `cities.toml`, labelled `weforge-pin`,
     with `weforge.pin.case` one of `build`, `seam`, `check-failed`,
     `rolled-back`, `weforge.pin.target` and `weforge.pin.since`, and its
     title `weforge: a switch to the factory at <12 hex> waits for <a build
     that works|a seam|a check that passes|the rollback's cause>`; created
     once with one mail, rewritten and not mailed again when the target
     moves.

  `--rollback` takes the lock, waits for the seam as step 7, runs `nix-env
  --profile <profile> --rollback`, opens the `rolled-back` task holding the
  revision it left (step 2 does not try it while the task is open), then
  step 8's reloads and scheduled restart, and prints `rolled-back: <12
  hex>..<12 hex>`. `--check` changes nothing and exits 0 when the installed
  revision is the target, there is no target or no factory is installed, 1
  when it is behind, naming the case of any waiting task, and 2 when it
  cannot read them; the `pin-level` check runs it. Exit 0 done or level; 1 a
  command failed; 2 refused. The `pin` order keeps clean close's form.
- **Clean close's interim pin** compares the pin, the head and the
  installed programs, fast-forwards the import checkout, rewrites the
  `version` lines of `pack.toml` and `city.toml` and commits to the city's
  `main`; that half retires in Task 3.3, with its tests. Its scratch-copy
  check, its route-audit task, its waiting task, its failed-check task and
  its mail carry over to the switch, as above. Until part 3 is delivered,
  the interim pin installed on Babbie from pentaxis93-nix-config still runs
  and waits once the programs on `main` differ from the installed ones.
  **Until the cutover, delivery is by hand:** a merge to weforge-method
  that the city needs before part 5 is delivered by the old procedure
  (nix-config's input, weforge-infra's pin and a deploy) and the city's pack
  pin is then moved by hand, since a program built from `main` after part 3
  carries the re-aimed pin, which reads `level: no factory installed` and
  moves nothing. `docs/delivery.md` keeps this as a dated section, "Until
  the cutover", which Task 5.1's merge makes obsolete and part 5's hand
  removes in the city's documents and the next weforge-method change in
  this one.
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
  provider table, a capacity row or a line an owner added. It informs and
  never holds a switch: exit 1, a warning in the doctor's terms, naming
  each line that differs; 0 otherwise. It rewrites nothing, and it is not
  among the pin's checks.
- **The test of what the template is free of**, `tests/template_free.rs`,
  over `factory/`, `agents/`, `assets/`, `commands/*/help.md`, `doctor/`,
  `formulas/`, `orders/`, `skills/`, `template-fragments/` and
  `methodologies/superpowers/`: it fails on an absolute path under `/home/`,
  `/var/home/`, `/Users/` or `/root/`; `/run/secrets`; the names `babbie`,
  `metal-1`, `compute-1`, `oreb`, `mani` and `.ts.net`, each as a whole word
  (`mani` is not `manifest`); and the words `claude`, `codex`, `opus`,
  `sonnet`, `haiku`, `fable`, `gpt-` and `sol` as a provider's or model's
  name, as whole words, outside `factory/providers/`,
  `factory/defaults/claude.toml`, `factory/defaults/codex.toml`, the
  capacity table's rows and an allow list in the test of each other line
  that names one for a reason it states: a harness's own directory or flag
  (`.claude/skills`), Gas City's `mayor-slash-note-claude` block in the
  Mayor's prompt, `doctor/models-current/help.md`, which a capacity check
  must name, and `skills/PROVENANCE.md`'s provenance record.
- **The records** in weforge-method's series: *The WeForge pack is
  installed with the factory it runs on, and a city imports it by path*,
  amending ADR 0019's account of delivery and clean close's pin record; and
  *A city's optional integrations are set in its own settings file*.

## Parts, in order

Each part's work in its repository goes on a branch named below; for the
dispatched parts 1 to 3 the dispatched path cuts each task's worktree from
the forge's default branch or from its blocker's head, and publish proposes
the part. The spec's part 1, the factory, is built as parts 1 to 3 here, so
that a failure in one never holds the tasks of another and each review and
proposal stays readable; the spec's parts 2 to 6 are parts 4 to 8.

**Before part 1.** The machine-wide Beads session hooks and the
machine-wide Superpowers plugin are removed from pentaxis93-nix-config and
delivered to Babbie by another hand and the Mayor, under this slug; every
part below assumes it done. Its merge in pentaxis93-nix-config is
`7c0eb2d`.

### Part 1: weforge-method, the flake

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 1.1 to 1.4 in that order,
`superpowers-build-from-convoy`, `nix flake check` at publish's preflight,
publish merging through the forge as Babbie, the Mayor slinging and touching
nothing until the merge.
`artifact_root=docs/superpowers/builds/factory-definition-flake/`. Nothing of
it reaches the city before part 5's cutover. The part is done when the pins,
the wrappers, the one version and the packs are on `main`.

**Requirements**

1. The flake pins Gas City with its patch, `bd` and Dolt once, as parts of
   their own, and checks that each reports its pinned version.
2. The flake pins the harnesses, both forges' tools and what `gc` and the
   checks call, and wraps `gc` with the lifecycle's delegation and the
   metrics' opt-outs and the harnesses with their auto-update off.
3. The definition has one version, the root `Cargo.toml`'s, which every
   program and the wrapped `gc` report with the revision.
4. Every pack a city imports is a directory of the factory, with every
   `python3` in the upstream copies bound to the definition's Python.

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
`self.rev or "unknown"`); `bd` and `dolt` unwrapped, as the Decisions say;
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
then the version and the revision; `bd metrics` run by the wrapped `gc`'s
environment (the stand-in below running `bd metrics`) reads `OFF`; `gc`'s environment, printed by a wrapped `gc` stand-in built
the same way (`env` in place of the binary), holds the unit's name and the
user scope and the three opt-outs, and ends `PATH` with util-linux, procps
and lsof.

`src/forge.rs`: the fallback search directories for `rad` gain
`<home>/.local/state/nix/profiles/weforge-factory/bin` first, after
`WEFORGE_NIX_PROFILE_BINS` as now; test in `tests/forge.rs`,
`the_factory_profile_is_searched_first`.

Verify: `nix build .#gc .#bd .#dolt .#claude .#codex .#gh .#radicle-node
.#checks.x86_64-linux.pins`, `cargo test --test forge`.

Commit: subject `Pin the harnesses and the tools they call, and wrap gc and the harnesses`.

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
it for the programs' derivation, the wrapped `gc`'s line and Task 3.1's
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
gc.build.requirements.v1 --path <this plan's part 1 `requirements.md`>` exits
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

### Part 2: weforge-method, the city's side

Repository weforge-method, rig `weforge-method`, as part 1. Built by the
dispatched path: one convoy over Tasks 2.1 to 2.6 in that order, slung
after part 1's merge, as part 1.
`artifact_root=docs/superpowers/builds/factory-definition-city/`. The part is
done when the settings file, the programs' state, the Mayor's agent, the
defaults and the template, the free-of test and the remainder check are on
`main`.

**Requirements**

1. The pack's programs read the city's `weforge.toml`, with an environment
   variable first and every integration off without either, and the factory
   ships the example.
2. The watchdog and the wake keep their state in one directory for each
   city, outside the city and the store, carried once from where it was.
3. The Mayor's agent, prompt and channel are the pack's, the prompt opening
   with the charter's slot, the channel projected into the Mayor's own
   working directory for either harness, and the channel and the watchdog
   know the Mayor by its session's name.
4. WeForge's defaults are fragments of the factory, and the template has a
   Claude copy and a Codex copy from one source, each making a city with
   `gc init --from` that lints.
5. A test fails on a path, host, secret's path, forge or provider in the
   template, the defaults or the pack's text outside the allowed places.
6. A doctor check names each of a city's copied lines that is WeForge's and
   differs from the installed template's copy for its provider.

#### Task 2.1: the settings file and its example

**Covers:** 1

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
used. Task 3.1 installs it.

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

#### Task 2.2: one state directory for each city

**Covers:** 2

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

#### Task 2.3: the Mayor in the pack, its prompt and its channel

**Covers:** 3

**Files:**
- Create: `agents/mayor/agent.toml`, `agents/mayor/prompt.template.md`, `agents/mayor/mcp/weforge-channel.toml`, `methodologies/superpowers/template-fragments/weforge-methodology.template.md`, `tests/mayor.rs`
- Modify: `src/channel/mcp.rs` (`is_mayor`), `src/watchdog.rs` (the Mayor's session), `src/channel/` (the ping from the settings file, if Task 2.1 left it), `tests/channel_mcp.rs`, `tests/watchdog.rs`, `tests/fragment.rs` if it pins the fragment's caller

**Brief:**

The Mayor arrives from the definition (the spec's "The Mayor's prompt" and
"The Mayor's channel", as revised; personal-pack's spec, "The Mayor's
prompt"; Decisions "The Mayor"). Copy the city's prompt from
`~/cities/weforge/agents/mayor/prompt.template.md` at the build; open it
with the charter's slot and its comment as the Decisions give them, in place
of the city's own charter lines, so that the charter of any pack the city
imports opens the Mayor's prompt and a city with none has nothing above Gas
City's template; remove every WeForge-city fact (Babbie, metal-1, compute-1,
the workstations, `/var/home/...` and `/var/mnt/...` paths, the four rigs by
name, the repository IDs that are the city's, and the repository that holds
its charter); and write the section on the city from Gas City's data and
commands as the Decisions say, so that the same prompt serves any city; keep
Gas City's `mayor-slash-note` blocks and the `weforge-method-mayor`
fragment's call as they are. The Superpowers
integration's `weforge-methodology` fragment says the methodology's
continuation formula is `superpowers-build-from-convoy` in the sentence the
city's prompt uses today. `agent.toml` and the channel's file as the
Decisions give them. The channel's `is_mayor` accepts `GC_TEMPLATE` equal
to `mayor` or ending `.mayor`, and the watchdog finds the Mayor's session
by `alias == "mayor"` in `gc session list --json`, then by the same rule on
`template`, so that both today's city and a city made from the template
work.

Tests in `tests/mayor.rs`: `the_mayor_is_city_scoped_in_its_own_directory`;
`the_prompt_opens_with_the_charter_s_slot` (its first line is the
Decisions' line exactly, the next is the template comment, which says the
line stays above the copy of Gas City's template, and the file names no
`mayor-charter-none`); `the_prompt_names_no_city_s_facts` (no host, path,
rig name or repository ID of WeForge's city, and no `weforge-internal`);
`the_prompt_takes_the_city_from_gas_city` (it holds
`.CityRoot`, `site.toml`'s `workspace_prefix`, `gc rig list` and the
`city-facts` and `weforge-methodology` calls, and not `.IssuePrefix`);
`the_channel_is_the_mayor_s_and_carries_no_secret_path` (the file parses,
`name` matches its stem, no `env`); `the_methodology_line_is_the_integration_s`;
in `tests/channel_mcp.rs`, `escalate_is_listed_for_mayor_and_for_weforge_method_mayor`
and `escalate_is_not_listed_for_another_template`; in `tests/watchdog.rs`,
`the_mayor_is_found_by_its_alias_and_by_either_template`. Task 3.2's
account check renders the prompt with `gc prime`, with a charter and
without one, and reads the projection and the `escalate` tool.

Verify: `cargo test --test mayor --test channel_mcp --test watchdog --test fragment --test links`.

Commit: subject `Give the WeForge pack the Mayor's agent, its prompt and its channel, in a directory of its own`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the agent, the prompt, the channel and the fragment.**
- [ ] **Step 3: test**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 2.4: WeForge's defaults and the template's two copies

**Covers:** 4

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

#### Task 2.5: what the template is free of

**Covers:** 5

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

#### Task 2.6: the doctor check of the copied remainder

**Covers:** 6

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
`the_codex_copy_is_read_for_a_codex_city`; `no_link_is_named`;
`a_difference_is_a_warning_and_never_an_error` (the script exits 1, which
the doctor reports as a warning).

Verify: `cargo test --test doctor`.

Commit: subject `Add the factory-remainder check, which names a city's copied lines that differ from the installed template`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the reader and the check.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

### Part 3: weforge-method, the factory and its switch

Repository weforge-method, rig `weforge-method`, as part 1. Built by the
dispatched path: one convoy over Tasks 3.1 to 3.6 in that order, slung
after part 2's merge, as part 1.
`artifact_root=docs/superpowers/builds/factory-definition-switch/`. The
account check of Task 3.2 is an output outside `nix flake check`, run
detached by its task and by the Mayor before this part's sling is closed,
never at publish's preflight. The part is done when the factory, the unit,
the account contract, the machine module, the account check, the re-aimed
pin, the fragment's passage, the documents and the two records are on
`main`.

**Requirements**

1. The factory ships the supervisor's unit, starting the supervisor through
   the account's login shell, and the account contract.
2. A machine module gives a named account the factory and applies the
   contract, and an account check proves both copies of the template under
   it and one switch made by the `pin` order.
3. `weforge-pin` switches the account's profile to the target revision
   after checking a scratch copy of every registered city with the target's
   own `gc`, only at a seam, survives the restart it schedules, and retires
   clean close's pin-specific half.
4. `weforge-pin --rollback` undoes a switch under the same seam and holds the
   revision it left, the route audit opens once per target, `pin-level`
   reads the factory's revision, and the capacity route's proof reads its
   pins from the factory.
5. The Mayor's fragment says how a seam is made for a switch, and the
   pack's text describes the factory as it is.
6. The README carries the account's install steps, `docs/delivery.md` and
   the roadmap describe the factory's delivery with its interim section,
   and two records state the decisions.

#### Task 3.1: the supervisor's unit, the account contract and the factory

**Covers:** 1

**Files:**
- Create: `factory/weforge-factory.service.in`, `factory/manifest.toml`, `nix/factory.nix`, `tests/factory.rs`
- Modify: `flake.nix`

**Brief:**

The one environment an account installs (the spec's "The flake", "The
supervisor's unit", "The account contract"; Decisions "The installed
factory", "The unit", "The account contract", "The version"). The unit's
text with its `ExecStart` and settings as the Decisions give them, and
`libexec/weforge-supervisor`, the starter, the store path of `sh` on its
first line; `release.toml` with the Decisions' fields, `gc` and `unit`
among them. The manifest's entries as the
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

Tests in `tests/factory.rs`: `the_starter_runs_the_supervisor_through_the_login_shell_with_the_factory_first`
(run with a stand-in `$SHELL` and `gc` that print their arguments and
`PATH`); `the_starter_drops_the_old_store_variables`;
`the_unit_keeps_babbie_s_settings` (each of the Decisions' settings);
`the_manifest_lists_every_entry_and_how_it_is_removed`;
`the_manifest_says_what_the_harnesses_keep`.

Verify: `cargo test --test factory`, `nix build .#factory .#checks.x86_64-linux.factory`.

Commit: subject `Build the factory as one environment, with the supervisor's unit and the account contract`.

- [ ] **Step 1: write the tests and the check**; expected: fail.
- [ ] **Step 2: write the unit, the manifest and `nix/factory.nix`.**
- [ ] **Step 3: test and build**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 3.2: the machine module and the account check

**Covers:** 2

**Files:**
- Create: `nix/module.nix`, `nix/checks/account.nix`
- Modify: `flake.nix`

**Brief:**

The machine module, thin, and the check that proves the account's form
(the spec's "The checks", fourth item; Decisions "The machine module").
`nixosModules.default` as the Decisions give it. The check is
`packages.x86_64-linux.account-check`, a `nixosTest`, and not an attribute
of `checks`, so that `nix flake check` at publish's preflight never runs it:
this task runs it detached, and the Mayor runs it detached before part 3's
sling closes, recording the log's end on the part. One machine, one account
`adopter` given the factory by the module:

- the profile is at its path with one generation; the unit is active under
  its own name, `systemctl --user show -p ExecStart` names the starter, and
  `~/.config/systemd/user/` holds no unit `gc` wrote; `gc supervisor status`
  answers;
- for each copy, a city is made as Decisions "Making a city" says, under a
  Dolt identity, with `gc init --skip-provider-readiness`, and registered;
  the city has a `template-fragments/city-facts.template.md` defining
  `city-facts`; `gc --city <city> lint <city>` passes, and `gc doctor`
  reports `weforge-method:factory-remainder` passed;
- `gc prime mayor` renders the Mayor's prompt with the city's path, its
  prefix and the city-facts text in it; in the Claude copy's city, which
  imports a stand-in pack whose fragment defines `mayor-charter` as one
  line, the prompt opens with that line and one blank line, and in the
  Codex copy's city, which imports none, it begins at the first line of Gas
  City's template with nothing above it (Review Focus 10);
- `gc mcp list --agent mayor` names `<city>/.gc/agents/mayor/` and the
  channel, no `.mcp.json` at the city's root holds a server, and an MCP
  `tools/list` exchange with `weforge-channel serve` under
  `GC_TEMPLATE=weforge-method.mayor` names `escalate` (Review Focus 8);
- a tmux server for the city is started from an environment without the
  factory's `bin`, the unit is restarted, the server's global `PATH` is set
  as part 5's cutover sets it, and a session started anew finds `gc` in the
  factory's `bin` (`gc session new` of a stand-in provider whose command
  prints `command -v gc` into a file; Review Focus 4);
- one switch by the `pin` order between two builds of the factory that
  differ in a pack's text, the second given to the machine as a store path
  and named by `--target` through a stand-in `factory.toml`: the order's run
  records an outcome, the profile names the second, no waiting task stays
  open, and the sessions of the first step are the same processes;
- the account holds what the manifest lists and nothing else under its home
  but the cities, compared by listing (`find ~ -maxdepth 3`) against the
  manifest's paths.

The harnesses are never logged in; the provider's readiness is skipped.
Give the test `meta.timeout` of 3600.

Verify: `nix build .#account-check`, detached, with its log under
`/var/mnt/scratch/factory-definition/`.

Commit: subject `Add the machine module and the account check that an account given the factory makes a city from each copy of the template and switches`.

- [ ] **Step 1: write the module and the check**; expected: the check fails before the module applies the contract.
- [ ] **Step 2: complete the module.**
- [ ] **Step 3: run the check**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 3.3: `weforge-pin` re-aimed: the switch

**Covers:** 3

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
empty directories and its processes stopped, now also made from a city's
files when the city is no git repository or holds uncommitted changes, and
checked with the candidate's own `gc`; the waiting task, now one for the
account with the cases `build`, `seam` and `check-failed`; the failed-check
task and its hold; the mail as `controller` with its dedup key. Every
outside call (`nix`, `nix-env`, `systemctl`, `systemd-run`, `flock`, `git`,
`gc`) goes through the process seam the tests fill with the double. The
switch is step 8 exactly: the soft reloads, the waiting task's close and the
`switched:` line come first, and the unit's restart, only when
`release.toml`'s `gc` or `unit` changed, is scheduled through `systemd-run`
as the run's last act, since Gas City cancels the order's process group
about two seconds after its supervisor begins to stop
(`cmd/gc/order_dispatch.go`, `cmd.Cancel` and `shellExecSignalGrace`).
`commands/pin/help.md` describes the run, `--target`, `--rollback` and
`--check`, and the account's `factory.toml`.

Tests in `tests/pin.rs`, with a temporary profile directory, a stand-in
`cities.toml` of two cities and the double: `no_target_is_level`;
`no_factory_installed_is_level`;
`a_target_equal_to_the_installed_revision_is_level_and_closes_a_waiting_task`;
`the_target_is_the_account_s_not_a_city_s` (a `weforge.toml` in a city sets
nothing); `a_city_that_is_not_a_repository_is_checked_from_its_files`;
`the_check_runs_the_candidate_s_gc`;
`the_seam_names_the_workflow_roots_that_hold_it`;
`a_new_target_is_built_checked_in_each_city_and_switched_once` (calls in the
steps' order; one `nix-env --set`; one soft reload per city);
`a_failed_build_waits_with_one_task_and_one_mail`;
`a_build_in_flight_in_any_city_waits` and `a_hand_or_the_mayor_does_not_hold_the_switch`
(Review Focus 5); `a_failed_check_in_either_city_switches_nothing` (Review
Focus 6); `a_held_target_is_not_tried_again_while_its_task_is_open`;
`the_lock_is_the_account_s` (a second run while one holds it prints
`busy:`); `a_changed_gc_or_unit_schedules_the_restart_last_and_an_unchanged_one_does_not`
(the `systemd-run` call is the last the double logs, after the reloads, the
task's close and the `switched:` line; a new revision with the same `gc`
and unit schedules none; Review Focus 7); `older_generations_are_deleted_and_two_kept`;
`a_moved_target_rewrites_the_waiting_task_and_mails_nothing`;
`a_switch_closes_the_waiting_task`.

Verify: `cargo test --test pin --test order`.

Commit: subject `Re-aim weforge-pin at the factory's profile: check every registered city, then switch once at a seam`.

- [ ] **Step 1: rewrite the tests**; expected: fail.
- [ ] **Step 2: rewrite the run.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 3.4: the rollback, the route audit and `pin-level`, and capacity's pins

**Covers:** 4

**Files:**
- Modify: `src/pin.rs`, `doctor/pin-level/{run.sh,help.md}`, `src/capacity/routes.rs`, `tests/pin.rs`, `tests/doctor.rs`, `tests/capacity_route.rs`

**Brief:**

The rest of the pin's surface, and the one program that read the old pin
(Decisions "The pin, re-aimed": `--rollback`, step 6 and `--check`).
`--rollback` as the Decisions say, with the `rolled-back` task that holds
the revision it left. The route audit by step 6, its paths read in the
run's own bare cache, never the rig's checkout, opened once per target. `--check` and
`doctor/pin-level/run.sh` read the installed revision against the target.
`src/capacity/routes.rs`'s `pins` reads `pack.toml`'s import `version`s,
which a city made from the template no longer has: it reads the factory's
`release.toml` through the city's `factory` link (`revision` as
weforge-method's pin, `gascity_packs` as gascity-packs'), and falls back to
the old reading for a city with no link, which strips a `sha:` prefix, the
form today's city's `pack.toml` holds (`version = "sha:<40 hex>"`), which
the old reading refuses now.

Tests: `rollback_waits_for_the_seam_then_rolls_back_and_reloads`;
`a_rolled_back_revision_is_not_switched_to_again`;
`a_waiting_run_does_not_open_the_audit_again`;
`a_change_to_the_defaults_or_providers_is_a_route_change`;
`a_route_change_opens_one_audit_in_each_city_before_the_switch` and
`a_documents_only_change_opens_none`; `a_moved_gascity_packs_input_is_a_route_change`;
`the_check_reads_the_installed_revision_against_the_target`; in
`tests/capacity_route.rs`, `the_pins_are_read_from_the_factory_through_the_link`
and `a_city_with_no_link_reads_pack_toml_with_its_sha_prefix`.

Verify: `cargo test --test pin --test doctor --test capacity_route`.

Commit: subject `Add the pin's rollback, read the route audit and pin-level from the factory's revision, and read capacity's pins through the link`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the rollback, the audit's read, the check and capacity's read.**
- [ ] **Step 3: test, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 3.5: the fragment's seam and the factory in the pack's words

**Covers:** 5

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`, `tests/fragment.rs`, `agents/hand/prompt.template.md` and `commands/*/help.md` where they describe the pin or the pack's delivery

**Brief:**

The Mayor makes the seam a switch needs (the spec's "A build in flight";
the passage the Mayor settled). Add to the fragment, where it speaks of the
pin's order, in its voice: the `pin` order switches the account's factory
to the head of the branch the account's `factory.toml` follows, only when no
dispatched build is in flight in any registered city; a waiting task with
the case `seam` says a switch waits, for which revision and since when;
the Mayor judges how soon it matters, a routine merge waiting for a natural
seam or riding with the next, a fix the city needs worth making one; to
make one it pauses lifting: it slings no next part and starts no new line's
build in any rig, recording the hold on each line it holds with the pin as
its reason, as city capacity's hold is recorded: the change epic's metadata
`weforge.capacity.hold` set to `pin: switch to <12 hex>`, which the card shows,
and unset when the hold is lifted; a running build is never
stopped for it; once the order switches, or the Mayor runs `gc
weforge-method pin` itself, it lifts the holds; after a switch an open
session has the new text of what it already had and gets the new prompt and
new skills at its next start; a switch that breaks a city is undone with
`gc weforge-method pin --rollback`, which waits for the same seam and holds
the revision it left until the Mayor closes its `rolled-back` task. Remove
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

#### Task 3.6: the README, the delivery document, the roadmap and the records

**Covers:** 6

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
say; the settings file from the example; the account's `factory.toml` for
following a branch; the metrics' default off in the factory's own processes,
how to turn them on, and how a person sets `DO_NOT_TRACK=1` and
`DOLT_DISABLE_EVENT_FLUSH=1` for `bd` and Dolt run from their own shell;
upgrading with `gc weforge-method pin --target <revision>`
and rolling back with `--rollback`; the manifest as the uninstall's list.
It claims only what the checks run: x86-64 Linux, and a city on either
provider's copy made and checked, with no claim that a change is delivered
on Codex alone. `docs/delivery.md` is rewritten as the factory's delivery:
a merge to `main` reaches Babbie by the `pin` order, the switch and its
seam, the rollback, what restarts Babbie and what no longer does, the
program list (every installed program, as `tests/pack.rs` requires), and
its verification; with a first, dated section, "Until the cutover", saying
that until part 5 of `factory-definition` the city runs the pack pinned and
its programs from pentaxis93-nix-config, so a merge is delivered by the
procedure as it stood before this change, which the section keeps, and the
city's pin is moved by hand (Decisions "Clean close's interim pin"). The roadmap's current capabilities gain the factory, the
template and the switch. `AGENTS.md`'s first paragraph names the definition.
The two records of Decisions "The records", each amending as it says.

Verify: `cargo test --test links --test pack`, then `nix flake check`
detached with its log under `/var/mnt/scratch/factory-definition/`.

Commit: subject `Describe the factory, its install and its delivery, and record that the pack is installed with the factory and a city's integrations are its own`.

- [ ] **Step 1: write the documents and the records.**
- [ ] **Step 2: run the tests and `nix flake check`**; expected: pass.
- [ ] **Step 3: commit.**

### Part 4: Babbie, the install beside and the scratch cities

On Babbie, in the operator's account. The Mayor, with a hand it starts
with `gc weforge-method hand city factory-definition-babbie --repo
~/src/weforge-method`, once part 3 has merged. Nothing of the running city
changes. Done when the factory is installed beside the system's tools, a
scratch city on each provider alone came up and was removed, and the
account holds what the manifest lists.

#### Task 4.1: the install beside

By the README's steps, without the unit's `enable` and `start` and without
the `PATH` line: `nix build` of `factory` at part 3's merged commit, from
the seed's HTTPS address; `nix-env --profile
~/.local/state/nix/profiles/weforge-factory --set <path>`; `systemctl
--user link` of the unit, which stays inactive. Read: the profile has one
generation; `<profile>/bin/gc version` prints `1.5.1+7497` and the
factory's line with part 3's commit; `command -v gc` in a new login shell
is still the system's; `systemctl --user is-active gascity.service` is
`active`; `readlink ~/.config/systemd/user/weforge-factory.service` names the
profile's path and not a store path (if it names a store path, link a fixed
file the install writes and report it to the Mayor, since the pin's
daemon-reload rests on it); `systemctl --user show -p ExecStart
weforge-factory.service` names the starter. Record each on the part, as the steps that the light install
starts from.

#### Task 4.2: the store's two collections keep the generations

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

#### Task 4.3: a scratch city on each provider alone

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

#### Task 4.4: the account as the manifest says

List the account's home against the manifest (`find ~ -maxdepth 3` before
Task 4.1 and after Task 4.3, compared), and record that what was added is
the manifest's entries and nothing else, or name what else.

### Part 5: weforge, the city: its files and the cutover

Repository weforge, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, the city at
`~/cities/weforge`, default branch `main`, branch `factory-definition`. The
Mayor's. Task 5.1's files are written by a hand the Mayor starts with `gc
weforge-method hand city factory-definition --repo ~/cities/weforge`, since
the Mayor writes no code; Tasks 5.2 to 5.5 are the Mayor's. After part 4.
Done when the city runs from the installed factory under its unit, its
repository holds no `packs.lock` and no hand-written `.mcp.json`, and the
first switch and proving run are recorded.

#### Task 5.1: the city's files as the template plus WeForge's choices

On the branch, made from the installed template's Claude copy, with
WeForge's choices put back: `city.toml` (the include list, the Claude
provider and Codex's beside it with their models, `[defaults.rig.imports]`
and the four rigs with `default_branch`, `prefix` where today's has one and
the four path imports `gc rig add` would write, with each `[[rigs.patches]]`
kept); `pack.toml` the template's, every import a path and no
`[[named_session]]`, which the defaults carry, and beside the template's
lines the city's own import of its owner's private pack, `weforge-internal`,
whose fragment defines the Mayor's charter (its `source` the absolute path
of the pack's directory, `pack/` in the checkout today's `file://` source
names, with no version, written by hand, since `gc import add` records a
directory inside a git repository as a `file://` source with a pin; a line
the remainder check never reads and no upgrade rewrites); the roles on Codex at their
efforts as rows of `capacity.toml` and the `routes.toml` that `gc
weforge-method route` renders from them, never in `overrides.toml`, which
comes later and would keep the route tool from moving them;
`overrides.toml` holding the choices that are not routes (the Mayor's
`args` for Remote Control on `weforge-method.mayor`, the dog's model, and
every other patch of today's `city.toml` that is neither the defaults' nor
a route); no `[orders]`; `weforge.toml` (the watchdog's and the channel's
ping files, the Healthchecks key's file, the bridge's push scopes, the
wake's quiet limit), from today's `[orders]` overrides and `.mcp.json`; and,
outside the repository, the account's `~/.config/weforge/factory.toml` with
`[pin] follow` = the factory's seed address on `main`; `template-fragments/city-facts.template.md` defining
`city-facts`: Babbie, metal-1, compute-1, the workstations and the scratch
archive, from today's prompt and `city.toml`'s head comment; `.gitignore`
the template's, which keeps today's entries; removed: `packs.lock`,
`.mcp.json` and `agents/mayor/`, the city's copy of the prompt with its own
charter lines, since the pack's prompt opens with the charter's slot and
the charter stays in the private pack that `pack.toml` imports. The README's
recreation steps, which Gas City 1.5.1 refuses (the finding of the city's
README), are replaced by making a city from the template as the factory's
README says, then these choices; `AGENTS.md` says the city is the template
plus WeForge's choices and where each lives, the charter in the private
pack the city imports. No sentence of the charter is copied into the city's
files. The hand commits, pushes with `git push -o no-sync rad
refs/heads/factory-definition:refs/heads/factory-definition`, and mails the
Mayor.

#### Task 5.2: the resolved configuration, before and after

In two scratch copies of the city (clean close's form: a detached worktree
under `.gc/worktrees/`, rigs bound to empty directories, every `gc` call
with the cleaned environment), one at `main` and one at the branch with a
`factory` link to the profile: `gc --city <copy> config show` in each,
normalized (sorted tables, the copy's path replaced by `<city>`), and
`diff`. Equal but for the differences named in advance: the packs'
sources (every import's `source` and `version`); the settings that moved to
`weforge.toml` (the `env` of the orders' overrides); the Mayor's agent (its
qualified name, prompt path, `scope` and `work_dir`, and the named
session's `template`); and the channel's declaration. Each role resolves
to the same provider, model and effort as today. Any other difference stops
the part and is fixed on the branch. Then list, per session, which fields of
its configuration fingerprint differ between the copies (its command, the
environment Gas City fingerprints, `GC_TEMPLATE` among it, its MCP servers,
its overlay directory, pre-start and copied files), since each such session
is restarted by the new supervisor unless the drift is accepted; name every
session so listed in the cutover's record. Then `gc --city <copy> prime
mayor` in each, and read that both prompts open with the charter and the
new one holds the city's facts; the record says that the charter opens
each and quotes none of it. Record the diff on the part.

#### Task 5.3: the cutover, at a seam

The Mayor makes a seam as the fragment says: holds the next sling of every
line, waits until no workflow is open in any rig, and records the holds.
Every `gc` in these steps is `<profile>/bin/gc`, with `<profile>` the
profile's path, never the session's own, whose environment still names the
old unit. The way back is written out and read once before the first step.

1. `gc session list` saved; `tmux -L weforge show-environment -g` saved.
2. `gc session pin mayor`, so that the new supervisor does not restart the
   Mayor, who runs these steps, for its changed configuration.
3. `ln -s ~/.local/state/nix/profiles/weforge-factory
   ~/cities/weforge/factory`, which the new files' `.gitignore` names.
4. `systemctl --user stop gascity.service`, so that the old supervisor
   never loads the new files.
5. Merge the branch by the Mayor's form for a hand's branch, which needs no
   supervisor, then `git -C ~/cities/weforge merge --ff-only <merged
   commit>`, since the city reads its checkout.
6. Set the tmux server's global `PATH` to `<profile>/bin` followed by the
   saved `PATH` with the old `gascity-supervisor-path` directory removed
   (`tmux -L weforge set-environment -g PATH <it>`), before any session can
   be started.
7. `systemctl --user enable --now weforge-factory.service`; wait for `gc
   supervisor status`.
8. At once, `gc --city ~/cities/weforge reload --soft`, recording its
   `accepted config drift on N session(s)` and any `config drift detected`
   event, so that no session restarts for the new configuration.
9. `systemctl --user mask gascity.service`.

The way back: `systemctl --user disable --now weforge-factory.service`;
restore the tmux server's saved environment; revert the merge and bring the
checkout level with the revert; `systemctl --user unmask gascity.service`
and `systemctl --user start gascity.service`; `gc session unpin mayor`.

#### Task 5.4: the cutover read

`gc session list` names every session the saved list did, each with the
same process; `gc doctor` passes, with `weforge-method:factory-remainder`
and `weforge-method:pin-level`; `gc order list` names `pin`; a session
started after the cutover runs the factory's `gc` (`command -v gc` in it);
`weforge-pin --check` reads level; the Mayor's channel answers on its
escalation path; `command -v gc claude codex bd` in a new session and in the
operator's own shell, and which still finds the system's until part 7, since
NixOS's `gc` and its `GC_SUPERVISOR_SYSTEMD_UNIT=gascity.service` stay in
the system until then. Then the Mayor hands off (`gc handoff`), so that its
next incarnation starts fresh in `.gc/agents/mayor`, where the old
conversation is not found; `gc session unpin mayor`; the new incarnation's
working directory and channel read, and its prompt opening with the
charter. Then lift the holds. Record each on the part, saying of the
charter only that it opens the prompt.

#### Task 5.5: the first switch and the proving run

The first merge to weforge-method's `main` after the cutover that changes
a program, whichever change carries it, is watched: the `pin` order builds
it, checks a scratch copy, opens the route audit where the route changed,
and switches at the next seam with no restart of Babbie, no workstation and
no hand; `weforge-forge --version` from the profile prints the merged
commit. The next dispatched part slung after that switch merges through the
loop with no hand between the sling and the part's close; it is the route
audit's proving run. Record both on the change's epic as the completion's
evidence.

### Part 6: pentaxis93-nix-config, the removals

Repository pentaxis93-nix-config, `rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`,
default branch `main`, branch `factory-definition-removals`. Not a rig: a
hand the Mayor starts with `gc weforge-method hand city
factory-definition-removals --repo ~/src/pentaxis93-nix-config`, after part
5. Its base is `main` at `7c0eb2d` or later: that merge (patch `478e613`)
already removed the machine-wide Beads session hooks and Superpowers plugin
under this slug, and this part holds the other removals, the factory's
modules, its pins and checks and the operator's `PATH` line. Done when the
branch is merged by the repository's own procedure.

#### Task 6.1: the factory's modules leave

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
entry, as the operator's own setting. With `modules/gascity.nix` go the
system-wide `GC_SUPERVISOR_SYSTEMD_UNIT` and `GC_SUPERVISOR_SYSTEMD_SCOPE`
variables and the old unit; confirm nothing else names them. The README and `AGENTS.md` say what
the repository now is: the operator's machines, with no part of the
factory. Run the repository's checks; propose and merge by its own
procedure; report the commit to the Mayor.

### Part 7: weforge-infra, the pool's input, the guest's check and the deploy

Repository weforge-infra, `rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`, default
branch `main`, rig `weforge-infra` (prefix `wi`), branch
`factory-definition`. A hand, after part 6. Done when Babbie runs part 6's
configuration.

#### Task 7.1: the pool's input and the guest's check

The compute pool takes `bd` and Dolt from the definition: a
`weforge-method` input (`git+https://seed.weforge.build/z2LuffJQq988nTwt4xePkdaD8kpYE.git?ref=main&rev=<part 3's or a later merged commit>`)
and its `packages.x86_64-linux.bd` and `dolt` in place of what the pool
takes today. The `pentaxis93-nix-config` input moves to part 6's commit.
The guest's check (`tests/run --check guest-babbie`) reads the new
arrangement: no `gascity.service` in the system, no Gas City, `bd` or pack
module, and the factory nowhere in the system's closure. Propose and merge
by the repository's procedure, the Mayor's form for a hand's branch.

#### Task 7.2: the deploy from a workstation

The deploy restarts Babbie, so it is the Mayor's proposal with a deadline
first, by the escalation's form; it may ride with any other deploy. Then
from Oreb or Mani, detached, `bin/deploy --skip-checks .#metal-1`, as
`docs/operations.md` describes. Verify on Babbie: the factory's unit came
up by itself at the boot and the old one is absent; `gc session list`
answers; `command -v gc` is the factory's; `systemctl --user unmask
gascity.service` removes the mask, now of no unit. This is the last restart
of Babbie the factory causes, and the change's deploy phase closes with it.

### Part 8: weforge-commons, the records

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, default
branch `main`, rig `weforge-commons` (prefix `wc`), branch
`factory-definition-records`. A hand, after part 7. Done when the records
are Accepted on `main`.

#### Task 8.1: the two records accepted, and their index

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
| 1, weforge-method | this plan's branch merged: the spec as revised, this plan, `docs/superpowers/builds/factory-definition-flake/{requirements,implementation-plan,tasks}.md`, status `approved`; clean close's parts 1 and 5 merged | `docs/superpowers/builds/factory-definition-flake/` |
| 2, weforge-method | the same merge, with `docs/superpowers/builds/factory-definition-city/{requirements,implementation-plan,tasks}.md`; part 1 merged | `docs/superpowers/builds/factory-definition-city/` |
| 3, weforge-method | the same merge, with `docs/superpowers/builds/factory-definition-switch/{requirements,implementation-plan,tasks}.md`; part 2 merged | `docs/superpowers/builds/factory-definition-switch/` |

Each part is slung with the fragment as it stands at its sling. Each convoy
holds its part's tasks in plan order; the Mayor makes it at the sling.

## The beads

Made after the review's round, from the plan as it then stands, by this
plan's session on 2026-11-13. Each part is
an epic labelled `factory-definition` and `member:<repository>` at P1, its
description the part's prose and requirements; each task a child with
`--no-inherit-labels -l factory-definition -p 1`, its description the task's
brief, for parts 1 to 3 with the Global Constraints and the Decisions;
`bd dep add <later> <earlier>` chains each part's tasks in plan order.
Parts 1 to 3 are in weforge-method's scope, part 7 in weforge-infra's and
part 8 in weforge-commons', with no parent; parts 4, 5 and 6, of no rig,
are children of the change's epic in the city's scope. Task 7.2 is also
labelled `deploy`. No convoy is made and nothing is slung: part 1 waits on
this plan's merge and on clean close's parts 1 and 5.

| Part or task | Scope | Bead |
| --- | --- | --- |
| Part 1 | weforge-method | wm-sd8te |
| Task 1.1 | weforge-method | wm-sd8te.1 |
| Task 1.2 | weforge-method | wm-sd8te.2 |
| Task 1.3 | weforge-method | wm-sd8te.3 |
| Task 1.4 | weforge-method | wm-sd8te.4 |
| Part 2 | weforge-method | wm-w1fx3 |
| Task 2.1 | weforge-method | wm-w1fx3.1 |
| Task 2.2 | weforge-method | wm-w1fx3.2 |
| Task 2.3 | weforge-method | wm-w1fx3.3 |
| Task 2.4 | weforge-method | wm-w1fx3.4 |
| Task 2.5 | weforge-method | wm-w1fx3.5 |
| Task 2.6 | weforge-method | wm-w1fx3.6 |
| Part 3 | weforge-method | wm-6fhjz |
| Task 3.1 | weforge-method | wm-6fhjz.1 |
| Task 3.2 | weforge-method | wm-6fhjz.2 |
| Task 3.3 | weforge-method | wm-6fhjz.3 |
| Task 3.4 | weforge-method | wm-6fhjz.4 |
| Task 3.5 | weforge-method | wm-6fhjz.5 |
| Task 3.6 | weforge-method | wm-6fhjz.6 |
| Part 4 | the city | wf-akhz.5 |
| Task 4.1 | the city | wf-akhz.5.1 |
| Task 4.2 | the city | wf-akhz.5.2 |
| Task 4.3 | the city | wf-akhz.5.3 |
| Task 4.4 | the city | wf-akhz.5.4 |
| Part 5 | the city | wf-akhz.6 |
| Task 5.1 | the city | wf-akhz.6.1 |
| Task 5.2 | the city | wf-akhz.6.2 |
| Task 5.3 | the city | wf-akhz.6.3 |
| Task 5.4 | the city | wf-akhz.6.4 |
| Task 5.5 | the city | wf-akhz.6.5 |
| Part 6 | the city | wf-akhz.7 |
| Task 6.1 | the city | wf-akhz.7.1 |
| Part 7 | weforge-infra | wi-7sfy |
| Task 7.1 | weforge-infra | wi-7sfy.1 |
| Task 7.2 | weforge-infra | wi-7sfy.2 |
| Part 8 | weforge-commons | wc-5l8o |
| Task 8.1 | weforge-commons | wc-5l8o.1 |

## What each part waits on

| Part | Waits on |
| --- | --- |
| Before 1 | the removal of the machine-wide hooks and plugin, delivered and verified |
| 1 | this plan merged; clean close's parts 1 and 5 merged |
| 2 | part 1 merged |
| 3 | part 2 merged |
| 4 | part 3 merged; its account check passed |
| 5 | part 4 done; a seam |
| 6 | part 5's cutover read |
| 7 | part 6 merged; the deploy on the Mayor's proposal passing |
| 8 | part 7's deploy verified |

## The spec's completion condition, mapped

| The spec's condition | Evidence |
| --- | --- |
| Babbie's city runs its tools, programs and packs from one installed revision, in the operator's account, and the city's repository holds no `packs.lock` | Task 5.4's reads; part 3's merge |
| The resolved configuration matched across the cutover but for the named differences, and the sessions running at the cutover survived | Task 5.2's diff; Task 5.4's session list |
| A merge to the factory's `main` that changes a program reached Babbie by the `pin` order alone | Task 5.5's first switch |
| A dispatched part then merged through the loop with no hand | Task 5.5's proving run |
| A scratch city came up on Claude alone and on Codex alone, its Mayor answered, and each was removed leaving the account as the manifest says | Tasks 4.3 and 4.4 |
| pentaxis93-nix-config holds no factory module, and weforge-infra pins the factory through nothing else | Parts 6 and 7 merged; Task 7.2's reads |
| The checks pass, and the two records are on weforge-commons' `main` | The preflights of parts 1 to 3 and the account check; Task 8.1 merged |

## Left to the builder

- The means by which the pinned Codex's update check is turned off, read
  from that Codex (Task 1.2).
- Whether the remainder check is a program of its own or a mode of one
  that exists (Task 2.6).
- Where `systemd-analyze verify` runs in the sandbox (Task 3.1).

## Left to the Mayor

- **Delivery until the cutover.** From part 1's merge to part 5's cutover
  the city runs the pack pinned and its programs from pentaxis93-nix-config.
  A merge the city needs meanwhile is delivered by the old procedure, kept
  as `docs/delivery.md`'s dated section, and the city's pin is moved by
  hand, since a build from `main` after part 3 carries the re-aimed pin,
  which moves nothing in a city with no factory installed (Decisions "Clean
  close's interim pin"). The hand of part 5 and the next weforge-method
  change remove the dated sections.
- **The account check before part 3's sling closes.** `nix build
  .#account-check`, detached, its log's end recorded on part 3 (Task 3.2).
- **The hand for the city's files** in part 5, since the Mayor writes no
  code; the cutover is the Mayor's.
- **The first switch and the proving run** depend on the next merge to
  weforge-method after the cutover and the next dispatched part (Task 5.5).
- **A host other than Babbie that loses its harnesses** in part 6.
- **The restart's proposal** for part 7's deploy, by the escalation's form.
- **The record numbers** in weforge-commons, renumbered in part 8 if city
  capacity's record merged first.
- **The light install's and the release's brainstorms** take what the spec's
  Left to the Mayor names, with the spike's two additions: the Dolt identity
  an account needs before its first city, and that order runs write into
  `$TMPDIR`.

## The review's round

One outside review, by a fresh reader on Claude Opus given only the spec as
revised, `docs/delivery.md`, this plan and its build inputs, read only
(`/var/mnt/scratch/factory-definition/plan/review.md`). It read the code and
Gas City's source and ran the upstream validator on the inputs, which
passed. Twenty-seven findings, three blocking; the three blocking ones were
checked against the code before they were taken (`src/channel/mcp.rs`'s
`MAYOR` and `is_mayor`; `src/watchdog.rs`'s lookup by `template ==
"mayor"`; `cmd/gc/order_dispatch.go`'s `cmd.Cancel` and its two-second
grace; `session_reconciler.go`'s thirty-second drift deferral).

Taken:

1. The pin's run dies with the supervisor it restarts, and the wrapped `gc`
   changes at every revision: the restart is decided on the unwrapped Gas
   City and the unit (`release.toml`'s `gc` and `unit`), scheduled through
   `systemd-run` as the run's last act after the reloads and the task's
   close, and a level run closes a waiting task a killed run left; the
   account check makes one switch by the order (Decisions "The pin", Tasks
   3.2, 3.3, Review Focus 7).
2. The channel and the watchdog know the Mayor by the template `mayor`:
   both accept `weforge-method.mayor`, the watchdog finds the Mayor by its
   alias first, both forms work until the cutover (Decisions "The Mayor",
   Task 2.3).
3. The new supervisor would restart the Mayor for drift in the middle of
   the cutover: the Mayor is pinned first, the soft reload is the new
   supervisor's first act, and the Mayor hands off after the reads; Task 5.2
   lists each session's fingerprint differences (Tasks 5.2 to 5.4, Review
   Focus 9).
4. `.IssuePrefix` is empty for a city-scoped agent: the prompt names
   `site.toml`'s `workspace_prefix`; the account check renders it.
5. What the pin follows was a city's: it is the account's
   `~/.config/weforge/factory.toml`, in the manifest; one waiting task for
   the account.
6. A rollback was undone by the next run: it holds the revision it left
   with a `rolled-back` task.
7. A city need not be a git repository: the scratch copy is made from its
   files then, and every check runs the candidate's own `gc`.
8. The route audit opened at every waiting run and missed the defaults:
   once per target, and `factory/defaults/` and `factory/providers/` count.
9. The account check ran inside `nix flake check` at publish's preflight,
   which detaches nothing, and sixteen tasks were one convoy: the check is a
   package run detached by its task and the Mayor, and the spec's part 1 is
   parts 1 to 3, the flake, the city's side and the factory with its
   switch.
10. The cutover's steps: the tmux `PATH` is set before the new unit starts,
    the checkout is brought level with the merge, every `gc` is the
    profile's, and the way back disables the new unit, restores tmux's
    environment and reverts before the old unit starts.
11. The old road does not survive part 3: delivery until the cutover is the
    old procedure with the pin moved by hand, a dated section of
    `docs/delivery.md`, and the re-aimed pin reads `level: no factory
    installed` where none is.
12. The Codex roles in `overrides.toml` would beat `routes.toml`: they are
    `capacity.toml` rows and routes, and Task 5.2 compares each role.
13. The remainder check's exit 1 is a warning: it informs, never holds a
    switch, and leaves the pin's checks; its test reads the doctor's
    verdict.
14. The unit's quoting: `ExecStart` names a shipped starter script, which
    also keeps the old unit's `env -u` of the store variables.
15. Whether `systemctl --user link` names the profile: read in Task 4.1.
16. Nix's own files in the home: in the manifest as the person's.
17. Wrapping `bd` and Dolt would rename the Dolt server's process: they are
    not wrapped, and inherit the opt-outs from `gc` and the unit; the spec's
    sentence says so.
18. The free-of test's patterns: whole words, and the four lines named with
    their reasons in the allow list.
19. Capacity's old reading refuses `sha:`: the fallback strips it.
20. `city_dir` returns a `Result` and takes its digest through
    `sha256sum`, the crate taking no hash dependency.
21. City capacity's hold is named: `weforge.capacity.hold` on the change
    epic, `pin: switch to <12 hex>`.
22. The candidate is a root while it is checked: `--out-link`.
23. The seam's query adds `--include-ephemeral` and names the roots.
24. The machine module sets the profile only when it does not exist.
25. The account check renders a `city-facts` fragment and restarts the unit
    under a tmux server started from another environment.
26. The system's `gc` and NixOS's unit variable stay until part 7: read in
    Task 5.4, and part 6 removes them.
27. The city's `.gitignore` keeps today's entries.

Declined: none. Two were taken in another form than the review proposed:
13, where the review left the choice open, and 17, where the review's second
choice was taken.

Amended on 2026-11-14 from `personal-pack`'s approved spec of that day
(`docs/superpowers/specs/2026-11-14-personal-pack-design.md`, Findings this
change takes), so that the Mayor's charter survives the cutover in
whichever order the two changes build: the pack's Mayor prompt opens with
the charter's slot, which a test holds there, and the city keeps the import
of its owner's private pack as a path when its copy of the prompt goes
(Decisions "The Mayor", Review Focus 10, Part 2's requirement 3, Tasks 2.3,
3.2, 5.1, 5.2 and 5.4).
