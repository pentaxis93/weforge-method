# The Mayor's channel: implementation plan

Date: 2026-11-07. Status: planned by the Mayor's session on 2026-11-07,
awaiting the Mayor's approval. Slug: `mayor-channel`. Home: weforge-method,
the WeForge pack. The third change of the city upgrade (`gascity-adoption`),
planned from the approved spec
`docs/superpowers/specs/2026-11-07-mayor-channel-design.md` in this
repository and the arc's record in the weforge repository,
`docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`.

> **For agentic workers:** the rig parts of this plan are built by the
> dispatched path (`build-from-convoy` over each part's convoy, slung by the
> Mayor); part 2 is worked by a hand the Mayor starts from the charge written
> under it, and part 4 by the Mayor's own hand. A task's brief is what its
> bead carries; an implementer reads its bead, this plan's Global
> Constraints and the Decisions it names, and nothing else of the plan is
> needed. Steps use checkbox
> (`- [ ]`) syntax.

**Goal:** every escalation in the city reaches the Mayor; the Mayor reaches
the operator's phone by one structured proposal that passes by lazy
consensus; a watchdog reaches the operator when the Mayor cannot act; the
bridge records its outcome and reports a persistent error; and three drills
prove it on the operator's device.

**Architecture:** one Rust program, `weforge-channel`, with one library and
two faces (an MCP server the Mayor loads from the city's `.mcp.json`, and a
command `gc weforge-method escalate`), records each proposal as a bead
labelled `escalation` in the city's scope and carries it through a
Healthchecks check, `mayor-escalation`, behind a one-method carrier
interface. A second program, `weforge-watchdog`, is a pack order every five
minutes: a dead-man's switch on the check `city-healthy` and the lifecycle's
clock. The bridge writes gc's order outcome and mails the Mayor on an error
three runs long. weforge-infra declares the two checks and delivers their
ping URLs as files the operator's user reads; the city moves its pin and
points every escalating order at the Mayor.

**Tech Stack:** Gas City 1.5.1, bd 1.3.2, Dolt 2.6.2 (pinned in
pentaxis93-nix-config); Claude Code 2.1.312; Rust 1.98 in the pack's crate
with its existing dependencies (clap 4, serde, serde_json, regex, libc;
tempfile and toml for tests), adding none: the MCP protocol is hand-written
JSON-RPC over standard input and output, the pings spawn `curl`, and UTC
times are formatted by a small module of the crate (the Decisions say why);
`curl` joins the flake's `nativeCheckInputs`; Nix flakes; Healthchecks.io.
Programs in Rust under weforge-commons ADR 0014.

**Spec:** `docs/superpowers/specs/2026-11-07-mayor-channel-design.md`
(weforge-method). The arc's record: weforge
`docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`.

## Global Constraints

Every task's brief includes these.

- Gas City 1.5.1, bd 1.3.2 and Dolt 2.6.2 are pinned in
  pentaxis93-nix-config; a pack change reaches the city by a pin bump, moved
  only to a commit whose installed build carries its programs.
- The city's scope is bridged to the public weforge repository, and each rig's
  scope to its repository: every bead, mail, patch, commit message and report
  of this change is public text, names the change by its slug,
  `mayor-channel`, never by a store ID, and keeps bead IDs to store commands.
- A ping URL is a secret. Nothing in a bead, a mail, a commit, a plan, a
  test, a log line or a report carries a credential, a key, a ping URL, a
  decrypted secret or the output of a credentialed command (`bin/ops`,
  `sops`, `bws`, `curl` against a real check). A program reads a ping URL from
  the file an environment variable names, passes it to `curl` on standard
  input, never in an argument, and never prints it or `curl`'s own messages;
  a test uses a URL of its own stub endpoint. No test or check contacts
  Healthchecks.
- The pack's programs start children through `weforge_method::process` with
  an explicit environment, and find `gc`, `bd`, `git` and `curl` by name on
  `PATH`, as the bridge does; weforge-infra's Rust processes start only through
  `weforge_ops::run::Cmd`. Shell is glue; logic is Rust.
- A decision that binds more than one WeForge repository is an ADR in
  weforge-commons, numbered without a gap (the next free number is 0016); a
  decision about the pack is a record in weforge-method's series (the next is
  0021), Proposed until a release contains it and revised in place until then
  (weforge-method ADR 0001).
- Commit subjects: weforge-infra uses `<area>: <imperative summary>`;
  weforge-commons, weforge-method, weforge and pentaxis93-nix-config use one
  imperative sentence with no prefix, as their histories show.
- Each rig's `Checks:` line is what publish's preflight runs on the assembled
  tree: weforge-commons `cargo test`, weforge-method `nix flake check`,
  weforge-infra `tests/run --quick`. A task's own verification runs the
  smaller checks it names.
- On Babbie `cargo` is the compute-pool client and waits for `compute-1`; set
  `CARGO_TARGET_DIR` under `/var/mnt/scratch` (for this change,
  `/var/mnt/scratch/mayor-channel/target`). Tests that need `bd` and Dolt are
  `#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]` and run under
  `nix flake check`, which passes `--include-ignored`; outside nix, run what
  runs and say which were ignored.
- A Claude Code tool call ends after ten minutes, so a check that may run
  longer (`nix flake check`, `tests/run --quick`, `tests/run --check
  guest-babbie`) is started detached with its output in a log file under
  `/var/mnt/scratch` and the session reads the log's end. On Babbie run one
  Nix command at a time, check `free -m` before a heavy evaluation and stop
  below 1 GiB available.
- The output of `tests/run`, `bin/nix`, `bin/deploy`, `bin/ops` and `cargo`
  names hosts, users and store paths: it is never pasted whole into a bead, a
  note, a mail or a report; a verdict line is what is recorded.
- Historical records under `docs/evidence/` and `docs/superpowers/` keep their
  words; only the current documents a task names are re-poured.

## Review Focus

Inputs the spec implies that no task's tests exercise by themselves; each
line's test is added to the task that owns it.

1. **A session that is not the Mayor loads the city's `.mcp.json`.** Claude
   Code loads a project's `.mcp.json` into every session whose working
   directory is that project: at the city root that is also the dog and the
   city's pool worker, and a hand in a worktree of the weforge repository
   finds the tracked file too. The spike saw Claude Code pass its own
   environment to the server, so `weforge-channel serve` offers `escalate`
   only when `GC_TEMPLATE` is `mayor`, and otherwise lists no tool and refuses
   a call (Task 1a.5).
2. **The client probes a protocol the server does not speak.** Claude Code
   2.1.312 first sends `server/discover` and falls back to `initialize` only
   on a JSON-RPC error; a server that ignores an unknown request hangs the
   client. Every unknown request is answered `-32601` (Task 1a.5).
3. **A repeated tool call.** The Mayor may call `escalate` again after a
   failure or a compaction; an open bead labelled `escalation` and the slug,
   with the same title, is the same proposal and is reused, its missing
   metadata filled, and no second ping is sent once `pinged_at` is set
   (Task 1a.3).
4. **A ping URL leaks through an error.** `curl`'s messages name the host;
   a Healthchecks URL's secret is its path. The carrier reports only `curl`'s
   exit status and the ping file's path, and a test asserts that neither the
   receipt nor standard error contains the stub's secret path (Task 1a.3).
5. **A close carries no author.** bd 1.3.2 records a comment's author
   (`BEADS_ACTOR`) but not who closed a bead (`closed_by` is null, history's
   committer is `root`). The Mayor sets `weforge.escalation.closed_by=mayor`
   before it closes; a close without it is reported as the operator's
   (Task 1b.2, and the fragment in Task 1c.2).
6. **The watchdog's state is lost.** `GC_PACK_STATE_DIR` is named by the
   pack's cache hash, which changes at every pin move (seen in the spike), so
   every once-only act is marked on the bead itself and the state directory
   only narrows the scan (Task 1b.2).
7. **bd returns metadata typed.** `--set-metadata weforge.escalation.waits=false`
   reads back as the JSON boolean `false`; readers take a string or a boolean
   (Tasks 1a.2 and 1b.2).
8. **gc honours an outcome only on exit 0.** A declaration written by an
   order that exits nonzero is ignored, so the bridge exits 0 when it has run
   every scope and declared the ones that failed (Task 1c.1).

---

## What the spike settled

Run on 2026-11-07 under `/var/mnt/scratch/mayor-channel/spike/`, whose
scripts and logs stay there. The scratch city was made as the pilot's
Adoption spike made one: `GC_HOME` inside the spike for every command, a
clean environment with the machine-wide `GC_SUPERVISOR_SYSTEMD_UNIT` and
`GC_SUPERVISOR_SYSTEMD_SCOPE` and every `GC_*`, `BEADS_*` and `TMUX`
variable of the hand's own session removed, `[supervisor] port = 8382`,
`gc init --template minimal --default-provider claude --name scratch
--no-start --skip-provider-readiness`, its own embedded store, the core and
bd packs at the live pins (gascity `2e643dc`), and a throwaway probe pack
imported by its `file://` path with four exec orders. `gc start` installed
the unit `gascity-supervisor-gchome-ede80d12.service` beside the live
`gascity.service`. At the end the city was stopped and unregistered, the
unit uninstalled, its tmux socket and directories removed, and `gc cities`,
`gascity.service` and the live sessions were checked untouched. Nothing ran
against the live city but reads.

- **(a) The MCP face.** A stub stdio server (a few lines answering
  `initialize`, `tools/list` and `tools/call`) declared in a scratch
  project's `.mcp.json` as
  `{"mcpServers": {"weforge-channel": {"type": "stdio", "command": …, "args": ["serve"], "env": {…}}}}`
  showed `Pending approval` in `claude mcp list` alone and `Connected` with
  `--settings` naming a file that holds `enableAllProjectMcpServers: true`,
  as gc's `.gc/settings.json` does by default. A brief `claude -p` session on
  `claude-opus-5-5` with `--settings` could not call the tool without
  `--dangerously-skip-permissions`, which gc passes to every session, and
  with it the call reached the stub and its result came back. The server
  received the `env` entry and the session's own environment
  (`GC_TEMPLATE` included). Claude Code's sequence was `server/discover`
  (a probe of protocol `2026-07-28`, id `server-discover-probe-1`), the
  stub's `-32601`, then `initialize` (protocol `2025-11-25`, id 0),
  `notifications/initialized`, `tools/list` and `tools/call` with `name`,
  `arguments` and `_meta`. In the scratch city a Mayor started by gc in the
  city root loaded a hand-written `<city>/.mcp.json`, with
  `GC_TEMPLATE=mayor` in the server's environment, and gc left the file
  byte for byte as it was across a start and a restart. The first try failed
  `Connection closed` because the stub's interpreter was not on the
  session's `PATH`, so the file names `weforge-channel` by name, which the
  live Mayor's `PATH` resolves through the supervisor's tool directory.
  `gc mcp list --agent mayor` names `<city>/.mcp.json` as gc's own
  projection target for the Mayor and reports no projected servers: gc
  writes that file only for MCP servers a pack declares under `mcp/`, which
  no pack does. The live Mayor's environment holds `GC_TEMPLATE=mayor`,
  `GC_AGENT=mayor`, `GC_ALIAS=mayor` and `BEADS_ACTOR=mayor`. **Settled:**
  hand-written JSON-RPC, by the dependency rule: the protocol used is four
  requests on newline-delimited JSON, about two hundred lines over
  `serde_json`, which the crate has; the official Rust SDK would remove those
  lines and bring an async runtime, its macro and schema crates and their
  lock entries into a crate that has no async code, and the next protocol
  probe is answered the same way by a `-32601`.
- **(b) The carrier's calls.** weforge-infra's `ops/src/healthchecks.rs` and
  `os/mixin/health-ping.nix` ping by `curl --config -` with the URL in the
  configuration on standard input: success is `POST <url>`, failure
  `POST <url>/fail`, a body by `--data-binary @<file>`. Against a stub
  endpoint on `127.0.0.1` (a few lines that log each request's method, path
  and body), `printf 'url = "%s"\n' "$url" | curl --config - --fail --silent
  --show-error --max-time 30 --retry 2 --request POST --data-binary @<file>
  --output /dev/null` recorded the success and then the `/fail` with its body
  in order; an unreachable port exited 7 with a message naming host and port
  but not the path. `curl` is on Babbie's `PATH` and on the supervisor's
  (the system profile is in its tool directory). **Settled:** spawn `curl`,
  as weforge-infra's own ping does; an HTTP crate would bring a TLS stack
  into the lock for two requests. The tests' endpoint is a
  `std::net::TcpListener` thread in `tests/support/mod.rs` that records each
  request and answers as scripted, with `curl` added to the flake's
  `nativeCheckInputs` (the sandbox has a loopback interface).
- **(c) The outcome file.** `GC_ORDER_OUTCOME_FILE` names a file gc creates
  empty before each run, `/tmp/gc-order-outcome-<n>.json`, mode 0600. Core's
  contract, decoded strictly (`order_outcome.sh` at gascity `2e643dc`):
  `{"outcome":"skipped"|"partial","reason":"<text>","scopes":[{"scope":"<label>","reason":"<text>"}]}`,
  "skipped" when nothing the order exists to do ran, "partial" when some of
  it ran. Four probe orders showed: exit 0 with the file left empty is
  `order.completed` and the run bead's label `exec`; exit 0 with a `partial`
  declaration is `order.completed` and an `order.skipped` event carrying the
  outcome, reason and scopes; exit 1, with a declaration or without, is
  `order.failed` and the label `exec-failed`, the declaration ignored.
  `gc order history <name> --json` in 1.5.1 lists each run's bead and
  `executed` time and no outcome at all. Overrides by name reach a core
  order's environment (`gc order show jsonl-export` lists the `Env`), and an
  order runs with `BEADS_ACTOR=order:<name>`.
- **(d) The watchdog's reads.** `gc session list --json` is
  `{"ok", "schema_version", "sessions": [...], "summary", "filters"}`; the
  live Mayor is `{"template": "mayor", "alias": "mayor", "state": "active",
  "closed": false, "work_dir": "<city>", "last_active": …}`. In the scratch
  city `gc session suspend mayor` turned the state to `suspended` and then
  `asleep`, where it stayed for six minutes with `named_session` mode
  `always`, until woken. A comment is
  `{"id", "issue_id", "author", "text", "created_at"}` from
  `bd comments <id> --json`, its author the writer's `BEADS_ACTOR` (`mayor`,
  `order:watchdog`) or, from a plain shell, git's `user.name`
  (`pentaxis93`); a close records `closed_at` and `close_reason` and no
  author. `bd list` takes `--label` (all must match), `--status`,
  `--closed-after <RFC3339>`, `--has-metadata-key` and `--json`, whose rows
  carry `metadata`, `closed_at`, `close_reason` and `comment_count`.
  `gc mail send --from` accepts only an existing session, so mail from an
  order or a shell is from `human`; `--dedup` suppresses a repeat with exit
  0. `gc mail inbox mayor --json` lists unread messages with `from`,
  `subject` and `created_at`; `gc order list --json` lists each order with
  `enabled`. `GC_PACK_STATE_DIR` is `<city>/.gc/runtime/packs/<hash>`, and
  the hash changed when the probe pack's pin moved. A store read took about a
  second. The live bridge, a ten-minute cooldown, ran 10 to 13 minutes apart
  in the last eight runs, so a five-minute order runs five to seven minutes
  apart. The `[[orders.overrides]]` form is the city's own
  (`name = "bridge"`, then `[orders.overrides.env]`), and an order at city
  scope without a work gate is `scope = "city"` and `no_work_gate = true`,
  as `orders/bridge.toml` declares.
- **(e) The secrets.** weforge-infra's `os/mixin/checks.nix` turns each
  `weforge.checks.<name>` into the sops secret `pings/<name>` in the
  machine's default file, and `bin/ops secrets reconcile <machine>` mints a
  declared check's URL into that file and commits it (`docs/operations.md`,
  "Create, change and remove a guest"). sops-nix at the pinned `ee48786`
  takes `owner` as a user name, the group defaulting to that user's, mode
  `0400`, path `/run/secrets/<name>`. On Babbie `/run/secrets/pings` is
  `drwxr-x--x root:keys`, traversable, and `pings/babbie-healthy` is
  `-r-------- root:root`. **Settled:** `owner = "pentaxis93"` on both
  secrets; the city's override names `/run/secrets/pings/city-healthy` and
  `/run/secrets/pings/mayor-escalation`. Nothing was created.
