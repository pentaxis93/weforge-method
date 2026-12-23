# harness-adapter in its small form: implementation plan

Date: 2026-12-11, planned again on 2026-12-23. Slug: `harness-adapter`. Home:
weforge-method, with parts in the city's repository. The plan of ten parts
that stood here is at commit `34ecf013`.

**Spec:** `docs/superpowers/specs/2026-12-11-harness-adapter-design.md`
(weforge-method), its section "Revision of 2026-12-23: the small form", which
holds over the rest of the spec.

> **For agentic workers:** parts 1 and 6 are rig parts built by the dispatched
> path (`superpowers-build-from-convoy` over one convoy each, slung by the
> Mayor) from the inputs `gc weforge-method derive` makes from this plan. Part
> 5 is a weforge-method part worked by a hand in a scratch city. Parts 3 and 10
> are in the city's repository, which `derive` does not reach: a hand or the
> Mayor. Steps use checkbox (`- [ ]`) syntax.

**Goal:** a city role is moved to Antigravity by one line of the city's
settings, does its work there with mail into its turns, its skills, the alert,
a capacity meter and a route, and is moved back.

**Architecture:** no new module or program. The line, the policy, the route
proof, the skills and the meter are what `main` has. Added: agy's command name,
a table and a step in the harnesses skill, one stanza of the city's file, up to
two patches to the pack's Gas City series, and a hand on Antigravity declared
as the Codex hand is.

## The order

1. **Part 5,** the wake of an idle Antigravity session, and the alert's tool.
   Everything leans on it.
2. **Part 6,** the Antigravity hand, once part 5 has merged.
3. **Part 1,** agy's command name, the seat table and the print run that leaves
   the list, once part 5 has merged, so that the table says what it proved.
4. **Part 3,** the city's effort option, at any time before the proof.
5. **Part 10,** the deliveries after each part, then the proof.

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
  each rule with its reason, with no em-dashes. Commit subjects are one
  imperative sentence with no prefix.
- On Babbie `cargo` is the compute pool's client. Each task ends with its named
  tests, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`
  passing; a part's last task runs `nix flake check`, in the way the host's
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

Read first this plan's Global Constraints
(`docs/superpowers/plans/2026-12-11-harness-adapter.md` on `main`).

Make a scratch city by `gc init`, with its own `GC_HOME` and supervisor beside
the live one (see `docs/delivery.md`, "Moving what the factory is built from"),
on the pack's delivered `gc`, with the `antigravity` provider as the live city
declares it and one agent on it that names its model. Read the meter and state
the budget on the part's bead: two points of Gemini's weekly window for this
task, six for the part.

Start a session, let it finish its turn and go idle, send it a nudge and a mail
with `--notify`, and watch whether a turn opens. Read what the nudge dispatcher
and the execution backstop decided, in Gas City's logs and event log, and name
the cause in its source (`nix/gascity-series.sh checkout <dir>`). Leads, from
`/var/mnt/scratch/harness-adapter/surveys/gascity-provider-layer.md` and
`gascity-claims-telemetry-launch.md`: the dispatcher's quiescence wait, the
unverified submit for this harness, and the backstop's need of the session's
last activity. Use the systematic-debugging skill. Write no patch yet.

Verify: the part's bead names the cause, with the log lines that show it and
the commands that reproduce it.

- [ ] **Step 1: make the scratch city and state the budget.**
- [ ] **Step 2: reproduce, find the cause and write it on the bead.**

#### Task 5.2: the patch that wakes it

**Covers:** 2

**Files:**
- Create: `nix/gascity-antigravity-wake.patch`, `docs/upstream/gascity-antigravity-wake.md`
- Modify: `nix/gascity-series.txt`, `nix/gascity-main/series.txt` where the patch applies, `docs/upstream/departures.md`, `docs/upstream/README.md`, `skills/harnesses/agy.md`

**Brief:**

Read first this plan's Global Constraints.

From the cause the part's bead names, write the smallest patch that opens a
turn in an idle Antigravity session on a nudge, with a Go test beside the code
it changes. Add it to the series, build the pack's `gc` with it, and run Gas
City's suite against its baseline (`nix/gascity-series.sh test <dir>`), as the
host's rules for heavy runs give on the day. Put the build in the scratch city
only and wake an idle session twice by a nudge. Prepare the upstream filing in
`docs/upstream/gascity-antigravity-wake.md`, unfiled, and the departure's line
with what retires it. Bring `skills/harnesses/agy.md`, "Under gc", to what now
happens.

Verify: the nudge opens a turn twice on the patched build; the series builds
and its baseline holds; `cargo test --test upstream --test links` passes.

Commit: `Wake an idle Antigravity session with a nudge, by a patch of the series`.

- [ ] **Step 1: write the Go test and the patch, and add it to the series.**
- [ ] **Step 2: build, run the suite and wake a session in the scratch city.**
- [ ] **Step 3: write the filing, the departure and the skill's lines; commit.**

#### Task 5.3: the alert's tool on Antigravity

**Covers:** 3

**Files:**
- Modify: `skills/harnesses/agy.md`; and only where configuration does not serve, create `nix/gascity-antigravity-tools.patch` and `docs/upstream/gascity-antigravity-tools.md` and modify the series files and `docs/upstream/departures.md`

**Brief:**

Read first this plan's Global Constraints.

Gas City projects an agent's tool servers for other harnesses
(`internal/materialize/mcp_project.go`) and not for agy, which takes a tool
server from a plugin in the session's directory (its own help and its
`agy-customizations` skill give the form). Try configuration first: the
agent's `overlay_dir`, whose files Gas City copies into the session's
directory, holding that plugin for the server
`agents/mayor/mcp/weforge-channel.toml` names. The channel is set to a test
target, never the operator's. agy starts a workspace's plugin servers only at
its first message, so a first turn lacks the tool. Only where the overlay does
not serve, add a series patch that writes the plugin from the agent's declared
tool servers, with a Go test, built and checked as Task 5.2 says.

Record in `skills/harnesses/agy.md` which way served, on which agy version and
how to repeat it.

Verify: the session in the scratch city calls the tool and the test target
records it. `nix flake check` passes on the part's branch.

Commit: `Give an Antigravity session the channel's tool`.

