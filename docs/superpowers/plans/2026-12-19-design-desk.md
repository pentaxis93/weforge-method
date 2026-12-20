# design-desk: implementation plan

Date: 2026-12-20. Status: planned by the design-desk hand, alone, from the
spec the liaison approved on 2026-12-19 and filed at ed1c17fe, which replaces
the earlier spec and the plan written from it. To be reviewed by a model of
another family than its author's before the Mayor approves it (The review's
round). Parts 1 and 3 pass `gc weforge-method derive --dry-run` against the
spec. Slug: `design-desk`. Home: weforge-method, the WeForge pack.

> **For agentic workers:** Parts 1 and 3 are rig parts built by the
> dispatched path (`superpowers-build-from-convoy` over one convoy each,
> slung by the Mayor). A task's bead carries its brief, and the brief is read
> with this plan's Global Constraints and Decisions; nothing else of the plan
> is needed. Part 2 is the city's, worked by a deploy hand, a hand and the
> Mayor, each task filed and charged by the Mayor (Parts, in order). Steps use
> checkbox (`- [ ]`) syntax.

**Goal:** a change whose design is derived in the Gemini app is prepared,
reviewed and triaged by its own brainstorm hand, in the background, so that
the design does not wait on the liaison's conversation, while the operator
works with that hand when they have a window and the liaison keeps the
approval of a finished spec.

**Architecture:** nothing new is declared, and no program, store or standing
session is added. The desk is the brainstorm hand the Mayor already starts
for each change, charged `Works: alone`, reached by the operator in Remote
Control by its name. A pack skill, `weforge-method.design-desk`, gives that
hand its acts. A wait on the operator or the liaison is one key added to the
wait record that `src/wait.rs` owns, written by `gc weforge-method wait` and
passed over by the sweep where it already passes over a proposal that waits
for its owner; a wait on a background run is the bead `blocked` with a due
time. The review runs detached under a bound and mails the hand on exit. The
hand's prompt, the Mayor's fragment, the liaison's prompt, the handover and
packet skills, the city's `AGENTS.md` and weforge-commons' CONTRIBUTING learn
the changed flow, and the pack records it in ADR 0050.

**Tech Stack:** Markdown skills, prompts and records; Rust 1.98.1 in the
pack's crate (`src/wait.rs`, `src/bin/wait.rs`, `src/wake.rs`) with tests in
`tests/`; bd 1.3.2; Gas City 1.5.1 for hands, mail and Remote Control; Nix
flakes for `nix flake check` and the deploy.

**Spec:** `docs/superpowers/specs/2026-12-19-design-desk-design.md`
(weforge-method), cited as "the spec", with its Design sections as "Design,
n".

## Global Constraints

Every brief includes these.

