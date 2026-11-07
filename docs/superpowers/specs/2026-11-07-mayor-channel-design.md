# The Mayor's channel

Date: 2026-11-07. Status: approved by the operator on 2026-11-07, after an
outside review and one round of changes. Home: weforge-method, the WeForge
pack. Slug: `mayor-channel`. Change 3 of the city upgrade, the arc
`gascity-adoption`, whose record is weforge's
`docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`.

## Intent

The city has no way to reach the operator. Every escalation the pack and
Gas City make is `gc mail send human`, and `human` is an inbox no session
reads: fifteen messages stood unread on 2026-11-06, and when the compute
host's disk filled on 2026-11-05 nobody was told. The operator's words, on
record: no formal approval gates; never hold finished work for a go; the
human enters by attaching to the Mayor's session, or by an escalation for a
real judgement decision, asked declaratively with options and trade-offs,
and reaching them wherever they are.

After this change, agents, formulas, orders and builds write to the Mayor,
never to `human`. The Mayor resolves what it can, which the operator expects
to be nearly everything, and for the rest sends one escalation, a proposal,
that reaches the operator's phone and watch. A proposal passes by lazy
consensus, Apache style: unless the operator objects within 72 hours, the
Mayor proceeds. Two orders that shout are quiet. A watchdog reaches the
operator by the same carrier when the Mayor itself cannot act. The change
completes on a drill: one escalation from the Mayor and one from the
watchdog each reach the operator's device.

The operator's larger intent, recorded so that this change does not
foreclose it: a remote command-and-control system on the phone and watch,
through which the operator stays in the loop, sees the city's state at a
glance and acts, because the more the human can be leveraged remotely, the
higher the city's throughput. That is the arc after this one. This change
builds the Mayor's side of the seam, the tool the Mayor calls and the
structured message it sends, and the first carrier behind it, which the app
replaces.

## Goals

- One escalation reaches the operator's device: the Mayor's proposal,
  structured, with the change's position, the question, the options with
  their trade-offs, the Mayor's default and the deadline.
- Nothing else reaches the operator but the watchdog, and only when the
  Mayor cannot act.
- `human` is retired as a recipient in every document and program of the
  pack, and every escalation of Gas City's own orders lands at the Mayor.
- The lifecycle of a decision that waits on the operator is one rule the
  Mayor applies without a person present: lazy consensus.
- The bridge records each run's outcome and tells the Mayor when it keeps
  failing; the JSONL export's spike alert no longer fires on every build.
- The carrier is replaceable without changing the Mayor's tool, the message,
  the watchdog or the documents.

## Non-goals

- The remote work app, its reply path, its view of the city's state and its
  helper functions: the next arc.
- Any change to the Healthchecks project's notification integration, which
  already reaches the operator's phone.
- Any formal approval. A proposal is not an approval gate; silence passes it.
- Parking a failed build (change 4), the clean close (change 5), the loop's
  documents (change 6). Where their text names `human`, this change retires
  the word; the behaviour is theirs.
- Upstream's other orders and gc's own escalation script, beyond the
  recipient and threshold the city sets in their environment.

## Constraints

- The city as it stands: Gas City 1.5.1, bd 1.3.2, Dolt 2.6.2; three rigs;
  the Mayor on Fable 5.1 in a Claude Code session whose working directory is
  the city root; the WeForge pack imported at `2405152`. gc's session
  settings (`.gc/settings.json`) already set
  `enableAllProjectMcpServers: true`, so a `.mcp.json` tracked at the city
  root loads an MCP server into the Mayor's session with no further step.
- Programs are Rust (weforge-commons ADR 0014), as the pack's five are, built
  and tested under `nix flake check`. The pack's programs reach Babbie
  through pentaxis93-nix-config's pin of weforge-method and weforge-infra's
  pin of pentaxis93-nix-config, deployed to `metal-1`.
- weforge-infra declares Healthchecks checks as `weforge.checks.<name>`
  (schedule, grace) per machine; its `ops` commands reconcile them and
  deliver each check's ping URL as the sops secret `pings/<name>` on that
  machine. Each machine's `weforge-health` timer pings `<machine>-healthy`
  every five minutes while its conditions hold; `babbie-healthy` and
  `compute-1-healthy` already fail at 80% disk. The project's integration
  reaches the operator's Android phone; Android mirrors notifications to a
  Wear OS watch.