- [ ] **Step 1: try the overlay; patch only if it does not serve.**
- [ ] **Step 2: record it in the skill, run the checks and commit.**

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
- Modify: `pack.toml`, `src/policy/mod.rs`, `src/policy/fragment.rs`, `src/policy/audit.rs`, `src/launch.rs`, `tests/launch.rs`, `tests/pack.rs`

**Brief:**

Read first this plan's Global Constraints.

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
program `agy` is the provider `antigravity`; `with_policy` sets `--model` and
passes no effort beside a model that carries one; and, as a Codex hand, an
Antigravity hand with no policy record is not started.

Tests: an Antigravity hand is started with its model and no flag of another
harness; one with no record is refused; Claude's and Codex's cases are
unchanged; a table with no Antigravity model writes no entry for the new hand.

Verify: `cargo test --test launch --test pack`, clippy, fmt.

Commit: `Declare the hand on Antigravity, started through the launcher`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the agent, the provider, the policy's lines and the launcher's.**
- [ ] **Step 3: run the tests, clippy and fmt; commit.**

#### Task 6.2: the hand command starts it

**Covers:** 2

**Files:**
- Modify: `src/hand.rs`, `commands/hand/help.md`, `tests/hand_command.rs`

**Brief:**

Read first this plan's Global Constraints.

`src/hand.rs` refuses a kind that resolves to a provider other than `claude`
or `codex` as having no hand template. Take `antigravity` too, and start its
hand on `weforge-method.hand-antigravity`, as a Codex hand is started on its
template. The choice between the table's provider and Claude by `Works:` does
not change. The hand's help says so.

Tests in `tests/hand_command.rs`: a hand working alone, of a kind whose
provider is `antigravity`, starts on its template and is recorded on that
provider; a charge with a person stays on Claude; a provider with no template
is still refused by name.

Verify: `cargo test --test hand_command --test hand`, clippy, fmt; `nix flake
check`.

Commit: `Start a hand on Antigravity where its kind's line names it`.

- [ ] **Step 1: write the tests**; expected: fail.
- [ ] **Step 2: write the change and the help.**
- [ ] **Step 3: run the tests, the checks and commit.**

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

Read first this plan's Global Constraints.

`capacity::harness::command` takes the provider's `command` from `city.toml`,
else the name after `builtin:` in its `base`, else the provider's own name, so
Antigravity's version is read by running `antigravity`, a program that does not
exist: the program is `agy`. Where the name comes from the base or from the
provider's name and is `antigravity`, give `agy`. A command `city.toml` names
is kept.