- **Beyond the brief's questions.** The live city has more orders that
  escalate than the three the spec names: core's `reaper` (through
  `escalate.sh`, `GC_ESCALATION_RECIPIENT`), `orphan-sweep` and
  `spawn-storm-detect` (`GC_ESCALATION_TARGET`, default `human`), and the bd
  pack's `mol-dog-backup`, `mol-dog-doctor` and `mol-dog-phantom-db`
  (through `_notify.sh` and `escalate.sh`). The bd pack's `mol-dog-stale-db`
  is a formula the dog works from its prompt, which no variable reaches.
  `gc mail inbox human` held 15 messages, all unread, while this plan was
  written.

## Decisions this plan makes

Within the spec's "Left to the builder", settled here so that every brief
can carry them.

- **Part 1 is three dispatched parts.** One convoy over the whole pack part
  would be about ten tasks, twice the longest convoy the city has run. Part 1
  is built as **1a, the program** (five tasks), **1b, the watchdog** (three)
  and **1c, the senders and the record** (three), in that order, each a part
  epic in weforge-method's scope with its own artifact root:
  `docs/superpowers/builds/mayor-channel-program/`,
  `docs/superpowers/builds/mayor-channel-watchdog/` and
  `docs/superpowers/builds/mayor-channel-senders/`. 1b builds on 1a's library
  and 1c documents both, so each waits on its predecessor's merge.
- **The crate's layout.** The library is `src/channel/` (`mod.rs`, the send;
  `message.rs`; `store.rs`; `carrier.rs`; `mcp.rs`), with `src/clock.rs` for
  UTC times and `src/watchdog.rs`; the binaries are `src/bin/channel.rs`
  (`weforge-channel`, subcommands `serve` and `escalate`) and
  `src/bin/watchdog.rs` (`weforge-watchdog`); the launcher is
  `commands/escalate/run.sh`; the order is `orders/watchdog.toml`. The flake's
  package installs every `[[bin]]` the crate declares, so the flake changes
  only by `curl` in `nativeCheckInputs`.
- **No time crate.** UTC instants are seconds since the epoch, parsed from
  and written as `YYYY-MM-DDTHH:MM:SSZ`, the form bd writes, by the civil
  calendar conversion (about forty lines with tests); a crate would remove
  those lines and add a dependency for one format.
- **`WEFORGE_NOW`.** Both programs read "now" from `WEFORGE_NOW`
  (`YYYY-MM-DDTHH:MM:SSZ`) when it is set, for tests only, as core's
  `GC_ESCALATE_NOW_EPOCH` does; their help says so.
- **The message.** Fields: `slug`, `position`, `proposal`, `options` (each
  `{label, tradeoff}`), `reason`, `deadline_hours`, `deadline_reason`,
  `waits`. **The first option is the proposal**, the Mayor's default, rendered
  "(proposed)"; the schema's description says so, and two options at least
  are required unless the proposal waits. The tool's schema bounds
  `deadline_hours` to 24..72 (default 72) and requires `deadline_reason` when
  it is not 72; the command alone takes `--deadline-minutes <n>` with a
  reason, in place of hours. A proposal that waits has no deadline and needs
  no options or reason. The server validates every argument itself, since
  the client does not enforce a schema, and reports a violation as a tool
  error naming the field.
- **The rendering.** One text, used for the bead's description and the
  carrier's body. Its first line is the preview,
  `[<slug>] <proposal's first line> (by <YYYY-MM-DD HH:MM> UTC | <N> open)`,
  or `(waits on a hand | <N> open)`, shortened with `…` to 140 characters,
  where `<N>` counts open escalation beads with this one. Then the headings
  `Proposal:`, `Position:`, `Options:` (one line per option, the first marked
  `(proposed)`), `Why this default:`, `Deadline:` (the UTC time, the window,
  the reason when shortened, and "silence by then is consent"; for a
  proposal that waits, that it never passes by silence) and `How to answer:`
  (attach to the Mayor's session with `gc session attach mayor` on Babbie; or
  from anywhere `gc bd --city <city> list --label escalation --label <slug>`,
  then `gc bd --city <city> comment <id> "<+1, -1 and why, another option, or
  more time>"`, or close it with the answer as its reason). No bead ID, no
  secret. A reminder renders the same message with the preview
  `[<slug>] <time> left: <proposal's first line> (by … | <N> open)`, the time
  in hours, or in minutes under two hours; for a proposal that waits,
  `[<slug>] still waiting on a hand: <proposal's first line>`.
- **The bead.** The city's store is reached with `bd` run in the city's
  directory with `BEADS_DIR=<city>/.beads`, as the bridge reaches it, and the
  caller's own `BEADS_ACTOR`. A repeated call is the same proposal when an
  open bead carries the labels `escalation` and the slug and the title
  `Proposal: <slug>: <proposal's first line>`. Priority is the open epic's
  labelled with the slug (`bd list --label <slug> -t epic --no-parent`), else
  P1. Metadata keys, all UTC or `true`/`false`:
  `weforge.escalation.proposal` (the proposal's compact JSON),
  `weforge.escalation.sent_at`, `.waits`, `.deadline`, `.remind_at` (sent
  plus two thirds of the window), `.pinged_at`, `.acknowledged_at` (the
  Mayor), `.reminded_at`, `.passed_mailed_at`, `.reported_through` (the
  newest comment or close the watchdog has reported) and `.closed_by` (the
  Mayor sets `mayor` before it closes).
- **The send's order.** The ping file is read first: missing or empty fails
  the send with that reason and the path, and nothing is created. Then the
  bead, then the carrier (success, at least one second, `/fail` with the
  rendered text), then `pinged_at` and the receipt: the bead's ID, the
  deadline (or `none`), and `delivered` or `queued`. A carrier failure after
  the bead exists is `queued`, exit 0. The command's exit codes: 0 delivered
  or queued, 1 failed (the ping file or the store), 2 invalid arguments.
- **Mail from the programs** goes `gc --city <city> mail send mayor --notify
  -s <subject> -m <body> --dedup <key>`, run in the city's directory. Its
  sender reads `human`, since gc accepts `--from` only for a session, so each
  subject begins with the program's name (`weforge-watchdog:`,
  `<scope>: the bridge …`).
- **Bounded children.** `process::run_bounded` (Task 1a.2) runs a child with
  a deadline and kills it at the deadline, std only. The channel bounds each
  `bd` call to 30 seconds and each `curl` to 45; the watchdog bounds its
  reads to 20 seconds, the store's answer to 60 (the spec's), and stays
  within the order's two-minute timeout.
- **The watchdog's rules.** Running is `state` `active`, and the Mayor's
  session fails condition 1 only when two runs in a row found it otherwise,
  since a handoff or a context cycle restarts it for seconds; mail to the
  Mayor from `mayor` (its own handoff) does not count as unread; a run keeps
  within 100 seconds. Its watermark is the
  bead markers above; its state directory holds only the time of its last
  run, and without it the scan of closed beads reaches back seven days. A
  comment is the operator's when its author is neither `mayor` nor
  `order:*`; a close is the operator's when `closed_by` is not `mayor`. A
  comment "newer than the acknowledgement" is one created after
  `acknowledged_at`, or after `sent_at` when nothing was acknowledged. Its
  `/fail` body is the first condition that failed, then the others, one line
  each. It exits 0 when it pinged `city-healthy` either way, and 1 when that
  ping itself failed, which the supervisor's journal keeps.
- **The bridge's outcome.** Each run writes the declaration when a scope
  failed: `partial` when another scope succeeded, `skipped` when none did,
  each failed scope with its fingerprint's text as its reason; and exits 0
  once it has run every scope, so that gc decodes it (the spike). It exits 1
  only when it cannot run at all (no city, the scopes cannot be listed),
  writing `skipped` too. A run with no failure leaves the file empty. The
  contract is copied into the test with its source and commit named, since
  the nix sandbox cannot read the city's pack cache.
- **The bridge's fingerprint** is the program, its exit status and the first
  line of its output with timestamps, process IDs and temporary paths
  replaced by placeholders; its key is the 64-bit FNV-1a of that text in
  hexadecimal, written by hand. The scope's record, `weforge/bridge.json` in
  the scope's git directory, gains an optional `error` object
  (`fingerprint`, `text`, `runs`, `first_at`, `last_at`, `mailed`); its three
  publication fields stay together and become optional, so that an unpushed
  scope keeps a record that holds only an error, and a scope with neither has
  no file.
- **Every escalating order points at the Mayor.** The city's overrides set
  `GC_ESCALATION_RECIPIENT = "mayor"` for `jsonl-export` (with
  `GC_JSONL_SPIKE_THRESHOLD = "100"`), `notify-on-human-gate-creation`,
  `renudge-stale-human-gates`, `reaper`, `mol-dog-backup`, `mol-dog-doctor`
  and `mol-dog-phantom-db`, and `GC_ESCALATION_TARGET = "mayor"` for
  `orphan-sweep` and `spawn-storm-detect`: the spec's three, and the six the
  spike found, since the spec's goal and completion are every order's
  escalation and its non-goal allows the recipient the city sets in their
  environment.
- **The fragment's two waits.** An unregistered repository becomes a
  briefing line (registration is the arc's seventh change, so no choice
  exists); missing build inputs become a briefing line, and a proposal where
  the plan leaves a choice of how to supply them.
- **A deploy or a drill is a task of its part** in the rig's or city's
  scope, blocked on the part's last dispatched task, labelled `by-hand` and
  left out of the convoy, as the worker's hands' were. Publish leaves a part
  open while a task beneath it is open; the Mayor closes the part when its
  last task closes.
- **Part 5 goes first,** in parallel with part 1a, in another rig, so that
  ADR 0021 and the fragment cite a merged ADR 0016; it may go last without
  harm.

## Parts, in order

In the spec's order: 1 and 2 before 3, all before 4, 5 free (recommended
first). Each part's branch is `mayor-channel` in its repository. The
dispatched path cuts each task's worktree from the forge's default branch, or
from its blocker's commit, and publish assembles the tasks' commits in convoy
order onto a delivery branch, so a rig's `mayor-channel` branch is where this
plan's build inputs land before the sling, and the build's commits reach
`main` through publish's proposal.

### Part 1: weforge-method, the pack

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`, checkout
`/var/home/pentaxis93/src/weforge-method`, worktrees under
`/var/mnt/worktrees/weforge-method`). Branch `mayor-channel`, which holds the
spec's approval, this plan and the three build roots. Built by the dispatched
path as three parts in order, 1a, 1b, 1c: for each, a convoy over its tasks,
`build-from-convoy`, `nix flake check` at publish's preflight, publish
merging through the forge as Babbie, the Mayor slinging and touching nothing
until the merge. Before 1a's sling the Mayor's merge of this branch has put
the three roots on `main`. The findings this part takes: the escalations to
`human` by Tasks 1c.1 and 1c.2, the bridge's silent error by Task 1c.1.

**Interfaces the parts share** (each later task builds on these names):

- `weforge_method::clock`: `Utc(u64)` seconds since the epoch;
  `Utc::parse(&str)` of `YYYY-MM-DDTHH:MM:SSZ` (and of bd's form with
  fractional seconds, which it truncates); `Display` in that form;
  `Utc::now(env)` honouring `WEFORGE_NOW`; addition of seconds.
- `weforge_method::channel::message`: `Proposal { slug, position, proposal,
  options: Vec<Choice { label, tradeoff }>, reason: Option<String>, window:
  Window, deadline_reason: Option<String>, waits: bool }`, `Window::Hours(u32)
  | Minutes(u32) | None`; `Proposal::from_tool(&Value) -> Result<Proposal,
  Invalid>` (the schema's bounds), `Proposal::from_command(…)` (minutes
  allowed); `input_schema() -> Value`; `Proposal::title()`;
  `render(&Proposal, &Rendering { deadline: Option<Utc>, open: usize, city:
  &Path }) -> String` and `render_reminder(…)`.
- `weforge_method::channel::store`: `Store::new(city, env)`; `Bead { id,
  title, status, labels, metadata: Map<String, Value>, description,
  closed_at: Option<Utc>, close_reason }`; `Store::{find_open, create,
  set_metadata, unset_metadata, open_escalations, closed_escalations_since,
  comments, epic_priority}`; `Comment { author, text, created_at: Utc }`;
  metadata readers that take a string or a boolean.
- `weforge_method::channel::carrier`: `trait Carrier { fn send(&self,
  message: &str) -> Result<(), CarrierError>; fn clear(&self) -> Result<(),
  CarrierError>; }`; `Healthchecks { ping_file, env, pause }` implementing
  `send` as success, pause, `/fail` with the body, and `clear` as the success
  alone; on `Healthchecks` only, `up()` and `down(body)` for the watchdog's
  dead-man's switch; `read_ping_file(path)`, whose error names the path and
  nothing of the contents.
- `weforge_method::channel::{send, Context, Receipt, Delivery}`:
  `send(&Proposal, &Context) -> Result<Receipt, SendError>`; `Context { city,
  ping_file, env, now: Utc }`; `Receipt { bead, deadline: Option<Utc>,
  delivery: Delivered | Queued }`.
- `weforge_method::process::run_bounded(program, args, cwd, env, allowed,
  stdin, timeout)`.
- `Proposal` is serde `Serialize` and `Deserialize`, so that its JSON can
  ride on the bead as `weforge.escalation.proposal`.

#### Part 1a: the program

Artifact root `docs/superpowers/builds/mayor-channel-program/`. Waits on
nothing but this plan's merge (part 5 may run beside it).

##### Task 1a.1: the message and UTC time

Blocks Task 1a.2.

**Files:**
- Create: `src/clock.rs`, `src/channel/mod.rs`, `src/channel/message.rs`,
  `tests/channel_message.rs`
- Modify: `src/lib.rs` (`pub mod channel;` and `pub mod clock;`)

**Brief (the bead's description):**

Add the pure core of `weforge-channel`, the Mayor's escalation program, as a
library module of the pack's crate; no program, no I/O. The spec is
`docs/superpowers/specs/2026-11-07-mayor-channel-design.md`, "The message",
and the plan `docs/superpowers/plans/2026-11-07-mayor-channel.md`, Decisions
("The message", "The rendering", "No time crate"), both in this repository.

`src/clock.rs`: `pub struct Utc(pub u64)`, seconds since the epoch, with
`parse` of `YYYY-MM-DDTHH:MM:SSZ` and of the same with a fractional part
before the `Z` (truncated), `Display` writing `YYYY-MM-DDTHH:MM:SSZ`, a
`minutes()`-free API of plain seconds (`plus(secs)`, `since(other) ->
i64`), and `now(env)` returning `WEFORGE_NOW` parsed when that variable is
set (an unparsable value is an error, never the real clock) and the system
clock otherwise. Write the civil calendar conversion by hand (days from
civil and back); add no crate.

`src/channel/mod.rs` declares `pub mod message;` (later tasks add the rest).
`src/channel/message.rs`:

- `Proposal`, `Choice`, `Window` as the plan's Interfaces name them, with
  serde `Serialize` and `Deserialize`.
- `Proposal::from_tool(&serde_json::Value)`: the MCP tool's arguments. Fields
  `slug` (a string that is a valid branch name of one component: letters,
  digits, `-`, `_`, `.`, not starting with `-`), `position`, `proposal`
  (nonempty), `options` (array of `{label, tradeoff}`, both nonempty), `reason`,
  `deadline_hours` (integer, default 72, 24 to 72), `deadline_reason`
  (required when `deadline_hours` is given and not 72), `waits` (boolean,
  default false). Unless `waits`: at least two options and a nonempty
  `reason`. With `waits`: options and reason optional, `deadline_hours` and
  `deadline_reason` refused if given, `Window::None`. Unknown fields refused.
  Each refusal is an `Invalid` naming the field and the rule.
- `Proposal::from_command(…)`: the same fields from the command's arguments,
  plus `deadline_minutes` (1 or more, with `deadline_reason` required, and
  refused together with `deadline_hours` or `waits`) giving
  `Window::Minutes`.
- `input_schema() -> Value`: the JSON Schema of `from_tool`'s input, `type:
  object`, `additionalProperties: false`, `required` `[slug, position,
  proposal]`, `deadline_hours` with `minimum` 24, `maximum` 72, `default` 72,
  and descriptions that say: the first option is the proposal, the Mayor's
  default; `deadline_reason` is required when the deadline is shortened; a
  proposal that waits is for an act only a hand outside the city can do and
  never passes by silence.
- `Proposal::title()`: `Proposal: <slug>: <proposal's first line>`.
- `render(&Proposal, &Rendering)` and `render_reminder(&Proposal, &Rendering,
  left_secs)`: the text the plan's Decisions fix, first line the preview of
  at most 140 characters (counted in characters, shortened with `…`), the
  deadline as `YYYY-MM-DD HH:MM` UTC in the preview and in full under
  `Deadline:`, `How to answer:` naming the city's path in its commands. It
  carries no bead ID.

