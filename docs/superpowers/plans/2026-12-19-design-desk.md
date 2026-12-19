# design-desk: implementation plan

Date: 2026-12-19, revised the same day for the operator's correction. Status:
planned by the design-desk hand, alone, from the spec the liaison approved on
2026-12-19, read through its section "The outside review", which is the
liaison's triage and governs wherever the spec's body differs from it; the
triage carries the operator's correction of 2026-12-19 (a hand per design),
which governs the triage above it. To be reviewed by a model of another
family than its author's before the Mayor approves it (The review's round).
Parts 1 and 2 pass `gc weforge-method derive --dry-run` against the spec.
Slug: `design-desk`. Home: weforge-method, the WeForge pack.

> **For agentic workers:** Parts 1 and 2 are rig parts built by the
> dispatched path (`superpowers-build-from-convoy` over one convoy each,
> slung by the Mayor). A task's bead carries its brief, and the brief is read
> with this plan's Global Constraints and Decisions; nothing else of the plan
> is needed. Part 3 is the city's, worked by a hand and by the Mayor, each
> task filed and charged by the Mayor (Parts, in order). Steps use checkbox
> (`- [ ]`) syntax.

**Goal:** a change whose design is derived in the designer's app is prepared,
reviewed and triaged by its own brainstorm hand, in the background, so that
the design does not wait on the liaison's conversation, while the operator
works with that hand when they have a window and the liaison keeps the
approval of a finished spec.

**Architecture:** nothing new is declared and no program is added. The desk
is the brainstorm hand the Mayor already starts for each change, in the home
rig's worktree on the change's branch, reached by the operator in Remote
Control by its name. A pack skill, `weforge-method.design-desk`, gives that
hand its acts: the readiness test, the packet cut with `gc weforge-method
packet`, the work with the operator in their window, the review by another
family run in the background, the triage, the request for the liaison's
approval and the close. The design's thread is the hand's notes on its
`phase:brainstorm` bead; a wait is that bead's `blocked` status, which the
Mayor's sweep reads as waiting; the design session's record is a comment on
the bead at close. The Mayor's fragment, the liaison's prompt,
weforge-commons' CONTRIBUTING and the city's `AGENTS.md` learn the changed
flow, and the pack records it in ADR 0050, amending ADR 0048.

**Tech Stack:** Markdown skills, prompts and records in the pack; Rust 1.98.1
tests in the pack's crate (`tests/`), no new crate and no change under
`src/`; bd 1.3.2 for the stores; Gas City 1.5.1 for hands, mail and Remote
Control; Nix flakes for `nix flake check`.

**Spec:** `docs/superpowers/specs/2026-12-19-design-desk-design.md`
(weforge-method), cited as "the spec", its triage as "the triage, #n" for
finding n of "The outside review", and the operator's correction there as
"the correction".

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
- **No program changes.** Nothing under `src/` changes, so the pin carries
  Part 1's merge to the city and no deploy is needed. A task that finds it
  needs a change under `src/` stops and says so on its bead.
- **What tests never freeze.** No test asserts the wording of
  `skills/design-desk/SKILL.md`, `agents/liaison/prompt.template.md`, the
  Mayor's fragment or the records (the standing decision of 2026-11-19).
  Tests check structure, pointers (a skill's or command's name that must be
  present) and what must be absent. Every existing assertion in
  `tests/fragment.rs`, `tests/liaison.rs`, `tests/packet.rs`,
  `tests/skills.rs`, `tests/what_and_how.rs`, `tests/operator_intent.rs` and
  `tests/pack.rs` stays as it is.
- **The public pack.** Nothing in the pack's files, tests, commits or ADR
  names a host, a home path, a private repository, a private file's name or
  contents, a store ID or a book. The liaison's prompt names no harness,
  provider or model (`tests/liaison.rs`,
  `the_prompt_names_no_tool_host_person_or_path`). The skill may name the
  harnesses and the designer's app, as `skills/derivation/SKILL.md` and
  `skills/harnesses/SKILL.md` do, and names no model ID.
- **Public text.** Every bead, mail, patch and commit message names the
  change by its slug, `design-desk`, never by a store ID. Commit subjects are
  one imperative sentence with no prefix and no attribution lines. No
  em-dashes. Words a person reads are plain American English with the serial
  comma (weforge-commons ADR 0037).
- **Records.** The pack's record takes the next free number in `docs/adr/`
  at the build (`git fetch` and `rad sync --fetch` first; 0050 at this
  plan), is Proposed until a release contains it (ADR 0001), and names no
  model or version (ADR 0007). Historical records under `docs/adr/`,
  `docs/evidence/` and `docs/superpowers/` keep their words, apart from the
  one-line amendment note Task 1.3 adds.
- **One chain.** A part's blockers form one chain: each task is blocked by
  the one before it alone. A task ends with one commit.

## Review Focus

Inputs the spec implies that no single task's tests exercise by themselves.

1. **A wait reads as waiting.** A desk hand that waits days on the
   operator's window is live, its bead `blocked`, and the sweep reads it
   neither quiet nor gone (Decisions "The wait"; `src/wake.rs`, `hands` and
   `waits_on_store`). Check the skill and the Mayor's fragment against the
   sweep's cases: a live hand whose bead is blocked is not quiet; a hand
   whose session is closed while its bead is claimed is gone; the hook
   adopts only an in-progress bead.
