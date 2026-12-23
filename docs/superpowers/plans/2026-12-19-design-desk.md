# design-desk: implementation plan

Date: 2026-12-20. Status: planned by the design-desk hand, alone, from the
spec the liaison approved on 2026-12-19 and filed at ed1c17fe, which replaces
the earlier spec and the plan written from it. Reviewed by a model of another
family than its author's, a critique by Codex, and revised by its triage (The
review's round). Parts 1 and 3 pass `gc weforge-method derive --dry-run`
against the spec. Amended on 2026-12-23, on the Mayor's word, to agree with
derivation-desk, which lands with Part 1. Corrected on 2026-12-23, by the
Mayor's mail of that day, after the built change's review: the close runs no
`bd sync`, the reviewer's command follows `weforge-method.harnesses`, and the
clean boot report's summary names a hand's wait. The record Task 1.6 writes
took number 0064. Corrected again on 2026-12-23, by the Mayor's mail of that
day, after a second review: the brainstorm bead's close is the hand's last act,
and each of the liaison's replies is on that bead before it is mailed. Slug:
`design-desk`. Home:
weforge-method, the WeForge pack.

> **For agentic workers:** Parts 1 and 3 are rig parts built by the
> dispatched path (`superpowers-build-from-convoy` over one convoy each,
> slung by the Mayor). A task's bead carries only the text under its heading,
> since that is what `derive` puts in it, so each brief opens with a **Read
> first** line naming this plan's sections and the spec's that it rests on:
> read them, at the plan's and spec's paths in weforge-method, before
> starting. Part 2 is the city's, worked by a deploy hand, a hand and the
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

Every brief's **Read first** line names these, since `derive` carries into a
task's bead only the text under its heading (`src/derive.rs`).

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
- **Programs change.** Tasks 1.1, 1.2 and 1.4 change `src/`, which is in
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
   and the rig's; that `gc weforge-method hand` under a policy finds a
   `blocked` charge and keeps its kind and `Works: alone` (Task 1.4); and
   that the skill (Task 1.3) sets the bead back to `in_progress` when a wait
   ends and before a handoff.
3. **The review outlives the hand and wakes it.** Check the wrapper in the
   skill (Decisions, "The review's run") against `commands/close/help.md`'s
   orphan sweep, against `gc mail send`'s refusal of an unknown `--from`, and
   against its refusal of a closed hand's alias, where the exit mail goes to
   the Mayor instead.
4. **The operator can reach the hand.** Remote Control is Claude's. Check
   that nothing in the plan starts a design's hand the operator could not open
   by its name (Decisions, "The hand").
5. **The derivation skill.** derivation-desk lands with Part 1. Check that
   the two agree: the new skill defers to `weforge-method.derivation` for the
   method and says only who does what.

## Decisions this plan makes