- A worker never puts a secret where it becomes text (ADR 0015). The ping
  URLs are secrets: read from files, never printed, never in a bead, a mail,
  a patch or a report.
- Public text names a change by its slug, never by a bead ID. The city's
  scope is public on the forge, so an escalation bead carries no secret.
- The operator enters at this brainstorm and by attaching to the Mayor; the
  spec is approved after an outside review and one round. No step after it
  holds work for a go.

## Approaches

Seven choices were laid out in the brainstorm and settled there.

**The shape.** Three were weighed: an MCP server the Mayor loads, with an
`escalate` tool whose schema enforces the declarative framing, over one Rust
library that also runs as a command for the watchdog and the drill; MCP
alone, with the watchdog sending through the carrier directly from
weforge-infra, which implements the message twice; and a command alone,
with the framing enforced by the Mayor's prompt rather than a schema. The
operator chose the first: one program, two faces. The MCP server is an
interface of the Mayor's own and the seat for its later tools; the command
is for the two callers that are not sessions.

**The carrier.** Healthchecks, which the operator already receives on their
phone (`compute-1-healthy`, Babbie's alerts), against ntfy and a Telegram
bot, both real message carriers with a new service, app and credential to
hold. The operator chose Healthchecks: proven to the device, no new
credential class, the watchdog's hardest case (the Mayor's host down) a
built-in dead-man's switch, and exactly as disposable as a carrier should be
before the app. Its cost is accepted and recorded: alerts are DOWN/UP
transitions of a named check, so the notification's title is the check's
name, the body's rendering depends on the integration, and a second
proposal while one stands must force a transition.

**The lifecycle.** A default-and-proceed rule with a long wait was the
operator's first instinct and their discomfort: an erratic absence could
return to an unexpected state, and a stall was no better. Three resolutions
from the literature were put forward: one-way and two-way doors, with no
default through a one-way door; preparing the default up to the door (the
open patch as the waiting room); and Apache's lazy consensus, opt-in by
standing orders. The operator chose lazy consensus alone, always on, Apache
style, as a live solution with its whole lifecycle, and judged the other two
to need more control than the city yet has.

**The senders.** One mechanism for everything that writes to `human`: the
pack's five senders say `mayor`; Gas City's own escalations, which read
`GC_ESCALATION_RECIPIENT` (default `human`), get `mayor` from the city's
order overrides. The JSONL export's spike alert, which fires when one build
grows a rig's scope 40%, is routed to the Mayor and its threshold raised
to a doubling.

**The watchdog.** Two Healthchecks checks declared in weforge-infra, with the
watchdog as a pack order beside `bridge`, against a systemd user timer in
pentaxis93-nix-config independent of gc's supervisor. The operator chose the
order: the dead-man's switch covers a dead supervisor, and the order keeps
the watchdog in the pack and the city.

**The home and records.** weforge-method, with parts in pentaxis93-nix-config,
weforge-infra, weforge and weforge-commons; a record in the pack's series for
what is the pack's, and an ADR in weforge-commons for the lifecycle, which
binds every session and the operator.

**The drill.** The operator's device is the proof; the lapse of a shortened
deadline proves the whole lifecycle in an hour rather than three days. The
outside review added a floor of 24 hours to the deadline the Mayor's tool
may set, so the one-hour proposal is sent by the command on the operator's
word, and the Mayor's own tool is proved by a proposal the operator answers.

## Design

### The message

An escalation is a proposal. Its fields, which the tool's schema requires
and the command takes as arguments:

- `slug`: the change, and `position`: which part, what stands, what waits.
- `proposal`: what the Mayor intends to do, stated declaratively.
- `options`: two or more, each a label and its trade-off; the proposal is
  one of them.
