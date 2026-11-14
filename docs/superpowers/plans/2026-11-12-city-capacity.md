# City capacity: implementation plan

Date: 2026-11-12. Status: planned by the Mayor's session on 2026-11-12,
approved by the Mayor on 2026-11-12. Slug: `city-capacity`. Home: weforge-method,
the WeForge pack. A change of the cockpit milestone, planned from the
approved spec `docs/superpowers/specs/2026-11-12-city-capacity-design.md` in
this repository, as revised on 2026-11-12 from this plan's spike.

> **For agentic workers:** parts 1 and 5 are weforge-method rig parts and
> part 6 a weforge-commons rig part, each built by the dispatched path
> (`superpowers-build-from-convoy` over one convoy, slung by the Mayor) from
> the build inputs this plan commits. A task's brief is what its bead
> carries: for parts 1 and 5 with this plan's Global Constraints and
> Decisions, and for part 6 its task's section alone, which is written to
> stand by itself. Parts 2, 3 and 4 are worked by hands and by the Mayor.
> Steps use checkbox (`- [ ]`) syntax.

**Goal:** an hourly order records every provider's gauges; a program prints
the capacity card from the stores, the readings and the routes; a route tool
moves a group of roles between providers within its range and only to a
proven model; the Mayor's fragment runs the city to its subscriptions' burn
with no count of slots; and weforge-commons records that priority orders the
queue.

**Architecture:** part 1 builds, in the pack's crate, `weforge-capacity`
with its entries `meter`, `card`, `route` and `models`, the `capacity-meter`
order, the commands `capacity` and `route`, the `models-current` check and
the two records. Parts 2 and 3 deliver the program to Babbie. Part 4 gives
the city its table, moves the groups' patches into the routes file, and
opens the table's route audit. Part 5 re-pours the fragment and the hand's
prompt, slung as the proving run of the pairs in use. Part 6 accepts
weforge-commons' record and rewrites CONTRIBUTING, slung as the standing
set's other proving run.

**Tech Stack:** Gas City 1.5.1+7497, bd 1.3.2, Dolt 2.6.2, pinned in
pentaxis93-nix-config; gascity-packs at `0b0d962`; both WeForge packs at the
city's pin until part 4; Rust 1.98.1 in the pack's crate, its one change of
dependency being `toml`, moved from the dev-dependencies to the
dependencies, already in `Cargo.lock` (weforge-commons' ADR 0014 counts
upkeep, not crates); `curl` for HTTPS, as the channel's carrier runs it;
POSIX `sh` for command shims and the check's script; Nix flakes; Radicle
1.10.3.

**Spec:** `docs/superpowers/specs/2026-11-12-city-capacity-design.md`
(weforge-method).

## Global Constraints

Every dispatched task's brief includes these.

- Gas City 1.5.1+7497, bd 1.3.2 and Dolt 2.6.2 are pinned in
  pentaxis93-nix-config. Gas City's source at v1.5.1 is at
  `/var/mnt/scratch/gascity-src/gascity`, read only; nothing in this change
  edits upstream or prepares a contribution.
- The principles bind every task: a distribution supplies the minimum glue,
  users adapt to the system, and a program reports the facts and the Mayor
  makes the decisions. Nothing in this change acts on a threshold.
- Claude's access token is read from `$HOME/.claude/.credentials.json`
  (`claudeAiOauth.accessToken`) inside the one function that uses it, given
  to `curl` on standard input as a configuration line (`header =
  "Authorization: Bearer <token>"`) and in no argument, and dropped. It is
  never printed, logged, written to a file, put in an error or a test
  fixture, and nothing refreshes or rewrites it. `curl`'s own output and the
  response's body never go into an error.
- The city's scope is bridged to the public weforge repository and a rig's
  scope to its repository: every bead, mail, patch, commit message, report
  and test fixture is public text, names the change by its slug,
  `city-capacity`, never by a store ID, and carries no credential, key or
  ping URL. No meter's figures go into the store: not in a bead, a comment, a
  mail, an order's output or a commit; the card prints them to the Mayor
  alone.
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
  `CARGO_TARGET_DIR=/var/mnt/scratch/city-capacity/target`. A tool call ends
  after ten minutes, so `nix flake check` is started detached (`setsid -f
  nohup nix flake check < /dev/null >
  /var/mnt/scratch/city-capacity/<task>-check.log 2>&1`) and read from the
  log's end. One Nix command at a time; `free -m` first, stop below 1 GiB
  available.
- Programs start children as the pack's programs do (`src/process.rs`,
  `run_bounded` for anything that reaches the network), with an explicit
  environment and `gc --city <city>` on every call, and name the rig in
  every store call (`gc --city <city> bd --rig <rig> ...`).
- Tests run programs against the test double (`src/bin/test_double.rs`,
  answers mode, which already reads `curl --config -`), in `tests/wake.rs`'s
  and `tests/stop.rs`'s style; files a test needs (a credentials file, Codex
  session files, a city's `capacity.toml`) are made in a temporary
  directory, the credentials file holding a made-up token. Prompt and
  fragment tests squash the text and assert phrases, in `tests/fragment.rs`'s
  style.
- The build runs on `main` as it stands at the sling. Clean close's part 1
  may land before or after part 1 here: where it has landed, `src/version.rs`
  gives every program its `--version` and the program lists hold
  `weforge-close` and `weforge-pin`. A brief that changes a shared file
  (`src/lib.rs`, `Cargo.toml`, `README.md`, `docs/delivery.md`,
  `tests/pack.rs`, the fragment) names its change by content, and the task
  applies it to the text it finds.
- The spec is on weforge-method's `main` at its path. A brief that names a
  passage of it, as "the spec's "The card"", means that passage, read there
  whole; the brief and the Decisions win where they are more exact.
- Historical records under `docs/evidence/` and `docs/superpowers/` keep
  their words; only the documents a task names are rewritten.
- A part's blockers form one chain: each task is blocked by the one before
  it alone.

## Review Focus

Inputs the spec implies that no task's tests exercise by themselves; each
line's test is added to the task that owns it.

1. **A routes file absent, empty or short.** Every load of the city's
   configuration fails while `city.toml` names an absent fragment, and an
   empty one moves every role to the workspace's default. `route` writes the
   whole file by rename before any `gc` call, never writes one missing a role
   of the table, and refuses to remove it (Task 1.5).
2. **The token in no text.** On a 200, a 401, a body of the wrong shape, a
   `curl` that fails and a `curl` that times out, the made-up token appears
   in no argument of the call log, no output, no error and no line of the
   readings file (Tasks 1.2, 1.7).
3. **Claude's reset moves by a second.** Readings of one window whose
   `resets_at` differ by up to a second are one window to the projection, and
   a reset that moved by a week is a new window (Task 1.3).
4. **A meter that failed after good readings.** Within two hours of its last
   good reading the row is worked from it and names the failure's kind;
   past two hours it shows that reading with `as of` and its time and the
   kind, with no projection, spare or word; a meter never read shows as
   missing (Tasks 1.3, 1.6).
5. **A line nobody looks idle on.** A change with a step in `blocked`, or a
   build running in a rig with no task in progress, is never `idle` (Task
   1.4).