- **Building and checking.** The pack's crate is the repository's root. On
  Babbie `cargo` is the compute-pool client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/design-desk/target`. Wrap every
  `nix build` and `nix flake check` in `flock /var/mnt/scratch/heavy-run.lock`
  with no timeout, one Nix command at a time, `free -m` first. A tool call
  ends after ten minutes, so a Nix command that may take longer is started
  detached (`setsid -f nohup flock /var/mnt/scratch/heavy-run.lock nix flake
  check </dev/null >/var/mnt/scratch/design-desk/<task>-check.log 2>&1`) and
  read from the log's end. weforge-method's `Checks:` line is `nix flake
  check`. A task's own verification runs the tests it names, then `cargo
  clippy --all-targets -- -D warnings` and `cargo fmt --check`.
- **Programs change.** Tasks 1.1 and 1.2 change `src/`, which is in
  `PROGRAM_PATHS`, so the pin holds the pack until Part 2's deploy installs
  the programs; Part 1's prose tasks reach the city with it. Task 1.4 changes
  `agents/`, so the part's merge opens a `route-audit` task.
- **What tests never freeze.** No test asserts the wording of
  `skills/design-desk/SKILL.md`, the prompts, the Mayor's fragment, the
  handover and packet skills or the records (the standing decision of
  2026-11-19). Tests check machinery, state, structure, pointers (a skill's or
  command's name that must be present) and what must be absent. Every
  existing assertion in `tests/wait.rs`, `tests/wake.rs`, `tests/fragment.rs`,
  `tests/liaison.rs`, `tests/packet.rs`, `tests/skills.rs`, `tests/prompt.rs`
  and `tests/pack.rs` stays as it is unless a brief names the change.
- **The public pack.** Nothing in the pack's files, tests, commits or ADR
  names a private repository's contents, a store ID, a book, the operator's
  devices or a personal detail. The liaison's prompt names no harness,
  provider, model, host or path (`tests/liaison.rs`,
  `the_prompt_names_no_tool_host_person_or_path`). The skill may name the
  harnesses, the Gemini app and the scratch directory, as
  `skills/derivation/SKILL.md` and `skills/harnesses/SKILL.md` do, and names
  no model ID.
- **Public text.** Every bead, mail, patch and commit message names the
  change by its slug, `design-desk`, never by a store ID. Commit subjects are
  one imperative sentence with no prefix and no attribution lines. No em
  dashes. Plain American English with the serial comma (weforge-commons ADR
  0037).
- **Records.** The pack's record takes the next free number in `docs/adr/`
  at the build (`git fetch` and `rad sync --fetch` first; 0050 at this
  plan), is Proposed until a release contains it (ADR 0001), and names no
  model or version (ADR 0007). Historical records under `docs/adr/`,
  `docs/evidence/` and `docs/superpowers/` keep their words, apart from the
  one-line amendment note Task 1.6 adds to ADR 0048.
- **One chain.** A part's blockers form one chain: each task is blocked by
  the one before it alone. A task ends with one commit.

## Review Focus

Inputs the spec implies that no single task's tests exercise by themselves.

1. **A wait reads as waiting across a restart.** A hand that waits days on
   the operator may lose its session at any controller start. Check Task
   1.2's pass-over against `hands()` in `src/wake.rs`: a bead whose record
   waits on `owner` or `liaison` must reach neither the quiet nor the gone
   case, live or not, while a claimed bead with no record and no session
   still reads gone; and the boot report must not list such a hand among its
   failed checks.
2. **The restarted hand finds its bead.** A hand's hook takes ready work
   only, and a `blocked` bead is not ready. Check that the prompt's step 3
   (Task 1.4) finds a held bead in progress or blocked, in the city's scope
   and the rig's, and that the skill (Task 1.3) sets the bead back to
   `in_progress` when a wait ends and before a handoff.
3. **The review outlives the hand and wakes it.** Check the wrapper in the
   skill (Decisions, "The review's run") against `commands/close/help.md`'s
   orphan sweep and against `gc mail send`'s refusal of an unknown `--from`.
4. **The operator can reach the hand.** Remote Control is Claude's. Check
   that nothing in the plan starts a design's hand the operator could not open
   by its name (Decisions, "The hand").
5. **The derivation skill.** Parts 1 and 5 of `weforge-method.derivation`
   still give the old flow until derivation-desk lands. Check that the new
   skill defers to it for the method and says only who does what, so the two
   agree once derivation-desk lands.

## Decisions this plan makes

The spec leaves these to the plan ("Unverified repository claims", "Left to
the plan"). Each was checked against the live system on 2026-12-19 and
2026-12-20 (weforge-method at 8c38f373, the city at its head, gc 1.5.1, bd
1.3.2), and the briefs build on it.

### The verified claims

| Spec claim | Found | Decision |
| --- | --- | --- |
| 1. `gc session pin`, `gc session wait --on-beads` | `pin` sets a durable override that keeps a session awake; it clears no suspend hold. `wait --on-beads` registers a wait that wakes a session when watched beads close. | `wait --on-beads` does not fit: every design wait ends on mail, not on a bead's close. `pin` may keep an owner-waiting hand's session across a controller start; it is tried in Part 2's live check (Task 2.3), and the key and the pass-over are built regardless, since without them a hand with no session reads gone. |
| 2. Does `--notify` wake a hand | Probed on this change's own hand, a live idle Claude rig hand: mail sent with `--notify` by a detached job with the session variables removed opened the hand's turn within two seconds, both with the default sender and with `--from` the hand's own alias. `gc mail send` refuses a `--from` that names no session (`session not found`). The owed-turn rule in `src/wake.rs` covers only the standing sessions (`standing::NAMES`). | `--notify` wakes a live idle hand. The owed-turn rule is not extended. The exit mail is sent `--from` the hand's alias, since the spec's `--from "review:$SLUG"` is refused, and the default sender reads as `human`. Waking a hand with no session is checked in Task 2.3. |
| 3. The Drive connector on a hand | This change's hand, a Claude rig hand the Mayor started with `gc weforge-method hand`, has the account's Google Drive connector. | Used as it is; no configuration. A Codex hand is not used for a design (see "The hand"). |
| 4. The scratch layout | `gc weforge-method close --help`: a change's scratch is `<scratch>/<slug>/` under the `scratch` key of the environment's workspace file; `/var/mnt/scratch` on Babbie. | The skill writes under `<scratch>/<slug>/`, naming the workspace file's key as where `<scratch>` comes from. |
| 5. The Taildrop target | `tailscale file cp --targets` runs non-interactively and lists the operator's devices; no repository or configuration names a target. The workspace file is read with unknown fields denied (`src/workspace.rs`), so a key there would need a program change. | The target is named in one line of the city's `AGENTS.md` (Task 2.2), which the skill points to; no configuration key and no program. Whether a device's name may stand in the city's public text is the Mayor's to confirm before Task 2.2 (Left to the Mayor). |
| 6. The harnesses' read-only flags and the detachment | `skills/harnesses/` gives each harness's read-only form and where its run shows the model that ran. `close hand` detaches its child with `setsid` and without `GC_SESSION_ID`, `GC_SESSION_NAME`, `GC_ALIAS`, `GC_AGENT` and `GC_DIR` (`src/close/hand.rs`). | The wrapper uses `setsid -f` with those five removed (Decisions, "The review's run"). |
| 7. bd comments on a closed bead | not found on record. | Tried in Task 2.3; if bd refuses, a late Option D note goes on the change's epic instead, and the skill is corrected by a quick fix. |
| 8. The design kind's provider under the policy's final table | The table was withdrawn on 2026-12-18 for correction; `gc weforge-method hand` gives a `Works: alone` charge the kind's provider. | Left to the Mayor: when the table returns, `design` keeps a provider whose hands the phone can reach, or the Mayor starts a design's hand so it can be reached. |
| 9. The wait key and the command | `src/wait.rs` owns `weforge.wait.*`; `gc weforge-method wait` writes the proposal's record. | The key is `weforge.wait.on`, its values `owner` and `liaison`. The command gains `gc weforge-method wait <bead> --on <owner\|liaison>` and `gc weforge-method wait <bead> --off` (Task 1.1). |
| 10. The readers | Searched the pack, the city and weforge-commons for the liaison's design duties, `Works: with a person` for a brainstorm and the brainstorm's flow. | The spec's list, plus `skills/README.md`, `docs/roadmap.md` (the desk among the pack's capabilities) and ADR 0048's amendment note. weforge-infra and weforge-internal were not searched by this plan; the review is asked to. |

### The hand

The design's hand is the brainstorm hand the Mayor starts for the change, in
the home rig's worktree on the change's branch, charged `Works: alone` with
the spec's charge text (Design, 2), and closed by whoever merges the change's
last part, as any hand. Today rig hands run on Claude and the city's patch
puts every city hand on Codex, so a design homed in a repository no rig holds
is staged in a rig hand the Mayor chooses, on a branch there, until the model
policy takes effect (the liaison's word of 2026-12-19). The hand runs at what
the policy gives its kind; until the policy, the city's default model. The
Mayor's one-tier move down (`gc weforge-method hand … --move down --reason
<text>`) is the Mayor's call for a coordinating hand.

### The wait

The skill gives four waits, each recorded on the `phase:brainstorm` bead with
a note that says what it waits on, since when, and what ends it:

- **On the operator** (their window, or their answer): `gc weforge-method wait
  <bead> --on owner`, then `bd update <bead> --status blocked`.
- **On the liaison's approval:** `--on liaison`, then `--status blocked`.
- **On a background run** (a review, or a pinch derivation): `bd update
  <bead> --status blocked --due <the run's bound plus 15 minutes>`, no key.