- `reason`: why the Mayor's default is this option.
- `deadline_hours`: default 72. The Mayor may shorten it, to no less than
  24, with `deadline_reason`, which is required when the default is not
  used; it never lengthens it beyond 72. The tool's schema enforces the
  floor, so the Mayor cannot pass a one-way decision while the operator
  sleeps. The command alone takes `--deadline-minutes` below the floor, for
  the drill, on the operator's word.
- `waits`: true for an act only a hand outside the city can do (restarting
  the host the city runs on, supplying a credential no machine holds, paying
  for something). A proposal that waits has no default to proceed on: it
  has no deadline and never passes by silence, and `options`, `reason` and
  `deadline_hours` are optional for it, so that the Mayor need not invent
  alternatives to a deploy.
- `how_to_answer`: filled in by the program, not the caller: attach to the
  Mayor's session, or close or note the escalation bead from anywhere with
  `gc bd --city <city>`.

The program renders the message once, as text with these headings, for the
bead and for the carrier. The carrier's copy opens with one line that a
phone's or watch's preview shows whole, `[<slug>] <one-line proposal> (by
<deadline UTC> | <N> open)`, with the count of open proposals, and carries
no bead ID; nothing carries a secret.

### The program: `weforge-channel`

One Rust program in the pack, with one library and two faces.

- `weforge-channel serve` speaks MCP over standard input and output and
  offers one tool, `escalate`, whose input schema is the message above and
  whose result is a receipt: the escalation bead's ID (for the Mayor's own
  store operations) and the deadline in UTC. It is the seat for the Mayor's
  later tools; this change adds no other.
- `weforge-channel escalate <fields…>` is the same escalation as a command,
  for the watchdog and the drill. Its pack wrapper is `commands/escalate/`,
  so `gc weforge-method escalate` runs it with `GC_CITY` set, as `hand` is.
  Nothing else runs it: a hand sends nothing to the operator, as its prompt
  already says.

Sending does three things, in this order, and reports the first that fails:

1. **The bead.** Finds or creates the escalation in the city's scope. An
   open bead labelled `escalation` with the same slug and proposal is the
   same escalation and is reused, so that a tool call repeated after a
   failure makes no second proposal. Otherwise it creates one: type task,
   title `Proposal: <slug>: <first line of the proposal>`, labels
   `escalation` and the slug, priority that of the change's epic, the
   rendered message as its description, and metadata
   `weforge.escalation.sent_at`, `weforge.escalation.waits`, and, unless it
   waits, `weforge.escalation.deadline` and `weforge.escalation.remind_at`
   (UTC; the reminder at two thirds of the window, 48 hours for the default).
2. **The carrier.** Always pings the `mayor-escalation` check success, waits
   at least a second, and pings it `/fail` with the rendered message as the
   body, so that every proposal is a DOWN transition and alerts, whatever
   the check's state was, which the program cannot read. Healthchecks'
   integration delivers the alert to the operator's phone; the UP that
   precedes it is the carrier's cost, and whether the integration shows it
   is the operator's setting.
3. **The record.** Sets `weforge.escalation.pinged_at` on the bead and
   prints the receipt: the bead's ID, the deadline, and the delivery,
   `delivered` or `queued`. A ping that fails after the bead exists is
   `queued`, not an error: the proposal is recorded, and the watchdog
   delivers it within five minutes. The ping URL is read from the file named
   by `WEFORGE_CHANNEL_ESCALATION_PING` and never printed.

The carrier is a module behind one interface, `send(message) -> Result`, and
the only module that knows Healthchecks. The app, when it comes, is another
module or the same check's consumer; the tool, the message, the bead and the
documents do not change.

The Mayor's session loads the server through `.mcp.json` at the city root,
tracked in weforge, naming `weforge-channel serve` and the ping file's path
in its environment. The path is not a secret; the file's contents are.

### The lifecycle: lazy consensus

The rule, which the Mayor's fragment states and weforge-commons records:

1. **Proposal.** When the Mayor meets a decision that is the operator's (the
   rule below), it sends a proposal through `escalate`: "I intend to do X
   for `<slug>`, because …; the alternatives were …; unless you object by
   `<time UTC>`, I proceed." The bead is the proposal's record; every
   briefing lists open proposals first.