6. **A proof left behind.** A routes file holding a proof's entries whose
   task is closed is warned of in `route show` and on the card's Routes line,
   and its rig still runs the proof's models until `route proved` or `route
   failed` removes them (Tasks 1.5, 1.6).

---

## What the spike settled

Run on 2026-11-12, 18:56Z to 22:46Z with a pause, from Babbie, by this
plan's session; the log, item by item with each command and its result, is
`/var/mnt/scratch/city-capacity/plan/notes.md` and `results.md`, the traces
and probes under `spike/` beside them. Every `gc` call in the scratch city
ran under `env -i` with `HOME`, `XDG_RUNTIME_DIR`, `TMUX_TMPDIR` and
`GC_HOME` inside the spike, traced for every exec and connection; the
scratch city was a clone of the city's repository at `2a12c85` with each rig
bound to an empty scratch directory and its own workspace name. No command
named the running city except reads, nothing registered with a supervisor,
no session of the running city was touched, and no scratch process outlived
its command.

- **The routes in a fragment (run).** With `include =
  [".gc/capacity/routes.toml"]` at the top of the copy's `city.toml`, an
  untracked file under the ignored `.gc/`, holding the fifteen `rig = "*"`
  patches moved out of `city.toml`, every agent's provider, model and effort
  in `gc config show` was identical to the city's. The file absent: `gc
  config show` and `gc rig list` exit 1, `loading fragment ... no such file
  or directory`; `gc lint` passes, since it does not compose the
  configuration. The file empty: the configuration loads and the fifteen
  roles fall to the workspace's provider and model. Two `rig =
  "weforge-method"` tables after the `rig = "*"` ones moved that rig's
  implementation worker to Claude's Sonnet and its code reviewer to Opus, and
  no other rig's. Read in `internal/config/compose.go` (`LoadWithIncludes`,
  `mergeFragment`) and `internal/config/patch.go` (`ApplyPatches`,
  `applyAgentMutation`): a fragment's patches apply after `city.toml`'s in
  order, and `option_defaults` merge key by key. **Settled:** the routes file
  is a fragment outside git; it is written before `city.toml` names it and
  never left absent or short; the spec's fallback of a tracked file is not
  needed (Decisions "The routes file").
- **The reload (read; the help run).** A session's start command, which
  carries its model, is in the configuration hash Gas City records for it
  (`cmd/gc/session_hash.go`), so a changed model is drift; a plain reload
  drains drifted sessions, and `gc reload --soft` writes the new hash onto
  every open session and cancels queued drift drains
  (`cmd/gc/soft_reload.go`). Not run: reload needs a controller (`connecting
  to controller ... (is the controller running?)` in the copy), and a
  controller for a scratch city is a supervisor's. **Settled:** `route`
  reloads with `gc --city <city> reload --soft`; part 4's first reload and
  part 6's proof observe it (Left to the builder).
- **The order's process and Claude's endpoint (read and run).** An exec
  order runs `sh -c` with the supervisor's environment and Gas City's
  variables over it (`cmd/gc/order_dispatch.go` `shellExecRunner`,
  `cmd/gc/order_store.go`); Babbie's supervisor runs as `pentaxis93` with
  `HOME=/var/home/pentaxis93`, and the credentials file is that user's, mode
  0600. From `env -i` with that `HOME` and the supervisor's `PATH`, `curl`
  with the token on its standard input answered 200 at 21:53Z. `limits`
  held `weekly_all` and `weekly_scoped`, the scoped row naming its model in
  `scope.model.display_name` (`Fable`) with `scope.model.id` null;
  `resets_at` carried fractional seconds that moved by about a second from
  call to call; `seven_day_breakdown` held `window_started_at` and `as_of`.
  A made-up token was answered 401, `{"type":"error","error":{"type":
  "authentication_error","message":"OAuth access token is invalid."}}`.
  **Settled:** the reader's fields and its kinds of failure (Decisions "The
  readers"); an expired token's own answer is left to the first quiet
  stretch.
- **Claude's token (observed and read).** The credentials file was written
  at 14:44:37Z with `expiresAt` 22:44:37Z, was not rewritten through the
  afternoon of sessions, and was rewritten at 22:40:58Z, 3 minutes 39
  seconds before its expiry and while the Mayor and this session were
  working, with `expiresAt` 2026-11-13T06:40:58Z; its keys hold a
  `refreshToken` beside the access token. A working session renews it
  before it runs out; a quiet stretch past its expiry was not seen. Claude Code 2.1.312 offers `claude auth status`, which may renew the
  token without spending any; the spike may not run a command that could, so
  that run is the Mayor's (Left to the Mayor). The meter never renews it.
- **The model lists (run).** Claude's `GET /v1/models?limit=100`, with the
  same token and header and `anthropic-version: 2023-06-01`, answered 200
  with each model's `id` and `created_at`: `claude-fable-5-2`,
  `claude-opus-5-5`, `claude-sonnet-5-5` and `claude-haiku-5-5` the newest of
  their families. Codex keeps `~/.codex/models_cache.json`, rewritten when it
  runs (`fetched_at`, `client_version` 0.167.0), whose visible models are
  `gpt-6.1-sol`, `gpt-6-astra`, `gpt-6.1-terra`, `gpt-6-sol`, `gpt-6-luna`
  and the `gpt-5.6` family. No token was spent. **Settled:** Terra is
  `gpt-6.1-terra`, Luna `gpt-6-luna`, and how the check reads each list
  (Task 1.7).
- **The part rule against the stores (run, reads).** Every scope read on
  2026-11-12 at 22:00Z: the line rule found seven lines, and the part rule
  found the parts of every change planned since loop-in-city. Three older
  beads stand for parts without being parts by it (stability-sweep-1's city
  part as three tasks beneath the epic, its single-task part, and
  github-adapter's city part as two tasks), and findings filed beneath an
  epic are rightly none. No deploy phase bead has children and no deploy
  task carries a mark. **Settled:** the rule stands, the three are brought
  level by the Mayor, and a deploy task carries the label `deploy`
  (Decisions "Deploy tasks").
- **The pack's state directory (seen on the machine).** Gas City names the
  directory it gives a pack's order and command (`GC_PACK_STATE_DIR`) by the
  pack's cached copy (`internal/citylayout/runtime.go`): the city's
  `.gc/runtime/packs/` holds nine directories of weforge-method, one for each
  pin it has run, each with its own `watchdog.json`, and the wake's cursors
  only in the current pin's. **Settled:** the readings and the routes live
  in a directory the city's table names, which a pin move leaves where it is
  (Decisions "The directory").

## Decisions this plan makes

Within the spec and its "Left to the builder", settled here so that every
brief can carry them.

- **`weforge-capacity`'s interface.** A program of the crate, `src/capacity.rs`
  with its parts in `src/capacity/`, and `src/bin/capacity.rs`, parsed with
  clap as `src/bin/stop.rs` is:
  - `weforge-capacity meter [--city <path>]`
  - `weforge-capacity card [--json] [--city <path>]`, run as `gc
    weforge-method capacity` through `commands/capacity/run.sh` (`exec
    weforge-capacity card "$@"`)
  - `weforge-capacity route show|set|prove|proved|failed ... [--city
    <path>]`, run as `gc weforge-method route` through
    `commands/route/run.sh` (`exec weforge-capacity route "$@"`)
  - `weforge-capacity models [--city <path>]`, which the `models-current`
    check runs.

  The city is `--city`, else `GC_CITY`, refused without either. Exit 0 done;
  1 a command it ran failed, after every later step has run; 2 a refusal or
  invalid arguments, before anything is changed.
- **The city's table** is `<city>/capacity.toml`, tracked in the city's
  repository, read with the `toml` crate:

  ```toml
  dir = "/var/home/pentaxis93/cities/weforge/.gc/weforge-capacity"
  target = 95
  ahead = 97          # a projection above it is ahead
  behind = 90         # a projection below it is behind
  stale_hours = 2
  builds = 2          # rig builds Babbie carries at once
  mayor_provider = "claude"
  gated = "claude:Fable"
  brainstorm_cost = 2

  [providers.claude]
  reader = "claude-oauth-usage"
  [providers.codex]
  reader = "codex-session-files"

  [classes.premium]
  claude = { id = "claude-fable-5-2", name = "Fable" }
  codex = { id = "gpt-6-astra", name = "Astra" }
  [classes.heavyweight]
  claude = { id = "claude-opus-5-5", name = "Opus" }
  codex = { id = "gpt-6.1-sol", name = "Sol" }
  [classes.middleweight]
  claude = { id = "claude-sonnet-5-5", name = "Sonnet" }
  codex = { id = "gpt-6.1-terra", name = "Terra" }
  [classes.lightweight]
  claude = { id = "claude-haiku-5-5", name = "Haiku" }
  codex = { id = "gpt-6-luna", name = "Luna" }

  [groups.implement]
  roles = ["gc.run-operator", "gc.implementation-worker", "gc.publisher",
           "superpowers.implementer", "superpowers.finisher",
           "superpowers.review-fixer"]
  min = "middleweight"
  max = "heavyweight"
  formula = "superpowers-build-from-convoy"
  default = "gpt-6.1-sol"
  standing = ["gpt-6.1-sol", "claude-sonnet-5-5"]
  effort = { claude = "high", codex = "high" }

  [groups.review]
  roles = ["gc.implementation-reviewer", "gc.design-implementation-reviewer",
           "gc.design-test-risk-reviewer", "gc.quality-judge",
           "gc.review-synthesizer", "superpowers.code-reviewer",
           "superpowers.code-quality-reviewer", "superpowers.plan-reviewer",
           "superpowers.spec-reviewer"]
  min = "heavyweight"
  max = "heavyweight"
  formula = "superpowers-build-from-convoy"
  default = "gpt-6.1-sol"
  standing = ["gpt-6.1-sol", "claude-opus-5-5"]
  effort = { claude = "high", codex = "medium" }

  [groups.janitor]
  roles = ["dog"]
  min = "lightweight"
  max = "middleweight"
  formula = "the dog's orders"
  default = "claude-sonnet-5-5"
  standing = ["claude-sonnet-5-5"]
  effort = { claude = "high", codex = "high" }
  ```

  `dir` is absolute, or relative to the city's root. A model's provider and
  class are the column and row of `classes` that hold its `id`; a model the
  classes do not hold is refused wherever it is named. The janitor's
  standing set names Claude's model alone, since no Codex model below Sol
  can be routed while Codex's command override stands. A table that fails to
  parse, names a reader the program lacks, or gives a group a `default` or
  `standing` model outside its range is refused, exit 2, by every entry.
- **The directory.** The table's `dir` holds `readings.jsonl`,
  `routes.json` and `routes.toml`, made with mode 0700 when absent. Gas
  City's `GC_PACK_STATE_DIR` is not used, since it moves at every pin move.
  The order takes no override.
- **The readings file** is JSON lines, one per meter and run, appended under
  an exclusive `flock` on `readings.jsonl.lock` as the wake locks its state:
  `{"at":"<run, UTC to the second>","provider":"claude","meter":"claude",
  "percent":85,"resets_at":"2026-11-13T14:00:01Z","window_seconds":604800,
  "gauge_at":"2026-11-12T21:53:13Z"}`, or for a failure
  `{"at":...,"provider":"claude","failure":"unauthorized"}`. `percent` is a
  whole number; `resets_at` and `gauge_at` are truncated to the second;
  `window_seconds` and `gauge_at` are omitted where the reader does not know
  them. A meter's name is the provider's for its main meter and
  `<provider>:<name>` for another, `claude:Fable` and `codex:secondary` on
  the day. Each run, after appending, rewrites the file by rename without
  the lines whose `at` is more than 56 days old. Failure kinds:
  `unauthorized`, `shape`, `http-<status>`, `unreachable`, `no-credentials`,
  `no-gauge`.
- **The readers.** `claude-oauth-usage`: the token as the Global Constraints
  say; `curl --silent --show-error --fail-with-body --max-time 30 --config -
  -H "anthropic-beta: oauth-2025-04-20" -w "\n%{http_code}"
  https://api.anthropic.com/api/oauth/usage` under `run_bounded` with a
  35-second bound, the last line of standard output the status. 200 with a
  `limits` array: each row of kind `weekly_all` is the meter `claude`, each
  of kind `weekly_scoped` the meter `claude:<scope.model.display_name>`, its
  `percent` and `resets_at`, `window_seconds` the reset less
  `seven_day_breakdown.window_started_at`, `gauge_at`
  `seven_day_breakdown.as_of`; any of those missing or of the wrong type, or
  no row, is `shape`. 401 or 403 is `unauthorized`, another status
  `http-<status>`, `curl` failing to answer `unreachable`, no readable token
  `no-credentials`. `WEFORGE_CAPACITY_CLAUDE_URL` replaces the base
  `https://api.anthropic.com` for the tests alone. `codex-session-files`:
  among the ten newest files under `$CODEX_HOME/sessions` (else
  `$HOME/.codex/sessions`), `*/*/*/*.jsonl`, the newest line holding a
  `rate_limits` object with `primary`, as `meter.py` at
  `/var/mnt/scratch/archive/capacity/` reads it: `primary` is the meter
  `codex`, `secondary` where present `codex:secondary`, each with
  `used_percent` rounded, `resets_at` (epoch seconds), `window_minutes` × 60
  and the line's `timestamp` as `gauge_at`. A window whose reset has passed
  is recorded with `percent` 0 and no `resets_at`. No such line is
  `no-gauge`.