The spec leaves these to the plan ("Unverified repository claims", "Left to
the plan"). Each was checked against the live system on 2026-12-19 and
2026-12-20 (weforge-method at 8c38f373, the city at its head, gc 1.5.1, bd
1.3.2), and the briefs build on it.

### The verified claims

| Spec claim | Found | Decision |
| --- | --- | --- |
| 1. `gc session pin`, `gc session wait --on-beads` | `pin` sets a durable override that keeps a session awake; it clears no suspend hold. `wait --on-beads` registers a wait that wakes a session when watched beads close. | `wait --on-beads` does not fit: every design wait ends on mail, not on a bead's close. `pin` may keep an owner-waiting hand's session across a controller start; it is tried in Part 2's live check (Task 2.3), and the key and the pass-over are built regardless, since without them a hand with no session reads gone. |
| 2. Does `--notify` wake a hand | Probed on 2026-12-20 before the build, each time by a detached job with the session variables removed. A live idle Claude rig hand (this change's own): its turn opened within two seconds, with the default sender and with `--from` the hand's own alias. A probe hand suspended by `gc session suspend`: the session resumed and its turn opened 34 seconds after the send, then slept again under its hold. The same hand after `gc session close`: the send was refused, `unknown recipient … session not found`, so the mail was never written. `gc mail send` also refuses a `--from` that names no session. The owed-turn rule in `src/wake.rs` covers only running standing sessions (`standing::NAMES`), so it could not reach a closed hand either. | `--notify` wakes a live idle or suspended hand, and the owed-turn rule is not extended. The exit mail is sent `--from` the hand's alias, since the spec's `--from "review:$SLUG"` is refused (an implementation correction that keeps the wake, as the probes show), and the default sender reads as `human`. Where the send to the hand is refused, the wrapper mails the Mayor instead (Decisions, "The review's run"), and an owner wait whose hand has no session is the boot report's line, for Remote Control, which only the owner needs; a liaison's answer to such a hand is refused when it is sent. A waiting hand's session is suspended, never closed, by anyone who must stop it. |
| 3. The Drive connector on a hand | This change's hand, a Claude rig hand the Mayor started with `gc weforge-method hand`, has the account's Google Drive connector. | Used as it is; no configuration. A Codex hand is not used for a design (see "The hand"). |
| 4. The scratch layout | `gc weforge-method close --help`: a change's scratch is `<scratch>/<slug>/` under the `scratch` key of the environment's workspace file; `/var/mnt/scratch` on Babbie. | The skill writes under `<scratch>/<slug>/`, naming the workspace file's key as where `<scratch>` comes from. |
| 5. The Taildrop target | `tailscale file cp --targets` runs non-interactively and lists the operator's devices; no repository or configuration names a target. The workspace file is read with unknown fields denied (`src/workspace.rs`), so a key there would need a program change. | No device name stands in public text (the Mayor, 2026-12-20): the target is named in weforge-internal's `operations/`, and the city's `AGENTS.md` (Task 2.2) and the skill point there, naming no device; no configuration key and no program. |
| 6. The harnesses' read-only flags and the detachment | `skills/harnesses/` gives the read-only form and the run's model record for Codex and the Antigravity CLI, and has no file for Claude, which reviews a spec derived in the Gemini app wherever the review route gives it. agy's model of record is in the transcript named by the run's `conversation_id`, not in its streams. `close hand` detaches its child with `setsid` and without `GC_SESSION_ID`, `GC_SESSION_NAME`, `GC_ALIAS`, `GC_AGENT` and `GC_DIR` (`src/close/hand.rs`). | The wrapper uses `setsid -f` with those five removed (Decisions, "The review's run"). Task 1.3 adds `skills/harnesses/claude.md`, established on the installed CLI. |
| 7. bd comments on a closed bead | Probed on 2026-12-20 (bd 1.3.2): a comment on a closed bead is taken. | A late Option D note goes on the closed `phase:brainstorm` bead, as the spec says. |
| 8. The design kind's provider under the policy's final table | The table was withdrawn on 2026-12-18 for correction. Under a policy, `gc weforge-method hand` gives a `Works: alone` charge the kind's provider and only a `Works: with a person` charge Claude (`src/hand.rs`); Claude alone opens Remote Control. | A condition on the policy's taking effect (Left to the Mayor): no design's hand is started under the policy unless `policy resolve design` gives Claude, so the phone reaches it. |
| 9. The wait key and the command | `src/wait.rs` owns `weforge.wait.*`; `gc weforge-method wait` writes the proposal's record. | The key is `weforge.wait.on`, its values `owner` and `liaison`. The command gains `gc weforge-method wait <bead> --on <owner\|liaison>` and `gc weforge-method wait <bead> --off` (Task 1.1). |
| 10. The readers | Searched the pack, the city and weforge-commons for the liaison's design duties, `Works: with a person` for a brainstorm and the brainstorm's flow; the review searched the private checkouts. Found beside the spec's list: the city's `city.toml` comment that every brainstorm runs on Fable by the operator's hand; the city's `AGENTS.md` paragraph that the Mayor gives the hand's name through the liaison for the operator to open; the liaison's prompt, which answers a hand's permission prompt in an envoy brainstorm; and a private fragment for hands that sends a brainstorm hand to a reading step before it settles an approach. | The spec's list, plus `skills/README.md`, `docs/roadmap.md` (the desk among the pack's capabilities), ADR 0048's amendment note, the two city texts (Task 2.2) and the liaison's envoy rule (Task 1.5). The private fragment stands: a design's hand settles an approach only where it derives the design itself (the pinch, or private source), and there the step applies as written. |

### The hand

The design's hand is the brainstorm hand the Mayor starts for the change, in
the home rig's worktree on the change's branch, charged `Works: alone` with
the spec's charge text (Design, 2), and closed by whoever merges the change's
last part, as any hand. Today rig hands run on Claude and the city's patch
puts every city hand on Codex, so a design homed in a repository no rig holds
is staged in a rig hand the Mayor chooses until the model policy takes effect
(the liaison's word of 2026-12-19). Staging is about the phone reaching the
hand, never about where the spec lives (the liaison's word of 2026-12-20,
10:26Z, which brings the spec's Design 3 and 6 into line): the session runs
in the rig's worktree, and the hand writes the spec's commits in a worktree
of the home that it makes under `<scratch>/<slug>/home/` from the home's
checkout, on the change's branch, pushes them to the home's forge, and
removes that worktree at the brainstorm's close. The spec keeps its one home. The hand runs at what
the policy gives its kind; until the policy, the city's default model. Under
the policy alone, the Mayor's one-tier move down (`gc weforge-method hand …
--move down --reason <text>`) is the Mayor's call for a coordinating hand;
today's table refuses `--move`.

A waiting hand is restarted by `gc weforge-method hand <rig> <slug>
--no-attach` with its bead still `blocked`: Task 1.4 lets the command find a
`blocked` charge, so that under the policy it keeps the bead's kind and its
`Works: alone`, and the prompt's step 3 finds the bead where the hook does
not.

A design whose designer needs material that may not go outside the host sends
none of it to the Gemini app (the spec's scope and public-only boundary): it
takes the in-city route, on which the hand derives it in the city by the
derivation skill's method, reading the live checkouts, and cuts no packet. It
is not a pinch: the operator's questions still go to the operator. The packet
skill's `--allow-private` is never used for a change design's packet.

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
    trap '\''rc=$?
      s="review $N finished for $SLUG (exit $rc)"; m="exit=$rc out=$OUT meta=$META"
      gc --city "$CITY" mail send "$HAND" --from "$HAND" --notify -s "$s" -m "$m" \
        >>"$META" 2>&1 ||
      gc --city "$CITY" mail send mayor --notify -s "$s; $HAND has no session" \
        -m "$m" >>"$META" 2>&1'\'' EXIT
    timeout --kill-after=60 "$BOUND" <the harness command> </dev/null >"$OUT" 2>"$META"
  ' </dev/null >/dev/null 2>&1
```

`<the harness command>` is, under the policy, what
`weforge-method.harnesses` says for the provider: `gc weforge-method policy run
critique --provider <provider> --city "$CITY" -- <read-only arguments>` where
the pack starts it, and where that skill has it started directly, its own
command with the model and effort that `policy resolve critique` names. Before
the policy it is the harness's own command with its model and effort from
`route show`.
The mail's diagnostics are kept in `$META`. Where the hand has no session the
send to it is refused (claim 2), and the Mayor, told instead, restarts the
hand as "The hand" says, which reads the run from its scratch paths. The
bound is 90 minutes for a review and 180 for a pinch derivation (`agy` on
Neon, with `--print-timeout` set to the same bound); the bead's due time is
the bound plus 15 minutes. `$OUT` and `$META` are `review-<n>-out.md` and
`review-<n>-meta.log` under `<scratch>/<slug>/`.

The model that ran is read where the harness's file in
`weforge-method.harnesses` says: Codex's header in `$META`; agy's transcript
under the `conversation_id` its JSON answer in `$OUT` names; Claude's as
`skills/harnesses/claude.md` (Task 1.3) gives it. A run whose record does not
show a model of an admitted family is not counted as the review, and the
hand runs it again or asks the Mayor.

### The operator's question

The skill gives the form of the bead's note (the question, why it is the
operator's, the options with their trade-offs, the hand's recommendation
first) and of the pointer mail to the liaison (`operator question: <slug>`,
naming the hand's Remote Control name and the bead's note, and carrying no
spec or review). The liaison's prompt (Task 1.5) takes it as an item and
brings it at the operator's next exchange, never by an alert the operator did
not ask for and never through escalate.

The bead's note and the pointer mail hold only what public text may; where
the question cannot be put so, the hand stops and asks the Mayor.

Every transition back to the hand is a mail with `--notify` that opens its
turn, and the hand acts on it as the spec's Design 4 and 6 say:

- **The operator's answer through the liaison:** the liaison records the
  answer and its reason on the `phase:brainstorm` bead and mails the hand;
  the hand clears the wait, sets `in_progress`, and goes on from the answer.
- **The operator's answer in the hand's session first:** the hand records the
  decision and its reason on the bead, clears the wait, and mails the liaison
  (`operator question answered: <slug>`) so that it closes its item.
- **Approval:** `spec approved: <slug> <approved-sha>`; the hand checks the
  SHA against the commit it sent before it stamps, and a mismatch is put back
  to the liaison, not stamped.
- **Revision:** `spec revision needed: <slug>`; the hand clears the wait,
  reads the corrections on the bead, revises, has the revision reviewed again
  where it went beyond the corrections, and asks for approval again.
- **Mail already present at a restart** is read before anything else, by the
  prompt's mail step, and acted on as above.
- **A reply with no mail:** the liaison writes each reply on the bead, under a
  fixed first line, before it mails it, and the hand reads the newest at a start
  and applies it unless its own note says it has; an approval is applied only
  when the bead is closed.

### The brainstorm's close

On approval the hand stamps the spec (`<final-sha>`), rewrites the change's
epic brief, and then, in this order: for a no-rig home, pushes the branch and
removes the home's worktree under the scratch; sends its outcome mail to
`mayor` with `--notify`, saying that the `phase:brainstorm` bead closes next and
naming `<approved-sha>` and `<final-sha>`; and, as its last act, closes the bead
with both commits in its reason. The hand's prompt sends the outcome mail before the last
bead closes because that close can start the hand fresh, and a fresh start
must not eat the mail (the liaison's word of 2026-12-20, 10:26Z, which brings
the spec's Design 6, step 3 into line).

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
it, the hand command's finding of a `blocked` charge, the skill a design's
brainstorm hand works by and the Claude harness's file, the changes to the hand's,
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

**Read first:** this plan's Global Constraints, and its Decisions "The
verified claims" (claim 9) and "The wait"; the spec's Design 4.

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

**Read first:** this plan's Global Constraints, and its Decisions "The
verified claims" (claims 1, 2 and 9) and "The wait"; the spec's Design 4 and
its Testing Strategy's "The watch".

In `hands()`, where a bead whose `wait::Record` holds a proposal is passed
over, pass over too a bead whose record holds `on`, keeping what the sweep
read of the bead as that point does. Collect the aliases of hands that hold a
bead whose record says `owner` and have no session, beside `unsessioned`, and
give them to the boot report, which adds one informational line for them,
`Hand <alias> waits on its owner and has no session; start it again with
--no-attach to restore Remote Control.`, outside its failed checks, so a
start whose only such hands are these still reads clean. The clean report's
summary, which says every hand's bead has a session, is worded so that it
stays true beside that line (every hand's bead has a session or names its
wait).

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
live idle hand whose `blocked` bead has a due time not yet passed gets
neither the quiet mail nor the dated mail; a `blocked` bead with a due time
passed draws the existing dated mail; a boot report with one owner-waiting
hand and no session prints the informational line, reads clean, and its
summary does not say that every hand's bead has a session; the room case with the design meter behind and the one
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
- Create: `skills/design-desk/SKILL.md`, `skills/harnesses/claude.md`
- Modify: `skills/README.md`, `skills/harnesses/SKILL.md`, `tests/skills.rs`

**Brief:**

**Read first:** this plan's Global Constraints and every section of its
Decisions; the spec's Design 1 to 7.

`skills/design-desk/SKILL.md`, with front matter `name: design-desk` and a
description that begins "Use in a change's brainstorm hand charged to derive
its design", says how that hand does its work. It defers to
`weforge-method.derivation` for the method (the brief, the spec's form, the
review's brief and checks, how a finding is checked), to
`weforge-method.packet` for the packet's cut and audit, and to
`weforge-method.harnesses` for each harness's read-only form and run record,
and says only what is the hand's. Its sections render the spec's Design 2 to
7 and this plan's Decisions as instructions:

1. **The hand and its charge.** The hand is the design's desk for its whole
   brainstorm; `Works: alone`; the operator may enter in Remote Control, and
   what they give crosses as the hand's prompt says; change designs only. For
   a home no rig holds, the home's worktree under the scratch (Decisions,
   "The hand").
2. **Readiness and the route.** The readiness test; the public-source gate
   before any packet is cut: a design whose designer needs material that may
   not go outside the host takes the in-city route, derived by the hand from
   the live checkouts, by the derivation skill's method, with no packet cut
   and nothing of it sent to the app; otherwise the app route by
   default; the pinch only on the Mayor's call, run as "The review's run"
   with `agy` on Neon, its answers labeled answered from silence.
3. **The packet.** The brief to `<scratch>/<slug>/`; the cut by
   `weforge-method.packet` once its design kinds work, with a public `--dest`
   and never `--allow-private`, and by hand by the spec's rules until then;
   Taildrop to the target named in weforge-internal's `operations/`, which
   the skill points to and does not name; the note on the bead;
   the wait on the owner.
4. **The spec back.** The operator's one message; the Doc read through the
   Drive connector, or text pasted or given by path; `returned-spec-raw.txt`;
   the headings and every code span restored against the raw export; the
   public-text pass; the one-line ask for the app's model only where nothing
   names it; the commit, in the home (section 1).
5. **The waits.** This plan's Decisions "The wait", whole, and that a waiting
   hand's session is suspended, never closed (claim 2).
6. **The review.** The review's brief, with the live repositories as they
   stand when it runs and the session's own record where one exists, which is
   never the returned text, each as the derivation skill's "What may go where"
   allows; the report kept in the change's scratch as a private record; the
   reviewer's provider by family (Design, 5); the Mayor
   asked where more than one or none remains; "The review's run", whole,
   with the Mayor as the exit mail's fallback; the model that ran read from
   the run's record where the harness's file says, and a run that does not
   show an admitted family's model run again.
7. **The triage.** Each finding checked against its evidence, the live files,
   the session's record or the brief; a brief that frames the wrong problem
   corrected and the design derived again, with a further session record; the
   spec revised with every change in its body; "The outside review";
   `Answered from silence`; a second review where the revision went beyond
   the findings, excluding the hand's family too; `packet audit` and
   `packet miss add` once the packet builder cut the packet.
8. **The operator's question.** This plan's Decisions "The operator's
   question", whole, with each transition back to the hand.
9. **Approval and the close.** The two commits, the mail to the liaison, the
   wait on the liaison, the approval and revision transitions, and on
   approval this plan's Decisions "The brainstorm's close", in its order.
10. **The session record.** The spec's fixed form (Design, 7); a late
    Option D note as a `Design session cost note` on the closed
    `phase:brainstorm` bead (claim 7).

`skills/harnesses/claude.md` gives Claude Code's print-mode review as the
other harness files give theirs: the read-only form, stdin from `/dev/null`,
how a run names its model and effort, and where its record shows the model
that ran, each fact established on the installed CLI by its help and one
run, with the version it was checked on. `skills/harnesses/SKILL.md` lists
it.

`skills/README.md` lists `weforge-method.design-desk` in its table and its
list of the pack's skills. `tests/skills.rs` gains
`the_design_desk_skill_is_present_under_its_name`: the skill's front matter
names `design-desk`, and the skill names `weforge-method.derivation`,
`weforge-method.packet`, `weforge-method.harnesses`, `gc weforge-method wait`,
`--on owner`, `--on liaison`, `--status blocked`, `--status in_progress`,
`--notify`, `GC_SESSION_ID`, `returned-spec-raw.txt`, `--allow-private` and
`Design session record`, and names no model ID (no `claude-`, `gpt-` or
`gemini-` token); and the harnesses skill names `claude.md`.

Verify: `cargo test --test skills --test links --test pack`, then clippy and
fmt.

Commit: `Give a change's brainstorm hand the design desk's skill`.

- [ ] **Step 1: the failing test.**
- [ ] **Step 2: the skill.**
- [ ] **Step 3: the Claude harness file, from its help and one run.**
- [ ] **Step 4: the READMEs**; expected: the tests pass.
- [ ] **Step 5: clippy, fmt, commit.**

#### Task 1.4: the hand's prompt, the handover and the packet skill

**Covers:** 4

**Files:**
- Modify: `src/hand.rs`, `commands/hand/help.md`, `tests/hand_command.rs`,
  `agents/hand/prompt.template.md`, `skills/handover/SKILL.md`,
  `skills/packet/SKILL.md`, `tests/prompt.rs`

**Brief:**

**Read first:** this plan's Global Constraints, and its Decisions "The
verified claims" (claims 2 and 8), "The hand", "The wait" and "The
brainstorm's close"; the spec's Design 2 and 4.

`src/hand.rs`: `alias_beads` lists the beads assigned to the alias that are
open, in progress or `blocked`, so that under a policy a hand restarted while
its bead waits keeps the bead's kind and its charge's `Works:` instead of
being refused for want of `--kind`. `commands/hand/help.md` says so where it
describes the charge's lookup. `tests/hand_command.rs`, by its existing
policy fixtures: a `blocked` `phase:brainstorm` bead whose charge says `Works:
alone` resolves kind `design` and the kind's provider with no `--kind`, and
two assigned beads, one `blocked`, are refused as today's two are.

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
their misses; the daily circle's formulations stay the liaison's. A change
design's packet goes to the Gemini app, so it is cut to a public `--dest`
and never with `--allow-private`; a design on the in-city route is not cut at
all (Decisions, "The hand").

The prompt's rule that the outcome mail goes before the last bead's close
stands: it is the order "The brainstorm's close" takes.

`tests/prompt.rs` gains a test that the hand's rendered prompt names
`weforge-method.design-desk` and names both `in_progress` and `blocked` in
step 3's search. No test asserts wording.

Verify: `cargo test --test hand_command --test prompt --test skills --test
links --test pack`, then clippy and fmt.

Commit: `Let a hand that works alone take the operator's word, and find its held bead after a restart`.

- [ ] **Step 1: the failing tests.**
- [ ] **Step 2: the charge's lookup and its help.**
- [ ] **Step 3: the prompt.**
- [ ] **Step 4: the handover and packet skills**; expected: the tests pass.
- [ ] **Step 5: clippy, fmt, commit.**

#### Task 1.5: the Mayor's fragment and the liaison's prompt

**Covers:** 5

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`,
  `agents/liaison/prompt.template.md`, `tests/fragment.rs`

**Brief:**

**Read first:** this plan's Global Constraints, and its Decisions "The
hand", "The wait", "The review's run", "The operator's question" and "The
brainstorm's close"; the spec's Design 2, 4 and 6.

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
  informational line names a hand to start again with `--no-attach`, its
  bead left `blocked`; a waiting hand's session is suspended, never closed,
  since mail to a closed hand's alias is refused.
- **A review's exit for a hand with no session**: mail `review <n> finished
  for <slug> … has no session` is the Mayor's cue to start that hand again.
- **A reviewer's provider**: a hand that asks which provider reviews its
  spec is answered from the meters, by mail with `--notify`.

The liaison's prompt (`## What you do`, what it says of approvals, and `## A
prompt you are told of`):

- packets for change designs are cut by the change's brainstorm hand; the
  liaison cuts packets for the daily circle's formulations;
- the liaison approves a finished spec a brainstorm hand sends, checking the
  spec at the commit the mail names and the triage, and mails the hand with
  `--notify` either `spec approved: <slug> <approved-sha>` or `spec revision
  needed: <slug>` with the corrections on the bead, pointing at part 5 of the
  derivation skill for how an approval is grounded;
- a hand's question for the operator is taken as an item and brought at the
  operator's next exchange with the hand's recommendation; no alert unless
  the operator asked for one; never through escalate; the operator's answer
  and reason are recorded on the bead and the hand mailed; a hand's mail that
  the operator answered in its session closes the item;
- the rule that the liaison answers a permission prompt in an envoy
  brainstorm is kept for a hand it works in with the operator's word, and a
  design's brainstorm hand, which works alone, is not one: its prompts are
  the Mayor's.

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

**Read first:** this plan's Global Constraints and its Decisions "The
records"; the spec's Context, Design 1 and "The records".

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
policy takes effect, its spec written in the home; and one line saying that
the Taildrop target the city's sessions send packets to is named in
weforge-internal's `operations/`, naming no device. The paragraph that has the Mayor give the
operator the hand's name through the liaison, and every restart find its
work on the hook, says instead that a design's hand needs no word to the
operator until it holds the packet, and that a waiting hand finds its
`blocked` bead by its prompt. `city.toml`'s comment on the Mayor's patch, that
every brainstorm runs on Fable by the operator's hand, says that a derived
design's brainstorm runs in its hand at what the city gives that hand. Done
when `gc lint .` passes and the commit is pushed.

#### Task 2.3: the live check

Worked by a hand on a test change (slug `design-desk-trial`, its epic and
`phase:brainstorm` bead filed by the Mayor and closed after), in the
`weforge-method` rig. It changes no repository file; its record is a note on
its bead and an empty commit on the city's `main` naming what was verified.
Each case is seen to pass, with its output noted. A case that fails is noted
with its output, the Mayor files its fix, and the task stays open until the
case passes, since Part 3 waits on this task:

1. A public-only packet cut by hand and sent by Taildrop reaches the phone.
2. With the bead's record `--on owner` and the bead `blocked`, two sweeps with
   the hand live and idle, two with its session suspended, and two with no
   session, send no quiet or gone mail; the next controller start's boot
   report shows the informational line and reads clean.
3. The hand restarted by `gc weforge-method hand … --no-attach` with its bead
   still `blocked`: it finds the bead by its prompt's step 3 and idles in its
   wait. `gc session pin` on the waiting hand across the controller start:
   whether it brings the session back with no Mayor step; where it does, the
   Mayor files a quick fix to the fragment's restart line.
4. A short exported Doc with headings and code spans damaged as the Docs
   export damages them, read through the Drive connector: headings and every
   code span restored against `returned-spec-raw.txt`.
5. A background review by "The review's run" through the review route's
   harness, the hand's session suspended and woken mid-run: the run survives,
   its exit mail opens the hand's turn, and the run's record shows the model
   that ran. A second run whose record shows no model is not counted.
6. A review that exits while the hand has no session, and one bounded to a
   minute so that it fails: each exit mail reaches the hand, or, with no
   session, the Mayor, and `$META` holds the mail's diagnostics.
7. An operator question by the skill: answered once through the liaison and
   once directly in the hand's session, each clearing the wait and closing
   the liaison's item.
8. The session record written; `approve spec` mail opens the liaison's turn;
   a `spec revision needed` round, then `spec approved` mail opens the
   hand's; the close in "The brainstorm's close"'s order, the outcome mail
   seen before the bead's close; a late Option D note on the closed bead.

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

**Read first:** in weforge-method, this plan's Decisions "The hand" and "The
brainstorm's close", and the spec's Design 1 and "The records" (its
weforge-commons item); the plan and spec are on weforge-method's `main`, at
the paths the epic's requirements name.

In moment 2, the brainstorm, the sentences on who prepares, reviews and
approves a design say that a derived design's brainstorm hand prepares it,
cuts its packet, has it reviewed by another family and triages the review,
records the design's session on the brainstorm bead, and closes the phase
bead once the liaison approves the finished spec on that record; the
operator approves directly a spec they shape in a hand themselves. No other
moment changes, and no ADR of weforge-commons is amended.

Verify: the repository's checks as its `Checks:` line gives them.

Commit: `Say that a derived design's brainstorm hand prepares and triages it`.

- [ ] **Step 1: the moment's sentences.**
- [ ] **Step 2: the checks, commit.**

## What each part needs before the sling

| Part | Before it starts |
| --- | --- |
| 1 | this plan and the spec on weforge-method's `main`; after the real `derive`, the Mayor reads each task bead's description and `tasks.md` before the sling, since `--dry-run` renders neither |
| 2 | Part 1 merged; for Task 2.2, the Taildrop target named in weforge-internal's `operations/`; for Task 2.4, derivation-desk merged |
| 3 | Task 2.3 closed with every case passing; the derived bead read as for Part 1 |

## The spec's completion condition, mapped

| Condition | Evidence |
| --- | --- |
| 1. Part 1 merged, `nix flake check` passing, deployed with `pin --check` printing `level:` | Part 1; Task 2.1 |
| 2. The city's `AGENTS.md` and any wiring, and CONTRIBUTING, merged | Task 2.2; Part 3 |
| 3. A real design end to end on its own hand | Task 2.4, with Task 2.3 as its rehearsal |
| 4. Every unverified claim resolved in the plan | Decisions, "The verified claims"; claims 2 and 7 settled by probes before the build; claim 1's `pin` closed by Task 2.3; claim 8 a condition on the policy (Left to the Mayor) |

## Left to the builder

Within the spec and the Decisions above: the wording of the skill, the
prompts, the fragment, the handover and packet skills, the ADR, the roadmap's
line, the departures entry, the city's paragraph and CONTRIBUTING's
sentences, within what each brief says they carry; the internal shape of the
code in Tasks 1.1, 1.2 and 1.4.

## Left to the Mayor

The Mayor approved this plan on 2026-12-20 and recorded its answers on the
city's design-desk epic; they are written in below as decided.

- **Parts 1 and 3's convoys**, made with `gc weforge-method derive
  docs/superpowers/plans/2026-12-19-design-desk.md --part 1` and `--part 3`,
  and slung with the variables each prints, Part 3's after Task 2.3 closes.
- **Part 2's tasks**, filed in the city's scope in the order given, each
  blocked by the one before; Task 2.1 labeled `deploy`.
- **The review's kind.** Decided: a spec's review is of the kind `critique`.
- **The Taildrop target.** Decided: no device name stands in public text.
  The target is named in weforge-internal's `operations/`, and Task 2.2's
  `AGENTS.md` line and the skill point there, naming no device.
- **The design kind's provider**, a condition on the model policy's taking
  effect, which stands as written: no design's hand is started under the
  policy unless `gc weforge-method policy resolve design` gives Claude, the
  provider whose hands the phone reaches (claim 8).
- **Designs before derivation-desk merges**, a condition that stands as
  written: until it does, the Mayor runs no ordinary design through its hand
  beyond Task 2.3's trial; Task 2.4 is the first, after it.
- **The route audit** Part 1's merge opens for `agents/`.
- **The order against derivation-desk.** Decided: whichever merges second
  applies its change to the text it finds; derivation-desk edits
  `skills/derivation/SKILL.md` and may touch the liaison's prompt or the
  Mayor's fragment.
- **The record's number.** Decided: the ADR is 0050.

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

The plan at 4397fa84 was reviewed on 2026-12-20 as a critique by Codex, read
only, with the review route's Codex model; its record shows gpt-6.2-sol at
reasoning effort medium. The report is kept beside this plan as
`2026-12-19-design-desk-review.md`. Verdict: approvable after revision; four
blocking findings, four should-fix and one minor. Each was checked against
the live files before it was decided, and two were settled by probes on
Babbie the same morning (claims 2 and 7). Two met the approved spec against
the live system and went to the liaison, whose word of 10:26Z, its own
judgment, is written in. No finding changes the spec's intent.

1. **Blocking: a blocked hand's restart under the policy, and its provider.**
   Taken. `alias_beads` in `src/hand.rs` lists only open and in-progress
   beads, so under a policy the restart of a waiting hand was refused for
   want of `--kind`. Task 1.4 adds `blocked` to the lookup, with its test;
   `--move` is qualified to the policy; claim 8 becomes a condition on the
   policy's taking effect (Left to the Mayor).
2. **Blocking: the wake of a hand with no session.** Taken, with the trials
   moved before the build as the spec asks. Probes: `--notify` wakes a
   suspended hand, and mail to a closed hand's alias is refused. The wrapper
   keeps the mail's diagnostics and falls back to the Mayor; a waiting
   hand's session is suspended, never closed; Task 2.3's cases must pass
   before Part 3. The owed-turn rule is not extended, since it reaches only
   running sessions and could not wake a closed one.
3. **Blocking: the derived briefs carry no Global Constraints or Decisions.**
   Taken. `derive` puts only the text under a task's heading in its bead;
   each brief now opens with a Read first line, and the Mayor reads the
   derived beads before a sling. The reviewer's dry runs failed on the
   placement of `--city`, not on the plan; this plan's own dry runs pass.
4. **Blocking: private source and a home with no rig.** Taken. The skill
   gains a public-source gate, and a change design's packet is never cut with
   `--allow-private`. The no-rig home went to the liaison: the spec's commits
   go to a worktree of the home under the scratch, the session staying in the
   rig's worktree (Decisions, "The hand").
5. **Should-fix: the derivation skill's old flow during the overlap.** Taken
   another way. The skill names the three points where it governs a design's
   hand until derivation-desk lands, and the Mayor runs no ordinary design
   through a hand before it merges; no further gate is built.
6. **Should-fix: each admissible reviewer's run and record.** Taken. Task 1.3
   adds `skills/harnesses/claude.md`; "The review's run" says where each
   harness's model of record is read, passes `--city` to `policy run`, and
   Task 2.3 checks a failed run and a run with no model shown.
7. **Should-fix: the question and approval transitions.** Taken. Decisions
   "The operator's question" gives every transition back to the hand; the
   close's order went to the liaison, who kept the hand prompt's order, the
   outcome mail before the close (Decisions, "The brainstorm's close"); the
   liaison's envoy permission rule is scoped in Task 1.5.
8. **Should-fix: readers and the late note.** Taken. Task 2.2 carries the
   city's `city.toml` comment and its `AGENTS.md` restart paragraph; Task 3.1
   carries packet ownership and the session record; Task 2.3 checks code
   spans; the private fragment's disposition is in claim 10. The late note's
   fallback to the epic is dropped, since bd takes a comment on a closed
   bead (claim 7).
9. **Minor: the boot report's clean summary and the future-due case.**
   Taken in Task 1.2.

No book, author or title of the library is named in the plan, the spec or
the report, and the reviewer found the Library section's reasons specific to
this design.