Verify: `cargo test --test capacity_harness --test capacity_route`, clippy,
fmt.

Commit: `Read Antigravity's version from agy`.

- [ ] **Step 1: write the test**; expected: fail.
- [ ] **Step 2: map the name, run the tests and commit.**

#### Task 1.2: the seat table, and a print run leaves the list

**Covers:** 2, 3

**Files:**
- Modify: `skills/harnesses/SKILL.md`, `skills/harnesses/agy.md`

**Brief:**

Read first this plan's Global Constraints.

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
record can still be read and cited by its path; a run to be resumed is cleaned
after its last turn. Bring "Conversations" level with it. A session stays in
the list for now.

Verify: `cargo test --test skills --test links`; `nix flake check`.

Commit: `Say what each harness serves, and take a city's agy print run out of the list`.

- [ ] **Step 1: write the table and the step.**
- [ ] **Step 2: run the tests, the checks and commit.**

### Part 3: weforge, Antigravity's effort option

Repository weforge, the city's. A hand; the Mayor reloads. One task.

**Waits on:** nothing

#### Task 3.1: the effort option that writes no flag (a hand)

**Brief:**

Read first this plan's Global Constraints.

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

**Waits on:** Part 1 merged, Part 3 closed, Part 5 merged, Part 6 merged

#### Task 10.1: each part's delivery (the Mayor; the deploy)

**Brief:**

Deliver parts 5, 6 and 1 as each merges, the factory's usual way. Part 5's
patch must be delivered to Babbie before a proof that needs the wake.

#### Task 10.4: the proof by a build (the Mayor)

**Brief:**

Read first this plan's Global Constraints.

Name the Gemini model at the tier in the city's table. Change the `implement`
kind's `provider` line to `antigravity` and apply it (`gc weforge-method
policy apply`), with a rig that has no standing assignment and no open proof.
Record the pair by `gc weforge-method route prove` and, with the part's
proposal, `route proved --proposal`. A fresh session builds one real part:
show mail reaching a turn, its skills, and a nudge waking it. Its review is by
a family other than Gemini, counted by hand before publication: take the build
session's conversation id, read its transcript and the reviewer's own record,
and count the review only where the families differ; write on the epic how an
interactive session's id was found. Restore the line, apply, and show that the
next session starts where it did before.

Verify: the epic holds the models read from both records, the line's two
changes and the meter before and after.

#### Task 10.5: the proof by a hand (the Mayor)

**Brief:**

Read first this plan's Global Constraints.

With a kind's line naming `antigravity`, charge a hand that works alone with
one real charge; send it a mail while it works and nudge it while it is idle.
Restore the line and start its next charge: it runs on Claude.

Verify: the epic holds both charges' models from their own records, the mail in
a turn and the nudge's wake.

#### Task 10.6: the proof of the alert (a hand)

**Brief:**

Read first this plan's Global Constraints.

In a scratch city on the delivered build, a session on Antigravity whose agent
holds the channel's tool server, set up as part 5 recorded, rings a test
target, never the operator's.

Verify: the test target's record of the ring is on the epic.

#### Task 10.7: the records (the Mayor)

**Brief:**

File the upstream reports these parts prepared, and the one drafted on the
effort flag, as the Mayor sees fit. Close gemini-harness's open pieces as the
spec's "The records" says.

Verify: each filing's address or bead is on the epic.

## Waiting for the operator's word

Not built in this form, and open with the operator, whose principles 1 to 3
(one contract, an adapter for each harness, no special case) and 5 (every run
reports its model, meter share and how it fared) they serve. None is
scheduled, and nothing above waits for them:

- part 2, the commons record of the contract;
- part 4, `prove`, the live probes;
- part 7, the Claude Code and Codex adapters;
- part 8, the doctor check;
- part 9, the record of what ran and publish's check.

Their tasks are in this file at commit `34ecf013`. They rest on the interface
of part 1 as it then stood, which this form does not build, so they are planned
again if the operator wants them. The code written toward them is on the branch
`harness-adapter-part-1`, which does not merge.

## Review Focus

1. No start writes a form a harness would replace, and none leaves the model
   to agy's saved default.
2. Claude Code's and Codex's routes, hands and readings are unchanged.
3. An absent `agy` is quiet.
4. What a proof says ran is what the run's own record names.

## Left to the Mayor

The order of these parts among the city's work, the Gemini model at the tier,
and which real part and charge prove it.