- **The meter's lines,** one each on standard output, with no figure in
  them since an order's output may reach the store: `recorded: <meter>` and
  `failed: <provider> <kind>`. Exit 0 whenever the file was written, failed
  readings included; 1 when it could not be.
- **The burn.** For each meter, the newest reading of the newest run that
  read it. With `t` that run's time, `R` its reset, `W` its window and
  `S = R - W`, `gone = (t - S) / W`. Readings are of one window when their
  resets differ by at most 60 seconds. The window's rate is `percent / (t -
  S)`; the day's rate is `(percent - p0) / (t - t0)` with `p0, t0` the
  earliest reading of the same window at or after `t - 24 h`, and is the
  window's rate when `t - S` is under 24 hours or `t - t0` under an hour.
  The projection is `percent + (rate_window + rate_day) / 2 × (R - t)`,
  rounded. `to spare` is `target - projection`. Words on the provider's
  meter with the longest window: `over` above 100, `ahead` above `ahead`,
  `on pace` from `behind` to `ahead`, `behind` below `behind`, `early` with
  no projection while `gone < 0.1`. A shorter window shows `over` above 100
  and no other word. The gated meter shows no projection and no word but
  `gated`, its spare `target - percent`. A meter whose newest good reading
  is older than `stale_hours` shows `as of <Ddd HH:MMZ>` and nothing
  computed; a provider whose newest run failed adds `· <kind> since <Ddd
  HH:MMZ>` (the first of the failures that followed its last good reading)
  to each of its rows, computed or not. A reading with no `resets_at` (a
  Codex window whose reset passed) shows its `0%` and `resets unknown`,
  with nothing computed. The rows are every meter the readings name, and
  for each provider of the table with none, one row under the provider's
  own name: `missing: <kind>` when it has only failures, `missing: never
  read` when it has nothing, and `no gauge` when its reader is `none`.
- **Lines, stages and parts** are the spec's rules, read from `gc --city
  <city> bd list --all --json -n 0` in the city's scope and, once per rig of
  `gc --city <city> rig list --json`, `gc --city <city> bd --rig <rig> list
  --all --json -n 0`. A line is an epic of the city's scope whose status is
  `open`, `in_progress` or `blocked`, whose priority is below 4, and which
  has a child labelled `phase:brainstorm`, `phase:plan`, `phase:build` or
  `phase:deploy`. Its slug is the epic's one label with no `:`. Its stage
  is read from the first of its phase beads, in that order, that is not
  closed:

  | First phase bead not closed | Its status | Stage, note |
  | --- | --- | --- |
  | brainstorm | open | briefed |
  | brainstorm | in progress | brainstorm |
  | plan | open | queued, `waits for its plan` |
  | plan | in progress | plan |
  | build | open | queued, `planned, waits to build` |
  | build | in progress | build |
  | deploy | open | deploy, `waits` |
  | deploy | in progress | deploy |

  A line with every phase bead closed, its deploy's or, planned with no
  deploy, its build's, holds no stage and is not listed: its epic stays open
  only for its follow-up checks, which are the Mayor's. Queues count `briefed`
  for the operator and `queued` for the city. A part is, in a rig's scope,
  an epic labelled with the slug and a `member:` label; in the city's scope,
  a child of the line's epic with no `phase:` label that has children of
  its own or a `member:` label. A part's tasks are its children; a task of
  the change is any bead labelled with the slug. Lines in a stage run by
  priority, then by creation. A part is being built
  when it is open and one of its tasks is no longer `open`. The bar has a
  cell per part, `▮` closed and `▯` not, ten cells beyond ten parts with
  `round(closed × 10 / parts)` filled; a change of one part, and the tasks
  that follow the bar, count tasks.
- **Deploy tasks** carry the label `deploy`, given by the change's plan.
  This plan gives it to Task 3.2.
- **Why a line waits,** on lines in build and deploy: `parked` when a bead
  labelled with the slug is `blocked`, or a step in `blocked` with
  `gc.root_bead_id` resolves to the change through its build root as the
  wake's sweep resolves it; `held: <reason>` when the epic's metadata holds
  `weforge.capacity.hold`; `idle` when neither holds, no bead labelled with
  the slug is `in_progress` and no build of the change is running. A build is
  running in a rig when its scope holds a bead not closed with metadata
  `gc.kind=workflow` and `gc.input_convoy_id`, a build root; its change is
  the one the wake's `slug` gives it.
- **The wake's resolution, shared.** `build_root`, `slug` and `rig_of` move
  from `src/wake.rs` to `src/workflow.rs` as public functions over a trait
  `pub trait StoreRead { fn json(&self, args: &[&str]) -> Result<Value,
  String>; fn show(&self, id: &str, rigs: &Value) -> Result<Value, String>;
  }`, which the wake implements; `tests/wake.rs` passes unchanged.
- **Limits.** `builds <n> of <table's builds>: <rigs>`: the rigs with a
  running build; `hands <n>`: the hands named by `weforge.charge.hand` on
  beads open, in progress or blocked in any scope, each hand once, whatever
  its charge (a part, a task, an audit or a fix), save a brainstorm's hand,
  which `brainstorms <n>` counts: phase beads `phase:brainstorm` in progress.
- **The card's text** is the spec's from `Queues` down, its columns as the
  spec's example; the Mayor heads it with `Capacity · <Ddd DD Mon,
  HH:MMZ>` and the Room line. `--json` prints `{"at", "queues": {"briefed",
  "queued"}, "pipeline": [{"stage", "lines": [{"slug", "priority", "note",
  "parts": {"closed", "total"}, "tasks": {"closed", "total"}, "deploy":
  {"closed", "total"}, "reason": {"kind", "text"}}]}], "burn": [{"label",
  "meter", "state", "percent", "gone", "projection", "spare", "word",
  "resets_at", "as_of", "failure"}], "routes": [{"group", "model",
  "alternate", "proven"}], "warnings": [...], "limits": {"builds", "rigs",
  "hands", "brainstorms"}}`, store IDs nowhere in either. A scope it could
  not read prints `unreadable: <scope>` after the card and exits 1. A
  meter's label is the part after `:`, else the provider's name
  capitalized.
- **The routes file.** `routes.json` is the routes' state, written whole by
  rename: `{"city": {"<group>": "<model>"}, "roles": {"<role>": "<model>"},
  "rigs": {"<rig>": {"groups": {...}, "roles": {...}}}, "proofs":
  {"<task>": {"rig": "<rig>", "pairs": {"<group>": "<model>"}}}}`.
  `routes.toml` is rendered from it and the table, whole, by rename, before
  any `gc` call: a header comment that `weforge-capacity route` writes it
  and `city.toml` includes it, then one `[[patches.agent]]` per role of every
  group with `rig = "*"`, `name`, `provider` and `option_defaults = { model,
  effort }` (the group's effort on the model's provider), then the city's
  role entries, then each rig's group and role entries with `rig =
  "<rig>"`, then each proof's with `rig = "<rig>"` (`rig = "*"` for the
  janitor's city proof, as its group's entry has: Gas City matches `*` to
  every rig and the city, so both reach the city's `dog`), each table
  preceded by a comment naming its group and, for a proof, `proof`.
  Absent, the state is the table's
  defaults. A rendering missing a role of the table is a bug the tests pin;
  nothing removes the file.
- **Proven.** A pair is `<group>=<model>` at the group's effort on the
  model's provider. It is proven when a bead labelled `route-proof` in the
  city's scope, closed, with `weforge.capacity.proof.result=proved` and the
  pair in `weforge.capacity.proof.pairs` and a `weforge.capacity.proof.merge`
  or, for the janitor's city proof alone, a `weforge.capacity.proof.run`,
  was created after the newest bead labelled `route-audit` (any status).
  Read with `gc --city <city> bd list --label route-proof --all --json -n
  0` and the same for `route-audit`.
- **One route change at a time.** Every form of `route` that writes takes an
  exclusive `flock` on `<dir>/routes.lock` before it reads the state and
  holds it until its reload has returned, so that two swaps never write
  over each other; a form that cannot take it in 30 seconds is refused.
- **The `route-proof` task:** city scope, type task, P1, labels
  `route-proof`, title `weforge: route proof of <pairs> in <rig>`,
  metadata `weforge.capacity.proof.rig`, `weforge.capacity.proof.pairs`
  (`implement=claude-sonnet-5-5@high review=claude-opus-5-5@high`),
  `weforge.capacity.proof.formula`, `weforge.capacity.proof.pins`
  (`weforge-method:<12 hex> gascity-packs:<12 hex>`, the `version`s of
  `[imports.weforge-method]` and `[imports.gc]` in the city's `pack.toml`),
  and on its close `weforge.capacity.proof.result` (`proved` or `failed`)
  and `weforge.capacity.proof.merge` (40 hex), or for the janitor's city
  proof `weforge.capacity.proof.run` (the order run it names, in the
  Mayor's words, with no figure). Its description names the rig, the
  formula, the pairs and the pins, that nothing else is slung in the rig
  while it is open, and, for a Codex pair while the override stands, that a
  resumed session runs Sol at high. Close reasons: `Proved by the merge
  <commit>`, `Failed: <reason>`.
- **The capacity bead:** the open bead labelled `capacity` in the city's
  scope, else made by `route set` as a task at P2 titled `weforge: the
  city's capacity, and the record of its route swaps`. A swap is
  `gc --city <city> bd comments add <bead> "route set <group|role> <model>
  [in <rig>]: <reason>"`.
- **Codex's command override** is read from `city.toml`'s
  `[providers.<provider>] resume_command`: a `--model <id>` in it is the
  override's model, and `route set` and `route prove` refuse another model
  of that provider while it stands, naming the override.