Tests, `tests/channel_message.rs`, in the style of the crate's other
integration tests: a valid tool input parses, with the defaults filled; each
refusal (one option, no reason, `deadline_hours` 23 and 73, 48 without
`deadline_reason`, an unknown field, a slug with `/`, `waits` with
`deadline_hours`) is an `Invalid` naming its field; `from_command` takes
`deadline_minutes` 60 with a reason and refuses it without one or with
`deadline_hours`; the schema has exactly the eight properties, the bounds
and `additionalProperties: false`; a rendering's first line is the preview
with the deadline and the count, under 141 characters for a 500-character
proposal, with every heading present and the first option marked
`(proposed)`; a waiting proposal's rendering says it waits and has no
deadline; a reminder's preview says `20 minutes left` with 1200 seconds and
`47 hours left` with 47 hours; no rendering matches the bead-ID regex the
hand test uses (`\b(?:wf|wc|wm|wi)-[a-z0-9]+\b`) for the city path and
slugs given; `clock` round-trips `2026-11-07T18:00:00Z`, parses
`2026-11-07T17:57:41.802Z` to `…:41Z`, crosses a month and a leap day
(`2028-02-28T23:30:00Z` plus one hour), and `now` honours `WEFORGE_NOW`.

Verify: `cargo test --test channel_message`, `cargo clippy --all-targets --
-D warnings`, `cargo fmt --check` (with `CARGO_TARGET_DIR` as the Global
Constraints say).

Commit: subject `Add the Mayor's proposal and its rendering`.

- [ ] **Step 1: write `tests/channel_message.rs`**; run it; expected: fails
      to build (no module).
- [ ] **Step 2: write `src/clock.rs`, `src/channel/mod.rs`,
      `src/channel/message.rs` and the two `pub mod` lines.**
- [ ] **Step 3: run the test, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

##### Task 1a.2: the store and bounded children

Blocked on Task 1a.1. Blocks Task 1a.3.

**Files:**
- Create: `src/channel/store.rs`, `tests/channel_store.rs`
- Modify: `src/channel/mod.rs` (`pub mod store;`), `src/process.rs`
  (`run_bounded`), `tests/support/mod.rs` (`RealCity`)

**Brief:**

Add the escalation bead's store access and a bounded way to run a child, for
the Mayor's escalation program `weforge-channel` (the spec's "The program:
`weforge-channel`", step 1; the plan's Decisions "The bead" and "Bounded
children").

`process::run_bounded(program, args, cwd, env, allowed, stdin: Option<&[u8]>,
timeout: Duration)`: as `run`, but with the given bytes written to the
child's standard input (none: an empty, closed input), and the child killed
when the timeout passes, the result then a `CommandError` with status -1 and
the output `timed out after <n>s`. Std only (spawn, write and close stdin on
a thread, read the pipes on threads, poll `try_wait`).

`src/channel/store.rs`: `Store::new(city: &Path, env)`; every call runs `bd
<args> --json` in the city's directory with the caller's environment and
`BEADS_DIR=<city>/.beads`, through `run_bounded` at 30 seconds, and parses
its JSON. `find_open(slug, title)`: the bead labelled `escalation` and the
slug, with status `open`, `in_progress` or `blocked`, whose title is
`title`, if any. `create(title, slug, priority, description)`: `bd create
<title> -t task -l escalation -l <slug> -p <n> -d <description>`, returning
the ID. `set_metadata(id, &[(key, value)])` with one `--set-metadata
key=value` per pair; `unset_metadata(id, &[key])`. `open_escalations()`:
`bd list --label escalation --status open,in_progress,blocked -n 0`;
`closed_escalations_since(Utc)`: `--status closed --closed-after <UTC>`.
`comments(id)`: `bd comments <id>`. `epic_priority(slug)`: the priority of
the one open epic labelled with the slug with no parent, else `None` (none or
several). `Bead` and `Comment` as the plan's Interfaces name them; a metadata
value is read as a string or a boolean (bd stores `false` as a boolean), and
a time as `clock::Utc`.

`tests/support/mod.rs` gains `RealCity`: a temporary directory that is a git
repository with an embedded store made by `bd init --prefix wf --skip-hooks
--skip-agents`, as `tests/move_parts.rs` makes its stores, an environment
holding `PATH`, `HOME` and a `BEADS_ACTOR`, and helpers to create an epic
labelled with a slug at a priority and to comment on a bead as a given
actor.

Tests, `tests/channel_store.rs`, `#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on
PATH"]` where they use `RealCity`: (1) `create` then `find_open` finds the
bead by its title and not by another title or slug; a closed one is not
found; one set `in_progress` is; (2) metadata set and read back, `false`
read as false and a time as `Utc`; `unset_metadata` removes a key; (3)
`open_escalations` and `closed_escalations_since` return what they should,
the latter honouring the time; (4) `comments` returns each comment's author
(the `BEADS_ACTOR` it was written with), text and time; (5)
`epic_priority` gives the epic's priority, and `None` without an epic; (6)
`run_bounded` passes standard input to `cat`, and kills `sh -c 'sleep 5'` at
a one-second timeout (no store needed).

Verify: `cargo test --test channel_store --test channel_message`, adding `--
--include-ignored` where `bd` 1.3.2 and Dolt 2.6.2 are on `PATH` (on Babbie
they are), clippy and fmt.

Commit: subject `Reach the city's store for the Mayor's proposals`.

- [ ] **Step 1: add `RealCity` and write `tests/channel_store.rs`**;
      expected: fails to build.
- [ ] **Step 2: write `run_bounded` and `store.rs`.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

##### Task 1a.3: the carrier and the send

Blocked on Task 1a.2. Blocks Task 1a.4.

**Files:**
- Create: `src/channel/carrier.rs`, `tests/channel_send.rs`
- Modify: `src/channel/mod.rs` (`pub mod carrier;`, `send`, `Context`,
  `Receipt`, `Delivery`, `SendError`), `tests/support/mod.rs`
  (`StubEndpoint`), `flake.nix` (`pkgs.curl` in the package's
  `nativeCheckInputs`)

**Brief:**

Add the carrier and the three steps of a send (the spec's "Sending does three
things" and "Error handling"; the plan's Decisions "The bead" and "The send's
order"). Task 1a.2 gave `Store` and `process::run_bounded`.

`carrier.rs`: `pub trait Carrier { fn send(&self, message: &str) -> Result<(),
CarrierError>; fn clear(&self) -> Result<(), CarrierError>; }`, `send` raising
an alert that carries the message and `clear` telling the carrier that no
proposal stands; the only interface the rest of the pack uses for the
operator's channel. `Healthchecks` implements it and is the only code that
knows Healthchecks: `send` pings success (`POST <url>`, empty body), waits
`pause` (one second in production), then pings `<url>/fail` with the message
as the body; `clear` pings success alone. Also on `Healthchecks`, not on the
trait, `down(body)` (the `/fail` ping alone) and `up()` (success alone), for
the watchdog's dead-man's switch. `read_ping_file(path)`: missing,
unreadable or empty is an error naming the path and nothing of its contents;
the URL is trimmed. Each ping runs `curl --config - --fail --silent
--show-error --max-time 30 --retry 2 --request POST --data-binary @<body
file> --output /dev/null` through `run_bounded` (45 seconds), with `url =
"<url>"` as standard input and the body in a file under a private temporary
directory (mode 0700, removed afterwards). `CarrierError` says which ping
failed and `curl`'s exit status, never the URL or `curl`'s output.

`mod.rs`: `send(&Proposal, &Context) -> Result<Receipt, SendError>`, in
order: read the ping file (an error here creates nothing); find the open
bead by `Proposal::title()` whose metadata `weforge.escalation.proposal`
equals this proposal's JSON (a bead with the title and another proposal is
not reused, and a new one is made), or create it with the epic's priority
or P1 and the rendered message as its description (the count of open
escalations includes this one); set the metadata the plan's Decisions list
that is not yet set (`proposal`, the proposal as compact JSON, from which the
watchdog rebuilds its reminder; `sent_at` now; `waits`; unless it waits,
`deadline` and `remind_at`, two thirds of the window); if `pinged_at` is set,
return the receipt `delivered` without pinging; otherwise `Carrier::send` the
rendered message, and on success set `pinged_at` and return `delivered`, on
failure return `queued` with the bead kept. A store failure is a
`SendError`. Add `Proposal`'s serde `Serialize`/`Deserialize` in
`message.rs` if Task 1a.1 did not.

`tests/support/mod.rs` gains `StubEndpoint`: a `TcpListener` on
`127.0.0.1:0` in a thread that answers HTTP/1.1 requests with a scripted
status (200 by default; a list of statuses answered in turn), records each
request's method, path, body and time, and gives `url(secret)` (a ping URL
`http://127.0.0.1:<port>/ping/<secret>`), `requests()`, and a helper writing
that URL to a 0600 file. In `flake.nix`, add `pkgs.curl` to the package's
`nativeCheckInputs`.

Tests, `tests/channel_send.rs`, ignored outside nix where they use
`RealCity`, with `WEFORGE_NOW` fixed and a short pause: (1) a send creates one
bead titled `Proposal: <slug>: <first line>`, labelled `escalation` and the
slug, at the epic's priority, its description the rendering, with
`proposal`, `sent_at`, `waits` false, `deadline` 72 hours on and `remind_at`
48 hours on; the stub saw `POST /ping/<secret>` then `POST
/ping/<secret>/fail` with the rendering as body, at least a second apart;
the receipt is `delivered` and `pinged_at` is set; (2) the same proposal
again reuses the bead, pings nothing and returns the same ID; one with the
same first line and a different body makes a second bead; (3) no epic gives
P1; (4) a 60-minute window gives `remind_at` 40 minutes on; (5) a proposal
that waits has `waits` true and no `deadline` or `remind_at`; (6) the stub
answering 500 gives `queued`, the bead kept without `pinged_at`, and neither
the receipt nor the error text contains the secret; a second send then pings
and is `delivered`; (7) a missing and an empty ping file each fail naming the
path, and no bead exists afterwards; (8) `clear` sends one success ping and
`down` one `/fail` (no store needed).

Verify: `cargo test --test channel_send --test channel_store --test
channel_message`, with `-- --include-ignored` where `bd` and Dolt are on
`PATH`, clippy and fmt; `nix flake check` is the preflight's.

Commit: subject `Send the Mayor's proposal: the bead, the carrier and the record`.

- [ ] **Step 1: add `StubEndpoint` and write `tests/channel_send.rs`**;
      expected: fails to build.
- [ ] **Step 2: write `carrier.rs` and `send`.**
- [ ] **Step 3: add `curl` to the flake's `nativeCheckInputs`.**
- [ ] **Step 4: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 5: commit.**

##### Task 1a.4: the command face and its launcher

Blocked on Task 1a.3. Blocks Task 1a.5.

**Files:**
- Create: `src/bin/channel.rs`, `commands/escalate/run.sh` (mode 0755),
  `commands/escalate/help.md`, `tests/channel_command.rs`
- Modify: `Cargo.toml` (a `[[bin]]` `weforge-channel` at
  `src/bin/channel.rs`)

**Brief:**

Add the program `weforge-channel` with its subcommand `escalate`, the same
escalation as the Mayor's tool, for a caller that is not a session: the
lifecycle's drill, run on the operator's word (the spec's "The program"; the
watchdog uses the library itself). Launched as `gc weforge-method escalate
<fields…>` by `commands/escalate/run.sh`, `#!/bin/sh` and `exec
weforge-channel escalate "$@"`, as `commands/hand/run.sh` launches its
program. clap, as `src/bin/hand.rs`:

```text
weforge-channel escalate --slug <slug> --position <text> --proposal <text>
  [--option "<label>: <trade-off>"]... [--reason <text>]
  [--deadline-hours <24..72> | --deadline-minutes <n>] [--deadline-reason <text>]
  [--waits] [--city <path>]
```

`--option` splits at the first `: `; the first option is the proposal. The
city is `--city`, else `GC_CITY` (gc sets it for a pack command); neither is
exit 2. The ping file is `WEFORGE_CHANNEL_ESCALATION_PING`; unset is exit 1
naming the variable. The arguments go through `Proposal::from_command`; an
`Invalid` is exit 2 with its message. Then `channel::send` with `now` from
`clock::now`. Output, one line each on standard output: `bead: <id>`,
`deadline: <UTC>` or `deadline: none`, `delivery: delivered` or `delivery:
queued`. Exit 0 delivered or queued, 1 failed, 2 invalid. The program's
help and `commands/escalate/help.md` (in the form of
`commands/hand/help.md`) say: it is for the lifecycle's drill and for
nothing else, a hand sends nothing to the operator; the ping file's variable
is the caller's to set, shown in the form
`WEFORGE_CHANNEL_ESCALATION_PING=/run/secrets/pings/mayor-escalation gc
weforge-method escalate …`;
`--deadline-minutes` is below the tool's 24-hour floor and is used only on
the operator's word; each field; the receipt lines; the exit codes; that a
ping URL is read from the named file and never printed; and that
`WEFORGE_NOW` is for tests.

Tests, `tests/channel_command.rs`, through the launcher as
`tests/hand_command.rs` runs its program (the built binaries' directory on
`PATH`, real `bd` and `curl`, `RealCity`, `StubEndpoint`): (1) a full
proposal prints the three lines with `delivery: delivered`, and the bead's
title and labels are as Task 1a.3 makes them; (2) `--deadline-minutes 60
--deadline-reason "the lifecycle drill"` gives a deadline one hour on; (3)
one `--option`, a missing `--reason`, `--deadline-hours 12`, and
`--deadline-minutes` without a reason each exit 2 creating nothing; (4) no
`GC_CITY` and no `--city` exits 2; (5) an unset
`WEFORGE_CHANNEL_ESCALATION_PING` exits 1 naming it; (6) `--waits` with no
options prints `deadline: none`; (7) the output never contains the stub's
secret.

Verify: `cargo test --test channel_command --test pack`, clippy, fmt.

Commit: subject `Add weforge-channel escalate, the command for the drills`.

- [ ] **Step 1: write `tests/channel_command.rs`**; expected: fails (no
      binary).
- [ ] **Step 2: add the `[[bin]]` and `src/bin/channel.rs`.**
- [ ] **Step 3: write the launcher and its help.**
- [ ] **Step 4: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 5: commit.**

##### Task 1a.5: the MCP face

Blocked on Task 1a.4 (the convoy's last).

**Files:**
- Create: `src/channel/mcp.rs`, `tests/channel_mcp.rs`
- Modify: `src/channel/mod.rs` (`pub mod mcp;`), `src/bin/channel.rs` (the
  `serve` subcommand)

**Brief:**

Add `weforge-channel serve`, the Mayor's MCP server over standard input and
output, with one tool, `escalate` (the spec's "The program"; the plan's
"What the spike settled", (a)). The Mayor's session loads it from the city's
`.mcp.json` (part 4), which names the program by name, with
`WEFORGE_CHANNEL_ESCALATION_PING` in its environment; the city is `GC_CITY`
from the session's environment.

`mcp::serve(input: impl BufRead, output: impl Write, env)`: newline-delimited
JSON-RPC 2.0, one message per line, until end of input. Requests (with an
`id`): `initialize` answers `{"protocolVersion": <the client's>,
"capabilities": {"tools": {}}, "serverInfo": {"name": "weforge-channel",
"version": <the crate's>}}`; `tools/list` answers `{"tools": [<escalate>]}`,
with `name` `escalate`, a description saying it sends the operator a
proposal under lazy consensus, for the three doors only, and `inputSchema`
equal to `message::input_schema()`, when `GC_TEMPLATE` is exactly `mayor`,
and `{"tools": []}` otherwise; `tools/call` with `name` `escalate` runs
`Proposal::from_tool` and `channel::send` and answers `{"content": [{"type":
"text", "text": "bead <id>; deadline <UTC|none>; <delivered|queued>"}],
"structuredContent": {"bead", "deadline", "delivery"}, "isError": false}`;
an `Invalid`, a `SendError`, an unknown tool, or a call when `GC_TEMPLATE`
is not `mayor` answers a result with `isError: true` and a text that names
the field or the reason (nothing created for an `Invalid` or a refused
caller); `ping` answers `{}`; every other request, `server/discover`
included, answers the error `{"code": -32601, "message": "method not
found"}`. Notifications (no `id`) get no answer. A line that is not JSON
answers `-32700` with a null id. Nothing but JSON-RPC goes to standard
output; diagnostics go to standard error and never hold a URL.

Tests, `tests/channel_mcp.rs`, spawning the built `weforge-channel serve`
with piped standard input and output: (1) `server/discover` first gets
`-32601` and the server keeps serving; (2) `initialize` echoes the
protocol version and names `weforge-channel`; (3) with `GC_TEMPLATE=mayor`,
`tools/list` holds exactly `escalate` and its schema equals
`input_schema()`; with `GC_TEMPLATE=weforge-method.hand` or unset it is
empty and a `tools/call` is an error result naming the Mayor; (4) a valid
`tools/call` against `RealCity` and `StubEndpoint` creates the bead and
answers the receipt in both forms; (5) `deadline_hours: 12` answers
`isError` naming `deadline_hours` and creates nothing; (6) a notification
gets no line back; (7) the exchange's whole output never holds the stub's
secret.

Verify: `cargo test --test channel_mcp --test channel_command
--test channel_send --test channel_message`, clippy, fmt.

Commit: subject `Serve the Mayor's escalate tool over MCP`.

- [ ] **Step 1: write `tests/channel_mcp.rs`**; expected: fails.
- [ ] **Step 2: write `mcp.rs` and the `serve` subcommand.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Part 1b: the watchdog

Artifact root `docs/superpowers/builds/mayor-channel-watchdog/`. Waits on
part 1a's merge (it uses the channel's library).