- **On the Mayor's word on a reviewer's provider:** as for a background run,
  with a due time of 24 hours.

When a wait ends the hand runs `gc weforge-method wait <bead> --off` or `bd
update <bead> --due ""`, then `bd update <bead> --status in_progress`, before
anything else in the turn; and it sets `in_progress` before a `gc handoff`,
since the hook adopts only an in-progress bead.

### The review's run

The reviewer's provider is chosen by family as Design, 5 says. Under the
policy the kind is `critique`, which the committed table gives "a reviewer of
another family, including when Neon authored the work"; the Mayor confirms it
(Left to the Mayor). While `capacity.toml` is in today's shape, the review
group's current model comes from `gc weforge-method route show`, and a
fallback takes only a pair `route show` reports proven. The skill gives the
run in this form, with the harness's read-only arguments from
`weforge-method.harnesses`:

```sh
setsid -f env -u GC_SESSION_ID -u GC_SESSION_NAME -u GC_ALIAS -u GC_AGENT -u GC_DIR \
  CITY="$CITY" HAND="$HAND" SLUG="$SLUG" N="$N" OUT="$OUT" META="$META" BOUND=90m \
  sh -c '
    trap '\''rc=$?; gc --city "$CITY" mail send "$HAND" --from "$HAND" --notify \
      -s "review $N finished for $SLUG (exit $rc)" \
      -m "exit=$rc out=$OUT meta=$META"'\'' EXIT
    timeout --kill-after=60 "$BOUND" <the harness command> </dev/null >"$OUT" 2>"$META"
  ' </dev/null >/dev/null 2>&1
```

`<the harness command>` is `gc weforge-method policy run critique --provider
<provider> -- <read-only arguments>` under the policy, and the harness's own
command with its model and effort from `route show` before it. The bound is
90 minutes for a review and 180 for a pinch derivation (`agy` on Neon, with
`--print-timeout` set to the same bound); the bead's due time is the bound
plus 15 minutes. `$OUT` and `$META` are `review-<n>-out.md` and
`review-<n>-meta.log` under `<scratch>/<slug>/`.

### The operator's question

