# harness-adapter in its small form: implementation plan

Date: 2026-12-11, planned again on 2026-12-23. Slug: `harness-adapter`. Home:
weforge-method, with parts in the city's repository.

**Scope:** the small form. Parts 2, 4, 7, 8 and 9 (the commons record, `prove`,
the Claude Code and Codex adapters, the doctor check, the record of what ran)
wait for the operator's word on their principles 1 to 3 and 5; nothing here
waits for them. Their tasks are in this file at commit `34ecf013`, and are
planned again if wanted, since they rested on an interface this form does not
build.

**Spec:** `docs/superpowers/specs/2026-12-11-harness-adapter-design.md`
(weforge-method), its section "Revision of 2026-12-23: the small form", which
holds over the rest of the spec.

> **For agentic workers:** parts 1 and 6 are rig parts built by the dispatched
> path (`superpowers-build-from-convoy` over one convoy each, slung by the
> Mayor) from the inputs `gc weforge-method derive` makes from this plan. Part
> 5 is a weforge-method part worked by a hand in a scratch city. Parts 3 and 10
> are in the city's repository, which `derive` does not reach: a hand or the
> Mayor.

**Goal:** a city role is moved to Antigravity by one line of the city's
settings, does its work there with mail into its turns, its skills, the alert,
a capacity meter and a route, and is moved back.

## The order

Part 5 first, the wake, on which the rest leans; then parts 6 and 1, the hand
and the table that says what part 5 proved; part 3 at any time before the
proof; part 10 as each part merges. The Mayor sets these among the city's work.

## Global Constraints

Every brief sends its worker here; these bind every task.

- **The live city is untouched by a dispatched task.** No test, step or check
  runs `gc`, `bd`, `agy`, `claude` or `codex` against the city on Babbie or its
  stores, or edits its files or a harness's saved settings on the host. Tests
  use the test double and temporary directories. Parts 3, 5 and 10 say what of
  the city they touch.
- **A run in agy has a budget** stated from Gemini's meter first, on the part's
  bead, and stops when the meter shows it spent. None starts during a crafting
  circle. The operator's Antigravity sign-in is placed in no guest.
- **What is there stays as it was.** Claude Code's and Codex's routes, hands,
  card and meter lines do not change, and a city that names no Antigravity
  model is read as before. A user with no Gemini account sees nothing fail and
  nothing nag. The tests that ran before a task pass unchanged.
- **Everything the city runs in Antigravity names its model,** and no start
  writes `--effort` beside a model whose name carries one: a bad start can
  silently take agy's saved default. A proof reads the model that ran from the
  run's own transcript, never from the request.
- **Public text** names the change by its slug and never by a store ID, names
  no path of the operator's home, and holds no prompt, answer or thought from a
  harness's record, no credential, and nothing of the operator's own record.
- **No test freezes approved text.** A new or changed test is seen failing
  before its code changes. Text is written with the pack's documentation skill,
  each rule with its reason, with no em-dashes.