2. **The window.** Within 72 hours the operator may +1 (the Mayor proceeds
   at once), choose another option, −1 with a reason (a veto must say why
   and, where it can, what instead), or ask for more time, which moves the
   deadline. The operator answers by attaching to the Mayor, or from
   anywhere by closing the bead with the answer as its reason or by adding a
   comment to it. The watchdog reports every close or comment on an
   escalation bead to the Mayor within five minutes, by mail with
   `--notify`; the Mayor acts on it and records
   `weforge.escalation.acknowledged_at`, moving the deadline and the
   reminder when more time was asked. While a comment stands newer than the
   acknowledgement, the reminder and the pass are held.
3. **Reminder.** At `remind_at` unanswered, the watchdog sends one reminder
   through the same carrier ("`<hours>` left on `<slug>`") and records it on
   the bead (`weforge.escalation.reminded_at`); a moved deadline recomputes
   `remind_at` and clears it.
4. **Silence is consent.** At the deadline the watchdog mails the Mayor, with
   `--notify`, that the proposal passed; the Mayor proceeds with it and
   closes the bead with reason `Passed by lazy consensus at <time>`, naming
   it in the next briefing. Work the proposal did not block was never
   waiting: the Mayor works every part, change and maintenance bead the open
   question does not block.
5. **The exception.** A proposal that waits (an act only a hand can do) never
   passes by silence: the watchdog repeats the reminder every 72 hours and
   the bead stays open until the hand acts and closes it.

### What qualifies

Three doors, and nothing else:

1. A real trade-off the spec did not settle, whose wrong answer is costly to
   undo: a design direction, a merge that changes a public contract, a
   deploy. Not a choice the spec, the plan, a record or the arc's brief
   already answers, and not one the Mayor can try and reverse.
2. A situation the plan did not foresee that stops a change and that the
   Mayor cannot clear itself, after it has done what the documents allow.
3. An act only a hand outside the city can do.

Not an escalation: an approval of any kind, progress, a parked build the
Mayor can resume, a gate's question (the Mayor answers it under the spec),
anything a briefing covers.

### The Mayor's standing instructions

The fragment `template-fragments/weforge-method-mayor.template.md` is
rewritten so that it says, in place of "brief the operator by mail to
`human`":

- **The briefing** is given on attach and on every start, not mailed. It
  opens with a **position header**: the arc, the change in the slot, its
  phase, what runs, what waits on whom, and the open proposals first.
- **Escalation** is the `escalate` tool, used only for the three doors,
  always as a proposal with options, trade-offs, the default and the
  deadline, under the lifecycle above. It is never a rubber stamp.
- **Mail is rare and visible**: the Mayor sends mail only to a session that
  must act, with `--notify`, names each in the briefing, and never to
  `human`. Mail to the Mayor from agents, orders and builds is read on every
  turn; a parked or failed workflow is resolved or becomes a proposal.
- The sling, the stores and the parts are as the fragment says today; the
  two mentions of waiting for the operator's word (an unregistered
  repository, missing build inputs) become a proposal where a choice exists
  and a briefing line where it does not.

The Mayor's prompt in weforge takes the new fragment; its own text changes
only where it says `human`.

### Everything writes to the Mayor

The pack's five senders (`wf-wxt`) become `mayor`, each with `--notify`, their
dedup keys kept: `assets/workflows/publish/merge.md`'s refusal mail,
`assets/workflows/build-base/publish.md`'s and
`build-from-review-base/publish.md`'s failure mail, `src/bridge.rs`'s refusal
mail, and the fragment. The hand's prompt already sends nothing to `human`;
its text stays. `docs/delivery.md` and the README say the Mayor, not the
operator, is told.

Gas City's own escalations go to the Mayor by the city's `[[orders.overrides]]`
env entries, one per order that escalates: `jsonl-export` (through core's
`escalate.sh`), `notify-on-human-gate-creation` and `renudge-stale-human-gates`
(a gate with no assignee), each with `GC_ESCALATION_RECIPIENT = "mayor"`.
`jsonl-export` also gets `GC_JSONL_SPIKE_THRESHOLD = "100"`: a scope must
double between two runs, above the floor of 100 records, to alert, which no
build of ours does and a runaway still would.