The skill gives the form of the bead's note (the question, why it is the
operator's, the options with their trade-offs, the hand's recommendation
first) and of the pointer mail to the liaison (`operator question: <slug>`,
naming the hand's Remote Control name and the bead's note, and carrying no
spec or review). The liaison's prompt (Task 1.5) takes it as an item and
brings it at the operator's next exchange, never by an alert the operator did
not ask for and never through escalate.

### The records

ADR 0050, "Each change's brainstorm hand is its design's desk, and the liaison
keeps the approval", Proposed, records the spec's "The records" item 1. ADR
0048 gains one line under its status: amended by ADR 0050, which moves the
cutting of a change design's packet from the liaison to the change's
brainstorm hand. `docs/upstream/departures.md` gains the sweep's reading of
`weforge.wait.on` and the boot report's line, with the reason and the
upstream capability that would retire them (a session wait on an external
party that the controller keeps across a start). `skills/README.md` and
`docs/roadmap.md` list the skill.

## Parts, in order

| Part | Where | Worked by | Waits on |
| --- | --- | --- | --- |
| 1 | weforge-method (rig) | the dispatched path, one convoy | this plan merged |
| 2 | the city and Babbie | a deploy hand, a hand, and the Mayor | Part 1 merged |
| 3 | weforge-commons (rig) | the dispatched path, one convoy | Task 2.3 closed |

Parts 1 and 3 are made from this plan by `gc weforge-method derive <plan>
--part 1` and `--part 3`. The city is not a rig, so the Mayor files Part 2's
tasks in the city's scope, in the order given, each blocked by the one before
it, Task 2.1 labeled `deploy`. derivation-desk, a change of its own, makes
the spec's section 8 requirements true in `skills/derivation/SKILL.md`;
neither blocks the other until Task 2.4.

### Part 1: weforge-method, the hand's wait and the design desk's skill

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 1.1 to 1.6 in that order, slung once
this plan is merged. It does not wait on packet-builder's part 2b or on
derivation-desk: the skill cuts a packet by hand until part 2b lands. The
part adds the wait record's key for a hand's wait and the sweep's reading of
it, the skill a design's brainstorm hand works by, the changes to the hand's,
the Mayor's and the liaison's texts and the handover and packet skills, and
the pack's record. It changes `src/`, so its programs reach Babbie by Part 2's
deploy, and `agents/`, so its merge opens a `route-audit` task. The part is
done when the six tasks are on `main` and `nix flake check` passes there.

**Requirements**

1. A bead's wait record can say that the hand holding it waits on its owner
   or on the liaison, written and cleared by `gc weforge-method wait`, and
   read by `wait::Record`.
2. The sweep reads a hand whose bead's record waits on its owner or the
   liaison as neither quiet nor gone, live or not; tells the Mayor of an
   owner-waiting hand with no session at a city start in an informational
   line, not a failed check; and does not tell the Mayor to open a design
   phase whose brainstorm bead waits on its owner.
3. The skill `weforge-method.design-desk` gives every act of a design's
   brainstorm hand, from the readiness test to the brainstorm's close.
4. A hand that works alone works with the operator where they enter its
   session, and a hand restarted while its bead waits finds the bead it
   holds; a design's brainstorm is charged `Works: alone` and the hand cuts
   its packets.
5. The Mayor's fragment and the liaison's prompt carry the changed flow.
6. The pack's record, its amendment of ADR 0048, the departures ledger, the
   skills' list and the roadmap describe the desk.

#### Task 1.1: a hand's wait in the wait record

**Covers:** 1

**Files:**
- Modify: `src/wait.rs`, `src/bin/wait.rs`, `commands/wait/help.md`,
  `tests/wait.rs`

**Brief:**

Add `pub const ON: &str = "weforge.wait.on"` beside the record's other keys
and `pub on: Option<On>` to `Record`, with `enum On { Owner, Liaison }`
parsed from `owner` or `liaison`; any other value reads as absent and is
reported once on standard error, as the module's other keys are. The module
keeps reading and writing every key alone.

`gc weforge-method wait <bead> --on <owner|liaison> [--city <path>]` writes
the key, and `gc weforge-method wait <bead> --off [--city <path>]` removes
it; both leave every other key and the bead's status unchanged, and running
either again writes nothing (`level: <bead>`). `--on` and `--off` refuse each
other and `--proposal` and `--head`, with exit 2 before any write.
`commands/wait/help.md` gains a section, "A hand's wait", saying what the
key means (the hand holding the bead waits on its owner or on the liaison,
and the sweep reads it as waiting, not failed), the two forms, and that the
hand sets the bead `blocked` itself.

Tests in `tests/wait.rs`, by the existing test double: each form writes or
removes only `weforge.wait.on`; a second run prints `level:`; an ill-formed
value parses as absent with one line on standard error; the refusals exit 2
and write nothing.

Verify: `cargo test --test wait`, then clippy and fmt.