2. **The operator can reach the hand.** Remote Control is Claude's, and a
   rig hand runs on Claude in the city today (Decisions "The hand"). Check
   that nothing in the plan starts a desk hand that the operator could not
   open by its name.
3. **A hand that works alone, with the operator in its window.** The hand's
   charge says `Works: alone`, and the operator speaks in it in their window.
   Check that the skill's reading of the hand's prompt for that exchange
   (Decisions "The hand") neither gates the work on the operator nor drops
   what they decide there.
4. **The derivation skill.** Parts 1 and 5 of `weforge-method.derivation`
   still give the old flow, and derivation-desk changes them. Check that
   this plan's skill defers to the derivation skill for the method and says
   only who does what, so that the two agree once derivation-desk lands.

## Decisions this plan makes

The spec leaves these to the plan ("Left to the plan", "Unverified
repository claims"), and the triage and the correction move more to it. Each
is taken here, and the briefs build on it.

### The spec read through its triage and the correction

What of the spec's body and its first triage is void, and what stands in its
place:

| The spec's body or triage | By | In this plan |
| --- | --- | --- |
| A Rust program `weforge-desk`, `<city>/.gc/weforge-desk/`, its ten states, ledgers and tests (3.4, 3.7, 4) | #4 | The design's phase bead: its notes, its status and a record comment (Decisions below) |
| A standing named session, its declaration, its fresh mode and its restarts (3.2; #1, #2, #6, #12) | the correction | The change's brainstorm hand, which the Mayor starts as today |
| The item store generalized beyond the liaison (#4) | the correction | Nothing: one hand holds one design |
| The desk's model at heavyweight (3.3; #7) | the correction | Whatever the Mayor routes for the hand's kind of work |
| A queue held at the desk, and its cutover (3.6, 6, 7 item 3) | the correction | The Mayor's open brainstorm phase beads, each opened at its hand as the gate allows |
| The inbox, its watcher, the outbox and a Taildrop root helper; host work (3.5, 3.6 Step 3, 6) | #3, #14 | No host change: packets go by `tailscale file cp`; a spec returns by Drive, or a paste (The transport) |
| The desk reads the meters to pick a reviewer (3.3, Answered from silence #3) | #9 | The review group's current route, skipping the author's family (The reviewer) |
| A review as a bounded foreground call (3.5) | #3 | A background run that mails the hand on its exit |
| The alone route as the Mayor dispatching a hand (#13) | the correction | The hand is already the Mayor's dispatch: it derives an alone design itself (The routes) |
| "No changes to weforge-commons ADRs or CONTRIBUTING.md required" (5, item 3) | #5 | Part 2 changes CONTRIBUTING's moment 2; ADR 0048 is amended; the Mayor's fragment is `template-fragments/weforge-method-mayor.template.md` |
| The derivation skill's parts 1 and 5 | #5 | Not this plan's: the change derivation-desk, built beside this one |
| `--allow-private` never used | #10 | Never for the circle's work, which is not the desk's; a design whose spec lands in a private repository takes packet-builder's destination gate |

### No new program, and no change under src/

The standing decision on mechanisms the city already has (2026-11-17) asks
the plan to carry the desk on existing ones and to add a program only for
what they cannot hold, with the reason recorded (the triage, #4). Every
outcome the spec's sections 3.4 and 3.7 serve is carried without one:

- **Each design distinct.** One hand holds one design, in its own worktree
  on its own branch, so no design's readings meet another's.
- **The thread and its state.** The phase bead holds the hand's notes, its
  assignee and its status, readable by the Mayor, the liaison and the
  operator. A hand writes where its work stands on that bead already.
- **A wait.** The bead's `blocked` status, which the sweep already reads as
  waiting (The wait).
- **The record that outlives the session.** A comment on the phase bead,
  backed up with the city's store.
- **The automatic figures.** Each is one shell command over a file the hand
  holds: `wc -c`, `grep -c`, and the packet's manifest and ledger.

Nothing was found that the hand and its bead cannot hold, so no program is
added and nothing under `src/` changes. The pin carries Part 1's merge to the
city, so the change needs no deploy, as the Mayor's opening note expected.

### The verified claims

The spec's "Unverified repository claims" and the correction's open points
were checked on Babbie on 2026-12-19:

1. **The hand.** `gc weforge-method hand <rig> <slug>` makes the worktree
   `weforge-method.<slug>` in the rig's `worktrees` directory on the branch
   `<slug>`, and takes the hand's kind from its bead's phase: `brainstorm` is
   `design` (`commands/hand/help.md`). A Claude hand opens Remote Control
   under `<slug> · <rig>`. In the city today every rig hand runs on Claude,
   and the city's own hands run on Codex by the city's patch of
   `weforge-method.hand`. The city's `AGENTS.md` already runs a change's
   brainstorm this way: the Mayor charges and starts the hand and gives the
   operator its name through the liaison, and the operator opens it by that
   name.
2. **The wake's sweep** (`src/wake.rs`, `hands`). A live hand whose charge
   says it works alone is quiet after the quiet limit unless its bead is
   `blocked` or has a blocking dependency on an open bead
   (`waits_on_store`); a hand whose charge says it works with a person is
   never quiet. A bead that is `in_progress` or `blocked`, or was started,
   counts as claimed, and a claimed bead whose hand has no session or a
   stopped one (suspended or closed) is reported gone every hour, whatever
   its status. That last case is a filed and accepted bug of the wake's,
   which this change does not need fixed (The wait). The hand template sets
   no idle timeout, so a hand is not put to sleep while it waits.
3. **The hook.** `gc hook --claim` adopts an assigned bead only when it is
   `in_progress` (Gas City's `hookClaimExistingAssignment`), so a hand
   started fresh while its bead is `blocked` finds its hook empty.
4. **The Mayor's text.** The Mayor's duties are
   `template-fragments/weforge-method-mayor.template.md`. Its section "The
   change and its phase beads" already says that the brainstorm's session
   closes its phase bead on the approved spec and rewrites the epic's brief.
5. **The model policy.** The city's `capacity.toml` has no `[policy]` yet.
   The review group's current route is read with `gc weforge-method route
   show`, whose `review` line names the group's model; the group's standing
   models are `standing` under `[groups.review]` in `capacity.toml`.
6. **The packet builder.** `gc weforge-method packet` has no gate on the
   session that runs it, and `weforge-method.packet` serves any session that
   cuts a packet for a design. Design kinds wait on packet-builder Part 2b.
7. **Who files a proposal.** `gc weforge-method escalate` is the Mayor's
   tool, and a hand sends nothing to the operator
   (`commands/escalate/help.md`). So a question for the operator reaches the
   Mayor by mail, and the Mayor files it (the triage, #8).
8. **The record's number.** `docs/adr/` ends at 0049 on `main` at
   `8c38f373`; the next free number is 0050.
9. **The plan's worktree.** The plan's hand reuses the brainstorm hand's
   worktree and branch, since `gc weforge-method hand` reuses a worktree git
   lists (`commands/hand/help.md`).

### The hand

A change whose design is to be derived opens at its brainstorm hand, which
the Mayor starts under the brainstorm's gate, as it starts every brainstorm
hand now, in the home rig, with `--no-attach`. The charge on the
`phase:brainstorm` bead says `Works: alone` and names the skill
`weforge-method.design-desk`; the Mayor gives the operator the hand's name
through the liaison, as now. The hand runs on what the Mayor routes for the
`design` kind (the correction).

The operator reaches the hand only by Remote Control, which is Claude's. A
rig hand runs on Claude in the city today, so every desk hand in a rig can be
opened. A home that no rig holds would take a city hand, which the city's
patch puts on Codex; and once the city's policy lands, a hand whose charge
says `Works: alone` takes its kind's provider from the table. Both are Left
to the Mayor.

The charge says `Works: alone` because the hand prepares, reviews and
triages with no one in the chair, and the sweep must read its idleness by its
waits. When the operator opens the hand in their window, a person works in
it for that exchange: the hand answers them, and what they decide there
crosses as the hand's prompt says it does where a person works with a hand,
written on the phase bead with its reason. Nothing of the hand's work waits
for the operator to open it.

### A design's thread on its phase bead

The hand writes its thread as notes on the phase bead in the city's scope
(`gc bd --city <city> note`). Each step it finishes is a note whose first
line is `desk: <stage>`, and whose following lines say what was done and
what comes next, so that a hand started fresh begins from them. The stages,
in order:

| Stage | Meaning |
| --- | --- |
| `taken in` | the bead claimed; the handover brief read |
| `waiting on principles` | the readiness test found a principle unsettled; the liaison mailed |
| `ready, <route>` | principles settled; the route is `operator-chair`, `alone` or `pinch` |
| `waiting on packet-builder` | design packets are not yet live (packet-builder Part 2b) |
| `packet cut, <packet id>` | the packet is in the packet builder's output directory |
| `with the operator` | the packet is ready for, or with, the operator's window |
| `returned` | the spec is back, committed as returned on the change's branch |
| `in review, round <n>` | the review by another family runs in the background |
| `triaged, <commit>` | the findings checked, the spec revised and committed |
| `waiting on the operator` | a question no decision settles is with the Mayor as a proposal |
| `for approval, <commit>` | the liaison mailed for approval |
| `approved, <commit>` | approved; the brief rewritten, the record written, the bead closed |

### The wait

A hand waits on an arrival: the operator's window or their return, the
liaison's answer, the Mayor's, a proposal's answer, packet-builder Part 2b,
or its own review's run. While it waits:

- It sets its phase bead `blocked` (`gc bd --city <city> update <bead>
  --status blocked`) and writes the stage note, whose lines name what it
  waits on, since when (from `date -u`), and what ends the wait. The sweep
  reads a live hand whose bead is blocked as waiting, not quiet (The
  verified claims, 2), and the note says on the item itself how long the
  wait has stood and on whom (library record, 3). A wait is a state of its
  own, not an idle working state (library record, 2).
- Its session stays live: the operator reaches only a live hand, and the
  sweep rightly reports a claimed hand with no live session as gone. So the
  Mayor does not suspend or close a desk hand while it waits on the
  operator; one that must be closed (a host restart, a provider swap) is
  started again by the Mayor's steps for a hand gone, its bead set
  `in_progress` first.
- When a turn opens on the arrival (a mail with `--notify`, or the operator
  speaking), the hand sets the bead `in_progress` before anything else, and
  sets it `blocked` again when it next waits.
- Before a fresh start of its own (`gc handoff`), it sets the bead
  `in_progress` and notes that it was waiting, since the hook adopts only an
  in-progress bead (The verified claims, 3); the next start reads the note
  and sets the bead `blocked` again if the wait stands.

This form needs no change to the sweep. The sweep's report of a closed hand
whose bead is blocked as gone is a filed bug of the wake's own; the desk does
not rely on its fix, because a desk hand waiting on the operator must be
live anyway. Whether to order that fix before the first live desk is Left to
the Mayor.

### The routes

The readiness test is part 1 of `weforge-method.derivation`, run by the hand
on the handover brief on the epic and the decisions on record.

- **Unsettled principle.** The hand notes it on the phase bead, mails the
  liaison with `--notify` naming the slug and the principle, and waits on
  the liaison.
- **`operator-chair`**, when at least one open question is the operator's:
  the packet, the operator's window, the review, the triage.
- **`alone`**, when every open question is a how: the hand derives the spec
  itself, as the change's own work, by the derivation skill, since the Mayor
  has already dispatched it; then the review and the triage. This replaces
  the triage's #13, which routed an alone design through the Mayor when the
  desk was to be a standing session that was not the change's own.
- **`pinch`**, when a question is the operator's but the design holds up
  waiting work and their window will not come in time: the hand mails the
  Mayor with `--notify`, and the Mayor rules and says how the pinch
  derivation runs (the standing decision of 2026-12-16: on Babbie, on Neon,
  through the Antigravity CLI). The spec comes back to the hand for review
  and triage.

### The library

The hand's prompt sends a brainstorm hand to the reference library once the
design's question and constraints are clear and before an approach is
settled. A desk hand reads it during the readiness test, before it writes
the packet's brief, and carries what it found into the brief in its own
words, naming no book, since the brief enters a packet. At the triage it
adds the spec's Library section and keeps the record, as
`weforge-internal.library` says.

### The design session's record

At the close, the hand writes one comment on the phase bead, its first line
fixed so that a reader finds it among the notes, every figure taken from a
tool in that turn:

```text
Design session record
route: <operator-chair | alone | pinch>
designer: <the model as the spec's Status line names it>
packet: <packet id>, <bytes> bytes, <estimated tokens> tokens (or: none)
spec as returned: <bytes> bytes, <n> [unverified], <n> mid-session asks
decisions in session: <n>; answered from silence: <n>
review <round>: <the model as the run's record shows it>, by <harness>; <verdict>; <b> blocking, <s> should-fix, <m> minor; <t> taken, <o> another way, <d> declined
approved: <commit> by <approver> on <YYYY-MM-DD>
limit notes: <n> on this bead (or: none)
```

One `review` line is written for each round. The packet's figures come from
its manifest and ledger line, the spec's from `wc -c` and `grep -c` over the
file as returned, and the counts of decisions and silences from the spec's
section 2 and its "Answered from silence". A figure that cannot be read is
written `unread`, never estimated. This is the whole of Decision 2's
automatic telemetry: nothing is asked of the operator.

### Limit notes

A limit the operator notices, said in passing in the hand, is a comment on
the design's phase bead: first line `Limit note`, then `model: <as the
operator named it, or unknown>`, `at: <from date -u>`, and the observation
restated in public terms. The hand never asks for one and never reminds the
operator (Decision 2).

### The reviewer

The hand takes the review's model from the review group's current route,
`gc weforge-method route show` (its `review` line), skipping a model of the
spec author's family, and otherwise the group's other standing model
(`standing` under `[groups.review]` in `capacity.toml`), at the group's
effort for that provider. A spec derived on Gemini takes the route's model as
it stands; a spec the hand derived itself (the alone route), and a re-review
after the hand revised a spec beyond its findings, exclude the hand's own
family as well as the designer's (the triage, #9). The meters are the
Mayor's to read, and the hand reads none. Once the city's capacity table has
a policy, the same choice is read from `gc weforge-method policy resolve
review --provider <provider>`.

The review runs in print mode and read-only by `weforge-method.harnesses`,
started in the background with its output in the change's scratch, its
command ending with `gc mail send "$GC_ALIAS" --notify`, so that its exit
opens the hand's turn. Its model counts only as the run's own record shows it
(weforge-commons ADR 0040).

### A question for the operator

A finding, or an item of the spec's "For the operator", that exposes a choice
no decision of the operator's settles is never answered by the hand. The
hand mails the Mayor with `--notify`: the slug, where the design stands, the
question, two options or more with the trade-off of each, the one the hand
would take and why, and how long the design can wait. The Mayor files it as
a proposal with `escalate` (weforge-commons ADR 0016), which reaches the
operator through the liaison; the hand waits on the Mayor with the stage
`waiting on the operator`. Where the design holds up work, the Mayor may take
the pinch route instead (the triage, #8).

### The transport

- **Out.** In the operator's window, on their word, the hand sends the
  packet's file with `tailscale file cp <file> <device>:`, the device being
  the one the operator names; the hand writes the device's name into no bead,
  mail or file. If the provider refuses the command, the hand says what was
  refused and gives the packet's path for the operator to fetch; it seeks no
  other way to run it.
- **Back.** The operator names the exported Doc; the hand reads it as plain
  text through the account's Drive connector, as the liaison read this
  spec's export on 2026-12-19, and a paste in the chat is the fallback. The
  returned spec is committed unchanged on the change's branch first, at
  `docs/superpowers/specs/<date>-<slug>-design.md` in the hand's worktree, so
  that every later change to it is a diff; its review is kept beside it as
  `-design-review.md`. The branch is pushed by its full refspec
  (`weforge-method.radicle`).
- Returning a spec asks nothing else of the operator (Decision 2).

### Approval and the close

The hand mails the liaison with `--notify`, subject `spec-for-approval:
<slug> @ <short commit>`, giving the slug, the home, the branch, the spec's
path and commit, the packet, the designer's model, the reviewer's verified
model and verdict, the triage's counts, the review's path, and pointers to
"Answered from silence" and "For the operator". The liaison checks it by part
5 of the derivation skill, writes its approval on the phase bead with the
commit, and mails the hand: approved at a commit, or what to change, which
the hand does, attributing the choice to the liaison in "Answered from
silence", and submits again.

On approval the hand checks that the approved commit is the branch's head,
rewrites the epic's brief from the spec as CONTRIBUTING's moment 1 lists its
contents, writes the design session's record, mails the Mayor its outcome
once with `--notify` (subject `spec-approved: <slug> @ <short commit>`), and
then closes the phase bead with "Approved spec at <commit> on branch <slug>
in <home>", as the Mayor's fragment already gives the brainstorm's session.
It leaves its worktree and branch for the plan's hand, and its own session
to the Mayor, who closes it before the plan's hand starts under the same
alias.

### The records

ADR 0050 records the decision: a derived design's brainstorm hand prepares
it, carries it to its designer and back, has it reviewed by another family
and triages it, and the liaison approves it; the wait is the phase bead's
blocked status with its note, the thread the bead's notes and the session's
record a comment on it; change designs only (Decision 1); automatic telemetry
and opportunistic limit notes (Decision 2); the boundaries (the Mayor opens,
gates and dispatches and files a proposal, the hand prepares, reviews and
triages, the liaison approves). Its alternatives declined, each with its
reason: a standing named session (the liaison's first form, replaced by the
operator's correction: less machinery, and the city already runs each
brainstorm in a hand); a program and a state directory of its own; the item
store's second holder; the liaison's conversation; an inbox, a watcher and a
root helper for transport. It amends ADR 0048: a design's packet is cut by
the design's brainstorm hand, and the liaison cuts a formulation's.

## Parts, in order

| Part | Where | Worked by | Waits on |
| --- | --- | --- | --- |
| 1 | weforge-method (rig) | the dispatched path, one convoy | this plan merged |
| 2 | weforge-commons (rig) | the dispatched path, one convoy | Part 1 merged |
| 3 | the city | a hand, and the Mayor | Part 1 in the city by the pin; derivation-desk merged before Task 3.3 |

Parts 1 and 2 are made from this plan by `gc weforge-method derive <plan>
--part 1` and `--part 2`. The city is not a rig, so the Mayor files Part 3's
tasks in the city's scope, in the order given, each blocked by the one
before it.

### Part 1: weforge-method, the desk's skill and the changed flow

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 1.1 to 1.3 in that order, slung once
this plan is merged. It does not wait on packet-builder Part 2b or on
derivation-desk: nothing it builds is used until Part 3. The part adds the
skill a derived design's brainstorm hand works by, teaches the Mayor's
fragment and the liaison's prompt the changed flow, and adds the pack's
record. It touches no `src/`, so the pin carries it to the city; it touches
`agents/liaison/`, so its merge opens a `route-audit` task. The part is done
when the three tasks are on `main` and `nix flake check` passes there.

**Requirements**

1. The skill `weforge-method.design-desk` gives every act of a derived
   design's brainstorm hand: the readiness test and the route, the packet,
   the wait, the operator's window and the transport, the review, the
   triage, a question for the operator, the approval, and the close with the
   design session's record.
2. The Mayor's fragment opens a derived design at its brainstorm hand,
   charged by that skill, keeps the hand live while it waits on the operator,
   files the hand's questions for the operator, and rules on the pinch
   route; the liaison's prompt approves the hand's specs, shapes a principle
   the hand returns as unsettled, and cuts packets for formulations alone.
3. The pack's record, its amendment of ADR 0048 and the roadmap describe the
   desk.

#### Task 1.1: the desk's skill

**Covers:** 1

**Files:**
- Create: `skills/design-desk/SKILL.md`
- Modify: `skills/README.md`, `tests/skills.rs`

**Brief:**

`skills/design-desk/SKILL.md`, with front matter `name: design-desk` and a
description that begins "Use in a change's brainstorm hand whose design is
derived in the designer's app", says how that hand does its work. It defers
to `weforge-method.derivation` for the method itself (readiness, the brief,
the spec's form, the review's brief and checks, the triage) and says only
what is the hand's. Its sections, with what each carries, are the plan's
Decisions rendered as instructions:

1. **The hand and its charge.** Decisions "The hand": the hand is the
   design's desk for its whole brainstorm; its charge says `Works: alone`;
   when the operator opens it in their window a person works in it for that
   exchange, and what they decide crosses as the hand's prompt says; nothing
   waits for them to open it. Change designs only (Decision 1).
2. **The thread.** Decisions "A design's thread on its phase bead": the
   stage table and the note's form.
3. **The wait.** Decisions "The wait", whole: `--status blocked` with the
   stage note at each wait; `--status in_progress` first in the turn an
   arrival opens and before a `gc handoff`; the session kept live.
4. **Readiness and the route.** Decisions "The routes" and "The library".
5. **The packet.** Write the brief in the handover's form (part 1 of the
   derivation skill) to the change's scratch, cut with `gc weforge-method
   packet build` by `weforge-method.packet` with `--dest <home>`, and note
   `packet cut, <id>`. Where design kinds still refuse for want of the
   method's file (packet-builder Part 2b), wait on `packet-builder`, mailing
   the Mayor once; never cut a packet by hand.
6. **The operator's window.** Decisions "The transport" and "Limit notes";
   nothing asked about cost. A file the designer asks for mid-session,
   relayed by the operator, is sent only where it is tracked in a public
   repository, headed with its repository, path and commit, and is noted on
   the phase bead so that the triage records it with `packet miss add` even
   where the spec's "Mid-session asks" omits it.
7. **The review.** Decisions "The reviewer"; the brief as part 4 of the
   derivation skill gives it, with what may be read but not quoted; a run
   whose record shows the wrong family or no model does not count and is run
   again; the report kept beside the spec.
8. **The triage.** Each finding checked against the live files; taken,
   taken another way or declined, each with its reason; the spec revised to
   it, with "The outside review" before "Answered from silence" and the
   Library section; a revision beyond the findings reviewed again by a model
   of neither the designer's family nor the hand's; `packet audit` and
   `packet miss add` as `weforge-method.packet` gives them, a quick fix
   mailed to the Mayor for each recall miss; the commit; `triaged,
   <commit>`.
9. **A question for the operator.** Decisions "A question for the operator".
10. **Approval and the close.** Decisions "Approval and the close" and "The
    design session's record".

`skills/README.md` lists `weforge-method.design-desk` in its table and its
list of the pack's skills. `tests/skills.rs` gains
`the_design_desk_skill_is_present_under_its_name`: the skill's front matter
names `design-desk`, and the skill names `weforge-method.derivation`,
`weforge-method.packet`, `weforge-method.harnesses`, `gc weforge-method
route show`, `--status blocked`, `--status in_progress`, `--notify` and
`Design session record`.

Verify: `cargo test --test skills --test links --test pack`, then clippy and
fmt.

Commit: `Give a derived design's brainstorm hand the design desk's skill`.

- [ ] **Step 1: the failing test.**
- [ ] **Step 2: the skill.**
- [ ] **Step 3: the README**; expected: the tests pass.
- [ ] **Step 4: clippy, fmt, commit.**

#### Task 1.2: the Mayor's fragment and the liaison's prompt

**Covers:** 2

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`,
  `agents/liaison/prompt.template.md`, `tests/fragment.rs`,
  `tests/liaison.rs`

**Brief:**

The Mayor's fragment, in "The change and its phase beads" and beside the
brainstorm's gate, says:

- A change whose design is to be derived opens at its brainstorm hand, which
  the Mayor charges and starts as any brainstorm hand, under the gate, in
  the home rig: the charge on the `phase:brainstorm` bead says `Works: alone`
  and names the skill `weforge-method.design-desk`, and the Mayor gives the
  operator the hand's name through the liaison as now. The hand prepares the
  design, carries it to its designer and back, has it reviewed and triages
  it, and the liaison approves it; the hand then closes its phase bead as
  the phase-closure list already says of the brainstorm's session.
- A desk hand waits with its phase bead `blocked` and its session live, and
  the sweep reads it as waiting. The Mayor does not suspend or close a desk
  hand that waits on the operator; one that must be closed is started again
  by the steps for a hand gone, its bead set in progress first.
- A question the hand mails for the operator is filed by the Mayor with
  `escalate`, as any proposal. A hand's mail asking for the pinch route is
  the Mayor's to rule on, with how the pinch derivation runs.
- At the brainstorm's close the Mayor closes the brainstorm hand's session
  before it starts the plan's hand under the same alias, and leaves its
  worktree and branch.

Keep every sentence `tests/fragment.rs` asserts, and none of the strings it
refuses.

The liaison's prompt:

- "What you do": the packet bullet speaks of a formulation alone; a new
  bullet says that the liaison approves a design's spec when the design's
  brainstorm hand brings it reviewed and triaged, checking it by part 5 of
  `weforge-method.derivation`, writes the approval on the phase bead with
  the commit, and answers the hand by mail; and that it shapes with the
  operator a principle the hand returns as unsettled, then mails the hand.
- "What is not yours": a derived design's readiness, packet, review and
  triage are its brainstorm hand's.
- `weforge-method.packet` stays named once, and the prompt still names no
  tool, host, person or path.

Tests: `tests/fragment.rs` gains `the_fragment_opens_a_derived_design_at_its_hand`
(the fragment names `weforge-method.design-desk`, `Works: alone`, `blocked`
and `escalate`); `tests/liaison.rs`'s
`the_prompt_names_its_commands_tool_and_standing_bead` gains
`weforge-method.derivation`; `tests/packet.rs`'s count of
`weforge-method.packet` in the prompt stays one.

Verify: `cargo test --test fragment --test liaison --test packet --test
what_and_how --test operator_intent`, then clippy and fmt.

Commit: `Open a derived design at its brainstorm hand, and have the liaison approve its spec`.

- [ ] **Step 1: the failing tests.**
- [ ] **Step 2: the Mayor's fragment.**
- [ ] **Step 3: the liaison's prompt**; expected: the tests pass.
- [ ] **Step 4: clippy, fmt, commit.**

#### Task 1.3: the record and the roadmap

**Covers:** 3

**Files:**
- Create: `docs/adr/<NNNN>-a-derived-design-is-prepared-reviewed-and-triaged-by-its-brainstorm-hand.md`
- Modify: `docs/adr/0048-the-liaison-cuts-a-packet-by-a-program-and-one-confined-selector.md`,
  `docs/roadmap.md`

**Brief:**

The pack's record, Proposed, at the next free number (Global Constraints),
in the form of ADR 0048: Context, the alternatives weighed and declined with
their reasons, Decision and Consequences, as the Decisions "The records"
list them. Its Status says it amends ADR 0048. ADR 0048 gains, under its
Status, the line `Amended <date> by [ADR <NNNN>](<file>): <what changed>`,
as ADR 0033 shows: that a design's packet is cut by the design's brainstorm
hand, and the liaison cuts a formulation's. The record names no model,
version, host, private repository or book.

`docs/roadmap.md`: its current capabilities say that a derived design is
prepared, reviewed and triaged by its own brainstorm hand by
`weforge-method.design-desk`, and its entry for packets says that a design's
packet is cut by that hand.

Verify: `cargo test --test pack --test links --test skills`, then a full
`nix flake check` under the lock (Global Constraints).

Commit: `Record that a derived design's brainstorm hand prepares, reviews and triages it`.

- [ ] **Step 1: the record and the amendment.**
- [ ] **Step 2: the roadmap.**
- [ ] **Step 3: `nix flake check`**; expected: pass.
- [ ] **Step 4: commit.**

### Part 2: weforge-commons, the brainstorm's moment

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, public,
default branch `main`, rig `weforge-commons` (prefix `wc`). Built by the
dispatched path: one convoy over Task 2.1, slung once Part 1 has merged, so
that CONTRIBUTING never describes a flow the pack does not have. The part
changes CONTRIBUTING's moment 2. The part is done when Task 2.1 is on `main`
and the repository's checks pass there.

**Requirements**

1. CONTRIBUTING's moment 2 says who prepares a derived design, who has its
   spec reviewed and who triages the review: the change's brainstorm hand,
   with the liaison approving, citing weforge-method's ADR 0050 as the
   record.

#### Task 2.1: CONTRIBUTING's moment 2

**Covers:** 1

**Files:**
- Modify: `CONTRIBUTING.md`

**Brief:**

In "The loop", moment 2, after the sentence on the spec's approval: a design
to be derived is prepared by the change's brainstorm hand, which tests its
readiness, carries it to its designer (in an app with the operator in the
chair, or derives it itself when no open question is the operator's), has
the spec reviewed by a model of another family than its author's and triages
each finding (ADR 0040), and brings it to the liaison, who approves it on
that record. Cite weforge-method's record as weforge-method ADR 0050
(`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, its path), by the number it took at
Part 1's merge. No other text changes. American English, the serial comma,
no em-dashes.

Verify: the repository's `Checks:` line in its `AGENTS.md`, and every link
in the changed paragraph resolves.

Commit: `Say who prepares, reviews and triages a derived design`.

- [ ] **Step 1: the change.**
- [ ] **Step 2: the checks; commit.**

### Part 3: the city, the desk in use

Worked by a hand in `~/cities/weforge` (Tasks 3.1 and 3.2) and by the Mayor
(Task 3.3), each task filed by the Mayor in the city's scope and blocked by
the one before. Task 3.1 waits on Part 1 reaching the city by the pin. Task
3.3 waits also on derivation-desk's merge, so that no hand meets the
derivation skill and the desk's skill in disagreement, and its
`operator-chair` designs on packet-builder Part 2b. The part is done when
one design has gone through its hand to the liaison's approval.

**Requirements**

1. The city's `AGENTS.md` describes a derived design's brainstorm hand.
2. This design's own session record is on its brainstorm phase bead.
3. One design has gone through its brainstorm hand by the desk's skill to
   the liaison's approval and its phase bead's close, with its record on
   that bead.

#### Task 3.1: the city's AGENTS.md

**Covers:** 1

A hand, in a city worktree, delivered as the city's `AGENTS.md` says (a
patch, then `main` pulled). In the paragraph on a change's brainstorm, add
that a design to be derived runs in that same hand by
`weforge-method.design-desk`: it prepares the design before the operator's
window, waits with its bead blocked and its session live, has the spec
reviewed and triages it, and the liaison approves it. No other text changes.

Verify: `gc lint .`; the paragraph reads as the city's own.

- [ ] **Step 1: the paragraph, the patch, its merge and the pull.**

#### Task 3.2: this design's record

**Covers:** 2

A hand. Write this design's own session record, in the Decisions' form, as a
comment on design-desk's brainstorm phase bead, from the spec's "The outside
review" (its record paragraph gives the figures; the operator's two
decisions; the route `operator-chair`; the approval at the spec's commit by
the liaison on 2026-12-19). A figure the spec does not give is `unread`.

Verify: the comment on the bead, its first line `Design session record`.

- [ ] **Step 1: the record.**

#### Task 3.3: the first design through its hand

**Covers:** 3

The Mayor's, once derivation-desk has merged. The designs waiting to be
derived (operator-state, evocative-channels and change-path at this plan,
and any opened since) open at their brainstorm hands as the gate allows,
each charged by the desk's skill. The Mayor closes this task when the first
of them, by either route, has its phase bead closed on its approved spec
with its record on it.

Verify: the phase bead closed by its hand, its stage notes, its waits shown
as `blocked`, and its record.

- [ ] **Step 1: one design to its close.**

## What each part needs before the sling

| Part | Before it starts |
| --- | --- |
| 1 | this plan and the spec on weforge-method's `main` |
| 2 | Part 1 merged, its record's number known |
| 3 | Part 1 in the city by the pin; Task 3.3 also derivation-desk merged, and for an `operator-chair` design packet-builder Part 2b (the hand waits on it, as its skill says) |

## The spec's completion condition, mapped

The spec's section 7 read through the triage and the correction:

| Condition | Evidence |
| --- | --- |
| 1. The skill, the prompt and fragment changes, tests and the record merged, `nix flake check` passing | Part 1, Tasks 1.1 to 1.3; publish's preflight at the merge |
| 2. In the city, and a desk hand reachable by the operator in Remote Control and woken by mail | the pin; Task 3.3's first hand |
| 3. The waiting designs held each at its own hand, on its own bead | Task 3.3 |
| 4. One design through its hand by either route, with its record readable on its bead, beside this design's own | Tasks 3.3 and 3.2 |
| (the triage, #5) CONTRIBUTING's moment 2, the city's `AGENTS.md` | Part 2; Task 3.1 |

## Left to the builder

Within the spec, the triage, the correction and the Decisions above, the
wording of the skill, the record, the amendment, the fragment's and the
prompt's lines, CONTRIBUTING's paragraph and the city's paragraph, within
what each brief says they carry.

## Left to the Mayor

- **Parts 1 and 2's convoys**, made with `gc weforge-method derive
  docs/superpowers/plans/2026-12-19-design-desk.md --part 1` and `--part 2`,
  and slung with the variables each prints, Part 2's after Part 1's merge.
- **Part 3's tasks**, filed in the city's scope in the order given, each
  blocked by the one before; Task 3.3 blocked also by derivation-desk's
  merge. No deploy phase: nothing under `src/` changes.
- **The route audit** Part 1's merge opens for `agents/`.
- **The order against derivation-desk**, which edits
  `skills/derivation/SKILL.md` and may touch the liaison's prompt or the
  Mayor's fragment: whichever merges second applies its change to the text
  it finds.
- **The record's number**, where another change takes 0050 first.
- **A desk hand the operator can open.** Remote Control is Claude's. A rig
  hand runs on Claude in the city today. A design whose home no rig holds
  would take a city hand, which the city's patch puts on Codex; and once the
  city's model policy lands, a hand whose charge says `Works: alone` takes
  its kind's provider from the table. Where either would start a desk hand
  off Claude, the Mayor routes the `design` kind to Claude for it, or starts
  the hand in a rig, or files a quick fix so that a derived design's hand
  keeps Claude.
- **The wake's bug on a closed hand whose bead is blocked**, filed and
  accepted: the sweep reports such a hand gone every hour. The desk does not
  rely on its fix, since a desk hand waiting on the operator stays live; the
  Mayor orders the fix as it judges.

## Library

The need: at the depth of a technique, how a worker that holds one
independent item at a time and may wait days on an outside party should
take up, set down and show that wait, so that a monitor which flags idle
work as stalled reads it as waiting, and so that the plan can set the hand's
queue discipline and the form of its wait. The spec carries no Library
section of its own; this plan's reading is its own.

The reference library was read, first by a delegated reader and, after the
operator's correction, again directly at the depth of a technique. The record
holds the passages cited, at `pentaxis93-library:
citations/weforge-method/2026-12-19-design-desk.md`. Where this plan's
judgment rests on a passage, the text says so by the passage's number in the
record, and the judgment is the plan's own: one hand holds one design, and
each step's end is an explicit note on its bead (library record, 1); a wait
is shown as a state of its own, the bead's blocked status, and no queue or
staging place is built beside the beads (library record, 2); the wait is
marked on the design's own bead with what it waits on and since when, so
that a reader sees a wait and its age rather than a stall (library record,
3).

The library held nothing adequate on the cost of switching between items for
one worker, and the record lists the terms searched. The first reading's two
passages on a second instance of a store and its testing no longer bear on
the plan after the correction, and the record drops them.

The record lists three corrections to the catalogue, all from the first
reading.

## The review's round

To be written when the plan's review by a model of another family has come
back and been triaged.