### The bridge's outcome

`weforge-bridge` (`wf-6h9`) writes `GC_ORDER_OUTCOME_FILE` on every run, in
the form core's `order_outcome.sh` writes (read from the pinned core pack
at build time and pinned by a test), so `gc order history bridge` carries
each run's outcome. An error that is not a refusal still fails the scope and
prints to standard error; the bridge keeps the error's fingerprint per scope
in its record (`weforge/bridge.json` beside the published commit): the
program, its exit status and the first line of its output with timestamps,
process IDs and temporary paths removed, so that the same failure reads the
same on every run. When the same fingerprint has failed the same scope on
three consecutive runs it mails the Mayor once, with the dedup key
`weforge-bridge:<scope>:error:<fingerprint>`, as a refusal is mailed today.
A run that succeeds clears the scope's error.

### The watchdog

Two checks are declared on the Babbie guest in weforge-infra, beside
`babbie-healthy`, and their ping URLs are delivered as sops secrets owned by
the operator's user, so that the Mayor's session and the watchdog order can
read them:

- `mayor-escalation`: the carrier, schedule `*:0/5`, grace 600. The
  watchdog pings it success on every run while no escalation bead is open,
  which keeps it up and quiet between proposals, and never while one is
  open: the program's `/fail` has put it down, and a check that is down
  does not alert again for missed pings until it is up. The program pings
  it success then `/fail` with each proposal and the watchdog with each
  reminder.
- `city-healthy`: the dead-man's switch, schedule `*:0/5`, grace 600.

`weforge-watchdog` is a pack order, `orders/watchdog.toml`, cooldown five
minutes, timeout two minutes, `exec = 'weforge-watchdog'`, at city scope with
`no_work_gate`. The city's override gives it the two ping files' paths in
`WEFORGE_WATCHDOG_CITY_PING` and `WEFORGE_CHANNEL_ESCALATION_PING`. Each run
it checks, in order, and pings `city-healthy` success when all hold or
`/fail` with the first that does not as the body:

1. The Mayor's session is running and not stuck: `gc --city <city> session
   list --json` lists an agent `mayor` whose state is running or idle, no
   mail to `mayor` is unread past 60 minutes, and no proposal the watchdog
   mailed as passed is still open past 60 minutes. A session whose process
   lives while it answers nothing fails this condition.
2. The city's store answers: `gc bd --city <city> list -n 1` returns within
   60 seconds.
3. Every escalation bead is attended. This is where the lifecycle's clock
   runs. For each bead labelled `escalation`, open or closed since the
   watchdog's last run (its watermark in `GC_PACK_STATE_DIR`): a close or a
   comment newer than what it last reported is mailed to the Mayor with
   `--notify`, once; an open bead without `pinged_at` is pinged to the
   carrier and marked; an open bead past `remind_at` with no comment newer
   than its acknowledgement gets the reminder once (success then `/fail`
   on `mayor-escalation`, and `reminded_at`); an open bead past its deadline
   with no such comment gets the pass mailed to the Mayor with `--notify`,
   once (`weforge.escalation.passed_mailed_at`); a proposal that waits gets
   the reminder every 72 hours. A bead it has handled is not a failure of
   this condition; a bead it cannot read or write is.
4. The bridge's last outcome is fresh: the bridge's outcome record is not
   older than 30 minutes while the bridge order is enabled.

The watchdog is the one thing besides the Mayor that uses the carrier, and
only for these conditions. If Babbie, the supervisor or the watchdog is
down, nothing pings and Healthchecks alerts after the grace: the case no
watchdog on Babbie could report is covered by silence.

Disk is already watched: `babbie-healthy` fails at 80% on `/var`, the store
overlay and the local volume, and `compute-1-healthy` at 80% on its root,
both reaching the operator's phone. This change adds Babbie's two shares,
`/var/mnt/worktrees` and `/var/mnt/scratch`, to `babbie-healthy` at the same
80%. No threshold changes.

### The parts, per repository

In order; 1 and 2 before 3, all before 4; 5 may go first or last.

1. **weforge-method** (the pack, this home). `weforge-channel` with its MCP
   server and command, `commands/escalate/`, `weforge-watchdog` and
   `orders/watchdog.toml`, the bridge's outcome file and persistent-error
   mail, the five senders turned to `mayor`, the fragment rewritten, the
   documents (`README.md`, `docs/delivery.md`, the roadmap) and ADR 0021 in
   the pack's series: *the Mayor's interface is an MCP server in the pack,
   and Healthchecks is its first carrier*. Tests under `nix flake check`:
   the message's rendering, the schema, the bead's shape, the carrier's
   up-then-fail, the watchdog's four conditions against stubs, the bridge's
   outcome file and the third-run mail, and the prompt tests moved from
   `human` to `mayor`.
2. **pentaxis93-nix-config.** The weforge-method input bumped to the merged
   commit, so that Babbie carries `weforge-channel` and `weforge-watchdog`.
3. **weforge-infra.** The two checks on the Babbie guest with their secrets
   owned by the operator's user; the two shares in `babbie-healthy`; the
   input bump to pentaxis93-nix-config; the checks table in
   `docs/operations.md` and a watchdog paragraph under Babbie. Then the full
   `tests/run` on the merged commit and the deploy to `metal-1` from a
   workstation, since it restarts Babbie, as a task of the part. This deploy
   is the bootstrap: it installs the very program and secrets the Mayor
   would escalate with, so it is not escalated. The Mayor names it in its
   briefing, the hand runs it on the operator's word, as workers-hands'
   deploy was run, and closes the task; the first live escalation is the
   drill in part 4.
4. **weforge** (the city). The pin moved to the merged pack with `gc lint .`
   and `formulas-win` passing; `.mcp.json` at the root; the order overrides
   (the three recipients, the spike threshold, the watchdog's two paths); the
   Mayor's prompt taking the new fragment; the README's two filtered-hook
   lines left as they are; then the drill and the evidence section 3.
5. **weforge-commons.** ADR 0016, *A decision that needs the operator is a
   proposal that passes by lazy consensus*: the three doors, the lifecycle,
   the 72-hour window, the reminder, the exception, and that every session
   escalates through the Mayor. CONTRIBUTING.md gains one sentence pointing
   to it; its rewrite is change 6's.

The findings under `mayor-channel`: both taken under the change's epic at
P1, `wf-wxt` by part 1's senders and fragment, `wf-6h9` by part 1's bridge.
Nothing is relabelled or rejected.

### Error handling

- A send whose bead is created but whose ping fails returns a receipt
  marked `queued` and keeps the bead: the proposal exists and the Mayor's
  briefing shows it; the watchdog's next run, seeing an open bead without
  `pinged_at`, pings the carrier for it and sets it. A repeated call for the
  same slug and proposal reuses the open bead. A ping that succeeds but
  whose receipt cannot be printed is still sent.
- A ping file missing or empty fails the send with that reason, naming the
  path and nothing of its contents.
- The watchdog never raises an error of its own to the operator: a condition
  it cannot evaluate is reported as that condition failed, in the `/fail`
  body.
- The bridge's outcome file is written last, after the scopes run, so an
  interrupted run leaves no outcome rather than a false one.

### Testing

`nix flake check` runs the pack's suite with bd and Dolt: the escalation
bead against a real store, the carrier against a stub HTTP endpoint that
records the sequence of pings, the MCP server's `initialize`, `tools/list` and
`tools/call` against the schema, the watchdog's conditions against a stub
`gc` and store, and the bridge's outcome and third-run mail against the
existing strict stubs. weforge-infra's `tests/run` covers the declarations
(`declares-own-healthy` and the fixture Babbie). The city's `gc lint .` and
`formulas-win` run at the pin move. The drill is the live test.

## Completion

The change is complete when:

- **The Mayor's drill passed.** The Mayor sent a proposal through `escalate`
  about something real but small, at the default deadline; the operator's
  phone received it; the operator answered +1 by a comment on the bead from
  a workstation; the watchdog reported the comment to the Mayor within five
  minutes; the Mayor proceeded and closed the bead; and `mayor-escalation`
  went up on the next watchdog run.
- **The lifecycle's drill passed.** On the operator's word, a proposal was
  sent by the command with `--deadline-minutes 60`; the phone received it;
  at 40 minutes the reminder reached the phone; the operator let it lapse;
  at the deadline the watchdog mailed the Mayor, and the Mayor closed the
  bead `Passed by lazy consensus at <time>`. Send, receipt, reminder and
  close times, and what the device showed, for both drills, are in
  weforge's evidence section 3.
- **The watchdog's drill passed.** With the Mayor's session stopped on the
  operator's word, the next watchdog run pinged `city-healthy` `/fail` naming
  the session; the operator's phone received it; the session was started
  again, the next run pinged success, and the phone received the recovery.
- The checks pass: `nix flake check` in the pack; `gc lint .` and
  `formulas-win` on the new pin; weforge-infra's `tests/run` before its
  deploy, which confirmed with no rollback.
- `gc mail inbox human` receives nothing new from any build, order or session
  after part 4 lands, checked by the Mayor at the close; change 4's drill
  re-checks it.
- Both findings are closed with their merges in the reasons; ADR 0021 and
  ADR 0016 are merged; the epic is closed with the evidence's path in the
  reason.

## Left to the builder

- The MCP implementation: the official Rust SDK or a hand-written JSON-RPC
  over standard input and output for the three methods used; chosen in the
  plan by the dependency rule (the complete work it removes).
- How the program pings: `curl` spawned as the pack's programs spawn `bd` and
  `git`, or an HTTP crate; the stub endpoint the tests use.
- The exact form of core's outcome file, read from the pinned core pack.
- The bead's priority when the slug names no epic (a proposal about the city
  itself): P1.
- The watchdog's reading of the Mayor's session state from `gc session list
  --json` on gc 1.5.1, and the timeout values' tuning.
- The secrets' ownership in sops-nix (`owner` on the two `pings/` secrets),
  and the exact paths the city's override names.
- The small real proposal the Mayor's drill is about.
- The watchdog's watermark and how it tells the operator's comments and
  closes from its own and the Mayor's writes (by author, as bd records it).

## Inputs

- weforge `docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`:
  change 3, the arc in the store, the conventions, anti-goals and
  constraints; `docs/evidence/2026-11-gascity-adoption.md` sections 1 and 2.
- weforge-commons ADR 0015 (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`,
  `docs/adr/0015-weforge-s-sessions-are-autonomous-and-the-mayor-is-their-executive.md`)
  and `CONTRIBUTING.md`.