Commit: `Let a bead's wait record say that its hand waits on its owner or the liaison`.

- [ ] **Step 1: the failing tests.**
- [ ] **Step 2: the key and the record.**
- [ ] **Step 3: the command's two forms and its help**; expected: the tests
  pass.
- [ ] **Step 4: clippy, fmt, commit.**

#### Task 1.2: the sweep reads a hand's wait as waiting

**Covers:** 2

**Files:**
- Modify: `src/wake.rs`, `tests/wake.rs`, `docs/upstream/departures.md`

**Brief:**

In `hands()`, where a bead whose `wait::Record` holds a proposal is passed
over, pass over too a bead whose record holds `on`, keeping what the sweep
read of the bead as that point does. Collect the aliases of hands that hold a
bead whose record says `owner` and have no session, beside `unsessioned`, and
give them to the boot report, which adds one informational line for them,
`Hand <alias> waits on its owner and has no session; start it again with
--no-attach to restore Remote Control.`, outside its failed checks, so a
start whose only such hands are these still reads clean.

In `room_design`, a change whose `phase:brainstorm` bead's record says
`owner` does not count as a change that waits for its brainstorm, so the
room mail does not tell the Mayor to open a phase already open.

`docs/upstream/departures.md` gains an entry for the pass-over of `on` and
the boot report's line, with its reason (a hand's wait of days on its owner
crosses controller starts, and Gas City keeps no session wait on an external
party) and what would retire it (such a wait kept by the controller across a
start).

Tests in `tests/wake.rs`, by the existing fixtures: a live idle hand that
works alone, past the quiet limit, whose `blocked` bead's record says `owner`
or `liaison`, gets no mail; the same hand with no session gets no gone mail;
a claimed bead with no record and no session still gets the gone mail; a
`blocked` bead with a due time passed draws the existing dated mail; a boot
report with one owner-waiting hand and no session prints the informational
line and reads clean; the room case with the design meter behind and the one
change's brainstorm bead waiting on its owner sends no room mail.

Verify: `cargo test --test wake` and the unit tests in `src/wake.rs`, then
clippy and fmt.

Commit: `Read a hand that waits on its owner or the liaison as waiting, across a restart`.

- [ ] **Step 1: the failing tests.**
- [ ] **Step 2: the pass-over and the room case.**
- [ ] **Step 3: the boot report's line**; expected: the tests pass.
- [ ] **Step 4: the departures entry, clippy, fmt, commit.**

#### Task 1.3: the design desk's skill

**Covers:** 3

**Files:**
- Create: `skills/design-desk/SKILL.md`
- Modify: `skills/README.md`, `tests/skills.rs`

**Brief:**

`skills/design-desk/SKILL.md`, with front matter `name: design-desk` and a
description that begins "Use in a change's brainstorm hand charged to derive
its design", says how that hand does its work. It defers to
`weforge-method.derivation` for the method (readiness, the brief, the
spec's form, the review's brief and checks, the triage), to
`weforge-method.packet` for the packet's cut and audit, and to
`weforge-method.harnesses` for each harness's read-only form and run record,
and says only what is the hand's. Its sections render the spec's Design 2 to
7 and this plan's Decisions as instructions:

1. **The hand and its charge.** The hand is the design's desk for its whole
   brainstorm; `Works: alone`; the operator may enter in Remote Control, and
   what they give crosses as the hand's prompt says; change designs only.
2. **Readiness and the route.** The readiness test; the app route by
   default; the pinch only on the Mayor's call, run as "The review's run"
   with `agy` on Neon, its answers labeled answered from silence.
3. **The packet.** The brief to `<scratch>/<slug>/`; the cut by
   `weforge-method.packet` once its design kinds work, and by hand by the
   spec's rules until then; Taildrop to the target the city's `AGENTS.md`
   names; the note on the bead; the wait on the owner.
4. **The spec back.** The operator's one message; the Doc read through the
   Drive connector, or text pasted or given by path; `returned-spec-raw.txt`;
   the headings and every code span restored against the raw export; the
   public-text pass; the one-line ask for the app's model only where nothing
   names it; the commit.
5. **The waits.** This plan's Decisions "The wait", whole.
6. **The review.** The reviewer's provider by family (Design, 5); the Mayor
   asked where more than one or none remains; "The review's run"; the model
   that ran read from the run's record first, and a run that does not show
   another family's model run again.
7. **The triage.** Each finding checked against the live files; the spec
   revised with every change in its body; "The outside review";
   `Answered from silence`; a second review where the revision went beyond
   the findings, excluding the hand's family too; `packet audit` and
   `packet miss add` once the packet builder cut the packet.
8. **The operator's question.** This plan's Decisions "The operator's
   question".
9. **Approval and the close.** The two commits, the mail to the liaison, the
   wait on the liaison, and on approval the stamp, the epic's brief, the
   phase bead's close with both commits, and the outcome mail to the Mayor.