- **`route`'s lines:** `show` prints per group `<group>  <model>@<effort>
  (<name>)  range <min>..<max>`, then per model of the classes within the
  range `  <model>@<effort>  proven by <12 hex>` or `unproven`, then each
  rig's entry `  in <rig>: <model> (<proof|set>)`; `warning: proof <task>
  is closed and its entries remain in <rig>`. The other forms print
  `set: <group|role> <model>@<effort> for <the city|rig>`, `opened:
  route-proof <task>`, `sling: <formula> in <rig>, alone, until the proof
  ends`, `closed: route-proof <task> <proved|failed>`, `removed: proof
  entries in <rig>`, `reloaded: soft`, `warning: the reload could not
  keep <sessions>; they may drain` when Gas City's standard error says
  `soft reload: failed to accept config drift` (the session names after
  it), `recorded: capacity <bead>`,
  `refused: <why>`, then the routes as `show` prints them. These lines name
  store IDs and are the Mayor's, never public text.
- **`models`' lines:** `newer: <provider> <family> <newest id> than
  <table's id>`, `unknown: <agent> runs <model>, which the table does not
  hold` (every agent's and provider's `option_defaults.model` in `gc --city
  <city> config show`), `stale: <provider>'s model list was fetched <date>`,
  `unreadable: <provider> <kind>`; `level` when none. Its first line is
  always the count of each, `<n> newer, <n> unknown, <n> stale, <n>
  unreadable`, the lines above after it. Exit 0 level, 1 a
  warning, 2 nothing could be read. A family is `claude-<family>-...` and
  `gpt-<version>-<family>`; the newest Claude model of a family has the
  latest `created_at`, the newest Codex one the highest version among
  visible models.
- **The `capacity-meter` order,** `orders/capacity-meter.toml`: `scope =
  "city"`, `no_work_gate = true`, `trigger = "cooldown"`, `interval = "1h"`,
  `timeout = "2m"`, `exec = 'weforge-capacity meter'`.
- **The records.** weforge-method: *A city's capacity is its subscriptions'
  burn, read by a meter, shown by a card and steered by the Mayor*, with the
  readers and the undocumented endpoint as a dependency taken knowingly;
  *A route's proof belongs to a pair and is kept standing*, amending ADR
  0024. weforge-commons: the record proposed on its branch, accepted by part
  6, amending its ADR 0013. Each at its series' next free number at the
  build.
- **weforge-commons' record merges with the build inputs.** Its proposal,
  `docs/adr/0027-a-city-s-capacity-is-its-subscriptions-burn-and-priority-orders-the-queue.md`
  (Proposed) with its README row, is on weforge-commons' branch
  `city-capacity` beside part 6's build inputs, so the one merge that gives
  part 6's sling its inputs lands the record as Proposed; part 6 accepts it,
  amends ADR 0013 and rewrites CONTRIBUTING.
- **The pin.** Part 4 needs the city's pin at part 1's merge or later. Where
  clean close's `pin` order is delivered it moves the pin; otherwise the
  Mayor moves it by `docs/delivery.md` step 3.

## Parts, in order

Each part's work in its repository goes on a branch named below; for the
dispatched parts 1, 5 and 6 the dispatched path cuts each task's worktree
from the forge's default branch or from its blocker's head, and publish
proposes the part.

### Part 1: weforge-method, the program

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 1.1 to 1.8 in that order,
`superpowers-build-from-convoy`, `nix flake check` at publish's preflight,
publish merging through the forge, the Mayor slinging and touching nothing
until the merge. `artifact_root=docs/superpowers/builds/city-capacity-program/`.
Its order and commands call a program Babbie does not have until part 3's
deploy. The part is done when the program, the order, the commands, the
check and the two records are on `main`.

**Requirements**

1. `weforge-capacity` reads the city's table and keeps the readings file in
   the directory the table names.
2. `weforge-capacity meter` and its hourly `capacity-meter` order record
   every provider's gauges through its reader, Claude's and Codex's, and the
   kind of each failure, with no token or figure in any text.
3. The burn of each meter is worked from the readings by the spec's rule.
4. The pipeline, each line's progress and why it waits, and the limits are
   read from every scope by the spec's rules.
5. `weforge-capacity route` and its command keep the routes file and its
   state, set a group or a role within its range on a proven model, and
   open and end a proof.
6. `weforge-capacity card` and its command print the card from Queues down
   and, with `--json`, the same facts as data.
7. The `models-current` check warns of a newer model, a model the table
   lacks and an old model list.
8. Two records in this repository's series state the capacity and the
   standing proofs, and the README and the roadmap describe the program.

#### Task 1.1: the table, the directory and the readings file

**Covers:** 1

**Files:**
- Create: `src/capacity.rs`, `src/capacity/table.rs`, `src/capacity/readings.rs`, `src/bin/capacity.rs`, `tests/capacity_table.rs`
- Modify: `src/lib.rs`, `Cargo.toml` (the binary `weforge-capacity`; `toml` moved to `[dependencies]`), `README.md` and `docs/delivery.md` (the program lists)

**Brief:**

The program's frame (Decisions on the interface, the table, the directory
and the readings file). `src/bin/capacity.rs` parses the four entries with
clap; this task makes `meter`, `card`, `route` and `models` print `not yet`
and exit 2 until their tasks. `src/capacity.rs`: `pub fn run(args: Args, env:
&Env) -> i32` and `pub fn city(args_city: Option<&Path>, env: &Env) ->
Result<PathBuf, String>`. `src/capacity/table.rs`: `pub struct Table`
holding every key of the Decisions' example, `pub fn load(city: &Path) ->
Result<Table, String>` reading `<city>/capacity.toml`, and `impl Table { pub
fn dir(&self, city: &Path) -> PathBuf; pub fn model(&self, id: &str) ->
Option<Model>; pub fn group_of_role(&self, role: &str) -> Option<&str> }`,
`Model { id, name, provider, class }`, the classes ranked lightweight,
middleweight, heavyweight, premium; refusing what the Decisions refuse.
`src/capacity/readings.rs`: `pub enum Reading { Meter { at, provider,
meter, percent, resets_at, window_seconds, gauge_at }, Failure { at,
provider, failure } }` with serde in the Decisions' JSON form, `pub fn
append(dir: &Path, readings: &[Reading], now: Utc) -> io::Result<()>` (lock,
append, prune 56 days, rename) and `pub fn load(dir: &Path) ->
io::Result<Vec<Reading>>` (a line that does not parse is skipped).
`Cargo.toml` gains the binary and moves `toml = "0.8"` to
`[dependencies]`. The README's list of the programs and `docs/delivery.md`'s
lists and `command -v` line gain `weforge-capacity`, and the counts rise by
one, since `tests/pack.rs` requires every installed program there; Task 1.8
describes it.

Tests in `tests/capacity_table.rs`: `the_weforge_table_loads_with_its_groups_and_classes`
(the Decisions' example: `model("gpt-6.1-terra")` is Codex's middleweight,
`group_of_role("dog")` is `janitor`); `a_default_outside_its_range_is_refused`;
`an_unknown_reader_is_refused`; `a_relative_dir_is_the_city_s`;
`readings_append_and_load_in_order`; `readings_older_than_eight_weeks_are_dropped`;
`an_unparsable_line_is_skipped`; `the_city_comes_from_the_flag_else_gc_city_else_refused`.
The `not yet` stubs carry no test of their own: each later task's tests
replace them.

Verify: `cargo test --test capacity_table --test pack`.

Commit: subject `Add weforge-capacity with the city's capacity table and its readings file`.

- [ ] **Step 1: write the tests**; expected: fail to build.
- [ ] **Step 2: write the frame, the table and the readings file.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.2: the readers, `meter` and the `capacity-meter` order

**Covers:** 2

**Files:**
- Create: `src/capacity/readers.rs`, `src/capacity/meter.rs`, `orders/capacity-meter.toml`, `tests/capacity_meter.rs`
- Modify: `src/capacity.rs`, `tests/order.rs`

**Brief:**

The meter (the spec's "The meter", as revised from the spike; Decisions on
the readers and the meter's lines). `src/capacity/readers.rs`: `pub fn
read(reader: &str, provider: &str, env: &Env, now: Utc) -> Vec<Reading>`
dispatching on `claude-oauth-usage` and `codex-session-files`, each as the
Decisions say; and `pub fn claude_get(path: &str, env: &Env) ->
Result<(u16, String), Failure>`, the one function that reads the token,
which Task 1.7 also uses for `/v1/models`. `src/capacity/meter.rs`: `meter`
loads the table, runs every provider's reader (a provider whose reader is
`none` records nothing), appends every reading with one `at`, prints its
lines and exits as the Decisions say. `orders/capacity-meter.toml` as the
Decisions say, with a comment in `orders/wake-sweep.toml`'s manner that the
city's `capacity.toml` names where the readings go and the order takes no
override.

Tests in `tests/capacity_meter.rs`, with a temporary `HOME` holding a
credentials file with the made-up token `sk-ant-oat01-made-up-for-tests`,
Codex session files, and the double answering `curl`:
`claude_s_two_limits_are_two_meters` (a 200 body with `weekly_all` 86 and
`weekly_scoped` Fable 90, `scope.model.id` null: lines `claude` and
`claude:Fable`, resets truncated to the second, `window_seconds` 604800,
`gauge_at` from `as_of`); `the_token_is_on_curl_s_stdin_alone` (the call
log's arguments hold no token; its stdin's configuration line does);
`a_401_is_unauthorized`; `a_body_without_limits_is_shape`;
`curl_failing_is_unreachable`; `no_credentials_file_is_no_credentials`;
`the_token_is_in_no_text_on_any_path` (for each of 200, 401, shape and a
`curl` exiting 28: the token appears in no output, no readings line and no
argument; Review Focus 2); `codex_s_newest_rate_limits_are_read`
(`primary` and `secondary`, from the newest of three files);
`a_passed_codex_reset_is_an_empty_window`; `no_codex_gauge_is_no_gauge`;
`the_meter_prints_no_figure`; `a_failed_reader_does_not_stop_the_other`;
`what_curl_echoes_reaches_no_text` (the double's `curl` writes the token
and a figure to its standard output and its standard error, then exits 22,
and again exits 28 after a delay past a bound the test sets short: neither
reaches the meter's output, an error or the readings file, since the
reader never puts `curl`'s output or `CommandError`'s `output` into text;
Review Focus 2);
and in `tests/order.rs`'s manner,
`the_capacity_meter_order_runs_hourly_city_scoped`.

Verify: `cargo test --test capacity_meter --test order`.

Commit: subject `Record every provider's gauges hourly with weforge-capacity meter and its order`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the readers, the meter and the order.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.3: the burn

**Covers:** 3

**Files:**
- Create: `src/capacity/burn.rs`
- Modify: `src/capacity.rs`

**Brief:**

The Burn rows' facts, worked from the readings with nothing else read (the
spec's "Burn", Decisions "The burn"). `pub struct Row { label, meter,
state: State, percent, gone, projection, spare, word, resets_at, as_of,
failure }` with `pub enum State { Fresh, Early, Gated, Old, Missing,
NoGauge }`, and `pub fn rows(table: &Table, readings: &[Reading], now: Utc)
-> Vec<Row>`, one per meter any reading names, in the table's provider
order, the provider's meter first.

Unit tests in `src/capacity/burn.rs`, each with readings built in the test:
`the_projection_blends_the_window_s_rate_and_the_day_s` (a window 5 days
gone at 70%, 60% a day earlier: projection 70 + mean(14/day, 10/day) × 2
days = 94, `on pace`, spare 1); `the_first_day_has_one_rate`;
`a_day_of_readings_younger_than_an_hour_uses_the_window_s_rate`;
`under_a_tenth_of_the_window_is_early`; `the_bands_choose_the_word`
(projections 101, 98, 97, 90, 89: over, ahead, on pace, on pace, behind);
`a_gated_meter_shows_its_spare_and_no_projection`;
`a_shorter_window_shows_only_over`; `a_reset_moved_by_a_second_is_the_same_window`
and `a_reset_a_week_later_is_a_new_window` (Review Focus 3);
`a_reading_older_than_two_hours_is_shown_as_of_its_time`;
`a_failure_after_good_readings_shows_the_last_as_of_and_the_kind` and
`a_meter_never_read_is_missing` (Review Focus 4); `a_reader_none_is_no_gauge`.

Verify: `cargo test --lib capacity::burn`.

Commit: subject `Work each meter's burn from its readings by the window's rate and the last day's`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the burn.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.4: the pipeline, the lines' progress and the limits