- weforge `docs/evidence/2026-11-cold-read.md` and the findings `wf-wxt` and
  `wf-6h9` (store IDs, for the store alone); `docs/evidence/2026-11-gascity-pilot.md`,
  the rows Mail to `human`, City orders, Compute pool, Bridge, Refusal mail,
  `superpowers-build` (gates) and Setup.
- This repository: `assets/workflows/publish/merge.md`,
  `assets/workflows/build-base/publish.md`,
  `assets/workflows/build-from-review-base/publish.md`, `src/bridge.rs`,
  `orders/bridge.toml`, `template-fragments/weforge-method-mayor.template.md`,
  `agents/hand/`, `commands/hand/`.
- weforge `city.toml`, `gc order list`, and gc's core pack at the city's pin:
  `orders/jsonl-export.toml`, `assets/scripts/jsonl-export.sh`,
  `assets/scripts/escalate.sh`, `orders/notify-on-human-gate-creation.toml`,
  `orders/renudge-stale-human-gates.toml`; `gc mail send --help`.
- weforge-infra `machines.toml`, `README.md`, `docs/operations.md` (Deploy
  and roll back, The compute pool, Babbie, Backups and the custodian's day,
  Checks and updates), `docs/recovery.md`, `docs/prerequisites.md` (Tailnet
  and Healthchecks), `os/mixin/health-ping.nix`, `os/guest/babbie/default.nix`,
  `ops/src/healthchecks.rs`.
- The operator's words of 6 November 2026 and of this brainstorm.
- Apache's lazy consensus, as practised by the Apache Software Foundation:
  a proposal passes when no one objects within 72 hours, and an objection
  carries its reason.