10. **The session record.** The spec's fixed form (Design, 7); a late
    Option D note as a `Design session cost note`.

`skills/README.md` lists `weforge-method.design-desk` in its table and its
list of the pack's skills. `tests/skills.rs` gains
`the_design_desk_skill_is_present_under_its_name`: the skill's front matter
names `design-desk`, and the skill names `weforge-method.derivation`,
`weforge-method.packet`, `weforge-method.harnesses`, `gc weforge-method wait`,
`--on owner`, `--on liaison`, `--status blocked`, `--status in_progress`,
`--notify`, `GC_SESSION_ID`, `returned-spec-raw.txt` and `Design session
record`, and names no model ID (no `claude-`, `gpt-` or `gemini-` token).

Verify: `cargo test --test skills --test links --test pack`, then clippy and
fmt.

Commit: `Give a change's brainstorm hand the design desk's skill`.

- [ ] **Step 1: the failing test.**
- [ ] **Step 2: the skill.**
- [ ] **Step 3: the README**; expected: the tests pass.
- [ ] **Step 4: clippy, fmt, commit.**

#### Task 1.4: the hand's prompt, the handover and the packet skill

**Covers:** 4

**Files:**
- Modify: `agents/hand/prompt.template.md`, `skills/handover/SKILL.md`,
  `skills/packet/SKILL.md`, `tests/prompt.rs`

**Brief:**

`agents/hand/prompt.template.md`:

- Where it says a hand that works alone records no decision as the
  operator's and tells the operator nothing, it says instead that where the
  operator enters a hand's session directly, the rule on what crosses applies
  to what they give there, and the hand records on the phase bead, with its
  reason, each decision they give.
- Step 3 gains: when the claim returns no bead, the hand looks for a bead
  assigned to its alias that is in progress or blocked, in the city's scope
  and, in a rig, the rig's too; finding one, it reads it whole with its
  comments, states in one line which charge it holds and which wait, and
  idles without repeating a finished step. Only with none does it say it
  waits for its charge.
- A hand whose charge names `weforge-method.design-desk` loads that skill.

`skills/handover/SKILL.md`: a design's brainstorm is charged `Works: alone`
and `Charge: below`, with the spec's charge text (Design, 2); `Works: with a
person` stays for a hand where the operator shapes principles not yet
settled.

`skills/packet/SKILL.md`: its caller is the liaison or a change's brainstorm
hand; the brainstorm hand cuts change-design packets, audits them and logs
their misses; the daily circle's formulations stay the liaison's.

`tests/prompt.rs` gains a test that the hand's rendered prompt names
`weforge-method.design-desk` and names both `in_progress` and `blocked` in
step 3's search. No test asserts wording.

Verify: `cargo test --test prompt --test skills --test links --test pack`,
then clippy and fmt.

Commit: `Let a hand that works alone take the operator's word, and find its held bead after a restart`.

- [ ] **Step 1: the failing test.**
- [ ] **Step 2: the prompt.**
- [ ] **Step 3: the handover and packet skills**; expected: the tests pass.
- [ ] **Step 4: clippy, fmt, commit.**

#### Task 1.5: the Mayor's fragment and the liaison's prompt

**Covers:** 5

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`,
  `agents/liaison/prompt.template.md`, `tests/fragment.rs`

**Brief:**

The Mayor's fragment:

- **The brainstorm's gate** reads the meter of the provider and tier the
  brainstorm's hand runs on; a design homed where no rig is, is staged in a
  rig hand the Mayor chooses until the model policy takes effect.
- **The charge**: a design's brainstorm hand is charged `Works: alone` with
  the spec's text (Design, 2); no mail to the liaison that the hand is ready,
  only for no room or a conflict.
- **The pinch**: the Mayor releases a design held on the operator by the
  pinch route, by mail with `--notify` to its hand, where waiting work is
  held behind it, and at opening where the handover says the design is in a
  pinch.
- **The waits**: a brainstorm bead `blocked` with `weforge.wait.on` is a
  hand's wait on its owner or the liaison, not a fault; the boot report's
  informational line names a hand to start again with `--no-attach`.
- **A reviewer's provider**: a hand that asks which provider reviews its
  spec is answered from the meters, by mail with `--notify`.

The liaison's prompt (`## What you do` and what it says of approvals):

- packets for change designs are cut by the change's brainstorm hand; the
  liaison cuts packets for the daily circle's formulations;
- the liaison approves a finished spec a brainstorm hand sends, checking the
  spec at its commit and the triage, and mails the hand with `--notify`;
- a hand's question for the operator is taken as an item and brought at the
  operator's next exchange with the hand's recommendation; no alert unless
  the operator asked for one; never through escalate.

The prompt still names no harness, provider, model, host or path.
`tests/fragment.rs` gains a test that the rendered fragment names
`weforge-method.design-desk`, `weforge.wait.on` and `pinch`.