##### Task 1b.1: the watchdog's checks and its order

Blocks Task 1b.2.

**Files:**
- Create: `src/watchdog.rs`, `src/bin/watchdog.rs`, `orders/watchdog.toml`,
  `tests/watchdog.rs`
- Modify: `src/lib.rs` (`pub mod watchdog;`), `Cargo.toml` (a `[[bin]]`
  `weforge-watchdog`), `tests/order.rs` (the watchdog's manifest)

**Brief:**

Add `weforge-watchdog`, the pack order that reaches the operator when the
Mayor cannot act (the spec's "The watchdog"). This task builds the run, its
conditions 1 (the Mayor's session and its mail), 2 (the store) and 4 (the
bridge), and the dead-man's ping; Tasks 1b.2 and 1b.3 add condition 3,
the lifecycle's clock, between 2 and 4.

`orders/watchdog.toml`, with a comment above it in the form of
`orders/bridge.toml`'s naming the city's override and its two variables:

```toml
[order]
scope = "city"
no_work_gate = true
trigger = "cooldown"
interval = "5m"
timeout = "2m"
exec = 'weforge-watchdog'
```

`src/bin/watchdog.rs` (clap with no arguments but `--city`, as the bridge's)
calls `watchdog::run(env) -> i32`. The city is `--city`, else `GC_CITY`. The
dead-man's file is `WEFORGE_WATCHDOG_CITY_PING`; the carrier's is
`WEFORGE_CHANNEL_ESCALATION_PING` (Task 1b.2 uses it). `now` is
`clock::now(env)`. Each condition is evaluated in order and gives `held` or
`failed: <reason>`, printed one line each on standard output:

1. **The Mayor.** `gc --city <city> session list --json` (bounded 20 s)
   lists a session with `template` `mayor`, `closed` false and `state`
   `active`; otherwise `the Mayor's session is <state>` or `is not listed`.
   A handoff or a context cycle restarts the session for a few seconds, so
   this clause fails only when the previous run also found the Mayor not
   `active` (`mayor_down_since` in `$GC_PACK_STATE_DIR/watchdog.json`, kept
   across runs and lost harmlessly at a pin move): the first such run prints
   `held: the Mayor's session is <state> (first seen)` and the second fails.
   And `gc --city <city> mail inbox mayor --json` lists no message whose
   `from` is not `mayor` and whose `created_at` is more than 60 minutes ago
   (the Mayor's own handoff mail to itself is read by its next session, not
   by a turn); otherwise `<n> messages to the Mayor unread past 60 minutes`.
   (Task 1b.3 adds the third clause.) A command that fails or times out
   fails the condition, naming the command.
2. **The store.** `gc --city <city> bd list -n 1` answers within 60 seconds;
   otherwise `the city's store did not answer within 60 seconds` or its
   failure's first line.
3. (Task 1b.2.)
4. **The bridge.** If `gc --city <city> order list --json` lists `bridge`
   with `enabled` true, `gc --city <city> order history bridge --json
   --limit 1` must hold an entry whose `executed` is at most 30 minutes ago;
   otherwise `the bridge last ran <n> minutes ago` or `no bridge run is
   recorded`. A bridge not listed or not enabled holds.

When every condition holds, ping `city-healthy` success (`Healthchecks::up`
on the dead-man's file); otherwise `/fail` (`Healthchecks::down`, Task
1a.3) with the body: the first failed condition's line, then the other
failed ones. The whole run keeps within 100 seconds of the order's
two-minute timeout: a condition not reached by then has failed (`not
evaluated: the run's time ran out`), and the dead-man's ping is still sent. Exit 0 when the dead-man's ping succeeded, 1 when it failed or
its file is missing or empty (printed to standard error, naming the path).
The watchdog never raises an error of its own to the operator: a condition
it cannot evaluate has failed. It sends no mail in this task.

Tests, `tests/watchdog.rs`, with `support::Harness` linking the test double
as `gc` in answers mode (`STUB_FIXTURE`, `STUB_LOG`; use the live shapes the
plan's spike records: `session list --json`'s `sessions` with `template`,
`alias`, `state`, `closed`; `mail inbox --json`'s `messages` with
`created_at`; `order list --json`'s `orders` with `name` and `enabled`;
`order history --json`'s `entries` with `executed`), `StubEndpoint` for
`city-healthy`, and `WEFORGE_NOW` fixed: (1) all hold: one success ping, the
four lines `held`; (2) the Mayor `asleep`: one `/fail` whose body's first
line names the session's state, on the second such run and not the first,
and a run that finds it `active` again resets it; (3) a message 61 minutes
old fails condition 1, one 59 minutes old holds, and one from `mayor` 600
minutes old holds; (4) `bd list` exiting 1 fails condition 2 with
its line; (5) the bridge's last run 31 minutes ago fails condition 4, and an
order list without `bridge` holds it; (6) two failures give one `/fail`
with both lines, the first first; (7) a missing dead-man's file exits 1 and
pings nothing; (8) the endpoint answering 500 exits 1; (9) no output line and no ping
body holds the stub's secret. In `tests/order.rs`,
a test that reads `orders/watchdog.toml` and asserts exactly the six keys
and values above, as `the_order_runs_the_bridge_on_a_cooldown` does for the
bridge.

Verify: `cargo test --test watchdog --test order --test pack`, clippy, fmt.

Commit: subject `Add the watchdog, the order that reaches the operator when the Mayor cannot`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the order, `src/watchdog.rs` and the binary.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

##### Task 1b.2: the lifecycle's clock: reports, delivery and the quiet ping

Blocked on Task 1b.1. Blocks Task 1b.3.

**Files:**
- Modify: `src/watchdog.rs`
- Create: `tests/watchdog_lifecycle.rs`

**Brief:**

Add the first half of the watchdog's condition 3, **every escalation bead is
attended** (the spec's "The watchdog", condition 3, and "The lifecycle: lazy
consensus", step 2): the operator's answers reported to the Mayor, a
proposal whose ping failed delivered, and `mayor-escalation` kept up between
proposals. Task 1b.3 adds the reminders, the hold and the pass. Read the
plan's Decisions ("The bead", "The watchdog's rules") and Review Focus 5 to
7. Use `channel::store::Store` on the city and the channel's carrier through
the `Carrier` trait (`Healthchecks` on `WEFORGE_CHANNEL_ESCALATION_PING`).

- **The beads.** `open_escalations()`, and `closed_escalations_since(t)`
  where `t` is ten minutes before the `last_run` recorded in
  `$GC_PACK_STATE_DIR/watchdog.json` (written at the end of each run beside
  Task 1b.1's field), or seven days ago when the file or the field is missing
  or unreadable.
- **Report.** For each bead, its operator's events newer than
  `weforge.escalation.reported_through` (or than its `sent_at` when unset):
  each comment whose author is neither `mayor` nor starts with `order:`, and
  its close if it is closed and `weforge.escalation.closed_by` is not
  `mayor`. When there are any, mail the Mayor once: `gc --city <city> mail
  send mayor --notify -s "weforge-watchdog: <slug>: the operator answered the
  proposal" -m <body> --dedup weforge-watchdog:<bead id>:report:<newest
  event's time>`, run in the city's directory; the body quotes each
  comment's text and the close's reason with their times, names the slug and
  the proposal's first line and how to find the bead (`gc bd --city <city>
  list --label escalation --label <slug>`, with `--all` for a closed one),
  and holds no bead ID. Then set `reported_through` to the newest event's
  time.
- **Deliver.** An open bead without `pinged_at`: `Carrier::send` of its
  description, then set `pinged_at`.
- A bead handled is not a failure. A bead that cannot be read or written (a
  store call, a ping or a mail that failed) fails the condition, naming the
  slug and the step, and the other beads are still handled. A missing
  carrier file fails the condition, naming the path.
- **The quiet ping.** After the beads, when no escalation bead is open,
  `Carrier::clear()`, so that `mayor-escalation` stays up and quiet between
  proposals; never while one is open. A failed quiet ping fails the
  condition.

Tests, `tests/watchdog_lifecycle.rs`, store-backed (`RealCity`, ignored
outside nix), with the gc double in answers mode for `session list`, `mail
inbox`, `bd list -n 1`, `order list`, `order history` and `mail send`
(strict: every mail the watchdog sends must be in the fixture; build each
run's fixture after creating the beads, since the dedup key holds a bead's
ID), two `StubEndpoint`s (the dead-man's and the carrier's) and
`WEFORGE_NOW`: (1) no escalation: the carrier gets one success ping and
nothing else; (2) an open bead without `pinged_at` (made by `channel::send`
with the carrier stub answering 500) is delivered on the next run (success
then `/fail`) and marked, and the carrier gets no quiet ping; (3) a comment
by `pentaxis93` is mailed once with its text, the next run mails nothing,
`reported_through` is set; comments by `mayor` and by `order:watchdog` are
not mailed; (4) a close without `closed_by` is mailed once; a close after
`closed_by=mayor` is not, and the next run sends the quiet ping; (5) with
`watchdog.json` removed, nothing is reported twice; (6) no mail body, output
line or ping body holds the stub's secret or a bead ID.

Verify: `cargo test --test watchdog_lifecycle --test watchdog`, with `--
--include-ignored` where `bd` and Dolt are on `PATH`, clippy, fmt.

Commit: subject `Report the operator's answers and keep the carrier quiet between proposals`.

- [ ] **Step 1: write the scenarios**; expected: fail.
- [ ] **Step 2: write the report, the delivery and the quiet ping.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

##### Task 1b.3: the lifecycle's clock: reminders, the hold and the pass

Blocked on Task 1b.2 (the convoy's last).

**Files:**
- Modify: `src/watchdog.rs`, `tests/watchdog_lifecycle.rs`

**Brief:**

Add the rest of condition 3 and the third clause of condition 1 (the spec's
"The lifecycle: lazy consensus", steps 2 to 5; the plan's Decisions "The
watchdog's rules"). Task 1b.2 gave the beads' scan, the report, the delivery
and the quiet ping.

- **Held.** An open bead is held when a comment by the operator (author
  neither `mayor` nor `order:*`) is newer than `acknowledged_at`, or than
  `sent_at` when nothing is acknowledged.
- **Remind.** An open bead that does not wait, is not held, has `remind_at`
  passed and no `reminded_at`: `Carrier::send` of the reminder, then set
  `reminded_at`. The reminder is `render_reminder` (Task 1a.1) of the
  proposal rebuilt from the bead's `weforge.escalation.proposal` (Task
  1a.3), with the deadline from the bead's current `deadline` (which the
  Mayor moves when more time is asked), the time left until it, and the
  count of open escalations. One that waits, not held: when 72 hours have
  passed since `reminded_at`, or since `sent_at` when unset, send the
  waiting reminder and set `reminded_at`. A bead without a readable
  `proposal` fails the condition naming its slug.
- **Pass.** An open bead that does not wait, is not held, has `deadline`
  passed and no `passed_mailed_at`: mail the Mayor once (`gc --city <city>
  mail send mayor --notify -s "weforge-watchdog: <slug>: the proposal passed
  by lazy consensus" -m <body> --dedup weforge-watchdog:<bead id>:passed`),
  the body naming the proposal's first line, the deadline and how to find
  the bead, with no bead ID; then set `passed_mailed_at`. A proposal that
  waits is never passed.
- **Condition 1's third clause.** No open bead whose `passed_mailed_at` is
  more than 60 minutes ago; otherwise `a proposal for <slug> passed <n>
  minutes ago and is still open`.

Tests, added to `tests/watchdog_lifecycle.rs`, with the same harness and the
clock stepped by `WEFORGE_NOW`: (1) at `remind_at` the reminder is pinged
once with `hours left` in its first line, and not again on the next run;
(2) an operator's comment newer than the acknowledgement holds the reminder
and the pass; after `acknowledged_at` moves past it they proceed; (3) a
deadline the Mayor moved (new `deadline` and `remind_at`, `reminded_at`
unset) reminds again against the new deadline; (4) at the deadline the pass
is mailed once and `passed_mailed_at` set; 61 minutes later, still open,
condition 1 fails with the slug; (5) a proposal that waits gets its reminder
at 72 hours and again at 144, and is never passed; (6) a 60-minute proposal
reminds between 40 and 45 minutes and passes between 60 and 65 with the
clock stepped by five minutes, as the lifecycle's drill will run it; (7) no
body holds the stub's secret or a bead ID.

Verify: `cargo test --test watchdog_lifecycle --test watchdog`, with `--
--include-ignored` where `bd` and Dolt are on `PATH`, clippy, fmt.

Commit: subject `Run lazy consensus's clock in the watchdog`.

- [ ] **Step 1: write the scenarios**; expected: fail.
- [ ] **Step 2: write the hold, the reminders, the pass and the clause.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Part 1c: the senders and the record

Artifact root `docs/superpowers/builds/mayor-channel-senders/`. Waits on part
1b's merge (its documents describe both programs) and on part 5's (its
fragment and ADR 0021 cite ADR 0016).

##### Task 1c.1: the bridge's outcome and its persistent error

Blocks Task 1c.2.

**Files:**
- Modify: `src/bridge.rs`, `src/bin/test_double.rs` (bridge mode's `gc`),
  `tests/bridge.rs`, `tests/order.rs` (expectations that change)

**Brief:**

Make the bridge record each run's outcome and tell the Mayor when an error
persists, and send its refusal mail to the Mayor (the spec's "The bridge's
outcome"; the findings on the bridge's silent error and on mail to `human`).
Read the plan's Decisions ("The bridge's outcome", "The bridge's
fingerprint") and "What the spike settled", (c).

- **The outcome.** At the end of `run`, after every scope, write
  `GC_ORDER_OUTCOME_FILE` when it is set and a scope failed:
  `{"outcome": "partial", "reason": "<k> of <n> scopes failed", "scopes":
  [{"scope": "<name>", "reason": "<the fingerprint's text>"}, …]}` when
  another scope succeeded, `"skipped"` with `"reason": "every scope failed"`
  when none did; leave it as gc made it (empty) when nothing failed. Write it
  last, so that an interrupted run leaves no outcome. Return 0 once every
  scope has run, with or without failures, since gc 1.5.1 decodes a
  declaration only on exit 0 (the spike); return 1 only when the bridge
  cannot run (no city; the scopes cannot be listed), after writing
  `{"outcome": "skipped", "reason": "<why>", "scopes": []}`. Failures still
  print to standard error as today. Name core's contract and its source in a
  comment (gascity `2e643dc`, `internal/bootstrap/packs/core/assets/scripts/order_outcome.sh`,
  decoded by `cmd/gc/order_outcome.go`).
- **The fingerprint.** For every scope that fails other than by a forge
  refusal, a hub push that `DOLT_PUSH` refused with a nonzero status included
  (`sync_scope_with` returns that status today): the text `<program> exited
  <status>: <first line of its output>` (`CommandError`'s program and
  status; `bd exited <n>: <first line of DOLT_PUSH's standard error>` for a
  refused hub push; for a `Failed` message, `bridge: <its first line>`),
  with the userinfo of any URL (`scheme://user:secret@`) removed, with RFC 3339 and `HH:MM:SS` times replaced by
  `<time>`, `pid` or `process` followed by a number replaced by `pid <n>`,
  and paths under `/tmp` or `$TMPDIR` replaced by `<tmp>`; the fingerprint is
  the 64-bit FNV-1a of that text, 16 hexadecimal digits, written by hand.
- **The record.** The scope's `weforge/bridge.json` (the same file
  publication records into) gains an optional `error` object: `fingerprint`,
  `text`, `runs`, `first_at`, `last_at` (UTC, `clock`), `mailed` (boolean).
  The publication's `ref`, `commit` and `dolt` stay together and become
  optional, so that a scope that never published keeps a record holding only
  an error; a record with neither is removed. `read_record` still refuses a
  malformed publication. Resolve the record's path without a new `git` call
  on a scope that failed before its fetch: `<scope>/.git/weforge/bridge.json`
  when `<scope>/.git` is a directory, and `git rev-parse
  --path-format=absolute --git-common-dir` as publication does only when it
  is not (a worktree). The test harness's scope roots get a `.git` directory
  in `Bridge::new`, so that no test sees a new `git` call and
  `a_failing_scope_does_not_stop_the_next`'s assertion of no `git` call on
  `rig1` holds. In the outcome's declaration a scope refused by the forge
  gives the refusal's own reason (`the forge refused the push as …`) as its
  `reason`.
- **The third run.** When a scope fails with the fingerprint its record
  holds, `runs` grows by one; a new fingerprint starts at one. When `runs`
  reaches three and `mailed` is false, mail the Mayor once: `gc --city <city>
  mail send mayor --notify -s "<scope>: the bridge has failed three runs in a
  row" -m <body> --dedup weforge-bridge:<scope>:error:<fingerprint>`, the
  body the text, the first and last times and that each run still publishes
  the other scopes; then set `mailed`. A run in which the scope succeeds
  clears its `error`.
- **The refusal mail** goes to the Mayor: `gc --city <city> mail send mayor
  --notify -s … -m … --dedup <the same key as today>`. Update the module's
  documentation, which names `human`.
- In `src/bin/test_double.rs`, bridge mode's `gc` accepts `mail send mayor
  --notify -s _ -m _ --dedup _` in place of `human`, and nothing else.

Tests, `tests/bridge.rs`, against the double in bridge mode with
`GC_ORDER_OUTCOME_FILE` set to an empty file in the harness: the existing
scenarios keep their meaning, their status expectations moved to the new
exit contract (a failing scope: status 0 and a `partial` declaration naming
it); a run with no failure leaves the file empty; every scope failing gives
`skipped`; a failure to list scopes exits 1 with `skipped`; the
declaration's keys and values are exactly core's contract (outcome in
`skipped`/`partial`, `reason` a string, `scopes` of `scope` and `reason`);
`a_forge_error_fails_the_scope_without_mail` becomes three scenarios: the
same forge error on the first and second runs mails nothing, on the third
mails the Mayor once with `--notify` and the key
`weforge-bridge:weforge:error:<16 hex>`, and on the fourth mails nothing; a
success after two failures clears the count; a different first line starts
again at one; a hub push `DOLT_PUSH` refuses on three runs mails once too;
two errors that differ only by a timestamp, a pid and a `/tmp/…` path have
one fingerprint, and a URL's userinfo never reaches the record, the
declaration or the mail; an unpushed rig's error leaves a record
with `error` alone, removed by its next success; every refusal mail is to
`mayor` with `--notify`; no mail is to `human`. `tests/order.rs` expects
status 0 as before.

Verify: `cargo test --test bridge --test order --test bridge_dolt`, clippy,
fmt.

Commit: subject `Record the bridge's outcome and tell the Mayor of an error that persists`.

- [ ] **Step 1: change the double and write the new scenarios**; expected:
      fail.
- [ ] **Step 2: change `src/bridge.rs`.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

##### Task 1c.2: the prompts and the Mayor's fragment

Blocked on Task 1c.1. Blocks Task 1c.3.

**Files:**
- Modify: `assets/workflows/publish/merge.md`,
  `assets/workflows/build-base/publish.md`,
  `assets/workflows/build-from-review-base/publish.md`,
  `template-fragments/weforge-method-mayor.template.md`, `tests/publish.rs`,
  `tests/fragment.rs`

**Brief:**

Turn the pack's other senders to the Mayor and rewrite the Mayor's standing
instructions (the spec's "Everything writes to the Mayor", "The Mayor's
standing instructions", "The lifecycle: lazy consensus" and "What
qualifies").

The three prompts: in `publish/merge.md`, "send exactly one `gc mail send
human`" becomes "send exactly one `gc mail send mayor --notify`"; in both
`publish.md` pointers, "`gc mail send human --dedup
weforge.publish.failed:<build root id>`" becomes "`gc mail send mayor
--notify --dedup weforge.publish.failed:<build root id>`". Their markers, keys
and every other word stay. In `tests/publish.rs`, the test
`a_failed_publish_mails_human_once_with_the_slug` becomes
`a_failed_publish_mails_the_mayor_once_with_the_slug` with the new string,
and a test asserts that no prompt under `assets/workflows` contains `mail
send human`.

The fragment, `template-fragments/weforge-method-mayor.template.md`, keeps
its `define`, its sections on reading the stores and slinging (every command
block exactly as it stands: one sling with the seven `--var`s, the convoy
forms, `gc --city <city>` on every line that starts with `gc `), and is
rewritten where it speaks to the operator, so that it says:

- The opening: you coordinate this city's WeForge changes; you are the single
  point of contact; agents, orders and builds write to you and you resolve
  nearly everything; write no code.
- **The briefing** is given on attach and on every start, not mailed. It
  opens with a **position header**: the arc, the change in the slot, its
  phase, what runs, what waits on whom, and the open proposals first (`gc bd
  --city <city> list --label escalation`).
- **Escalation** is the `escalate` tool, used only for the three doors (a
  real trade-off the spec did not settle and costly to undo; a situation the
  plan did not foresee that stops a change, which you cannot clear after
  doing what the documents allow; an act only a hand outside the city can
  do), and not for an approval, progress, a parked build you can resume, a
  gate's question or anything a briefing covers. Always a proposal: what you
  intend, the options with their trade-offs (the first is yours), why, and
  the deadline (72 hours; shortened to no less than 24 with a reason). An act
  only a hand can do is sent with `waits`. It is never a rubber stamp.
- **Lazy consensus**, the lifecycle: the bead is the proposal's record; the
  operator may +1, choose another option, −1 with a reason, or ask for more
  time; the watchdog mails you every comment or close within a run; you act
  on it, set `weforge.escalation.acknowledged_at`, and when more time is
  asked move `deadline` and `remind_at` and unset `reminded_at`; while an
  operator's comment stands newer than your acknowledgement nothing passes;
  at the deadline the watchdog mails you that it passed: proceed, and close
  it with reason `Passed by lazy consensus at <time>`; before any close of an
  escalation bead set `weforge.escalation.closed_by=mayor`; name each close in
  the next briefing; a proposal that waits never passes and stays open until
  the hand acts; work the proposal does not block goes on. Give the
  `gc bd --city <city> update <id> --set-metadata …` forms as prose or inline
  code, not as lines that start with `gc `.
- **Mail is rare and visible**: you send mail only to a session that must
  act, with `--notify`, and name each in the briefing; never to `human`. Mail
  to you from agents, orders and builds is read on every turn, and each mail,
  your own handoffs included, is marked read once handled (`gc mail
  mark-read <id>`), since the watchdog takes mail unread past an hour for a
  Mayor that cannot act; a parked or failed workflow is resolved or becomes a
  proposal.
- **The ping files** (`/run/secrets/pings/…`) are the channel's alone: you
  never read, print or pass them anywhere; the tool reads the one it needs.
- The two waits: a part whose repository is not a rig is worked by a hand
  session you start for it, and the repository awaiting registration (the
  arc's public steps) is a briefing line; missing or unapproved build inputs
  are a briefing line, and a proposal where the plan leaves a choice of how
  to supply them; never invent approval or write the artifacts yourself.
- The delivery sentence: a refusal parks the work and mails you, without a
  forced retry.
- The closing section's "Send the briefing with `gc --city <city> mail send
  human`" goes; the briefing's contents stay (each change's derived position,
  completed parts and merge evidence, running work, the next part, blockers,
  and repositories awaiting registration), and public text still names each
  change by its slug.
- Cite weforge-commons ADR 0016 (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`,
  `docs/adr/0016-a-decision-that-needs-the-operator-is-a-proposal-that-passes-by-lazy-consensus.md`)
  as the record of the lifecycle, in backticks, not as a link.

In `tests/fragment.rs`, `the_fragment_names_the_mayors_duties` drops
`human`, `worked by hand` and `operator's word` and adds `position header`,
`open proposals first`, `escalate`, `three doors`, `lazy consensus`, `72
hours`, `deadline`, `acknowledged_at`, `closed_by=mayor`, `Passed by lazy
consensus`, `waits`, `never a rubber stamp`, `--notify`, `mark-read`,
`hand session` and `briefing line`; a new test asserts the fragment contains no `mail send
human`, no `mail to \`human\``, and no `brief the operator by mail`. The
other tests (the named template, the sling's shape, the forge rule, the
bead-ID rule) pass unchanged.

Verify: `cargo test --test fragment --test publish --test hand --test links`,
clippy, fmt.

Commit: subject `Send the pack's escalations to the Mayor, and give it the channel's instructions`.

- [ ] **Step 1: change the tests**; expected: fail.
- [ ] **Step 2: change the prompts and rewrite the fragment.**
- [ ] **Step 3: run the tests**; expected: pass.
- [ ] **Step 4: commit.**

##### Task 1c.3: the pack's documents and its record

Blocked on Task 1c.2 (the convoy's last).

**Files:**
- Create: `docs/adr/0021-the-mayor-s-interface-is-an-mcp-server-in-the-pack-and-healthchecks-is-its-first-carrier.md`
- Modify: `docs/adr/0020-the-bridge-mirrors-a-scope-s-hub-to-its-forge.md`,
  `README.md`, `docs/delivery.md`, `docs/roadmap.md`

**Brief:**

Write the pack's record of the channel and bring its documents level with
it, changing nothing else.

ADR 0021, in the series' form (`docs/adr/0020-…` is the model; Nygard's
title, `Date:` the UTC day, `## Status` `Proposed`, Context, Decision,
Consequences): title `# 21. The Mayor's interface is an MCP server in the
pack, and Healthchecks is its first carrier`. Context: every escalation the
pack and gc made went to `human`, an inbox nobody read (fifteen unread on
2026-11-06; the compute host's full disk on 2026-11-05 told nobody); the
operator's requirement of one escalation, declarative, reaching them
wherever they are; the three shapes weighed (an MCP server with a schema
over one library that is also a command; MCP alone with the watchdog
sending directly from weforge-infra, which implements the message twice; a
command alone, with the framing left to a prompt) and the three carriers
(Healthchecks; ntfy; a Telegram bot, each a new service, app and
credential); the remote work app that will replace the carrier. Decision:
`weforge-channel`, one library with two faces; the tool's schema enforces
the proposal's framing and the deadline's floor; the carrier is one module
behind `send(message)`, the only code that knows Healthchecks; the server
offers its tool to the Mayor alone (`GC_TEMPLATE`); the city declares the
server in its own `.mcp.json`; the watchdog is a pack order and the only
other user of the carrier; the bridge records gc's order outcome and mails
the Mayor once on an error three runs long, and every sender of the pack
mails the Mayor with `--notify`. Consequences: the cost accepted (an alert
is a DOWN transition of a named check, so each proposal pings success then
`/fail` and the operator may see an UP between; the body's rendering is the
integration's); the app replaces the module, not the tool, the message, the
bead or the documents; the server is the seat for the Mayor's later tools;
gc 1.5.1 names the city's `.mcp.json` as its own projection target for the
Mayor, so if a pack ever declares MCP servers under `mcp/` the city's server
moves into gc's projection; the lifecycle the tool serves is weforge-commons
ADR 0016 (cite it in backticks with its RID). Name no model or version
beyond what the mechanism needs.

ADR 0020 is Proposed, so it is revised in place (ADR 0001): its "mails
`human` once" becomes "mails the Mayor once", and its "Other failures fail
the run without mail" becomes: other failures fail the scope, are declared
in the order's outcome, and the same failure on three consecutive runs mails
the Mayor once.

`README.md`: the programs are seven (`weforge-channel` and
`weforge-watchdog` join), installed by the flake's package with no flake
change; a paragraph on the channel: the Mayor's MCP server, the command
`gc weforge-method escalate` for the drills, the bead labelled `escalation`,
the carrier, and ADR 0021; a paragraph on the watchdog order and what it
checks; the city's configuration list gains the `.mcp.json` at the city's
root (its shape, the command by name, the ping file's variable), the
`watchdog` override's two variables, and `GC_ESCALATION_RECIPIENT` (or
`GC_ESCALATION_TARGET`) set to `mayor` for every order that escalates; the
bridge "mails the Mayor once" and records its outcome. `docs/delivery.md`:
seven programs; `command -v` names the two new ones; the verification reads
the bridge's outcome from the run bead's label and `gc events --type
order.skipped`, and the refusal and the persistent error "mail the Mayor";
the watchdog's first run pings both checks up. `docs/roadmap.md`: the
channel, the watchdog and the bridge's outcome among current capabilities;
the remote work app as open direction, replacing the carrier.

Verify: `cargo test --test links --test skills --test pack`, and `grep -rn
"mail send human\|mails \`human\`" README.md docs/*.md docs/adr/0020-*
docs/adr/0021-* assets template-fragments src` prints nothing.

Commit: subject `Record the Mayor's channel and describe it in the pack's documents`.

- [ ] **Step 1: write ADR 0021 and revise ADR 0020.**
- [ ] **Step 2: edit the three documents.**
- [ ] **Step 3: run the tests and the grep**; expected: pass, no match.
- [ ] **Step 4: commit.**

### Part 2: pentaxis93-nix-config, the input

Repository pentaxis93-nix-config, `rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`,
public, default branch `main`, the operator's own repository, not a rig.
Checkout `/var/home/pentaxis93/src/pentaxis93-nix-config`. Branch
`mayor-channel`. Waits on part 1c's merge, the last of weforge-method's. One
task, worked by a hand the Mayor starts; the Mayor creates its bead in the
city's scope as a child of the change's epic, labelled
`member:pentaxis93-nix-config`, with the charge below as its description, and
reads the hand's close as it reads any part's.

**The Mayor starts the hand** as the worker's hands settled, with the pack's
command at the city and `--repo`:

```sh
gc --city /var/home/pentaxis93/cities/weforge weforge-method hand city mayor-channel \
  --repo /var/home/pentaxis93/src/pentaxis93-nix-config --no-attach
```

It makes the worktree
`/var/mnt/worktrees/cities/weforge/weforge-method.mayor-channel` (the city's
`.gc/worktrees` link) on a new branch `mayor-channel` from the forge's head,
starts `weforge-method.hand` with alias `mayor-channel` and prints the mail
address `weforge-method.mayor-channel`. The Mayor saves the charge, with the
merged commit and the bead's ID filled in, at
`/var/mnt/scratch/archive/mayor-channel/part-2-charge.md` and sends it as the
session's first message, `gc --city /var/home/pentaxis93/cities/weforge
session nudge weforge-method.mayor-channel "$(cat <that file>)"`. When the
part closes, the Mayor closes the session (`gc session close
weforge-method.mayor-channel`) and removes the worktree, so that the name is
free.

**The hand's charge**, in full:

> You are a hand the Mayor started for part 2 of the change `mayor-channel`,
> in the worktree `/var/mnt/worktrees/cities/weforge/weforge-method.mayor-channel`
> of pentaxis93-nix-config, on branch `mayor-channel`. This message and what
> it names are your whole context; your task in the city's store is
> `<the part's bead>`. Read whole, first: this checkout's `AGENTS.md` and
> `README.md`, `flake.nix`, `modules/weforge-method.nix`, and, read only,
> the plan `docs/superpowers/plans/2026-11-07-mayor-channel.md` in
> weforge-method's checkout `/var/home/pentaxis93/src/weforge-method`, Part 2
> and the Global Constraints. The change: move the `weforge-method` input to
> weforge-method's merged commit `<part 1c's merged commit, 40 hex>`, so that
> `weforge-channel` and `weforge-watchdog` join the pack's programs on
> Babbie's `PATH` and in the supervisor's tool directory. In `flake.nix` the
> input's URL keeps its form
> `git+https://seed.weforge.build/z2LuffJQq988nTwt4xePkdaD8kpYE.git?ref=main&rev=<commit>`
> with the new commit; then `nix flake lock --update-input weforge-method`.
> Nothing else in the repository changes. Then this repository's check,
> `tests/run --quick`, from this worktree, with the three exports its README
> shows adapted to Babbie (`NIX=/var/home/pentaxis93/src/weforge-infra/bin/nix`,
> `WEFORGE_INFRA_EXTRA_CHECKOUT="$PWD"`, and `NIX_CHECK_STORE` from
> weforge-infra's `bootstrap/builder`), so that nothing is built in Babbie's
> bounded store: `free -m` first, then `tests/run --quick`, started detached
> with its output in a log under `/var/mnt/scratch/mayor-channel/`, reading
> the log's end, since a tool call ends after ten minutes. Commit `flake.nix`
> and `flake.lock` as one commit, subject `Take the WeForge pack with the
> Mayor's channel`. Check `git branch -vv` (the branch must track nothing),
> then push with a full refspec, `git push -o no-sync rad
> mayor-channel:refs/heads/mayor-channel`, open the patch and carry it to the
> merge with the `weforge-method.ship` skill, which merges through the forge
> as Babbie and ends at the merge: this repository names no delivery
> procedure, since weforge-infra deploys it by bumping its input, which is
> the next part. Then close your task: `gc bd --city
> /var/home/pentaxis93/cities/weforge close <the part's bead> --reason
> "Merged as <commit>; tests/run --quick passed"`, and mail the Mayor one
> line: `gc mail --city /var/home/pentaxis93/cities/weforge send mayor --notify
> -s "mayor-channel part 2 merged <commit>" -m "<the same line>"`. Public text
> names the change by its slug; the bead's ID stays in store commands. Put no
> credential, host address or command output into the bead, the mail or the
> commit: the checks' verdict line is enough. If the checks fail for a reason
> outside the change, a host that cannot build say, stop and mail the Mayor
> the failing step's name; do not improvise.

**Verification the Mayor reads at the close:** the bead closed with the
merged commit; `git ls-remote
https://seed.weforge.build/z4CJuBukmtGdmNLCdVSGj5dRAWn5s.git refs/heads/main`
names it; that commit's `flake.nix` carries part 1c's merged commit.

### Part 3: weforge-infra, the checks, the shares and the install

Repository weforge-infra, `rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`, private,
default branch `main`, rig `weforge-infra` (prefix `wi`, checkout
`/var/home/pentaxis93/src/weforge-infra`, worktrees under
`/var/mnt/worktrees/weforge-infra`). Branch `mayor-channel`, which holds this
part's build root. Waits on part 2's merge (Task 3.3 takes its commit).
Built by the dispatched path for Tasks 3.1 to 3.3: a convoy in that order,
`build-from-convoy`, `tests/run --quick` at preflight, merged as Babbie; Task
3.4, the deploy, is a task of the part outside the convoy, labelled
`by-hand`. Before the sling: this plan's weforge-infra branch merged;
`artifact_root=docs/superpowers/builds/mayor-channel/`.

#### Task 3.1: the two checks and the two shares

Blocks Task 3.2.

**Files:**
- Modify: `os/guest/babbie/default.nix`, `os/checks.nix` (the assertion
  `babbie-checks-and-health`), `tests/nixos/fixtures/babbie-secrets.yaml`,
  and `tests/nixos/fixtures/probe-secrets.yaml` if a check needs it,
  `tests/nixos/fixtures/README.md`

**Brief:**

Declare on the Babbie guest the two Healthchecks checks of the WeForge pack's
channel, whose ping URLs the operator's user reads, and watch Babbie's two
shares in its healthy check. The spec is weforge-method's
`docs/superpowers/specs/2026-11-07-mayor-channel-design.md` ("The watchdog";
public, at `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, read it in
`/var/home/pentaxis93/src/weforge-method`).

In `os/guest/babbie/default.nix`:

```nix
weforge.checks = {
  # The WeForge pack's channel (weforge-method, slug mayor-channel): the
  # carrier of the Mayor's proposals, and the city's dead-man's switch,
  # both pinged by the city's watchdog order as the operator's user.
  mayor-escalation = { schedule = "*:0/5"; grace = 600; };
  city-healthy = { schedule = "*:0/5"; grace = 600; };
};
sops.secrets."pings/mayor-escalation".owner = "pentaxis93";
sops.secrets."pings/city-healthy".owner = "pentaxis93";
```

beside the existing declarations (`os/mixin/checks.nix` turns each check
into the secret `pings/<name>`; the `owner` merges into it; sops-nix's mode
stays `0400` and the path `/run/secrets/pings/<name>`), and add to
`weforge.health.conditions`, after the three `df` lines and in their form,
`/var/mnt/worktrees` and `/var/mnt/scratch` strictly below 80 percent. In
`os/checks.nix`, `babbie-checks-and-health` expects the checks
`babbie-backed-up`, `babbie-healthy`, `city-healthy` and `mayor-escalation`
(in `attrNames` order), the two new ones `*:0/5` and 600, both secrets'
owner `pentaxis93` and mode `0400`, and the two new conditions among the
conditions; `babbie-builder-secret` stays. In the fixture
`tests/nixos/fixtures/babbie-secrets.yaml`, which the `guest-babbie` VM test
validates (`sops.validateSopsFiles`), add the keys `pings/mayor-escalation`
and `pings/city-healthy` with empty values, re-encrypted for the fixture
host key with `bin/with-tools sops` under `tests/nixos/fixtures/.sops.yaml`
(the fixture keys are public and open nothing outside the VM tests); do the
same in `probe-secrets.yaml` only if `fixture-policy` asks for the keys.
Name the new keys in the fixtures' `README.md` where it lists
`babbie-secrets.yaml`'s contents.

Verify: `free -m`; `tests/run --check fixture-policy`, then `tests/run
--check guest-babbie` (a VM test; detached, its log under
`/var/mnt/scratch/mayor-channel/`), each ending `tests/run: selected checks
passed`; `git diff --stat` names only the files above.

Commit: subject `babbie: declare the Mayor's channel checks and watch the shares`.

- [ ] **Step 1: declare the checks, the owners and the conditions.**
- [ ] **Step 2: update `os/checks.nix` and the fixtures.**
- [ ] **Step 3: run the two checks**; expected: passed.
- [ ] **Step 4: commit.**

#### Task 3.2: the checks' URLs

Blocked on Task 3.1. Blocks Task 3.3.

**Files:**
- Modify: `os/guest/babbie/secrets.yaml` (by the command, encrypted)

**Brief:**

Run `bin/ops secrets reconcile babbie` from this worktree, as
`docs/operations.md`, "Create, change and remove a guest", gives a running
guest a new secret: it reconciles the sops recipients, creates the two
Healthchecks checks the previous task declared (`mayor-escalation`,
`city-healthy`), copies their ping URLs into Babbie's encrypted secrets file
and commits that file itself, with the subject `secrets: reconcile babbie`.
This is the task's one `bin/ops` command and its target, as `AGENTS.md`
requires; run nothing else of `bin/ops`. A new check stays in Healthchecks'
"new" state until its first ping, so nothing alerts before the city's
watchdog runs. The machine is untouched until the deploy.

Never print, log or paste a ping URL or a decrypted value: do not run
`sops --decrypt`, do not read the file's values. Verify by names only: the
command's lines end `done:` or `unchanged:` for the two checks; `git show
--stat HEAD` names only `os/guest/babbie/secrets.yaml`; `grep -c
'mayor-escalation\|city-healthy' os/guest/babbie/secrets.yaml` counts the two
key names (sops keeps keys in the clear); `tests/run --check fixture-policy`
still passes. Record in your report the command's result lines without any
value. If the command refuses or fails, stop and report its `refused:` or
failing line; do not retry with other arguments.

Commit: the command's own commit; make no other.

- [ ] **Step 1: `free -m`, then `bin/ops secrets reconcile babbie`.**
- [ ] **Step 2: verify by names, as above.**

#### Task 3.3: the input and the documents

Blocked on Task 3.2 (the convoy's last).

**Files:**
- Modify: `flake.nix` (the `pentaxis93-nix-config` input's `rev`),
  `flake.lock`, `docs/operations.md`

**Brief:**

Move weforge-infra's `pentaxis93-nix-config` input to that repository's
merged commit `<part 2's merged commit>` (the Mayor fills it into this brief
before the sling), so that the deploy of `metal-1` installs `weforge-channel`
and `weforge-watchdog` in Babbie's interior. In `flake.nix` the input's URL
keeps its form
`git+https://seed.weforge.build/z4CJuBukmtGdmNLCdVSGj5dRAWn5s.git?ref=main&rev=<commit>`;
then `bin/nix flake lock --update-input pentaxis93-nix-config`.

In `docs/operations.md`: the table in "Checks and updates" gains a row
``| `mayor-escalation`, `city-healthy` | Every five minutes | 600 seconds |``,
and the count of checks the declarations name becomes nineteen, naming
Babbie's two new ones; the sentence on what `babbie-healthy` requires names
the two shares; "Babbie" gains a paragraph: the city's watchdog order, the
WeForge pack's `weforge-watchdog`, runs every five minutes as the operator's
user and pings `city-healthy` while the Mayor's session runs and answers,
the city's store answers, every proposal is attended and the bridge has run
in the last 30 minutes, so that a dead Babbie, supervisor or watchdog alerts
by silence; it and the Mayor's `weforge-channel` ping `mayor-escalation`,
down for each proposal and reminder and up while none is open; the two ping
URLs are `pings/mayor-escalation` and `pings/city-healthy`, owned by
`pentaxis93` so that the city's sessions read them, at
`/run/secrets/pings/<name>`; the pack's README describes the channel. Change
nothing else.

Verify: `free -m`; `tests/run --check guest-babbie` (detached), expected
`tests/run: selected checks passed`.

Commit: subject `babbie: take the Mayor's channel`.

- [ ] **Step 1: edit the rev, run the lock update, edit the document.**
- [ ] **Step 2: `tests/run --check guest-babbie`**; expected: passed.
- [ ] **Step 3: commit.**

#### Task 3.4: the deploy of `metal-1`

Blocked on Task 3.3; outside the convoy; labelled `by-hand`; closed by the
hand that deploys. This deploy is the bootstrap: it installs the program and
the secrets the Mayor would escalate with, so it is not escalated. The Mayor
names it in its briefing, and the operator's hand runs it on the operator's
word, as the worker's hands' deploy ran (their plan, Task 4.2).

**Brief (the bead's description):**

Deploy weforge-infra's merged commit `<the merge of Task 3.3, filled in by
the Mayor>` to `metal-1`, after the full `tests/run` on that commit. Step 1,
the full run, on Babbie, by a hand the Mayor starts in a worktree of the
merged commit. Step 2, the deploy, from Oreb (or Mani), by the operator's
hand, since it restarts Babbie and the city's supervisor; the patch is
merged, so no build is interrupted. Close this task with the deploy's
confirmation, naming the commit, the time and that it confirmed; no command
output.

**Step 1, the hand the Mayor starts:**

```sh
gc --city /var/home/pentaxis93/cities/weforge weforge-method hand weforge-infra mayor-channel-deploy --no-attach
```

The command makes `/var/mnt/worktrees/weforge-infra/weforge-method.mayor-channel-deploy`
on a new branch `mayor-channel-deploy` from the forge's head, which is the
merged commit when nothing has merged since; the charge checks it. The Mayor
sends the charge as its first message:

> You are a hand the Mayor started for the full `tests/run` of weforge-infra
> before the deploy of the change `mayor-channel`, in
> `/var/mnt/worktrees/weforge-infra/weforge-method.mayor-channel-deploy`. Your
> task in weforge-infra's scope is `<task>`. Read `AGENTS.md` first. Check
> that `git rev-parse HEAD` is `<merged commit>`; if it is not, run `git
> checkout --detach <merged commit>`. Then the full `tests/run`, as
> `AGENTS.md` says: `free -m` first, one Nix command at a time, stop below 1
> GiB available, started detached with its output in a log under
> `/var/mnt/scratch/mayor-channel/` and read from its end. When it ends
> `tests/run: all passed`, append `Full tests/run passed on <commit> at <UTC
> time>` to the task with `gc --city /var/home/pentaxis93/cities/weforge bd
> --rig weforge-infra update <task> --append-notes "…"` and mail the Mayor
> one line with `--notify`; if a step fails, append the failing step's name
> alone, no log text, and mail the Mayor the same. Change nothing and deploy
> nothing. Then stop and wait.

The Mayor then closes that session and removes its worktree and branch.

**Step 2, the Mayor's briefing line to the operator** (the bootstrap: named
in the briefing and given to the operator when they attach, not escalated,
since the channel it would use is what this deploy installs). The deploy
restarts the Mayor's session with Babbie, so the Mayor hands off first, `gc
handoff "HANDOFF: mayor-channel part 3 deploy pending" "<where the change
stands>"`, and gives the steps from the session that follows:

> weforge-infra `<commit>` (the Mayor's channel: Babbie's interior takes
> `weforge-channel` and `weforge-watchdog`, and the checks `mayor-escalation`
> and `city-healthy` with their URLs) is merged on `main` and its full
> `tests/run` passed on Babbie at `<time>`. The deploy restarts Babbie, so it
> runs from Oreb (or Mani), as `docs/operations.md`, Deploy and roll back,
> says. The commit goes over SSH from Babbie as bootstrap's refresh does: on
> Babbie, `git -C ~/src/weforge-infra fetch rad` and `git -C
> ~/src/weforge-infra push oreb:src/weforge-infra <commit>:refs/heads/reviewed`.
> On Oreb, in `~/src/weforge-infra`: `systemctl --user stop
> weforge-mirror.timer`, wait for `weforge-mirror.service` to end, `git
> merge --ff-only reviewed`, `git status --porcelain` prints nothing, then run
> the deploy detached so that Babbie's restart cannot end it:
>
> ```sh
> systemd-run --user --unit weforge-deploy-mayor-channel --collect \
>   -p WorkingDirectory=$HOME/src/weforge-infra \
>   -E WEFORGE_INFRA_OPERATOR_KEY=$HOME/.ssh/id_ed25519 \
>   $HOME/src/weforge-infra/bin/deploy --skip-checks .#metal-1
> journalctl --user -u weforge-deploy-mayor-channel -f
> ```
>
> Look for `Deployment confirmed.` and no `De-activating due to error` or
> `Failed to get activation confirmation`; `bin/deploy` prints `failed:
> deploy-rs rolled the deployment back` on a rollback, which is a failed
> deploy to report, not retry. Then `systemctl --user start
> weforge-mirror.timer`. Afterwards, from Oreb: `ssh babbie command -v
> weforge-channel weforge-watchdog` prints two paths; `ssh babbie stat -c
> '%U %a %n' /run/secrets/pings/mayor-escalation /run/secrets/pings/city-healthy`
> prints `pentaxis93 400` for each (metadata only; never `cat` them); `ssh
> babbie systemctl --user is-active gascity.service` prints `active`; and the
> Mayor's session is back on the city's tmux server within a few minutes.
> Close the task from Babbie, as the hand that ran the deploy: `gc --city
> /var/home/pentaxis93/cities/weforge bd --rig weforge-infra close <task>
> --reason "Deployed <commit> to metal-1 from Oreb at <UTC time>, confirmed
> with no rollback; weforge-channel and weforge-watchdog on Babbie's PATH,
> both ping files the operator's"`, with no line of the deploy's output.

The two checks stay "new" in Healthchecks until part 4's pin brings the
watchdog order, so the deploy alerts nothing. The Mayor closes the part when
this task is closed.

### Part 4: weforge, the city

Repository weforge, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, public, default
branch `main`, the city's own repository, not a rig until the arc's seventh
change. Checkout `/var/home/pentaxis93/cities/weforge`, which stays on
`main` since the supervisor runs the city from it; worktrees under
`/var/mnt/worktrees/cities/weforge`. Branch `mayor-channel`. Waits on every
other part: 1 (the pack, merged), 2 and 3 (Task 3.4 closed: the installed
build carries both programs and the ping files exist) and 5 (ADR 0016
merged). Worked by the Mayor's own hand. The Mayor creates the part's bead in
the city's scope, a child of the change's epic, labelled `member:weforge`,
with Tasks 4.1 to 4.5 beneath it in order, 4.2 to 4.4 labelled `by-hand`.

Until this part's pin move, the city runs the pack at `2405152`: every
failure mail of a build in parts 1 to 3 still goes to `human`, so the Mayor
reads `gc mail inbox human` at each briefing until Task 4.1 lands.

#### Task 4.1: the pin, the server and the overrides

By the Mayor's hand, in one commit, so that the watchdog order never runs
without its environment and the Mayor's next session loads the server.

- [ ] **Step 1: record the human inbox, and clear the Mayor's.** `gc --city
      /var/home/pentaxis93/cities/weforge mail count human` (15 total, 15
      unread on 2026-11-07); note the count and the time on this task. Then
      read and mark read every message in the Mayor's own inbox (`gc mail
      inbox mayor`, `gc mail mark-read <id>`; on 2026-11-07 its own "context
      cycle" handoff of 09:30Z stood unread), so that the watchdog's first
      run does not take an old message for a Mayor that cannot act.
- [ ] **Step 2: the pin, in the running checkout.** In
      `/var/home/pentaxis93/cities/weforge`, set `version = "sha:<part 1c's
      merged commit>"` in `pack.toml`'s `[imports.weforge-method]`, in
      `city.toml`'s `[defaults.rig.imports.weforge-method]` and in the three
      `[rigs.imports.weforge-method]` entries (five places; `grep -n
      weforge-method pack.toml city.toml`). Install nothing yet: the
      overrides and the server go in first, so that the watchdog order never
      runs without its environment.
- [ ] **Step 3: the overrides.** Append to `city.toml`, after the bridge's
      override:

      ```toml
      # The Mayor's channel: every order that escalates writes to the Mayor.
      [[orders.overrides]]
      name = "jsonl-export"
      [orders.overrides.env]
      GC_ESCALATION_RECIPIENT = "mayor"
      GC_JSONL_SPIKE_THRESHOLD = "100"

      [[orders.overrides]]
      name = "notify-on-human-gate-creation"
      [orders.overrides.env]
      GC_ESCALATION_RECIPIENT = "mayor"

      [[orders.overrides]]
      name = "renudge-stale-human-gates"
      [orders.overrides.env]
      GC_ESCALATION_RECIPIENT = "mayor"

      [[orders.overrides]]
      name = "reaper"
      [orders.overrides.env]
      GC_ESCALATION_RECIPIENT = "mayor"

      [[orders.overrides]]
      name = "mol-dog-backup"
      [orders.overrides.env]
      GC_ESCALATION_RECIPIENT = "mayor"

      [[orders.overrides]]
      name = "mol-dog-doctor"
      [orders.overrides.env]
      GC_ESCALATION_RECIPIENT = "mayor"

      [[orders.overrides]]
      name = "mol-dog-phantom-db"
      [orders.overrides.env]
      GC_ESCALATION_RECIPIENT = "mayor"

      [[orders.overrides]]
      name = "orphan-sweep"
      [orders.overrides.env]
      GC_ESCALATION_TARGET = "mayor"

      [[orders.overrides]]
      name = "spawn-storm-detect"
      [orders.overrides.env]
      GC_ESCALATION_TARGET = "mayor"

      # The WeForge pack's watchdog: its two ping files, the operator's.
      [[orders.overrides]]
      name = "watchdog"
      [orders.overrides.env]
      WEFORGE_WATCHDOG_CITY_PING = "/run/secrets/pings/city-healthy"
      WEFORGE_CHANNEL_ESCALATION_PING = "/run/secrets/pings/mayor-escalation"
      ```

- [ ] **Step 4: the server.** Write `/var/home/pentaxis93/cities/weforge/.mcp.json`:

      ```json
      {
        "mcpServers": {
          "weforge-channel": {
            "type": "stdio",
            "command": "weforge-channel",
            "args": ["serve"],
            "env": {
              "WEFORGE_CHANNEL_ESCALATION_PING": "/run/secrets/pings/mayor-escalation"
            }
          }
        }
      }
      ```

      The path is not a secret; the file's contents are. `git check-ignore
      .mcp.json` prints nothing (the city's `.gitignore` does not ignore it).
- [ ] **Step 5: the prompt.** `grep -n human agents/mayor/prompt.template.md`
      prints nothing: the city's prompt says `human` nowhere, so its text
      stays, and it takes the new fragment through the pin.
- [ ] **Step 6: install and check.** `gc import install`, which rewrites
      `packs.lock`; `gc lint .` prints `ok`; `gc doctor --check
      weforge-method:formulas-win` passes for every rig. If either fails,
      restore with `git checkout pack.toml city.toml packs.lock`, remove
      `.mcp.json`, run `gc import install`, and brief what failed. Then `gc
      reload`; `gc order list` lists `watchdog` (cooldown 5m) beside
      `bridge`; `gc order show <name>` lists the `Env` for each of the ten
      overrides; `gc mcp list --agent mayor` still reports no projected
      server (the city's file is its own).
- [ ] **Step 7: commit and merge.** `git -C
      /var/home/pentaxis93/cities/weforge worktree add --no-track -b
      mayor-channel /var/mnt/worktrees/cities/weforge/mayor-channel main`;
      copy `pack.toml`, `city.toml`, `packs.lock` and `.mcp.json` into it;
      commit there, subject `Move the WeForge pack's pin to <short commit>,
      which brings the Mayor's channel`; `git push -o no-sync rad
      mayor-channel:refs/heads/mayor-channel`; open the patch and merge it as
      Babbie with `weforge-method.radicle`'s merge form. In the running
      checkout, `.mcp.json` is untracked and would stop the pull, so move it
      aside and restore the three tracked files (`mv .mcp.json
      /var/mnt/scratch/mayor-channel/mcp.json.running; git checkout pack.toml
      city.toml packs.lock`), then `git -C /var/home/pentaxis93/cities/weforge
      pull --ff-only`, compare the pulled `.mcp.json` with the one moved aside
      (`cmp`) and remove the copy; `git status --short` there shows nothing.
      Remove the worktree.
- [ ] **Step 8: the Mayor's restart.** `gc handoff "HANDOFF: mayor-channel
      part 4, pin moved" "<where the change stands>"`. The next session loads
      the server and the new fragment: its tool list holds the channel's
      `escalate` tool; its briefing opens with the position header.
- [ ] **Step 9: the first watchdog runs.** Within ten minutes `gc order
      history watchdog` lists a run; `gc bd show <its run bead>` carries the
      label `exec`; the operator's Healthchecks shows `mayor-escalation` and
      `city-healthy` up (a check going from new to up does not alert).
      Record the commit, the time and these lines in this task's close.

#### Task 4.2: the watchdog's drill

Blocked on Task 4.1; `by-hand`. Run first of the three drills, so that the
dead-man's switch is proven before the proposals rely on the watchdog.

Before the drill, the operator confirms, read only in Healthchecks' web
page, that the project's integration notifies on a check going up as well as
down; if it does not, the recovery cannot reach the phone, and the drill
records that part of the condition unmet and files it as a finding.

The sequence, on the operator's word given while attached to the Mayor:

1. The operator, from their own shell on Babbie (`ssh babbie`), runs `gc
   --city ~/cities/weforge session suspend mayor` and notes the time. The
   Mayor cannot do this step itself, since it could not wake itself; the
   spike saw a suspended Mayor stay `asleep` with mode `always`.
2. The watchdog takes a Mayor not `active` for a failure on the second run
   in a row (a handoff's restart is not one), so the second run after the
   suspend, ten to fourteen minutes on (cooldown orders run five to seven
   minutes apart), pings `city-healthy` `/fail`, its body's first line
   `failed: the Mayor's session is asleep` (or `suspended`). The phone shows
   Healthchecks' alert that `city-healthy` is down, with that body as the
   integration renders it. The operator notes the time and what the phone
   showed.
3. The operator runs `gc --city ~/cities/weforge session wake mayor`. The
   next run pings success, and the phone shows `city-healthy` up. The
   operator notes both times.
4. Recorded: the four times, `gc order history watchdog --json` around them,
   and what the phone showed, in the operator's words, on this task, which
   the operator or the woken Mayor closes with reason `Watchdog drill:
   suspended <t1>, alert <t2>, woken <t3>, recovery <t4>; the phone showed
   <…>`.

#### Task 4.3: the Mayor's drill

Blocked on Task 4.2; `by-hand`. A real, small proposal at the default
deadline, answered +1 by a comment from a workstation.

The proposal, from what the arc faces next (change 4, parking and recovery,
sets the effort target for the proof run from the pilot's record, and the
Mayor writes its opening prompt). The Mayor calls `escalate` with:

- `slug` `gascity-adoption`; `position`: "Change 3, the Mayor's channel, is in
  its drills; change 4, parking and recovery, is next, and its opening prompt
  is mine to write. The arc's record has change 4 set the proof run's effort
  target against the pilot's run, and the pilot ran the build twice."
- `proposal`: "I intend to have change 4 set its effort target against the
  pilot's second run (4.6M output tokens for six tasks, the run that merged)
  and report the whole change's 9.8M beside it, run 1's 5.2M spent on a host
  that could not build."
- `options`: first, "Run 2 as the target, both reported": the target
  compares a clean proof run with a clean run, and the evidence still shows
  the waste the arc exists to remove; second, "Run 2 alone": the plainest
  comparison, and the waste drops out of the record; third, "Runs 1 and 2
  together as the target": counts the waste, and measures a clean run
  against a failed one, an easy target.
- `reason`: "The proof run must show the loop's own cost; the pilot's waste
  belongs in the evidence, not in the bar."
- the default deadline, 72 hours.

The sequence:

1. The tool's receipt names the bead, the deadline and `delivered`; the Mayor
   notes the send time and names the proposal in its briefing.
2. The phone shows `mayor-escalation` down, the body's preview line
   `[gascity-adoption] I intend to have change 4 set its effort target … (by
   <deadline> UTC | 1 open)`. The operator notes the time and what it showed.
3. The operator, from a workstation, answers: `ssh babbie gc --city
   ~/cities/weforge bd list --label escalation --label gascity-adoption`, then
   `ssh babbie gc --city ~/cities/weforge bd comment <id> "+1"`, and notes the
   time.
4. Within one watchdog run the Mayor receives `weforge-watchdog:
   gascity-adoption: the operator answered the proposal` with `--notify`; the
   Mayor notes the mail's time, sets `weforge.escalation.acknowledged_at`,
   proceeds (records the decision as a note on the arc's epic, for change
   4's opening prompt), sets `weforge.escalation.closed_by=mayor` and closes
   the bead with reason `Accepted by the operator's +1 at <time>; recorded
   for change 4's opening prompt`.
5. The next watchdog run finds no open escalation and pings
   `mayor-escalation` success; the operator notes whether the phone showed
   the recovery.
6. Recorded on this task's close: send, phone, comment, report-mail, close
   and recovery times, and what the phone showed.

#### Task 4.4: the lifecycle's drill

Blocked on Task 4.3 (one proposal at a time, so that the drill's alerts are
its own); `by-hand`. On the operator's word, a proposal sent by the command
with a one-hour deadline, let lapse.

The proposal, also real: how evidence section 3 records the drills. The Mayor
runs, from its session:

```sh
WEFORGE_CHANNEL_ESCALATION_PING=/run/secrets/pings/mayor-escalation \
gc --city /var/home/pentaxis93/cities/weforge weforge-method escalate \
  --slug mayor-channel \
  --position "Change 3 is in its drills; evidence section 3 is next, mine to compose." \
  --proposal "I intend to record the drills in evidence section 3 by the store's and the mail's UTC times, with what the phone showed in the operator's words beside them." \
  --option "Store and mail times, the phone's words beside: exact, and the device's view kept" \
  --option "The phone's own times: what the operator saw, in local time and to the minute" \
  --option "Healthchecks' event log: one clock, read from a service the city does not hold" \
  --reason "The store and the mail are the city's own record, to the second." \
  --deadline-minutes 60 --deadline-reason "the lifecycle's drill, on the operator's word"
```

The sequence:

1. The receipt prints `bead`, `deadline` (one hour on) and `delivery:
   delivered`; the Mayor notes the time.
2. The phone shows `mayor-escalation` down with the preview `[mayor-channel]
   I intend to record the drills … (by <deadline> UTC | 1 open)`.
3. At 40 minutes, within the next watchdog run (40 to 47 minutes), the
   reminder: `mayor-escalation` up then down, the preview `[mayor-channel] 20
   minutes left: …` (or fewer, by when the run falls). The operator notes
   when the phone showed it and does nothing else.
4. At the deadline, within the next run (60 to 67 minutes), the Mayor
   receives `weforge-watchdog: mayor-channel: the proposal passed by lazy
   consensus` with `--notify`; it proceeds (the evidence will be composed
   that way), sets `closed_by=mayor` and closes the bead with reason `Passed
   by lazy consensus at <time>`, naming it in its next briefing.
5. The next run pings `mayor-escalation` up.
6. Recorded on this task's close: send, phone, reminder, pass-mail and close
   times, and what the phone showed.

#### Task 4.5: the close

Blocked on Task 4.4. By the Mayor.

- [ ] **Step 1: the human inbox.** `gc mail count human` and `gc mail inbox
      human`: nothing newer than Task 4.1's commit from any build, order or
      session; note the count against Step 1 of Task 4.1. A message that
      arrived names its sender; it is a finding to file under the change
      before the close, not a reason to rescue.
- [ ] **Step 2: evidence section 3.** In a worktree of the weforge repository
      on branch `mayor-channel` (from `main`, `--no-track`), add to
      `docs/evidence/2026-11-gascity-adoption.md` the section `## 3. The
      Mayor's channel`, in the form of sections 1 and 2: closed date, home,
      spec, plan and record (ADR 0021 and weforge-commons ADR 0016); what was
      decided; what ran (a table of the seven parts, path, merge and sling to
      merge); the three drills with their times and what the phone showed;
      the human inbox count before and after; what was left in the rigs and
      removed; friction; what was settled. Commit `Record the Mayor's channel
      in the city upgrade's evidence`, push with the full refspec, merge as
      Babbie, pull `main` in the checkout.
- [ ] **Step 3: the rigs.** Remove the item worktrees, merged branches and
      reports the builds left, archiving reports under
      `/var/mnt/scratch/archive/mayor-channel/`, as the arc's record has the
      Mayor do until clean close lands.
- [ ] **Step 4: the findings and the epic.** Close the finding on the pack's
      escalations to `human` with reason naming part 1c's merge and Task
      4.1's commit, and the finding on the bridge's silent error with part
      1c's merge; close the part and the change's build bead when every part
      labelled `mayor-channel` is closed in every scope; check the spec's
      completion against the evidence and close the epic with the evidence's
      path in the reason, recommending change 4, parking and recovery, as
      the next.

### Part 5: weforge-commons, the record

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, public,
default branch `main`, rig `weforge-commons` (prefix `wc`, checkout
`/var/home/pentaxis93/src/weforge-commons`, worktrees under
`/var/mnt/worktrees/weforge-commons`). Branch `mayor-channel`. Built by the
dispatched path: a convoy of Task 5.1 then Task 5.2, `build-from-convoy`,
`cargo test` at preflight, merged as Babbie. Waits on nothing but this plan's
merge; recommended first. Before the sling:
`artifact_root=docs/superpowers/builds/mayor-channel/`.

#### Task 5.1: ADR 0016 and its index row

Blocks Task 5.2.

**Files:**
- Create: `docs/adr/0016-a-decision-that-needs-the-operator-is-a-proposal-that-passes-by-lazy-consensus.md`
- Modify: `README.md` (the Decisions table: one row above 0015)
- Test: `checks/tests/records.rs`, `checks/tests/readme.rs` (existing)

**Brief:**

Write weforge-commons' ADR 0016 in Nygard's form as the repository's records
use it (`docs/adr/0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md`
is the model): first line `# 16. A decision that needs the operator is a
proposal that passes by lazy consensus`, then `Date: <the UTC day you write
it>`, then the four sections `## Status` (`Accepted`), `## Context`, `##
Decision`, `## Consequences`, in that order and no others.

The decision, from the approved spec of the change `mayor-channel`
(weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`,
`docs/superpowers/specs/2026-11-07-mayor-channel-design.md`, sections "The
lifecycle: lazy consensus" and "What qualifies"), stated as one:

- Every session escalates through the Mayor; the Mayor resolves what it can,
  and for a decision that is the operator's sends one proposal.
- What qualifies, three doors and nothing else: a real trade-off the spec did
  not settle, whose wrong answer is costly to undo (a design direction, a
  merge that changes a public contract, a deploy), and not a choice a spec,
  plan or record already answers or one the Mayor can try and reverse; a
  situation the plan did not foresee that stops a change and that the Mayor
  cannot clear after doing what the documents allow; an act only a hand
  outside the city can do. Not an escalation: an approval of any kind,
  progress, a parked build the Mayor can resume, a gate's question, anything
  a briefing covers.
- A proposal states what the Mayor intends to do, the options with their
  trade-offs, why the default, and the deadline: "unless you object by
  <time>, I proceed".
- The window is 72 hours, which the Mayor may shorten to no less than 24 with
  a reason and never lengthens. Within it the operator may +1 (the Mayor
  proceeds at once), choose another option, −1 with a reason (a veto says why
  and, where it can, what instead) or ask for more time, which moves the
  deadline.
- A reminder at two thirds of the window; silence at the deadline is
  consent, and the Mayor proceeds and records that the proposal passed. Work
  the proposal does not block never waits on it.
- The exception: a proposal that waits on an act only a hand can do never
  passes by silence; its reminder repeats every 72 hours until the hand acts.
- It is never a formal approval and never a rubber stamp.

The Context: the posture of ADR 0015 (sessions are autonomous, the approved
spec is the decision, the Mayor escalates genuine choices and what a hand
must do) left the escalation's lifecycle open; a default that proceeds after
a long wait was the operator's first instinct and their discomfort, since an
absence could return to an unexpected state and a stall was no better; the
alternatives weighed in the change's brainstorm on 2026-11-07, each rejected
as needing more control than the city yet has: one-way and two-way doors,
with no default through a one-way door, and preparing the default up to the
door, the open patch as the waiting room; Apache's lazy consensus, as the
Apache Software Foundation practises it (a proposal passes when no one
objects within 72 hours, and an objection carries its reason), chosen alone
and always on, with its whole lifecycle. Cite ADR 0013 and ADR 0015 by their
file names, and the arc's record in the weforge repository
(`rad:zBHqhkM1cFioJbwsVithywp6wLVx`,
`docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`).

The Consequences: the Mayor's channel carries it (the WeForge pack's
escalation tool, its watchdog and its record, weforge-method's ADR 0021,
named in backticks with its repository); the pack's Mayor fragment states it;
this repository's `CONTRIBUTING.md` points to it, and its rewrite is the
arc's sixth change, the loop in the city; a session never waits for an
approval nobody is there to give; the cost taken is that a decision can pass
while the operator is away for three days, which the floor of 24 hours, the
reminder and the exception bound. Name no model, version or bead ID.

Add the row `| [0016](docs/adr/0016-a-decision-that-needs-the-operator-is-a-proposal-that-passes-by-lazy-consensus.md) | A decision that needs the operator is a proposal that passes by lazy consensus | Accepted |`
to the top of the Decisions table in `README.md`, above 0015.

Verify: from the repository root, `cargo test` passes (`records.rs`: the
numbering without a gap, the `Date:` before `## Status`, the four sections,
the first line `# 16. …`; `readme.rs`: newest first with the status word).

Commit: subject `Record that a decision needing the operator passes by lazy consensus`.

- [ ] **Step 1: write the ADR and the row.**
- [ ] **Step 2: `cargo test`**; expected: pass.
- [ ] **Step 3: commit.**

#### Task 5.2: the sentence in CONTRIBUTING

Blocked on Task 5.1 (the convoy's last).

**Files:**
- Modify: `CONTRIBUTING.md`

**Brief:**

Add one sentence to `CONTRIBUTING.md`, as its own paragraph directly after
the seven moments of "The loop" in "How WeForge is planned" and before
"**Priority is capacity.**": a session that meets a decision it cannot settle
from the spec takes it to the Mayor, and a decision that needs the operator
reaches them as the Mayor's proposal, which passes by lazy consensus, as
[ADR 0016](docs/adr/0016-a-decision-that-needs-the-operator-is-a-proposal-that-passes-by-lazy-consensus.md)
decides. Change nothing else; the document's rewrite is the arc's sixth
change.

Verify: `cargo test` passes (the links test resolves the new link; the
planning test's phrases stand).

Commit: subject `Point CONTRIBUTING at the lazy-consensus record`.

- [ ] **Step 1: add the sentence.**
- [ ] **Step 2: `cargo test`**; expected: pass.
- [ ] **Step 3: commit.**

## What each rig part needs before the sling

| Part | On the rig's `main` before the sling | `artifact_root` the Mayor passes |
| --- | --- | --- |
| 5 weforge-commons | this plan's weforge-commons branch `mayor-channel` merged: `docs/superpowers/builds/mayor-channel/{requirements,implementation-plan,tasks}.md`, status `approved` | `docs/superpowers/builds/mayor-channel/` |
| 1a weforge-method | this plan's weforge-method branch `mayor-channel` merged: the spec's approval, this plan and the three roots | `docs/superpowers/builds/mayor-channel-program/` |
| 1b weforge-method | part 1a merged (already on `main`: the root) | `docs/superpowers/builds/mayor-channel-watchdog/` |
| 1c weforge-method | parts 1b and 5 merged | `docs/superpowers/builds/mayor-channel-senders/` |
| 3 weforge-infra | this plan's weforge-infra branch `mayor-channel` merged: the root; part 2's merged commit filled into Task 3.3's bead | `docs/superpowers/builds/mayor-channel/` |

The sling, for each, is the fragment's form with that root's three paths in
`requirements_path`, `plan_path` and `decomposition_path`,
`interaction_mode=autonomous`, `push=true`, `open_pr=true` and the inherited
`drain_policy=separate`; the convoy holds the part's dispatched tasks in plan
order and not its `by-hand` deploy. Each part's tasks and edges are created
in the rig's scope with the fragment's command forms and their IDs recorded
in that root's `tasks.md`. The three weforge-method parts share the rig and
the slug but not a root, and no edge joins them: the Mayor holds 1b until 1a
closes and 1c until 1b closes, as the fragment's order between parts says,
since a convoy's task blocked from outside its convoy would wait on another
build. Before part 3's sling the Mayor fills part 2's merged commit into Task
3.3's bead (`gc --city <city> bd --rig weforge-infra update <task>
--description …`).

## The beads, before the merge

The planning session creates each rig part and its tasks before the Mayor
merges this plan's branches, so that every root's `tasks.md` names its beads
on `main` when the Mayor slings, as the worker's hands' plan did: in the
rig's scope, with the fragment's command forms, the part an epic labelled
`mayor-channel` and `member:<repository>` at P1 with no parent, each task a
child with `--no-inherit-labels -l mayor-channel -p 1` and its brief from
this plan as its description, Task 3.4 labelled `by-hand` too, and `bd dep
add <later> <earlier>` in each part's plan order. Parts 1a, 1b and 1c are
three epics in weforge-method's scope with no edge between them. The IDs go
into each root's `tasks.md`, committed on that repository's branch before the
push. The city's scope is the Mayor's: parts 2 and 4 and their tasks are
created by the Mayor, as their sections say. At the plan's approval the Mayor
also creates the change's build bead under the epic, as the arc's target
graph has it, which Task 4.5 closes.

## What each part waits on

| Part | Waits on |
| --- | --- |
| 5 | nothing: the plan approved and the branches merged |
| 1a | the same |
| 1b | part 1a merged |
| 1c | parts 1b and 5 merged |
| 2 | part 1c merged |
| 3 | part 2 merged; Task 3.4 on Task 3.3's merge and the full run |
| 4 | Task 3.4 closed and part 5 merged; Tasks 4.2 to 4.5 in order |

## The spec's completion condition, mapped

| Condition | Evidence |
| --- | --- |
| The Mayor's drill passed ("within five minutes" read as within one watchdog run, five to seven minutes, the measured delay recorded) | Task 4.3's close: send, phone, comment, report-mail, close and recovery times |
| The lifecycle's drill passed | Task 4.4's close: send, phone, reminder, pass-mail and close times |
| The watchdog's drill passed | Task 4.2's close: suspend, alert, wake and recovery times |
| `nix flake check` in the pack | the preflight records of parts 1a, 1b and 1c, in their final reports under their roots |
| `gc lint .` and `formulas-win` on the new pin | Task 4.1's close |
| weforge-infra's `tests/run` before its deploy, confirmed with no rollback | Task 3.4's notes (the full run) and close (the deploy) |
| `gc mail inbox human` receives nothing new after part 4 | Task 4.1's Step 1 and Task 4.5's Step 1 |
| Both findings closed with their merges | Task 4.5's Step 3 |
| ADR 0021 and ADR 0016 merged | part 1c's and part 5's final reports and merges |
| The epic closed with the evidence's path | Task 4.5's Step 3 |

Evidence section 3 of the arc's record carries: the parts' table (path, merge,
sling to merge), the three drills with every time and what the phone showed,
the human inbox before and after, what the builds left in the rigs, the
friction, and what was settled; the epic's close names it and each final
report where its build left it, as the arc's convention has it until the
sixth change.

## Left to the builder

Within the spec and the decisions above:

- The programs' module internals, clap definitions, error texts and help
  wording beyond what the briefs fix (Tasks 1a.1 to 1b.3).
- The rendered message's prose under each heading, within the Decisions'
  form (Task 1a.1).
- The tool's and the schema's descriptions, within Task 1a.1's and 1a.5's
  duties.
- The fingerprint's exact placeholder rules beyond the three kinds named
  (Task 1c.1).
- The fragment's and the documents' sentence order and prose (Tasks 1c.2,
  1c.3), the ADRs' prose given their titles, decisions and consequences
  (Tasks 1c.3, 5.1).
- Timeout values within the order's two minutes, should the first runs show
  the store slower than the spike's second (Task 1b.1).

## Left to the Mayor

Points the spec cannot be planned around as written, planned around here:

- **`gc order history` carries no outcome in gc 1.5.1.** The spec has the
  bridge's outcome file make `gc order history bridge` carry each run's
  outcome; the spike showed history listing only each run's bead and time,
  and gc reading a declaration only from a run that exits 0. The plan has the
  bridge declare its failed scopes and exit 0 once it has run every scope
  (Task 1c.1), so that each run's outcome is typed in gc's events
  (`order.skipped` with the scopes) and on the run bead's label, and is read
  there; the bridge exits 1 only when it cannot run. A run's own output then
  stays out of the supervisor's journal, which keeps output only for a failed
  exec; the declaration's scope reasons carry each failure's first line, and
  the third run's mail carries it to the Mayor.
- **The spec names three escalating orders; the city has nine.** The plan
  points all nine at the Mayor in Task 4.1, since the spec's goal and its
  completion ("nothing new from any … order") need it. The bd pack's
  `mol-dog-stale-db` is a formula the dog works from its prompt, which no
  variable reaches: should the dog mail `human`, Task 4.5's inbox check
  shows it, and it is filed as a finding under the change.
- **A close has no author in bd 1.3.2.** The spec has the watchdog tell the
  operator's closes from the Mayor's "by author, as bd records it"; bd
  records an author on comments only. The Mayor marks its own closes with
  `weforge.escalation.closed_by=mayor`, which the fragment says (Tasks 1b.2,
  1c.2).
- **"Within five minutes."** Cooldown orders run a little later than their
  interval (the bridge's ten minutes are 10 to 13 in practice), so a report,
  a reminder or a pass lands within one watchdog run, five to seven minutes.
  The drills record the delays they measure; the spec's five minutes is read
  as one run.
- **"Read from the pinned core pack at build time."** The nix sandbox cannot
  read the city's pack cache, so the outcome's contract is copied into the
  bridge's tests with its source and commit named; a pin bump of the core
  pack re-reads it.
- **gc's MCP projection.** gc 1.5.1 names `<city>/.mcp.json` as its own
  target for projecting packs' MCP servers into the Mayor's session, and
  writes nothing while no pack declares one; the city's hand-written file
  stands on that. ADR 0021 records that a pack declaring `mcp/` servers would
  move the channel into gc's projection.
- **Mail from an order is from `human`.** gc accepts `--from` only for a
  session, so the bridge's and the watchdog's mail to the Mayor reads as from
  `human`, the sender named in the subject, as the cold read's closing mail
  was. Nothing lands in `human`'s inbox by it.
- **Until part 4, the pack's failures still mail `human`.** The city runs the
  pack at `2405152` until Task 4.1, so a parked build of parts 1 to 3 is
  found by the Mayor reading `gc mail inbox human` at each briefing, as the
  fragment it runs under still says.
- **The city's README hook line.** The README's recorded drain-nudge hook
  ends `-- nudge drain --inject`; the running `.gc/settings.json` reads `gc
  hook run --timeout 15s --timeout-exit-code 0` without it. The spec leaves
  the README's two lines as they are; the difference is the arc's seventh
  change's, where the recreation steps are brought up to date.
- **Upstream prompts that mail `human`.** Core's `pool-worker.template.md`
  and `graph-worker.md` prompts tell a blocked worker `gc mail send human -s
  "BLOCKED: …"`, and `superpowers-build`'s gate prompts mail `human`; no
  variable reaches a prompt. The recommended path does not run the gates, and
  a blocked worker is rare, but either would put mail in `human`'s inbox
  after part 4 and fail Task 4.5's check. The plan files it as a finding
  under the change when it happens, and the pack's override of the pool
  worker's prompt, or an upstream contribution prepared under the arc's
  convention, is change 4's to weigh, since it parks the work those prompts
  report.
- **The fragment's artifact root.** The fragment the Mayor slings by says to
  use `docs/superpowers/builds/<slug>/` as `artifact_root`, and to use the
  approved paths where they differ; the three pack parts cannot share one
  root in one rig, so they are `mayor-channel-program`, `-watchdog` and
  `-senders`, which the sling table names.
- **The build bead.** The change's epic holds its brainstorm and plan beads
  and no build bead; the arc's target graph has one, so the Mayor creates it
  at the plan's approval (The beads, before the merge).
- **The worktree at the city.** Part 2's hand and any later hand at the city
  for this slug share the worktree name `weforge-method.mayor-channel`, so the
  Mayor closes part 2's session and removes its worktree at part 2's close;
  part 4 needs none.

## The review's round

A fresh session, given only the spec, the arc's record, the Mayor's fragment,
the worker's hands' plan, this plan and its fifteen build inputs, reviewed
them on 2026-11-07 and answered "approve with changes", with twenty-two
findings: the plan builds the spec whole, its additions are justified, the
inputs' frontmatter, coverage and trace hashes are right, and nothing puts a
ping URL into text. Two of its claims were checked before the round: the
Mayor's inbox held one unread message, its own handoff of 09:30Z, and core's
`pool-worker.template.md` and `graph-worker.md` do say `gc mail send human`.

Taken, and applied above:

- The lifecycle's drill's command lacked the ping file's variable, so it
  could not send: Task 4.4 sets it, and the command's help shows the form.
- The unread-mail clause would have alarmed from the first run on the
  Mayor's own handoff mail: the watchdog ignores mail from `mayor`, the
  fragment has the Mayor mark each handled mail read, and Task 4.1 clears the
  inbox before the pin moves.
- `run_bounded` takes standard input, which the carrier's `curl` needs.
- The watchdog rebuilds a reminder from the proposal's JSON, kept on the bead
  as `weforge.escalation.proposal`, with the bead's current deadline; the
  same key makes a repeated call match on the whole proposal, not its first
  line.
- The bridge's brief: a refused hub push is fingerprinted too, the test
  harness's roots get `.git` directories so that no new `git` call appears,
  and a refused scope's reason in the outcome is named.
- The beads are created and their IDs written into each `tasks.md` before the
  merge (The beads, before the merge).
- Part 1c waits on part 5, whose ADR its fragment and ADR 0021 cite.
- Task 4.1's pull would abort on the untracked `.mcp.json`: the step moves
  it aside and restores the tracked files first.
- The upstream prompts that mail `human`, the fragment's artifact root and
  the missing build bead are recorded under "Left to the Mayor".
- The watchdog's drill checks first that the integration notifies on
  recovery, since the spec requires the phone to receive it.
- "Within five minutes" read as one watchdog run is stated in the completion
  table, with the measured delay recorded.
- A restart no longer alarms: the Mayor's session fails condition 1 only on
  two runs in a row, and the drill's timing says so.
- Task 1a.2 is split into the store (1a.2) and the carrier and the send
  (1a.3), and Task 1b.2 into the reports, delivery and quiet ping (1b.2) and
  the reminders, hold and pass (1b.3); the roots follow.
- The quiet ping is the carrier trait's `clear`, so the watchdog uses the
  carrier only through the trait for proposals; the dead-man's switch stays
  Healthchecks'.
- Smaller: `open_escalations` reads `open`, `in_progress` and `blocked`; the
  fragment forbids reading the ping files; a URL's userinfo is stripped from
  the bridge's fingerprint; the watchdog's run keeps within 100 seconds; Task
  4.5 cleans the rigs before closing the epic; the bead-ID regex is the hand
  test's; the command's stated purpose is the lifecycle's drill; Verify lines
  name `-- --include-ignored`; the header says the briefs name Decisions.

Declined: the watchdog's dedup keys keep the bead's ID (`…:<bead id>:report:
<time>`, `…:<bead id>:passed`). A dedup key is mail metadata that no one
reads as prose, the publish pointers' key already carries the build root's
ID, and the slug with `sent_at` would not be unique for two proposals sent in
the same second; the mail's subject and body hold no ID. Kept as the spec
has it: `active` stands for the spec's "running or idle", since gc 1.5.1's
states are `active`, `suspended`, `asleep`, `creating`, `start-pending` and
`closed`, and an idle Mayor is `active`.

The build inputs' `status: approved` stands, since the Mayor's merge of the
branches is the approval, and their trace hashes were recomputed after this
round's edits.