- On Babbie `cargo` is the compute pool's client. Each task ends with its named
  tests passing; a part's last task runs `cargo clippy --all-targets -- -D
  warnings`, `cargo fmt --check` and `nix flake check`, in the way the host's
  rules for heavy runs give on the day.
- A Gas City patch is developed in the checkout `nix/gascity-series.sh` makes,
  never by editing its file. Nothing is filed upstream by these tasks.

## Parts

### Part 5: weforge-method, an idle Antigravity session is woken and holds a declared tool

Repository weforge-method, rig `weforge-method`. Worked by a hand the Mayor
charges, in a scratch city under `/var/mnt/scratch/harness-adapter/wake/`, since
it diagnoses Gas City, patches it and runs live agy sessions. The live city is
not touched. The part lands as one proposal. Where the wake cannot be made, the
hand writes the finding on the part's bead and mails the Mayor; no watch or
other workaround lands in its place.

**Waits on:** nothing
**Weight:** complex

**Requirements**

1. The cause why an idle Antigravity session is not woken is established in a
   scratch city, with its evidence.
2. A nudge opens a turn in an idle Antigravity session, by a patch of the
   pack's Gas City series with a test of its own.
3. A session on Antigravity whose agent holds the `weforge-channel` tool server
   can call its tool.

#### Task 5.1: why an idle Antigravity session is not woken

**Covers:** 1

**Brief:**

Read first the Global Constraints of
`docs/superpowers/plans/2026-12-11-harness-adapter.md`, as planned again on
2026-12-23 (on the branch `harness-adapter-small` until it merges).

Make a scratch city by `gc init`, with its own `GC_HOME` and supervisor beside
the live one (see `docs/delivery.md`, "Moving what the factory is built from"),
on the pack's delivered `gc`, with the `antigravity` provider as the live city
declares it and one agent on it that names its model. Read the meter and state
the part's budget on its bead.

Start a session and let it finish its turn and go idle. Send a nudge, and in a
second idle spell a mail with `--notify`, so that each cause shows by itself,
and watch whether a turn opens. Read what the nudge dispatcher
and the execution backstop decided, in Gas City's logs and event log, and name
the cause in its source (`nix/gascity-series.sh checkout <dir>`). Leads, from
`/var/mnt/scratch/harness-adapter/surveys/gascity-provider-layer.md` and
`gascity-claims-telemetry-launch.md`: the dispatcher's quiescence wait, the
unverified submit for this harness, and the backstop's need of the session's
last activity. Use the systematic-debugging skill. Write no patch yet.

Verify: the part's bead names the cause, with the log lines that show it, and
holds the scratch city's setup and the reproduction as commands, which the
later tasks and the proof repeat.

#### Task 5.2: the patch that wakes it

The patch for the upstream-main build is in the
[archived Gas City trial](../../adr/0036-the-pack-carries-a-pinned-gas-city-main-line-beside-the-release-line-the-city-runs.md).

**Covers:** 2

**Files:**
- Create: `nix/gascity-antigravity-wake.patch`, `docs/upstream/gascity-antigravity-wake.md`
- Modify: `nix/gascity-series.txt`, `nix/gascity.nix`, `docs/upstream/departures.md`, `docs/upstream/README.md`, `skills/harnesses/agy.md`

**Brief:**

Read first the Global Constraints of
`docs/superpowers/plans/2026-12-11-harness-adapter.md`, as planned again on
2026-12-23 (on the branch `harness-adapter-small` until it merges).

From the cause the part's bead names, write the smallest patch that opens a
turn in an idle Antigravity session on a nudge, with a Go test beside the code
it changes, and name that test in `nix/gascity.nix`'s check phase, which runs
only what it names. Add the patch to the series, build the pack's `gc` with it, and run Gas
City's suite against its baseline (`nix/gascity-series.sh test <dir>`), as the
host's rules for heavy runs give on the day. Put the build in the scratch city
only and wake an idle session twice by a nudge. Prepare the upstream filing in
`docs/upstream/gascity-antigravity-wake.md`, unfiled, and the departure's line
with what retires it. Bring `skills/harnesses/agy.md`, "Under gc", to what now
happens.

Verify: the nudge opens a turn twice on the patched build; the series builds
and its baseline holds; `cargo test --test upstream --test links` passes.

#### Task 5.3: the alert's tool on Antigravity

**Covers:** 3

**Files:**
- Modify: `skills/harnesses/agy.md`; and only where configuration does not serve, create `nix/gascity-antigravity-tools.patch` and `docs/upstream/gascity-antigravity-tools.md` and modify the series files and `docs/upstream/departures.md`

**Brief:**

Read first the Global Constraints of
`docs/superpowers/plans/2026-12-11-harness-adapter.md`, as planned again on
2026-12-23 (on the branch `harness-adapter-small` until it merges).

Gas City projects an agent's tool servers for other harnesses
(`internal/materialize/mcp_project.go`) and not for agy, which takes a tool
server from a plugin in the session's directory (its own help and its
`agy-customizations` skill give the form). Try configuration first: the
agent's `overlay_dir`, whose files Gas City copies into the session's
directory, holding that plugin for the server
`agents/mayor/mcp/weforge-channel.toml` names. The channel is set to a test
target, never the operator's. agy starts a workspace's plugin servers only at
its first message, so a first turn lacks the tool: try on the second turn
before deciding the overlay does not serve. Only where it does not serve, add a series patch that writes the plugin from the agent's declared
tool servers, with a Go test, listed, built and checked as Task 5.2 says.

Record in `skills/harnesses/agy.md` which way served, on which agy version and
how to repeat it, and on the part's bead the setup the delivered build's ring
will repeat.

Verify: the session in the scratch city calls the tool and the test target
records it. `nix flake check` passes on the part's branch.

### Part 6: weforge-method, the Antigravity hand

Repository weforge-method, rig `weforge-method`. Built by the dispatched path:
one convoy over Tasks 6.1 and 6.2. It mirrors the Codex hand, which `main` has.

**Waits on:** Part 5 merged

**Requirements**

1. The pack declares a hand on Antigravity, started through `weforge-launch` on
   the model its kind resolves to, with no flag of another harness and no
   effort beside a model that carries one; without its policy record it is not
   started.
2. A hand that works alone, of a kind whose provider is `antigravity`, starts
   there. A charge with a person stays on Claude, and a hand keeps its provider
   for its life. Claude and Codex hands are as before.

#### Task 6.1: the hand's agent, provider and launcher

**Covers:** 1

**Files:**
- Create: `agents/hand-antigravity/agent.toml`, `agents/hand-antigravity/prompt.template.md`
- Modify: `pack.toml`, `src/policy/mod.rs`, `src/policy/fragment.rs`, `src/policy/audit.rs`, `src/launch.rs`, `tests/launch.rs`, `tests/pack.rs`, `tests/policy_launch.rs`

**Brief:**

Read first the Global Constraints of
`docs/superpowers/plans/2026-12-11-harness-adapter.md`, as planned again on
2026-12-23 (on the branch `harness-adapter-small` until it merges).

Make `agents/hand-antigravity/` as `agents/hand-codex/` is made, with the same
prompt, taking the builtin `antigravity` provider's own way of passing a
prompt. `pack.toml` gains `[providers.hand-antigravity]` as
`[providers.hand-codex]` stands: `base = "antigravity"`, so that the city's
own provider settings reach it, `command = "weforge-launch"`, `args = ["agy"]`,
`path_check = "agy"`, and a resume through the launcher in the form the builtin
resumes a conversation.

In `src/policy/`, the new template is a hand template (`is_hand_template`),
its base is `antigravity` (`hand_base`), `fragment.rs` writes its provider by
its own name, and `audit.rs` maps that name back. In `src/launch.rs` the
program `agy` becomes the provider `antigravity` before `hands::for_launch`,
which compares the record's provider with it letter for letter. For `agy`,
`with_policy`, which today passes other programs' arguments unchanged, sets
`--model`, and where the model carries its effort drops any `--effort` and its
value that Gas City passed, else sets it. As a Codex hand, an Antigravity hand
with no policy record is not started.

Tests: fresh and resumed arguments of an Antigravity hand carry its model, no
flag of another harness and no effort beside the model's own; one with no
record is refused; Claude's and Codex's cases are unchanged; the fragment of a
table with no Antigravity model has no entry for the new hand.

Verify: `cargo test --test launch --test pack --test policy_launch`. In a
temporary city with no Antigravity model and no `agy` on the `PATH`, `gc config
show` and `gc doctor` say nothing of `agy`; `path_check` is looked up once a
template resolves, so where they complain, drop it and say why.

#### Task 6.2: the hand command starts it

**Covers:** 2

**Files:**
- Modify: `src/hand.rs`, `commands/hand/help.md`, `tests/hand_command.rs`

**Brief:**

Read first the Global Constraints of
`docs/superpowers/plans/2026-12-11-harness-adapter.md`, as planned again on
2026-12-23 (on the branch `harness-adapter-small` until it merges).

`src/hand.rs` refuses a kind that resolves to a provider other than `claude`
or `codex` as having no hand template. Take `antigravity` too, and start its
hand on `weforge-method.hand-antigravity`, as a Codex hand is started on its
template. The choice between the table's provider and Claude by `Works:` does
not change. The guard that refuses to attach an open Codex hand whose charge
now says `Works: with a person` takes an open Antigravity hand too, for the
same reason. The hand's help says so.

Tests in `tests/hand_command.rs`: a hand working alone, of a kind whose
provider is `antigravity`, starts on its template and is recorded on that
provider; a charge with a person stays on Claude; an open Antigravity hand
whose charge comes to name a person is refused; a provider with no template is
still refused by name.

Verify: `cargo test --test hand_command --test hand`.

### Part 1: weforge-method, agy's command name, the seat table and the print run that leaves the list

Repository weforge-method, rig `weforge-method`. Built by the dispatched path:
one convoy over Tasks 1.1 and 1.2.

**Waits on:** Part 5 merged
**Weight:** routine

**Requirements**

1. Where `city.toml` names no command for Antigravity, its version is read by
   running `agy`.
2. The harnesses skill says, for each seat and harness, what is shown to work
   or what is missing, on which version and how to check it again.
3. A print run of the city's in Antigravity is taken out of the operator's list
   of conversations once its record is read; its files stay.

#### Task 1.1: read Antigravity's version from agy

**Covers:** 1

**Files:**
- Modify: `src/capacity/harness.rs`, `tests/capacity_harness.rs`

**Brief:**

Read first the Global Constraints of
`docs/superpowers/plans/2026-12-11-harness-adapter.md`, as planned again on
2026-12-23 (on the branch `harness-adapter-small` until it merges).

`capacity::harness::command` takes the provider's `command` from `city.toml`,
else the name after `builtin:` in its `base`, else the provider's own name, so
Antigravity's version is read by running `antigravity`, a program that does not
exist: the program is `agy`. Where the name comes from the base or from the
provider's name and is `antigravity`, give `agy`. A command `city.toml` names
is kept. A table with no Antigravity model stays quiet where `agy` is absent,
and a configured route whose harness cannot be read still warns; test both.

Verify: `cargo test --test capacity_harness --test capacity_route`.

#### Task 1.2: the seat table, and a print run leaves the list

**Covers:** 2, 3

**Files:**
- Modify: `skills/harnesses/SKILL.md`, `skills/harnesses/agy.md`

**Brief:**

Read first the Global Constraints of
`docs/superpowers/plans/2026-12-11-harness-adapter.md`, as planned again on
2026-12-23 (on the branch `harness-adapter-small` until it merges).

In `skills/harnesses/SKILL.md`, a short table: the seats review, critique,
build, hand and standing session, against Claude Code, Codex and Antigravity.
A cell says served or what is missing, with the harness's version and how to
check it again; a cell nobody has shown says so. Read what part 5 proved from
its patch and `agy.md`, and state the wake and the channel's tool as it left
them. For Antigravity, too: review and critique run on the city's route, and
reviewers there have been reported to sit idle holding a step; a standing
session lacks Gas City's context advisory; and a build moved there before the
wake is in the delivered build is not refused, so it is the Mayor's own
measure.

In `skills/harnesses/agy.md`, beside the command that reads each step's model
from a transcript: once a print run of the city's has had its models read, take
it out of the operator's list, `agy conversations clean --yes --dry-run "$ID"`
listing exactly that id and then `agy conversations clean --yes "$ID"`, because
the operator decided their list stays their own. `brain/<id>/` stays, so the
record can still be read and cited by its path (checked 2026-12-21); a run to
be resumed is cleaned after its last turn. "Conversations" says to keep a
conversation a record cites: for a city's print run that no longer holds, since
the record cites `brain/<id>/`. A session stays in the list for now.

Verify: `cargo test --test skills --test links`; `nix flake check`.

### Part 3: weforge, Antigravity's effort option

Repository weforge, the city's. A hand; the Mayor reloads. One task.

**Waits on:** nothing

#### Task 3.1: the effort option that writes no flag (a hand)

**Brief:**

Read first the Global Constraints of
`docs/superpowers/plans/2026-12-11-harness-adapter.md`, as planned again on
2026-12-23 (on the branch `harness-adapter-small` until it merges).

Under the city's `[providers.antigravity]` in `city.toml`, keeping what is
there, add `options_schema_merge = "by_key"` and an `effort` option whose
choices write no flag, so that an override naming an effort adds none and is
not dropped whole as unknown:

```toml
[[providers.antigravity.options_schema]]
key = "effort"
label = "Effort"
type = "select"
choices = [
  { value = "low", label = "Low", flag_args = [] },
  { value = "medium", label = "Medium", flag_args = [] },
  { value = "high", label = "High", flag_args = [] },
  { value = "xhigh", label = "XHigh", flag_args = [] },
  { value = "max", label = "Max", flag_args = [] },
]
```

Verify on a copy of the city's files, never a live session: `gc config show`
has the option, and an Antigravity start with an effort override holds no
`--effort`. The change then lands the city's usual way.

### Part 10: weforge, the deliveries and the proof of done

Repository weforge, the city's. No convoy.

Each task carries its own order: a delivery follows its part's merge, the proof
by a build follows the deliveries of parts 5 and 1 and part 3, and the proof by
a hand those of parts 5 and 6 and part 3.

**Waits on:** nothing

#### Task 10.1: each part's delivery (the Mayor; the deploy)

**Brief:**

Deliver parts 5, 6 and 1 as each merges, the factory's usual way. A proof
starts only once the installed pack and `gc` hold what it proves and the city's
reload has taken part 3's stanza. After part 5's delivery, a session on
Antigravity in the scratch city, holding the channel's tool as part 5 recorded,
rings a test target, never the operator's: that ring is the alert's proof, and
the target's record of it goes on the epic.

#### Task 10.4: the proof by a build (the Mayor)

**Brief:**

Read first the Global Constraints of
`docs/superpowers/plans/2026-12-11-harness-adapter.md`, as planned again on
2026-12-23 (on the branch `harness-adapter-small` until it merges).

Name the Gemini model at the tier in the city's table. In a rig with no
standing assignment and no open proof, change the `implement` kind's `provider`
line to `antigravity`, apply it (`gc weforge-method policy apply`) and see a
fresh session run that model, before a proof's temporary entries hide whether
the line moved it. Then `gc weforge-method route prove --rig <rig>
implement=<model>` and sling one real part: show mail reaching a turn, its
skills, and a nudge waking a session. Its review is by a family other than
Gemini, counted by hand before publication: take the build session's
conversation id, read its transcript and the reviewer's own record, and count
the review only where the families differ; write on the epic how an
interactive session's id was found. End with `route proved <task> --merge
<commit>`, or `route failed <task> --reason <text>`. Either way restore the line,
apply, and see that the next session starts where it did before.

Verify: the epic holds the models read from both records, the line's two
changes and the meter before and after.

#### Task 10.5: the proof by a hand (the Mayor)

**Brief:**

Read first the Global Constraints of
`docs/superpowers/plans/2026-12-11-harness-adapter.md`, as planned again on
2026-12-23 (on the branch `harness-adapter-small` until it merges).

With a kind's line naming `antigravity`, charge a hand that works alone with
one real charge; send it a mail while it works and nudge it while it is idle.
Close that hand, which keeps its provider for its life, restore the line and
start the next charge: it runs on Claude.

Verify: the epic holds both charges' models from their own records, the mail in
a turn and the nudge's wake.