Verify: `cargo test --test fragment --test liaison --test pack`, then clippy
and fmt.

Commit: `Teach the Mayor and the liaison a design run by its brainstorm hand`.

- [ ] **Step 1: the failing test.**
- [ ] **Step 2: the fragment.**
- [ ] **Step 3: the liaison's prompt**; expected: the tests pass, the
  liaison's test of names among them.
- [ ] **Step 4: clippy, fmt, commit.**

#### Task 1.6: the record

**Covers:** 6

**Files:**
- Create: `docs/adr/0050-each-change-s-brainstorm-hand-is-its-design-s-desk-and-the-liaison-keeps-the-approval.md`
  (the number checked at the build)
- Modify: `docs/adr/0048-the-liaison-cuts-a-packet-by-a-program-and-one-confined-selector.md`,
  `docs/roadmap.md`

**Brief:**

The ADR, Proposed, records the spec's "The records" item 1: the decision, its
context (the liaison's one item at a time; the operator's decisions of
2026-12-16 and 2026-12-19; less internal machinery), the alternatives
declined with their reasons, and the consequences (the hand's skill, the wait
key and the sweep's reading, the Mayor's and the liaison's changed duties).
It names no model or version. ADR 0048 gains the one-line amendment note
(Decisions, "The records"). `docs/roadmap.md` gains the desk among the pack's
capabilities, in the roadmap's form.

Verify: `cargo test --test links --test pack`, then `nix flake check` under
the lock (Global Constraints), then clippy and fmt.

Commit: `Record that each change's brainstorm hand is its design's desk`.

- [ ] **Step 1: the ADR.**
- [ ] **Step 2: the amendment note and the roadmap.**
- [ ] **Step 3: the checks**; expected: `nix flake check` passes.
- [ ] **Step 4: commit.**

### Part 2: the city and Babbie, the desk in use

The city's repository and Babbie's system; not a rig. The Mayor files these
tasks in the city's scope once Part 1 is merged, each blocked by the one
before it, and charges each: Task 2.1 to a deploy hand, Tasks 2.2 and 2.3 to
a hand in the city, Task 2.4 by the Mayor's own act.

#### Task 2.1: the deploy

Labeled `deploy`. By `docs/delivery.md`: pentaxis93-nix-config's
`weforge-method` input moved to Part 1's merge, Babbie rebuilt from it, and
the pin moved. Done when `gc weforge-method pin --check` prints `level:` and
`weforge-wait --help` shows `--on`. Before the deploy, the Mayor suspends the
`benchmark` order as the delivery document says, and resumes it after.

#### Task 2.2: the city's AGENTS.md

`AGENTS.md`'s `## Sessions`: a design's brainstorm hand works alone from the
handover to the packet's delivery, waits for the operator's window, runs the
review in the background and the triage, and closes its phase after the
liaison's approval; the brainstorm no longer assumed to run interactively on
Fable; a design homed where no rig is, staged in a rig hand until the model
policy takes effect; and one line naming the Taildrop target the city's
sessions send packets to, once the Mayor has confirmed it may stand there.
Done when `gc lint .` passes and the commit is pushed.

#### Task 2.3: the live check

Worked by a hand on a test change (slug `design-desk-trial`, its epic and
`phase:brainstorm` bead filed by the Mayor and closed after), in the
`weforge-method` rig. It changes no repository file; its record is a note on
its bead and an empty commit on the city's `main` naming what was verified.
Each of these is seen, or its failure noted with its output:

1. A public-only packet cut by hand and sent by Taildrop reaches the phone.
2. With the bead's record `--on owner` and the bead `blocked`, two sweeps with
   the hand live and idle, and two with its session closed, send no quiet or
   gone mail; the next controller start's boot report shows the
   informational line and reads clean.
3. `gc session pin` on the waiting hand across that start: whether it brings
   the session back with no Mayor step. Where it does, the Mayor files a quick
   fix to the fragment's restart line.
4. Mail sent with `--notify` to the hand while its session is closed: whether
   it starts the session and opens a turn. Where it does not, the Mayor files
   the finding; the boot report's line stays the path back.
5. A short exported Doc read through the Drive connector, its headings
   restored.
6. A background review by "The review's run", the hand's session closed and
   restarted mid-run: the run survives, its exit mail opens the restarted
   hand's turn, and the run's record shows the model that ran.
7. `bd comment` on the closed test bead (Decisions, claim 7).
8. The session record written; `approve spec` mail opens the liaison's turn
   and `spec approved` mail the hand's.

#### Task 2.4: the first design through its hand

The Mayor opens the next change whose design is to be derived by the new
flow, once derivation-desk is merged, and charges its brainstorm hand by
`weforge-method.design-desk`. Done when that design has gone end to end as
the spec's Completion 3 says, with its session record on its bead.

### Part 3: weforge-commons, the brainstorm's moment

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, public,
default branch `main`, rig `weforge-commons` (prefix `wc`). Built by the
dispatched path: one convoy over Task 3.1, slung once Task 2.3 is closed. The
part brings the city's shared account of a change's brainstorm level with the
flow the live check confirmed. The part is done when Task 3.1 is on `main`.

**Requirements**

1. CONTRIBUTING's moment 2 says that a derivation-based design runs in the
   change's brainstorm hand, which cuts its packet, runs the review by
   another family and the triage, records the session on the brainstorm
   bead, and closes the phase bead once the liaison approves the finished
   spec.

#### Task 3.1: CONTRIBUTING's moment 2

**Covers:** 1

**Files:**
- Modify: `CONTRIBUTING.md`

**Brief:**

In moment 2, the brainstorm, the sentences on who prepares, reviews and
approves a design say that a derived design's brainstorm hand prepares it,
has it reviewed by another family and triages the review, and the liaison
approves the finished spec on that record; the operator approves directly a
spec they shape in a hand themselves. No other moment changes, and no ADR of
weforge-commons is amended.

Verify: the repository's checks as its `Checks:` line gives them.

Commit: `Say that a derived design's brainstorm hand prepares and triages it`.

- [ ] **Step 1: the moment's sentences.**
- [ ] **Step 2: the checks, commit.**

## What each part needs before the sling

| Part | Before it starts |
| --- | --- |
| 1 | this plan and the spec on weforge-method's `main` |
| 2 | Part 1 merged; for Task 2.2, the Mayor's word on the Taildrop target's line; for Task 2.4, derivation-desk merged |
| 3 | Task 2.3 closed |

## The spec's completion condition, mapped

| Condition | Evidence |
| --- | --- |
| 1. Part 1 merged, `nix flake check` passing, deployed with `pin --check` printing `level:` | Part 1; Task 2.1 |
| 2. The city's `AGENTS.md` and any wiring, and CONTRIBUTING, merged | Task 2.2; Part 3 |
| 3. A real design end to end on its own hand | Task 2.4, with Task 2.3 as its rehearsal |
| 4. Every unverified claim resolved in the plan | Decisions, "The verified claims"; claims 1, 2 (a closed session), 7 and 8 closed by Task 2.3 and the Mayor |

## Left to the builder

Within the spec and the Decisions above: the wording of the skill, the
prompts, the fragment, the handover and packet skills, the ADR, the roadmap's
line, the departures entry, the city's paragraph and CONTRIBUTING's
sentences, within what each brief says they carry; the internal shape of the
code in Tasks 1.1 and 1.2.

## Left to the Mayor

- **Parts 1 and 3's convoys**, made with `gc weforge-method derive
  docs/superpowers/plans/2026-12-19-design-desk.md --part 1` and `--part 3`,
  and slung with the variables each prints, Part 3's after Task 2.3 closes.
- **Part 2's tasks**, filed in the city's scope in the order given, each
  blocked by the one before; Task 2.1 labeled `deploy`.
- **The review's kind.** This plan takes `critique` for a spec's review under
  the policy; the Mayor, the policy's owner, confirms or names `review` at
  the plan's approval, and the skill follows.
- **The Taildrop target's line** in the city's `AGENTS.md`: whether a
  device's name may stand in the city's public text, as the public host
  configuration already names the operator's other machines; if not, the
  Mayor names the private place the skill reads it from.
- **The design kind's provider** when the model policy's table returns:
  that a design's hand stays reachable from the phone (claim 8).
- **The route audit** Part 1's merge opens for `agents/`.
- **The order against derivation-desk**, which edits
  `skills/derivation/SKILL.md` and may touch the liaison's prompt or the
  Mayor's fragment: whichever merges second applies its change to the text
  it finds.
- **The record's number**, where another change takes 0050 first.

## Library

The need: at the depth of a technique, how a worker that holds one
independent item at a time and may wait days on an outside party should take
up, set down and show that wait, so that a monitor which flags idle work as
stalled reads it as waiting. The spec carries no Library section of its own;
this plan's reading is its own, made for the earlier plan of this change and
still bearing on this one, since the wait's form is again the question.

The record holds the passages cited, at `pentaxis93-library:
citations/weforge-method/2026-12-19-design-desk.md`. Where this plan's
judgment rests on a passage, the text says so by the passage's number in the
record, and the judgment is the plan's own: one hand holds one design, and
each step's end is an explicit note on its bead (library record, 1); a wait
is shown as a state of its own, the bead's `blocked` status with the wait
record's key, and no queue or staging place is built beside the beads
(library record, 2); the wait is marked on the design's own bead with what it
waits on, since when and what ends it, so that the sweep and any reader see a
wait and its age rather than a stall (library record, 3).

The library held nothing adequate on the cost of switching between items for
one worker; the record lists the terms searched and three corrections to the
catalogue.

## The review's round

To be written when the plan's review by a model of another family has come
back and been triaged.