**Covers:** 4

**Files:**
- Create: `src/workflow.rs`, `src/capacity/pipeline.rs`, `tests/capacity_pipeline.rs`, `tests/fixtures/capacity/` (store listings, reduced)
- Modify: `src/lib.rs`, `src/wake.rs` (the three functions moved, behaviour unchanged), `src/capacity.rs`

**Brief:**

Everything the card says of the work (the spec's "The pipeline" and
"Limits", as revised from the spike; Decisions from "Lines, stages and
parts" to "Limits"). `src/workflow.rs` takes `build_root`, `slug` and
`rig_of` from `src/wake.rs` over the trait `StoreRead`, as the Decisions
say, and the wake implements the trait; nothing else of the wake changes.
`src/capacity/pipeline.rs`: `pub struct Stores { city: Vec<Value>, rigs:
Vec<(String, Vec<Value>)> }`, `pub fn read(city: &Path, env: &Env) ->
(Stores, Vec<String>)` (the scopes it could not read), and the pure `pub fn
pipeline(stores: &Stores, resolve: &dyn Fn(&Value) -> Result<Option<String>, String>) ->
Pipeline` with `Pipeline { lines: Vec<Line>, queues: (usize, usize), limits:
Limits }`, `Line { slug, priority, stage: Stage, note: Option<&'static
str>, parts: (usize, usize), tasks: Option<(usize, usize)>, deploy:
Option<(usize, usize)>, reason: Option<Reason> }`, `Stage` the seven
stages less shaping, `Reason { Parked, Held(String), Idle }`; `resolve`
gives a blocked step's or a build root's slug through `workflow`, as
`workflow::slug` does; an `Err` puts `<rig>: a build's change could not be
read` in `Pipeline`'s `unreadable: Vec<String>`, which the card prints, and
the step or build counts for no line. The stage table, the line and the
part are as the Decisions give them.

Tests in `tests/capacity_pipeline.rs`, from fixtures shaped as `bd list
--json` prints them: `the_first_phase_bead_not_closed_is_the_stage` (each
row of the spec's table); `an_epic_without_phase_beads_is_no_line`;
`a_deferred_or_p4_epic_is_no_line`; `rig_parts_are_found_by_slug_and_member`;
`city_parts_are_children_with_tasks_or_a_member_label`; `findings_beneath_the_epic_are_no_part`;
`the_bar_counts_parts_and_then_the_started_parts_tasks`;
`one_part_counts_its_tasks`; `eleven_parts_scale_to_ten_cells`;
`deploy_counts_the_tasks_labelled_deploy`; `a_blocked_step_parks_its_change`,
`a_running_build_with_no_task_in_progress_is_not_idle` and
`a_line_with_nothing_running_is_idle` (Review Focus 5); `a_hold_shows_its_reason`;
`queues_count_briefed_and_queued`; `limits_count_rigs_building_hands_on_parts_and_brainstorms`
(a hand charged on a plan's phase bead is not counted). `cargo test --test
wake` passes unchanged.

Verify: `cargo test --test capacity_pipeline --test wake`.

Commit: subject `Read the pipeline, each line's progress and the limits from every scope, sharing the wake's resolution of a build's change`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: move the wake's three functions, then write the pipeline.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.5: `route`, the routes file and the proofs, with its command

**Covers:** 5

**Files:**
- Create: `src/capacity/routes.rs`, `commands/route/run.sh`, `commands/route/help.md`, `tests/capacity_route.rs`
- Modify: `src/capacity.rs`, `src/bin/capacity.rs`

**Brief:**

The route tool (the spec's "The routes and their tool" and "Standing
proofs", as revised from the spike; Decisions from "The routes file" to
"`route`'s lines"). Every form first loads the table and the state, and
writes `routes.toml` when it is absent or differs from the rendering,
before it runs any `gc`. `pub fn render(table: &Table, state: &State) ->
String`; `pub fn proven(table: &Table, proofs: &[Value], audits: &[Value])
-> BTreeMap<(String, String), Option<String>>` (a pair to the merge that
proved it).

- `route show`: prints as the Decisions say, with the warning for a proof
  whose task is closed.
- `route set <group|role> <model> --reason <text> [--rig <rig>]`: refuses,
  exit 2 with `refused:`, a model the classes lack, outside the group's
  range, unproven (naming the `route prove` that would prove it), or of
  Codex's override's provider and not its model; else writes the state and
  the file, runs `gc --city <city> reload --soft`, adds the comment to the
  capacity bead (making it when absent), and prints.
- `route prove --rig <rig|city> <group>=<model> ...`: refuses a model outside
  its range, the override's refusal, and a rig with a proof open; opens the
  task, writes the proof's entries, reloads, and prints the sling line.
- `route proved <task> --merge <commit>` and `route failed <task> --reason
  <text>`: set the result metadata (and the merge), close the task with its
  reason, remove the proof's entries, reload. `proved` for the janitor's
  city proof takes `--run <text>` in place of `--merge`, recorded as
  `weforge.capacity.proof.run`; `--run` on a proof of another group is
  refused.

`commands/route/run.sh` is `#!/bin/sh` and `exec weforge-capacity route
"$@"`; `commands/route/help.md` in `commands/hand/help.md`'s form: the five
forms, the range and the proof, the soft reload, what a proof holds the rig
to, the lines and the exit status, and that the output names store IDs.

Tests in `tests/capacity_route.rs`, a city in a temporary directory with
the Decisions' `capacity.toml` and a `city.toml` whose codex provider's
`resume_command` names `--model gpt-6.1-sol`, and the double answering
`gc`: `an_absent_routes_file_is_written_from_the_defaults_before_any_gc_call`
(the double's log shows no call made before the file existed; every one of
the sixteen roles has an entry; Review Focus 1); `the_rendering_holds_every_role`;
`show_lists_each_model_in_range_with_its_proof`; `a_proof_after_the_newest_audit_proves_and_one_before_does_not`;
`set_refuses_outside_the_range`; `set_refuses_an_unproven_model_naming_the_prove`;
`set_refuses_another_codex_model_while_the_override_stands`;
`set_writes_reloads_soft_and_records_on_the_capacity_bead`;
`set_makes_the_capacity_bead_when_absent`; `a_rig_entry_follows_the_city_s`;
`prove_opens_its_task_with_its_keys_and_writes_the_rig_s_entries`;
`prove_refuses_while_the_rig_has_a_proof_open`; `proved_closes_removes_and_reloads`;
`failed_closes_with_its_reason`; `a_closed_proof_s_entries_are_warned_of`
(Review Focus 6); `a_failed_reload_leaves_the_file_written_and_exits_1`;
`an_empty_or_short_routes_file_is_rewritten_whole` (Review Focus 1);
`two_sets_at_once_are_serialized` (two processes started together: both
swaps are in the state and the file, one after the other);
`the_janitor_s_proof_ends_on_a_run`.

Verify: `cargo test --test capacity_route`.

Commit: subject `Add weforge-capacity route, which moves a group within its range to a proven model and runs a proof, run as gc weforge-method route`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the routes, the five forms, the command and its help.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.6: `card`, its command and its help

**Covers:** 6

**Files:**
- Create: `src/capacity/card.rs`, `commands/capacity/run.sh`, `commands/capacity/help.md`, `tests/capacity_card.rs`
- Modify: `src/capacity.rs`, `src/bin/capacity.rs`

**Brief:**

The card (the spec's "The card" and "The card's program"; Decisions "The
card's text"). `card` reads the table, the readings, the routes (Task 1.5's
`proven` and state) and the stores (Task 1.4's `read`), writes nothing, and
prints `pub fn text(card: &Card) -> String` or, with `--json`, `pub fn
json(card: &Card) -> Value`, where `pub fn build(table, readings, state,
proofs, audits, pipeline, now) -> Card`. The Pipeline block lists every
stage in order with its zero; the Burn block's header is `Burn      used /
window gone → at reset · to spare`; the Routes line names each group's
city-wide model by its class name and, in brackets, the standing
alternate on the other provider and whether it is proven, followed by `,
<n> set apart` when a role or a rig entry of the group runs another model
(`route show` names them), and is left out where the table has one
provider; a warning of Task 1.5 follows it as `Routes    warning:
...`. `commands/capacity/run.sh` is `exec weforge-capacity card "$@"`;
`commands/capacity/help.md` in `commands/hand/help.md`'s form: what each
block shows and where it is read from, that the Room line and the heading
are the Mayor's, the JSON's keys, and the exit status.

Tests in `tests/capacity_card.rs`, the stores from Task 1.4's fixtures,
readings written in the test, and the double: `the_card_has_the_spec_s_blocks_in_order`
(`Queues`, `Pipeline` with six stages, `Burn` with a row per meter,
`Routes`, `Limits`); `an_empty_stage_shows_its_zero`; `the_json_holds_the_same_facts`;
`no_store_id_is_printed` (no bead ID of the fixtures in either form);
`an_old_reading_is_shown_with_its_time_and_nothing_computed` (Review Focus 4);
`a_closed_proof_s_entries_are_warned_on_the_routes_line` (Review Focus 6);
`one_provider_has_no_routes_line`; `an_unreadable_rig_is_named_and_exits_1`.

Verify: `cargo test --test capacity_card`.

Commit: subject `Add weforge-capacity card, which prints the capacity card from the stores, the readings and the routes, run as gc weforge-method capacity`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the card, the command and its help.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.7: `models` and the `models-current` check

**Covers:** 7

**Files:**
- Create: `src/capacity/models.rs`, `doctor/models-current/doctor.toml`, `doctor/models-current/run.sh`, `doctor/models-current/help.md`, `tests/capacity_models.rs`
- Modify: `src/capacity.rs`, `src/bin/capacity.rs`, `tests/doctor.rs`

**Brief:**

The check that the city runs each family's newest model (the spec's "Models
stay current", as revised from the spike; Decisions "`models`' lines").
`models` reads Claude's list with `claude_get("/v1/models?limit=100")` and
the header `anthropic-version: 2023-06-01`, Codex's from
`$CODEX_HOME/models_cache.json` (else `$HOME/.codex/`), visible models only,
and the resolved configuration from `gc --city <city> config show` (standard
output alone, parsed with `toml`). `doctor/models-current/run.sh`, in
`doctor/formulas-win/run.sh`'s manner, runs `weforge-capacity models --city
"$GC_CITY_PATH"` and exits with its status, the first line of its output
the count of each kind; `doctor.toml`'s description `The city's table names
each family's newest model, and the city runs none it does not name`;
`help.md` in `doctor/formulas-win/help.md`'s manner.

Tests in `tests/capacity_models.rs`, with the double for `curl` and `gc`:
`a_newer_claude_model_of_a_family_is_warned` (a list adding
`claude-sonnet-5-6` with a later `created_at`); `a_newer_codex_version_is_warned`
(`gpt-6.2-sol` visible); `a_hidden_codex_model_is_not_newer`;
`a_resolved_model_the_table_lacks_is_warned`; `an_old_codex_list_is_stale`
(`fetched_at` fifteen days before now); `the_day_s_lists_are_level`;
`the_token_is_in_no_text` (Review Focus 2); `nothing_readable_exits_2`; and
in `tests/doctor.rs`'s manner, `the_models_current_check_warns_and_passes`.

Verify: `cargo test --test capacity_models --test doctor`.

Commit: subject `Add the models-current check, which warns when a provider offers a newer model than the city's table names`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write `models` and the check.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.8: the two records, the README and the roadmap

**Covers:** 8

**Files:**
- Create: two records in `docs/adr/`
- Modify: `docs/adr/0024-work-that-stops-wakes-the-mayor-by-gas-city-s-events-where-it-fires-them-and-a-sweep-where-it-does-not.md` (its amendment line), `README.md`, `docs/roadmap.md`, `docs/delivery.md`

**Brief:**

Two records at the next free numbers in `docs/adr/`, in the series' form
(ADR 0024 and 0025 for the shape: Status Proposed, Context, Decision,
Consequences), naming no model, version or figure (the spec's "The
records"; Decisions "The records"). The first, *A city's capacity is its
subscriptions' burn, read by a meter, shown by a card and steered by the
Mayor*: no count of slots; the meter, its readers and the readings file
outside git and the store; the card and its sources; the city's table, its
classes and groups with ranges; the route tool with its soft reload and
the routes file as a fragment that is never absent; the three levers and
the order of the Mayor's provider's points; and the undocumented usage
endpoint taken knowingly, with what a change of it costs (a reader fails
`shape` and the card shows the meter missing). The second, *A route's proof
belongs to a pair and is kept standing*: the spec's Standing proofs, its
four amendments of the route rule, the test of a proven pair, the standing
set and the breadth of an act; it amends ADR 0024, which gains `Amended
<date> by [ADR NNNN](<file>): a proof belongs to a pair and the standing
set is kept proven.` under its Status.

The README gains a paragraph after the wake's: the meter and its order, the
card as `gc weforge-method capacity`, the route tool as `gc weforge-method
route`, the city's `capacity.toml`, the routes file the city includes, and
the `models-current` check, linking the two records. `docs/delivery.md`'s
verification gains `gc --city <city> order list` naming `capacity-meter`
once, and `gc weforge-method capacity --help`. The roadmap's current
capabilities gain the capacity card, the meter and the route tool.

Verify: `cargo test --test links --test pack`, then `nix flake check`
detached with its log under `/var/mnt/scratch/city-capacity/`.

Commit: subject `Record that a city's capacity is its subscriptions' burn and that a route's proof belongs to a pair, and describe weforge-capacity`.

- [ ] **Step 1: write the two records, the amendment line and the documents.**
- [ ] **Step 2: run the tests and `nix flake check`**; expected: pass.
- [ ] **Step 3: commit.**

### Part 2: pentaxis93-nix-config, the input

Repository pentaxis93-nix-config, `rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`,
default branch `main`, branch `city-capacity`. Not a rig: a hand the Mayor
starts with `gc weforge-method hand city city-capacity --repo
/var/home/pentaxis93/src/pentaxis93-nix-config`, once part 1 has merged.
Done when the input names part 1's merged commit, or a later one, on `main`.

#### Task 2.1: the input

Edit the `rev` of the `weforge-method` input to part 1's merged commit, or
to weforge-method's `main` where that is later and the Mayor names it, and
`nix flake lock --update-input weforge-method`, as weforge-method's
`docs/delivery.md` step 1 says; deliver the change by the repository's own
procedure. Verify with the repository's checks. Report the commit to the
Mayor.

### Part 3: weforge-infra, the pin and the deploy

Repository weforge-infra, `rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`, default
branch `main`, rig `weforge-infra` (prefix `wi`), branch `city-capacity`. A
hand. Done when Babbie runs part 1's program.

#### Task 3.1: the pin

Edit the `rev` of the `pentaxis93-nix-config` input to part 2's commit and
`bin/nix flake lock --update-input pentaxis93-nix-config`; `tests/run
--check guest-babbie`; propose and merge by the repository's procedure, the
Mayor's form for a hand's branch.

#### Task 3.2: the deploy from a workstation

The deploy restarts Babbie, so it is the Mayor's proposal with a deadline
first, by the escalation's form. Then from Oreb or Mani, detached, `bin/deploy
--skip-checks .#metal-1`, as `docs/operations.md` describes. Verify on
Babbie: `command -v weforge-capacity` prints its path, and in a new
directory `/var/mnt/scratch/city-capacity/deploy-check/` holding this
`capacity.toml` alone,

```toml
dir = "/var/mnt/scratch/city-capacity/deploy-check/readings"
target = 95
ahead = 97
behind = 90
stale_hours = 2
builds = 2
mayor_provider = "claude"
gated = "claude:Fable"
brainstorm_cost = 2
[providers.claude]
reader = "claude-oauth-usage"
[providers.codex]
reader = "codex-session-files"
[classes.heavyweight]
claude = { id = "claude-opus-5-5", name = "Opus" }
codex = { id = "gpt-6.1-sol", name = "Sol" }
```

`weforge-capacity meter --city /var/mnt/scratch/city-capacity/deploy-check`
prints a `recorded:` or `failed:` line per meter and `readings/readings.jsonl`
holds them; read the file's lines for their meters alone, and print no
figure into a bead or mail. This task carries the
label `deploy`; the change's deploy phase closes with it.

### One delivery with clean close's

Clean close's parts 2 and 3 deliver its programs the same way. When both
changes' first parts have merged before either input has moved, one move
carries both: part 2 here and clean close's part 2 are one hand's one
commit, the `rev` set to the later of the two merges, which holds both
programs since both land on weforge-method's `main`; part 3 here and clean
close's part 3 are one pin and one deploy, so that Babbie restarts once. The
hand reports the commit to both changes' epics, each part closes with it,
and Task 3.2's verification reads `command -v weforge-capacity weforge-close
weforge-pin`. When one change's part 1 has merged and the other's is still
building, the Mayor weighs a second restart against the wait; it decides on
the day.

### Part 4: weforge, the city: the table, the routes and the audit

Repository weforge, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, the city at
`~/cities/weforge`, default branch `main`, branch `city-capacity`. A hand the
Mayor starts with `gc weforge-method hand city city-capacity --repo
~/cities/weforge` after part 3's deploy, with the Mayor for the reload and
the audit. Done when the city runs its roles from the routes file with every
role on the model it had, the meter's order has recorded, the card prints,
and the table's route audit is open.

#### Task 4.1: the table and the routes file

First, the city's pin names part 1's merge or later (Decisions "The pin").
The routes file must exist before `city.toml` names it, so the work is two
patches, each merged by the Mayor's form for a hand's branch and pulled into
`~/cities/weforge` before the next step. In a city worktree on the branch:

1. Write `capacity.toml` as the plan's Decisions, "The city's table", give
   it (this task's bead carries the Decisions after its brief), and the `AGENTS.md`
   lines of step 4; `gc lint .`; commit, push with `git push -o no-sync rad
   refs/heads/city-capacity:refs/heads/city-capacity`, and mail the Mayor,
   who merges and pulls.
2. In the running city, `weforge-capacity route show --city
   ~/cities/weforge`: the routes file is written under
   `~/cities/weforge/.gc/weforge-capacity/` from the table's defaults before
   anything names it. Record `gc --city ~/cities/weforge config show`'s
   agents (`provider`, `option_defaults.model` and `effort` of each) to a
   file under `/var/mnt/scratch/city-capacity/`.
3. On the branch, rebased on the merge, in `city.toml`: `include =
   ["/var/home/pentaxis93/cities/weforge/.gc/weforge-capacity/routes.toml"]`
   above `[workspace]`, absolute so that a city worktree loads it too; the
   fifteen `rig = "*"` patches and the `dog` patch removed with their
   comment; the Mayor's comment on its premium models rewritten so that
   design-grade compositions go to a Fable or an Astra subagent at the
   Mayor's choice; the claude provider's comment that pins the well-defined
   roles to Sonnet rewritten to say the groups' models are in the routes
   file, and Codex's comment's account of Sol and Astra likewise. The
   meter's order needs no setting: the table names its directory.
4. `AGENTS.md`'s Sessions (in step 1's patch): every brainstorm opens
   through the Mayor, which opens one when the gated meter and its
   provider's meter have a brainstorm's cost to spare, the city's own work
   there held to make it if need be, and otherwise says when there will be.
5. `gc lint .`; `gc --city <the worktree> config show`'s agents equal to the
   file of step 2 (the worktree reads the routes file by its absolute
   path, and the command reads no store); commit, push as in step 1, and
   mail the Mayor.

The Mayor merges the second patch, pulls `main` into
`~/cities/weforge`, runs `gc --city ~/cities/weforge reload --soft`, and
reads `gc session list` before and after: no session drained. Then `gc
--city ~/cities/weforge order list` names `capacity-meter` once.

#### Task 4.2: the first runs and the table's audit (the Mayor)

`gc weforge-method route show` reads every group on its model of today,
unproven. The table names models the routes did not hold, which is an act:
the Mayor opens the `route-audit` task in the city's scope naming
`superpowers-build-from-convoy` and the pins, and charges a hand with the
audit, which reads the path for every model within the implementing and
reviewing ranges as the Standing proofs say. After the order's first run,
`gc weforge-method capacity` prints the card with a Burn row for `Claude`,
`Fable` and `Codex`, and `gc doctor --check weforge-method:models-current`
passes or warns of what it names.

### Part 5: weforge-method, the fragment

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method`. Built by the dispatched path:
one convoy over Tasks 5.1 to 5.3,
`artifact_root=docs/superpowers/builds/city-capacity-fragment/`, slung once
part 4's audit is read, as the proving run of the pairs in use: first `gc
weforge-method route prove --rig weforge-method implement=gpt-6.1-sol
review=gpt-6.1-sol`, then the sling alone in that rig. Its merge with no
hand ends the proof (`route proved <task> --merge <commit>`) and closes the
audit's task. Done when the fragment and the hand's prompt are on `main`.

**Requirements**

1. The fragment carries the Capacity section: no count of slots, the
   target, the three levers, reading the card, the order of the Mayor's
   provider's points, the brainstorm's gate, who initiates, premium models,
   and the readings file in record first; naming no provider, model or
   figure.
2. The briefing opens with the card, and record first and the position
   header read the lines in flight in place of a slot.
3. Standing proofs replace the section on a new route.
4. The Mayor opens a change at the brief, with the phase beads' statuses.
5. A hand sets its phase bead in progress on its charge.

#### Task 5.1: the Capacity section and the briefing's card

**Covers:** 1, 2

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`, `tests/fragment.rs`

**Brief:**

A section `### Capacity` after "The change and its phase beads", in the
fragment's voice, saying the spec's "The Mayor's rule" whole: its nine
points, naming no provider, model or figure, speaking of the Mayor's own
provider, the gated meter, the target and a brainstorm's cost as the city's
table names them, and naming `gc weforge-method capacity`, `gc
weforge-method route` and the hold's key `weforge.capacity.hold`. A reason
written to the store names a meter and its word and never its figures. In
"The briefing": the briefing opens with the card, headed `Capacity · <the
card's time>` and the Room line the Mayor writes, then the program's
output; the card is given again in a reply when a line's stage, a meter's
word or a route has changed, and whenever the operator asks. "Record first"
names the readings file beside the stores as what the briefing is read
from, and its "the change epics at P1 in priority order" becomes the lines,
every open change with phase beads, in priority order. The position
header's "the change in the slot" becomes the lines in flight. Name each
change by content; the fragment may have changed since this plan.

Tests in `tests/fragment.rs`: `the_fragment_has_the_capacity_rule` (each
point's phrase: `no count of slots`, `the target`, `Lift`, `Hold`, `Swap`,
`never stopped for pace`, `the brainstorm's gate`, `the operator opens a
brainstorm`, `No convoy role runs on` a premium model, `its word and never
its figures`); `the_fragment_names_no_provider_model_or_figure` (no
`Claude`, `Codex`, `Fable`, `Sonnet`, `Opus`, `Sol`, `95`);
`the_briefing_opens_with_the_card`; `nothing_assumes_a_slot` (no `the
change in the slot`, no `focus slot`, no `at P1 in priority order`; the
one `slot` left is in `no count of slots`). The existing
`the_fragment_names_the_mayors_duties` asserts `P1` among its duties;
that entry becomes `lines`, since this task removes the fragment's `P1`.

Verify: `cargo test --test fragment`.

Commit: subject `Give the Mayor the capacity rule and open its briefing with the card`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: edit the fragment.**
- [ ] **Step 3: run the tests**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 5.2: Standing proofs, and a change opened at its brief

**Covers:** 3, 4

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`, `tests/fragment.rs`

**Brief:**

The section "A new route is audited, then proven" becomes `### Standing
proofs`, saying the spec's four amendments: what makes a route new (a
formula never run; a pin move that changes a formula, a step's prompt, a
check or the worker role; a change to the table that names a model or a
version it did not hold), and that a move between two proven models is
not; a proof belongs to a pair, the test of a proven pair as `route show`
reads it, the audit once per act by a hand; a proving run, opened by `gc
weforge-method route prove` and ended by `route proved` or `route failed`,
nothing else slung in its rig while it is open; and the standing set, kept
proven by the next smallest ready parts after an act. Where clean close's
text has made a pin move the `pin` order's act, keep it so. In "The change
and its phase beads": the Mayor makes the change's epic and its phase
beads, each blocked by the one before, when it writes the handover brief;
a phase bead goes to in progress when its work starts, the brainstorm's and
the plan's by their hand on its charge, the build's by the Mayor at the
first part's sling or its first hand's charge, the deploy's by the Mayor
when its first task starts; a plan gives its deploy tasks the label
`deploy`.

Tests in `tests/fragment.rs`: `standing_proofs_replace_the_new_route` (the
phrases `a proof belongs to a pair`, `route prove`, `route proved`, `the
standing set`, and no `A proof on other models is not a proof`); the
existing route audit assertions (`all three are yours` among them, or
what clean close made of it) asserting the three acts of Standing proofs,
`a formula the city has never run`, `a pin move` and `a change to the
table`, and `between two proven models is not`;
`a_change_opens_at_its_brief_with_its_phase_beads`; `who_sets_each_phase_bead_in_progress`.

Verify: `cargo test --test fragment`.

Commit: subject `Keep a standing set of proven routes in the Mayor's fragment, and open a change at its brief`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: edit the fragment.**
- [ ] **Step 3: run the tests**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 5.3: the hand's prompt on its phase bead

**Covers:** 5

**Files:**
- Modify: `agents/hand/prompt.template.md`, `tests/hand.rs`

**Brief:**

Under "Your charge", one paragraph: when the charge names a phase bead (one
labelled `phase:<name>`), the hand sets it in progress as it starts, `gc bd
--city <city> update <bead> --status in_progress`, and leaves its close to
whoever the loop names. Change nothing else.

Tests in `tests/hand.rs`: `the_hand_sets_its_phase_bead_in_progress`.

Verify: `cargo test --test hand --test links`, then `nix flake check`
detached with its log under `/var/mnt/scratch/city-capacity/`.

Commit: subject `Have a hand set the phase bead of its charge in progress`.

- [ ] **Step 1: write the test**; expected: fail.
- [ ] **Step 2: edit the prompt.**
- [ ] **Step 3: run the tests and `nix flake check`**; expected: pass.
- [ ] **Step 4: commit.**

### Part 6: weforge-commons, the record and CONTRIBUTING

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, public,
default branch `main`, rig `weforge-commons` (prefix `wc`). Built by the
dispatched path: one convoy over Tasks 6.1 and 6.2,
`artifact_root=docs/superpowers/builds/city-capacity/`, from the inputs and
the record's proposal that weforge-commons' branch `city-capacity` merges to
`main` before the sling. Slung after part 5's merge, as the standing set's
other proving run: first `gc weforge-method route prove --rig
weforge-commons implement=claude-sonnet-5-5 review=claude-opus-5-5`, then the
sling alone in that rig; its merge with no hand ends the proof. Done when
the record is Accepted and CONTRIBUTING rewritten on `main`.

**Requirements**

1. The record that a city's capacity is its subscriptions' burn and
   priority orders the queue is Accepted, and ADR 0013 names its amendment.
2. CONTRIBUTING's "Priority is capacity" states the record's table, its loop
   names the handover brief as the moment a change's epic is made, and no
   sentence of it speaks of a slot.

#### Task 6.1: the record accepted, and ADR 0013 amended

**Covers:** 1

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, default
branch `main`. The record
`docs/adr/0027-a-city-s-capacity-is-its-subscriptions-burn-and-priority-orders-the-queue.md`
is on `main` as Proposed; where another record has taken its number since,
renumber it to the next free one, its file name and every link to it. Set
its Status to `Accepted`, and its README row's status likewise. In
`docs/adr/0013-weforge-s-work-runs-on-its-beads.md`, under its Status, add
`Amended 2026-11-12 by [ADR 0027](0027-a-city-s-capacity-is-its-subscriptions-burn-and-priority-orders-the-queue.md):
priority orders the queue and no longer counts slots.` (with the record's
number as it stands). Change nothing else of either record. Name the change
by its slug, `city-capacity`, and no store ID.

Verify: `cargo test`, the repository's checks as its `AGENTS.md` names them.

Commit: subject `Accept the record that a city's capacity is its subscriptions' burn, and amend the record of the beads loop`.

#### Task 6.2: CONTRIBUTING

**Covers:** 2

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, default
branch `main`. In `CONTRIBUTING.md`: the section that begins `**Priority is
capacity.**` becomes `**Priority orders the queue.**`: the store no longer
writes capacity as a count; a city's capacity is each subscription's
allowance over its window and what its host can build at once, which the
city's Mayor reads and steers; the record's priority table, verbatim; the
Mayor takes the lowest number first among the changes that wait; P1 has no
limit; every bead under an epic carries the epic's priority, and the
paragraph on moving a change's beads together keeps its commands with
"enters a slot" rewritten to "changes priority". The loop's moment 2 says
the change's epic and its phase beads are made by the Mayor when the
handover brief is written, and the brainstorm ends at the approved spec and
the brief rewritten on the epic. Moment 6 and "One home per change"
recommend "the change that should be lifted next" in place of "the change
that should take the slot next". Link the record. No sentence of the file
speaks of a slot or a focus slot.

Verify: `cargo test`; `grep -n -i slot CONTRIBUTING.md` prints nothing.

Commit: subject `Say in CONTRIBUTING that priority orders the queue and a change opens at its brief`.

## What each part needs before the sling

| Part | On the rig's `main` before the sling | `artifact_root` the Mayor passes |
| --- | --- | --- |
| 1, weforge-method | this plan's branch merged: the spec as revised, this plan, `docs/superpowers/builds/city-capacity-program/{requirements,implementation-plan,tasks}.md`, status `approved` | `docs/superpowers/builds/city-capacity-program/` |
| 5, weforge-method | the same merge, with `docs/superpowers/builds/city-capacity-fragment/{requirements,implementation-plan,tasks}.md`; part 4 done and its audit read; the proof opened | `docs/superpowers/builds/city-capacity-fragment/` |
| 6, weforge-commons | weforge-commons' branch `city-capacity` merged: the record's proposal and `docs/superpowers/builds/city-capacity/{requirements,implementation-plan,tasks}.md`; part 5 merged and its proof closed; the proof opened | `docs/superpowers/builds/city-capacity/` |

Each convoy holds its part's tasks in plan order; the Mayor makes it at the
sling, through the city's continuation formula, with the fragment as it
stands at the sling.

## The beads, before the merge

This planning session creates parts 1 and 5 with their tasks in
weforge-method's scope, part 6 with its tasks in weforge-commons', and part
3 with its tasks in weforge-infra's: each part an epic labelled
`city-capacity` and `member:<repository>` at P1 with no parent, each task a
child with `--no-inherit-labels -l city-capacity -p 1`, its description the
task's brief (for parts 1 and 5 with the Global Constraints and the
Decisions), Task 3.2 also labelled `deploy`, and `bd dep add <later>
<earlier>` in plan order. In the city's scope it creates parts 2 and 4 as
children of the change's epic, labelled `city-capacity` and
`member:<repository>`, at P1, with their tasks as children, chained in plan
order within each part.

| Part or task | Scope | Bead |
| --- | --- | --- |
| Part 1 | weforge-method | wm-mgcdx |
| Task 1.1 | weforge-method | wm-mgcdx.1 |
| Task 1.2 | weforge-method | wm-mgcdx.2 |
| Task 1.3 | weforge-method | wm-mgcdx.3 |
| Task 1.4 | weforge-method | wm-mgcdx.4 |
| Task 1.5 | weforge-method | wm-mgcdx.5 |
| Task 1.6 | weforge-method | wm-mgcdx.6 |
| Task 1.7 | weforge-method | wm-mgcdx.7 |
| Task 1.8 | weforge-method | wm-mgcdx.8 |
| Part 5 | weforge-method | wm-vhpdn |
| Task 5.1 | weforge-method | wm-vhpdn.1 |
| Task 5.2 | weforge-method | wm-vhpdn.2 |
| Task 5.3 | weforge-method | wm-vhpdn.3 |
| Part 6 | weforge-commons | wc-8t5o |
| Task 6.1 | weforge-commons | wc-8t5o.1 |
| Task 6.2 | weforge-commons | wc-8t5o.2 |
| Part 3 | weforge-infra | wi-2pjc |
| Task 3.1 | weforge-infra | wi-2pjc.1 |
| Task 3.2 | weforge-infra | wi-2pjc.2 |
| Part 2 | the city | wf-xlnu.5 |
| Task 2.1 | the city | wf-xlnu.5.1 |
| Part 4 | the city | wf-xlnu.6 |
| Task 4.1 | the city | wf-xlnu.6.1 |
| Task 4.2 | the city | wf-xlnu.6.2 |

## What each part waits on

| Part | Waits on |
| --- | --- |
| 1 | this plan merged |
| 2 | part 1 merged; with clean close's part 1, as "One delivery" says |
| 3 | part 2 merged; the deploy on the Mayor's proposal passing |
| 4 | part 3's deploy verified; the pin at part 1's merge or later |
| 5 | part 4 done and the table's audit read |
| 6 | part 5 merged and its proof closed; weforge-commons' branch merged |

## The spec's completion condition, mapped

| The spec's condition | Evidence |
| --- | --- |
| Over 24 hours in a row the order ran each hour and recorded a line for every meter the two readers return | The readings file read for a day after part 4: per hour a `codex` line, and a `claude` and `claude:Fable` line or a `failure` of `unauthorized` in an hour after the token's expiry with no Claude session since; `gc events` naming each run of `capacity-meter` |
| The briefing opens with the card, its Room line above the program's output, every line a change with phase beads | Part 5 merged and the pin moved to it; the Mayor's next briefing; the card's lines checked against the stores |
| No document says the city has a count of slots | Task 6.2 merged (`grep -i slot CONTRIBUTING.md` empty), the record Accepted on weforge-commons' `main`, Task 5.1's `nothing_assumes_a_slot`, the outline's capacity line rewritten by the Mayor |
| Part 5 merged with no hand on Sol and part 6 on Sonnet and Opus, each proof closed on its merge, `route show` listing the four pairs proven | The two `route-proof` tasks closed `Proved by the merge <commit>`; `gc weforge-method route show` after part 6 |
| The Mayor moved the implementing group to Sonnet and back with `route set`, each swap on the capacity bead with its reason | The capacity bead's two comments; `route show` after each |
| The two records are in this repository's series | Task 1.8 merged |
| The follow-up checks, dated in the outline when the change completes | At the first reset of each subscription after a full window under the rule, the Mayor reads the meter's last reading before the reset: from 90% to 100% with no halt passes; lower with an empty queue is the queue's finding |

## Left to the builder

- **A soft reload with a model changed** is read and not run; part 6's
  `route prove` is its first run, and the Mayor records before and after: a
  session of weforge-commons' rig open before it keeps its model in `gc
  session list`'s provider and command, and the first implementer session
  after it runs Sonnet.
- **An expired token's own answer** is recorded by the first quiet stretch;
  any 401 or 403 is `unauthorized`.

## Left to the Mayor

- **Whether `claude auth status` renews the token without spending
  tokens.** The smallest run: after a stretch with no Claude session, once
  the meter has recorded `unauthorized`, run it once and read whether the
  credentials file's modification time and `expiresAt` moved and whether the
  next meter run reads. If it renews, a change to the order may run it
  first.
- **The pack's state directory moves at every pin move** (What the spike
  settled). Clean close's `pin.json` and the wake's cursors live there: a
  move resumed after its install reads an empty file in the new directory,
  and each wake order seeds itself again after a move. A finding for clean
  close's build, filed before its part 1 is slung, and one for the wake.
- **The stores brought level** as the revised spec's Left to the Mayor says,
  the three older beads and the open changes' deploy tasks among them,
  before part 4's first card.
- **The shared delivery** with clean close's parts 2 and 3, on the day.
- **The restart's proposal** for part 3's deploy, by the escalation's form.
- **The table's audit**, charged to a hand after part 4 (Task 4.2).
- **The swap to Sonnet and back,** after part 6's proof has closed: `gc
  weforge-method route set implement claude-sonnet-5-5 --reason <a meter
  and its word>`, the next briefing naming it, then `route set implement
  gpt-6.1-sol --reason <...>` the same way; `route show` after each, and
  the capacity bead's two comments, are the completion's evidence.
- **The follow-up checks** dated in the outline when the change completes,
  as the completion map says.
- **The interim meter** retires when the order brings its readings: the
  deploy of part 3 brings the program, and the order runs once part 4 has
  moved the pin and given the city its table, which is when the interim
  meter's timer stops.
- **Everything else the spec leaves to the Mayor:** the card by hand until
  part 5, the outline, the route audit of Codex's override when
  stability-sweep-1 retires it, the change that measures models, and the
  bands and the brainstorm's cost tuned from the readings.

## The review's round

One outside review, by a fresh reader given only the spec,
`docs/delivery.md` and this plan, read only
(`/var/mnt/scratch/city-capacity/plan/review.md`). It ran the upstream
validator on the nine build inputs (all passed) and read the code and Gas
City's source. Each point was checked against the code before it was taken.

Taken:

- The spec stated how the token is renewed beyond what was seen. Read again
  after its expiry: the file was rewritten 3 minutes 39 seconds before it,
  while sessions worked. The spec now states that, that nothing else was
  seen to renew it, and that a quiet stretch's behaviour is what the first
  one shows.
- The swap to Sonnet and back and the follow-up checks had no owner: both
  are under Left to the Mayor, and the follow-up checks are in the
  completion map.
- The interim meter's retirement is stated as the spec states it, with
  when the order first runs.
- A failed run within two hours of a good reading leaves the row computed
  and names the failure; only a reading past two hours is shown `as of`, as
  the spec says. A Codex window whose reset passed, a provider never read
  and a provider with the reader `none` each have their row.
- The soft reload is stated as the source has it: each open session it
  can, a session whose record it cannot write may still drain
  (`cmd/gc/soft_reload.go` 133-149), and `route` warns when Gas City says
  so.
- Task 1.1's test of the `not yet` stubs would have broken at Task 1.2; it
  is gone.
- The stage table, the line and the part are in the Decisions, which every
  part 1 brief carries; the resolver returns `Result<Option<String>,
  String>`, as `wake.rs`'s `slug` does, and an error is printed as
  unreadable.
- The janitor's proof ends on `weforge.capacity.proof.run`, which the test
  of a proven pair names; every route mutation holds `routes.lock`, with a
  test of two at once; an empty or short routes file is rewritten, with a
  test.
- The Routes line says when a role or rig entry runs another model; the
  check's first line is defined in `models`' lines.
- Task 3.2 has its own scratch table; Task 4.1's bead carries the
  Decisions.
- Task 5.1's tests contradicted each other (`no count of slots` against no
  `slot`), and the fragment's existing test asserts `P1`: both are now
  stated; Task 5.2 asserts three acts, as the spec's first amendment has
  them, not four, and part 5's requirements say the same.
- The reader's tests have `curl` echo the token and a figure on both of its
  streams and fail, past a bound and not, since `CommandError` keeps a
  command's output (`src/process.rs`).

Declined, with the reason:

- *Carry the spec's passages into each brief.* The spec is on `main` at its
  path when every part is slung, and clean close's briefs name its passages
  the same way; a Global Constraint now says a named passage is read there
  whole, and the Decisions carry every rule a test pins.
