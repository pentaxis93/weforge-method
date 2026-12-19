# design-desk: implementation plan

Date: 2026-12-19. Status: planned by the design-desk hand, alone, from the
spec the liaison approved on 2026-12-19, read through its section "The outside
review", which is the liaison's triage and governs wherever the spec's body
differs from it. To be reviewed by a model of another family than its
author's before the Mayor approves it (The review's round). Parts 1 and 2
pass `gc weforge-method derive --dry-run` against the spec once its two
headings `1. Intent` and `9. Non-goals` read `Intent` and `Non-goals` (Left
to the Mayor, "The spec's two headings"). Slug: `design-desk`. Home:
weforge-method, the WeForge pack.

> **For agentic workers:** Parts 1 and 2 are rig parts built by the
> dispatched path (`superpowers-build-from-convoy` over one convoy each,
> slung by the Mayor). A task's bead carries its brief, and the brief is read
> with this plan's Global Constraints and Decisions; nothing else of the plan
> is needed. Parts 3 to 5 are worked by hands, by the desk itself and by the
> Mayor, each task filed and charged by the Mayor (Parts, in order). Steps use
> checkbox (`- [ ]`) syntax.

**Goal:** the city's change designs run at a standing session of their own,
the design desk, so that a design proceeds in the background without waiting
on the liaison's conversation, while the operator works with the desk
whenever they have a window and the liaison keeps the approval of a finished
spec.

**Architecture:** no new program. The desk is a named session from a template
of this pack, `weforge-method.design-desk`, which the city declares in its
`pack.toml` beside the liaison's, in Remote Control under its own name and
woken by mail. It keeps one design in hand at a time in an item store of its
own: the liaison's item store, `weforge-item`, given a second holder with its
own root and prefix while the liaison's store, data and behavior stay as they
are. Each design's thread lives on its `phase:brainstorm` bead as the desk's
notes, and each design session's record is a structured comment on that bead
at close. A pack skill gives the desk its acts: intake, the readiness test,
the packet cut with `gc weforge-method packet`, the transport to and from the
operator, the review by another family run in the background, the triage, the
request for the liaison's approval and the close. The Mayor's fragment, the
liaison's prompt, weforge-commons' CONTRIBUTING and the city's `AGENTS.md`
learn the changed flow, and the pack records it in ADR 0050.

**Tech Stack:** Rust 1.98.1 in the pack's crate with its existing
dependencies (`clap` 4, `serde`, `serde_json`, `toml`, `regex`, `libc`;
`tempfile` for tests), no new crate (weforge-commons ADR 0014); bd 1.3.2 for
the stores; Gas City 1.5.1 for the named session, mail and `gc runtime
request-restart`; Nix flakes for the build and `nix flake check`.

**Spec:** `docs/superpowers/specs/2026-12-19-design-desk-design.md`
(weforge-method), cited as "the spec", and its triage as "the triage, #n" for
finding n of "The outside review".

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
- **The liaison's store does not move.** Every change to `weforge-item` keeps
  the liaison's root (`<city>/.gc/weforge-liaison`), prefix (`lia`), labels,
  messages, standard output and exit codes exactly as they are, so that every
  existing test in `tests/item.rs`, `tests/wake.rs`, `tests/capacity_card.rs`
  and `tests/packet.rs` passes unchanged, except where a brief names a test
  and says how it changes. The desk's store is a second instance beside it,
  not a shared one (library record, 1).
- **Tests.** Tests of `weforge-item` follow `tests/item.rs`'s `ItemTest`
  harness: a test that needs real `bd` is `#[ignore = "runs bd"]` as the
  file's others are, and every behavior that can be shown with the stubbed
  `bd` (`with_list_answer`) is shown that way too, so that `nix flake check`
  runs it. Two stores in one test are two real instances in the test's own
  temporary city (library record, 2). Every run sets `HOME` to a directory of
  the test's own and removes `XDG_STATE_HOME`, as `tests/item.rs` does. No
  test reaches the network, runs a model or reads the operator's home.
- **What tests never freeze.** No test asserts the wording of
  `agents/design-desk/prompt.template.md`, `skills/design-desk/SKILL.md`,
  `agents/liaison/prompt.template.md`, the Mayor's fragment or the records
  (the standing decision of 2026-11-19). Tests check machinery, structure,
  pointers (a skill's or command's name that must be present) and what must
  be absent.
- **The public pack.** Nothing in the pack's files, tests, fixtures, commits
  or ADR names a host, a home path, a private repository, a private file's
  name or contents, a store ID or a book. The desk's prompt also names no
  harness, provider or model, as `tests/liaison.rs`'s
  `the_prompt_names_no_tool_host_person_or_path` holds the liaison's; its
  skill may name the harnesses and the designer's app, as
  `skills/derivation/SKILL.md` and `skills/harnesses/SKILL.md` do, and names
  no model ID.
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
  one-line amendment notes Task 1.6 adds.
- **One chain.** A part's blockers form one chain: each task is blocked by
  the one before it alone. A task ends with one commit unless its brief
  names two.

## Review Focus

Inputs the spec implies that no single task's tests exercise by themselves;
each line's test is in the task named.

1. **The liaison is untouched.** The whole of `tests/item.rs`,
   `tests/wake.rs`, `tests/capacity_card.rs` and `tests/packet.rs` passes
   with no edit beyond those Task 1.1 and Task 1.2 name, and a test asserts
   that with no `--store` and no `GC_ALIAS` every act uses the liaison's
   store (Task 1.1).
2. **Two stores never meet.** Items captured in each store list only in that
   store, carry its prefix, and a take-up in one never refuses for an item
   in the other (Task 1.1).
3. **One design in hand.** The desk's store refuses a second take-up with
   exit `3`, and `boundary` fails while one is in hand and passes once it is
   set down (Task 1.1).
4. **Nothing waits silently.** The desk's store refuses a due time, since no
   sweep would call the desk for it (Task 1.1); every waiting state the
   desk's skill names is ended by a mail with `--notify` or by the operator
   speaking (Task 1.4).
5. **The desk's store stays private.** The packet builder's privacy gate
   refuses the desk's store as it refuses the liaison's, and its redaction
   removes the desk's prefix (Task 1.2).

## Decisions this plan makes

The spec leaves these to the plan ("Left to the plan", "Unverified
repository claims"), and the triage moves more to it. Each is taken here,
and the briefs build on it.

### The spec read through its triage

What of the spec's body is void, by the triage, and what stands in its place:

| The spec's body | By the triage | In this plan |
| --- | --- | --- |
| A Rust program `weforge-desk`, `<city>/.gc/weforge-desk/`, `thread.toml`, `active.json`, `sessions.jsonl`, `limit-notes.jsonl` (3.4, 3.7, the program's tests in 4) | #4 | The item store with a second holder; the thread on the phase bead; the record and the limit notes as comments (Decisions below) |
| The ten-state machine and `waiting_alone_hand` (3.4, 3.6 Step 1) | #4, #13 | The item's own states (queued, in hand, waiting on a party or pointer) and the desk's stage notes |
| The inbox, its watcher, the outbox and a Taildrop root helper; Part 2's host work (3.5, 3.6 Step 3, 6) | #3, #14 | No host change: packets go by `tailscale file cp` as they reach the operator's phone today; a spec returns by Drive, or a paste (The transport) |
| "Sole" and "uniquely determined" for the named session (3.2) | #2 | The named session is the liaison's choice, for its reason (The session) |
| The desk reads the meters to pick a reviewer (3.3, Answered from silence #3) | #9 | The review group's current route, skipping the author's family (The reviewer) |
| A review as a bounded foreground call (3.5) | #3 | A background run that wakes the desk on its exit |
| "No changes to weforge-commons ADRs or CONTRIBUTING.md required" (5, item 3) | #5 | Part 2 changes CONTRIBUTING, moment 2; ADR 0048 is amended; the Mayor's fragment is `template-fragments/weforge-method-mayor.template.md` |
| The derivation skill's parts 1 and 5 | #5 | Not this plan's: the change derivation-desk, built beside this one |
| A restart between every heavy turn (3.4) | #12 | A restart only at a boundary, never while the operator is in a conversation with the desk |
| "Zero hardcoded model IDs" in the city's patch | #13 | The patch copies the liaison's present model defaults |
| The rebase coordination with packet-builder Part 1 | #13 | Void: it is merged, and the pack has twenty-two programs |
| `--allow-private` never used | #10 | Never for the circle's work, which is not the desk's; a design whose spec lands in a private repository takes packet-builder's destination gate |

### No new program

The standing decision on mechanisms the city already has (2026-11-17) asks
the plan to carry the desk on existing ones first and to add a program only
for what they cannot hold, with the reason recorded (the triage, #4). Every
outcome the spec's sections 3.4 and 3.7 serve is carried without one:

- **One design in hand, each distinct.** The item store already refuses a
  second item in hand for a party (`src/item/acts.rs`, `check_in_hand`), and
  gives take-up, set-down with what an item waits on, `boundary` and `start`.
  It lacks only a second holder, which Task 1.1 adds.
- **The thread and its state.** The phase bead holds the desk's notes, its
  assignee and its status, readable by the Mayor, the liaison and the
  operator.
- **The record that outlives the session.** A comment on the phase bead
  outlives every session, is backed up with the city's store, and is readable
  by anyone who reads the stores.
- **The automatic figures.** Each is one shell command over a file the desk
  already holds: `wc -c`, `grep -c`, and the packet's manifest and ledger.

So no program is added, and nothing was found that the store and the beads
cannot hold.

### The parts and their derivation

`gc weforge-method derive` makes beads in one rig's scope alone
(`commands/derive/help.md`). weforge-method and weforge-commons are rigs, so
Parts 1 and 2 derive. Part 3 (pentaxis93-nix-config) is in no rig; Part 4
(weforge-infra) is a rig, but its one task is a deploy, worked by a hand
and not by a convoy; Part 5 is the city, which is not a rig. The Mayor files
Parts 3 to 5's tasks in the city's scope and charges them, as packet-builder's
Parts 2a and 2b were. Their headings carry a letter or are worked by hand,
and none of them is passed to `derive`.

Part 1 touches `src/` (`weforge-item` and the packet builder's gate), so its
merge needs a deploy of Babbie, which Parts 3 and 4 are. The brief's line
that the pin alone carries the change no longer holds: the Mayor adds a
deploy phase (Left to the Mayor).

### The verified claims

The spec's "Unverified repository claims" were checked on Babbie on
2026-12-19, and the plan builds on what was found:

1. **Registering the agent.** weforge-method's `pack.toml` declares no agent:
   Gas City finds each agent by its directory under `agents/`, as
   `agents/liaison/` is found. `agents/design-desk/agent.toml` and its
   `prompt.template.md` are all the pack needs. The named session is the
   city's: the city's `pack.toml` declares `[[named_session]] name =
   "liaison"`, `template = "weforge-method.liaison"`, `mode = "always"`, and
   its `city.toml` patches `weforge-method.liaison` with the model defaults
   and `args = ["--name", "liaison", "--remote-control", "liaison"]` (the
   triage, #1). No command is added (`commands/desk/` is void with the
   program).
2. **The Mayor's text.** The Mayor's duties are
   `template-fragments/weforge-method-mayor.template.md`; its sections "The
   change and its phase beads" and the brainstorm's gate are where a design's
   opening is said (the triage, #5).
3. **The wake sweep.** No sweep case is added (the triage, #3). The item
   store's due-item case (`src/wake.rs`, `item_due`) reads the liaison's
   store alone and mails the liaison; the desk's store refuses due times
   instead (Decisions "The desk's store").
4. **The model policy.** The city's `capacity.toml` has no `[policy]` yet, so
   `gc weforge-method policy resolve` answers that the city has no policy.
   The review group's current route is read with `gc weforge-method route
   show`, whose `review` line names the group's model; the group's standing
   models are `standing` under `[groups.review]` in `capacity.toml`.
5. **The program count.** Twenty-two, unchanged: no program is added.
6. **Taildrop.** No host change (the triage, #14); nothing to inspect.
7. **Backup.** The item store backs itself up by its own order,
   `orders/item-backup.toml`, to `<city>/.dolt-backup/lia`. The desk's store
   takes a second order to `<city>/.dolt-backup/dsk` (Task 1.2).
8. **The record's number.** `docs/adr/` ends at 0049 on `main` at
   `8c38f373`; the next free number is 0050.
9. **The plan's worktree.** `gc weforge-method hand` reuses the worktree
   `weforge-method.<slug>` in the rig's `worktrees` directory where git lists
   it, on the branch `<slug>` (`commands/hand/help.md`, "What it makes and
   reuses"). So the desk makes a design's worktree at exactly that path and
   leaves it in place at the close; the plan's hand reuses it.
10. **Who files a proposal.** `gc weforge-method escalate` is the Mayor's tool
    and the drill's; "a hand sends nothing to the operator"
    (`commands/escalate/help.md`). So a question for the operator reaches the
    Mayor by mail, and the Mayor files it (the triage, #8).
11. **The prefix.** The city's routes hold `ew`, `sc`, `wc`, `wf`, `wi`, `wm`
    and `wx`; `dsk` is free, and `item init` refuses it if that ever changes.

### The desk's store

`src/item/store.rs` gains a holder, passed explicitly to `Store` (library
record, 2):

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq, clap::ValueEnum)]
pub enum Holder {
    Liaison,
    DesignDesk,
}

impl Holder {
    pub const ALL: [Holder; 2] = [Holder::Liaison, Holder::DesignDesk];

    /// The session alias whose store this is.
    pub fn alias(self) -> &'static str {
        match self {
            Self::Liaison => "liaison",
            Self::DesignDesk => "design-desk",
        }
    }

    /// The store's directory under the city.
    pub fn dir(self) -> &'static str {
        match self {
            Self::Liaison => ".gc/weforge-liaison",
            Self::DesignDesk => ".gc/weforge-design-desk",
        }
    }

    pub fn prefix(self) -> &'static str {
        match self {
            Self::Liaison => "lia",
            Self::DesignDesk => "dsk",
        }
    }

    /// The parties an item of this store may be for.
    pub fn parties(self) -> &'static [Party] {
        match self {
            Self::Liaison => &[Party::Operator, Party::Liaison],
            Self::DesignDesk => &[Party::DesignDesk],
        }
    }

    /// Whether an item of this store may carry its own due time. Only the
    /// liaison's store has a sweep that calls its session when one comes.
    pub fn takes_due(self) -> bool {
        matches!(self, Self::Liaison)
    }

    pub fn of_alias(alias: &std::ffi::OsStr) -> Option<Holder> {
        Self::ALL.into_iter().find(|holder| alias == holder.alias())
    }
}
```

- `Store` holds its holder: `Store::of(city, holder)` sets
  `root = city.join(holder.dir())`, and `Store::at(city)` stays as
  `Store::of(city, Holder::Liaison)`, so every caller outside `src/item` and
  `src/bin/item.rs` (the wake sweep's `item::due`, the capacity card) keeps
  the liaison's store. `PREFIX` stays, equal to `Holder::Liaison.prefix()`,
  and `init` passes `holder.prefix()`.
- Messages that say "liaison store" say "`{alias}` store" from the holder,
  which renders the liaison's exactly as today ("the city has no liaison
  store. Run item init", "liaison store lock ...", "liaison store could not
  be read: ..."); `ItemError::NoStore` carries the holder.
- `Party` gains `DesignDesk`, value `design-desk`, label `to:design-desk`.
  `Item::from_bead` reads any of the three labels. `status` renders
  `DesignDesk` as it renders `Liaison` ("own"). The "last taken" marker
  (`src/item/list.rs`, the newest `taken_at` of the operator's items) reads
  the newest of `Party::DesignDesk`'s in the desk's store.
- `capture --to` and `change --to` refuse a party not in `holder.parties()`
  with `ItemError::Usage` (exit `2`), naming the store and its parties.
  `capture --due` and `change --due` on a store whose `takes_due()` is false
  refuse with `ItemError::Refused` (exit `3`) and write nothing: "the design
  desk's items take no due time; an arrival wakes the desk". Since the desk's
  store has one party, `check_in_hand` makes one design in hand in all.
- **Selecting the store.** `weforge-item` gains a global flag `--store
  <liaison|design-desk>`. Without it, `GC_ALIAS` names the holder when
  `Holder::of_alias` knows it; otherwise the holder is the liaison's. So the
  liaison, a terminal with no alias and every caller today keep the
  liaison's store, and the desk's session needs no flag.
- **Hooks.** `status` and `session` run when `GC_ALIAS` is a holder's alias,
  each against that holder's store, and stay silent in every other session,
  as today. The overlay's `settings.json` is unchanged.
- **Backup.** `backup::run` writes to `<city>/.dolt-backup/<prefix>`, so the
  liaison's stays `lia`. A second order, `orders/item-backup-desk.toml`, runs
  `weforge-item --store design-desk backup` with the first order's trigger,
  interval, timeout and `no_work_gate`; the two orders are separate so that
  each keeps its own five-minute bound and its own outcome, and the liaison's
  order is unchanged.
- **The packet builder.** `src/packet/privacy.rs` adds every holder's
  directory to the places nothing is copied from, and `src/packet/redact.rs`
  starts its prefixes from every holder's prefix.

### A design's thread on its phase bead

The desk works a design from the change's `phase:brainstorm` bead in the
city's scope, which the Mayor assigns to `design-desk`. Its thread is the
bead's notes, written with `gc bd --city <city> note`: each step the desk
finishes is a note whose first line is `desk: <stage>`, and whose following
lines say what was done and what comes next, so that a desk started fresh
begins from them. The stages, in order, are:

| Stage | Meaning |
| --- | --- |
| `taken in` | the item captured; the phase bead claimed |
| `waiting on principles` | the readiness test found a principle unsettled; the liaison mailed |
| `ready, <route>` | principles settled; the route is `operator-chair`, `alone` or `pinch` |
| `waiting on packet-builder` | design packets are not yet live (packet-builder Part 2b) |
| `packet cut, <packet id>` | the packet is in the packet builder's output directory |
| `with the operator` | the operator has the packet in the designer's app |
| `returned` | the spec is back, on the change's branch as returned |
| `in review, round <n>` | the review by another family runs in the background |
| `triaged, <commit>` | the findings checked, the spec revised and committed |
| `waiting on the operator` | a question no decision settles is with the Mayor as a proposal |
| `for approval, <commit>` | the liaison mailed for approval |
| `approved, <commit>` | approved; the brief rewritten, the record written, the bead closed |

The desk's item for a design is captured with `--title "<slug>"`, `--to
design-desk`, `--key change:<slug>`, `--points bead:<phase bead>` and
`--points change:<slug>`, and is set down waiting on what will wake the desk:
`party:liaison`, `party:operator`, `party:mayor` or a pointer such as
`change:packet-builder`. Listing what is ready, sending a packet and taking
in a return need no take-up (the triage, #12).

### The design session's record

At the close, the desk writes one comment on the phase bead, its first line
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

A limit the operator notices, said in passing, is a comment on the design's
phase bead when it concerns one design, and otherwise on one standing bead
for the designer's app: the one open task in the city's scope labelled
`designer-app-limits`, at P3, titled `design-desk: the designer app's limit
notes`, which the desk makes once, before the first such note, with a
description saying that it is a record and not work. A note's first line is
`Limit note`, then `model: <as the operator named it, or unknown>`, `at:
<from date -u>`, and the observation restated in public terms. The desk never
asks for one and never reminds the operator (Decision 2).

### The reviewer

The desk takes the review's model from the review group's current route,
`gc weforge-method route show` (its `review` line), skipping a model of the
spec author's family, and otherwise the group's other standing model
(`standing` under `[groups.review]` in `capacity.toml`), at the group's
effort for that provider (`effort` there). A spec derived on Gemini takes the
route's model as it stands; a re-review after the desk revised the spec
beyond its findings excludes the desk's own family as well as the
designer's (the triage, #9). The meters are the Mayor's to read, and the desk
reads none. Once the city's capacity table has a policy, the same choice is
read from `gc weforge-method policy resolve review --provider <provider>`.

The review runs in print mode and read-only by `weforge-method.harnesses`,
started in the background with its output in the change's scratch, and its
command ends by mailing the desk with `--notify`, so that its exit opens the
desk's turn. Its model counts only as the run's own record shows it
(weforge-commons ADR 0040).

### A question for the operator

A finding, or an item of the spec's "For the operator", that exposes a choice
no decision of the operator's settles is never answered by the desk. The
desk mails the Mayor with `--notify`: the slug, where the design stands, the
question, two options or more with the trade-off of each, the one the desk
would take and why, and how long the design can wait. The Mayor files it as
a proposal with its `escalate` tool (weforge-commons ADR 0016), which reaches
the operator through the liaison; the desk sets the item down waiting on
`party:mayor` and writes the stage `waiting on the operator`. The proposal's
deadline and lazy consensus are ADR 0016's. Where the design holds up work,
the Mayor may take the pinch route instead (the triage, #8).

### The transport

- **Out.** In the operator's window, the desk names what is ready (`item
  list` and each design's last stage note), and on the operator's word sends
  the packet's file with `tailscale file cp <file> <device>:`, the device
  being `WEFORGE_DESK_DEVICE` in the desk's environment where the city sets
  it, and otherwise the one the operator names. If the provider refuses the
  command, the desk says what was refused and gives the packet's path for the
  operator to fetch; it seeks no other way to run it.
- **Back.** The operator names the exported Doc; the desk reads it as plain
  text through the account's Drive connector, as the liaison read this
  spec's export on 2026-12-19, and a paste in the chat is the fallback. The
  returned spec is committed unchanged on the change's branch first, so that
  every later change to it is a diff.
- Returning a spec asks nothing else of the operator (Decision 2).

### The worktree and the branch

The desk makes a design's worktree where `gc weforge-method hand` would
(The verified claims, 9): `weforge-method.<slug>` in the home rig's
`worktrees` directory, or in `<city>/.gc/worktrees` for a home that is not a
rig, on the branch `<slug>`. It files the spec at
`docs/superpowers/specs/<date>-<slug>-design.md` and its review beside it, as
`-design-review.md`, pushes the branch by its full refspec
(`weforge-method.radicle`), and leaves the worktree in place at the close for
the plan's hand.

### Fresh starts

The desk starts fresh between designs, never in the middle of one and never
while the operator is in a conversation with it (the triage, #12): it sets
the item in hand down with its stage note written, then runs
`gc weforge-method item boundary && gc runtime request-restart`. At a start
it runs `gc weforge-method item start`, takes in any `phase:brainstorm` bead
assigned to `design-desk` that has no item yet, and takes up one queued
design or waits.

### The routes

The readiness test is part 1 of `weforge-method.derivation`. The
`operator-chair` route runs at the desk. The `alone` and `pinch` routes are
hands the Mayor dispatches (the triage, #13; Answered from silence #5): the
desk mails the Mayor with `--notify` naming the slug, the route and its
derivation brief, which it writes as a comment on the phase bead in public
terms; the Mayor files and charges a task for the hand under the brainstorm's
gate, and the hand's charge names the desk as where its spec goes. Either
way the spec returns to the desk for review, triage and the request for
approval (the triage, #15).

### The records

ADR 0050 records the desk: a standing named session declared by the city, for
the liaison's reason (the queue spans changes and outlives any one, while a
hand belongs to one change and closes at its merge; the triage, #2); one
design in hand by the item store's second holder; the thread on the phase
bead and the record as a comment; change designs only (Decision 1);
automatic telemetry and opportunistic limit notes (Decision 2); the
boundaries (the Mayor opens and dispatches, the desk prepares, reviews and
triages, the liaison approves); the declined alternatives (a program of its
own, an unmanaged session, a hand per design, the liaison's conversation,
an inbox and a root helper for transport). It amends ADR 0048 (a design's
packet is cut by the desk; the liaison keeps a formulation's) and ADR 0044
(the item store has a second holder), each of which gains the one-line
amendment note `docs/adr/0033-...` shows.

## Parts, in order

| Part | Where | Worked by | Waits on |
| --- | --- | --- | --- |
| 1 | weforge-method (rig) | the dispatched path, one convoy | this plan merged |
| 2 | weforge-commons (rig) | the dispatched path, one convoy | Part 1 merged |
| 3 | pentaxis93-nix-config | a hand | Part 1 merged |
| 4 | weforge-infra | a hand, the operator's hand where Babbie restarts | Part 3 |
| 5 | the city | a hand, the desk and the Mayor | Part 4; derivation-desk merged before Task 5.3 |

Parts 1 and 2 are made from this plan by `gc weforge-method derive <plan>
--part 1` and `--part 2`. The Mayor files Parts 3 to 5's tasks in the city's
scope, in the order given, each blocked by the one before it.

### Part 1: weforge-method, the desk

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 1.1 to 1.6 in that order, slung once
this plan is merged. It does not wait on packet-builder Part 2b or on
derivation-desk: nothing it builds runs until Part 5. The part gives the item
store a second holder, adds the desk's agent, prompt and skill, teaches the
Mayor's fragment and the liaison's prompt the changed flow, and adds the
pack's record and documents. Its merge needs a deploy of Babbie for
`weforge-item` (it touches `src/`; Parts 3 and 4) and opens a `route-audit`
task for the agents it adds and changes (it touches `agents/`). The part is
done when the six tasks are on `main` and `nix flake check` passes there.

**Requirements**

1. `weforge-item` keeps a second store, the design desk's, with its own root,
   prefix and party, chosen by `--store` or the session's alias, holding one
   item in hand and refusing due times, while the liaison's store, data and
   behavior are unchanged.
2. The desk's store is backed up by an order of its own, and the packet
   builder neither copies it nor lets its IDs through.
3. The agent `weforge-method.design-desk` is declared at the city's scope in
   its own directory, starts fresh with the harness's memory off, and its
   prompt says what the desk owns and what it never does, renders the
   operator-intent and sovereignty fragments, and names no host, harness,
   provider, model, person or path.
4. The skill `weforge-method.design-desk` gives every act of the desk's
   work, and the items skill serves the desk's session as well as the
   liaison's.
5. The Mayor's fragment opens a derived design at the desk and dispatches
   its alone and pinch hands, and the liaison's prompt approves the desk's
   specs and cuts formulations alone.
6. The pack's record, its amendments and the documents describe the desk.

#### Task 1.1: the item store's second holder

**Covers:** 1

**Files:**
- Modify: `src/item/store.rs`, `src/item/bead.rs`, `src/item/acts.rs`,
  `src/item/list.rs`, `src/item/status.rs`, `src/item/load.rs`,
  `src/item/mod.rs`, `src/bin/item.rs`, `tests/item.rs`,
  `commands/item/help.md`

**Brief:**

Read the Decisions "The desk's store" first; this task builds it. Add
`Holder` to `src/item/store.rs` as given there, and give `Store` a `holder`
field: `Store::of(city: &Path, holder: Holder) -> Self` and `Store::at(city)
= Store::of(city, Holder::Liaison)`, with `pub fn holder(&self) -> Holder`.
`init` passes `self.holder.prefix()` to `bd init --prefix` and to
`city_routes_prefix`, whose refusal names that prefix. Every message that
says "liaison store" takes `self.holder.alias()`; `ItemError::NoStore`
becomes `NoStore(Holder)` and renders "the city has no {alias} store. Run
item init". `PREFIX` stays as `pub const PREFIX: &str = "lia";` with a
comment that it is the liaison's, and a unit test asserts it equals
`Holder::Liaison.prefix()`.

`src/item/bead.rs`: `Party::DesignDesk` (clap value `design-desk`, label
`to:design-desk`); `Item::from_bead` accepts the three labels. `acts.rs`:
`capture` and `change` refuse a `--to` outside `store.holder().parties()`
with `ItemError::Usage("the {alias} store keeps items for {parties}")`, and
a `--due` when `!store.holder().takes_due()` with `ItemError::Refused("the
design desk's items take no due time; an arrival wakes the desk")`, both
before any write. `status.rs` renders `Party::DesignDesk` as `own`, as it
renders `Party::Liaison`. `list.rs`'s "last taken" marker reads the newest
`taken_at` among the items of the holder's first party (`Operator` for the
liaison, as today; `DesignDesk` for the desk).

`src/bin/item.rs`: a global `--store <liaison|design-desk>`
(`value_enum`); the holder is the flag's, else `Holder::of_alias(GC_ALIAS)`,
else `Holder::Liaison`. The hook acts (`status`, `session`) run only when
`GC_ALIAS` is some holder's alias, against that holder's store, and stay
silent otherwise, exactly as the liaison's do now. The command's `about`
becomes "Keep a standing session's items in its own store." and `init`'s
doc comment "Make the session's store.". `commands/item/help.md` gains a
section "The design desk's store": `--store`, the alias rule, the root
`<city>/.gc/weforge-design-desk`, the prefix `dsk`, the one party
`design-desk`, and that its items take no due time.

Tests, in `tests/item.rs` (stubbed `bd` unless marked) and the modules'
unit tests:

- `the_holder_is_the_flag_then_the_alias_then_the_liaison`: `init` with a
  stub prints `store: <city>/.gc/weforge-design-desk` for `--store
  design-desk`, and for `GC_ALIAS=design-desk` with no flag; the liaison's
  path with no flag and no alias, and with `GC_ALIAS=mayor`; `--store
  liaison` wins over `GC_ALIAS=design-desk`.
- `the_desk_s_store_keeps_its_own_party_alone`: `--store design-desk capture
  --to liaison` and `--store liaison capture --to design-desk` exit `2` and
  call no `bd` write.
- `the_desk_s_items_take_no_due_time`: `--store design-desk capture --due
  <time>` and `change <id> --due <time>` exit `3`, naming the rule, and call
  no `bd` write.
- `status_prints_in_the_desk_s_session_from_its_own_store`: the hook with
  `GC_ALIAS=design-desk` reads the desk's store (its stubbed list), and
  `status_prints_in_the_liaison_s_session_alone` keeps its assertion for
  every other alias it names.
- `init_refuses_a_prefix_the_city_routes` gains a case: a city whose routes
  hold `dsk` refuses `--store design-desk init` with exit `3`, and the
  liaison's case is unchanged.
- `#[ignore = "runs bd"]` `the_two_stores_never_meet`: both stores
  initialized in one city; an item captured in each; `list` in each shows its
  own alone, the IDs start `lia-` and `dsk-`; a take-up in the desk's store
  succeeds while the liaison holds an item of each party.
- `#[ignore = "runs bd"]` `the_desk_holds_one_design_in_hand`: two captured,
  the first taken up, the second's take-up exits `3`; `boundary` exits `1`;
  after `set-down --waiting-on party:liaison`, `boundary` exits `0`, and
  `start` returns an item left in hand to queued.
- Unit: `holder_names_its_alias_dir_and_prefix` and
  `the_liaison_s_prefix_is_unchanged`.

Verify: `cargo test --test item`, `cargo test --lib item`, then `cargo test
--test item -- --ignored` where `bd` is on `PATH`, then clippy and fmt; the
whole of `cargo test` passes with no other test edited.

Commit: `Give the item store a second holder, the design desk, beside the liaison's`.

- [ ] **Step 1: write the failing tests above.**
- [ ] **Step 2: `Holder`, `Store::of` and the messages**; expected: the unit tests pass, every existing test passes.
- [ ] **Step 3: the party, the refusals and the marker.**
- [ ] **Step 4: `--store`, the alias rule and the hooks**; expected: `--test item` passes.
- [ ] **Step 5: the help, the ignored tests with `bd`, clippy, fmt, commit.**

#### Task 1.2: the desk's backup, and the packet builder's gate

**Covers:** 2

**Files:**
- Create: `orders/item-backup-desk.toml`
- Modify: `src/item/backup.rs`, `src/packet/privacy.rs`,
  `src/packet/redact.rs`, `tests/item.rs`, `tests/order.rs`

**Brief:**

`backup::run` writes to `city.join(".dolt-backup").join(store.holder().prefix())`,
so the liaison's destination stays `.dolt-backup/lia`.
`orders/item-backup-desk.toml` copies `orders/item-backup.toml`'s
`[order]` table (`scope = "city"`, `no_work_gate = true`, `trigger =
"cooldown"`, `interval = "6h"`, `timeout = "5m"`) with `exec = 'weforge-item
--store design-desk backup'`, and a comment that it backs up the design
desk's store beside the liaison's, under the same lock, by an order of its
own so that each keeps its own bound. A store that does not exist is skipped
as today ("skipped no store"), so the order is harmless in a city without a
desk.

`src/packet/privacy.rs`: the places nothing is copied from take each
`Holder::ALL` directory (`lenient_canonical(&city.join(holder.dir()))`), and
its doc comment names both stores. `src/packet/redact.rs`: `from_listing`
starts its prefixes from `Holder::ALL`'s prefixes.

Tests:

- `tests/item.rs`, `#[ignore = "runs bd"]`
  `the_desk_s_backup_goes_to_its_own_destination`: as
  `backup_makes_its_destination_once_and_syncs`, for `--store design-desk`,
  asserting `.dolt-backup/dsk` and no `.dolt-backup/lia` made.
- `tests/order.rs`: `the_desk_s_backup_order_runs_its_store` parses the new
  order, asserts its exec and that its trigger, interval, timeout and
  `no_work_gate` equal the liaison's order's.
- `src/packet/privacy.rs` unit: the places cover
  `<city>/.gc/weforge-design-desk/x`, beside the liaison's case.
- `src/packet/redact.rs` unit: `dsk-12ab` is redacted, beside `lia-12ab`.

Verify: `cargo test --test order --test packet`, `cargo test --lib packet`,
`cargo test --test item`, then clippy and fmt.

Commit: `Back up the design desk's store and keep it out of every packet`.

- [ ] **Step 1: the failing tests.**
- [ ] **Step 2: the destination by prefix, and the order.**
- [ ] **Step 3: the privacy places and the redaction prefixes**; expected: the tests pass.
- [ ] **Step 4: clippy, fmt, commit.**

#### Task 1.3: the desk's agent and prompt

**Covers:** 3

**Files:**
- Create: `agents/design-desk/agent.toml`,
  `agents/design-desk/prompt.template.md`, `tests/design_desk.rs`
- Modify: `tests/operator_intent.rs`, `tests/what_and_how.rs`,
  `template-fragments/weforge-method-operator-intent.template.md`,
  `template-fragments/weforge-method-what-and-how.template.md`

**Brief:**

`agents/design-desk/agent.toml`, in the form of `agents/liaison/agent.toml`:
`description = "The city's design desk: holds the queue of designs to
derive, prepares each, reviews and triages its spec, and brings it to the
liaison to approve"`, `scope = "city"`, `work_dir = ".gc/agents/design-desk"`,
`wake_mode = "fresh"`, and `[env] CLAUDE_CODE_DISABLE_AUTO_MEMORY = "1"`
(the desk keeps its memory in the stores). No `prompt_mode`, `args`,
`provider` or `patch`: the city's patch gives the arguments.

`agents/design-desk/prompt.template.md` is the desk's standing instructions,
in the liaison's register, its wording the builder's within what follows.
It says:

- What the desk is and owns: the queue of the city's change designs to
  derive; for each, the readiness test, the packet, the work with the
  operator in their window, the review by another family, its triage and the
  revised spec, the request for approval, the close, and the design
  session's record. The Mayor owns the opening of a change and every
  dispatch; the liaison owns a finished spec's approval and the operator's
  conversation; the operator owns their decisions. Change designs only: the
  daily circle's work is not the desk's (Decision 1).
- It takes a turn when mail arrives or the operator speaks, and does nothing
  on a timer.
- `{{ template "weforge-method-operator-intent" . }}` once, for the
  operator's window; and `{{ template "weforge-method-what-and-how" . }}`
  once, as a section of its own level, for its crossings with the Mayor and
  the liaison.
- The operator is not a gate: nothing they did not ask for waits on them; a
  design with the operator simply holds until their window; the desk never
  asks for a cost reading or reminds them (Decision 2); a limit they mention
  is noted as the skill says.
- One design in hand, by `gc weforge-method item`, with the skill
  `weforge-method.items`; listing, sending a packet and taking in a return
  need no take-up; each step finished is a stage note on the design's phase
  bead.
- A question no decision of the operator's settles is never answered by the
  desk's guess; it goes to the Mayor as the skill says. A principle found
  unsettled goes to the liaison.
- The start and fresh starts as the Decisions "Fresh starts" give them, and
  never a restart while the operator is in a conversation with it.
- What it never does: send anything to `human`; put anything of the
  operator's own record into a mail, a bead or a spec; change its own prompt
  or skills (it proposes the change); start, close or charge a session;
  answer an operator's question by its own guess; reach private material for
  a design whose spec lands in a public repository.
- Its skills by name: `weforge-method.design-desk`,
  `weforge-method.derivation`, `weforge-method.packet`,
  `weforge-method.harnesses`, `weforge-method.radicle` and
  `weforge-method.items`.

The fragments' comments that list their renderers add the desk's prompt.

`tests/design_desk.rs` (pointers and structure, no wording):

- `the_desk_is_city_scoped_in_its_own_directory`: `agent.toml`'s
  description, scope, work directory and wake mode as above; `env` holds the
  one key; no `prompt_mode`, `args` or `patch`; the prompt file exists.
- `the_prompt_names_its_skills_and_commands`: each skill above,
  `gc weforge-method item`, `gc runtime request-restart` and `human`.
- `the_prompt_names_no_tool_host_person_or_path`: the liaison test's regex
  and path parts, and no `rad:` ID but weforge-commons'.
- `the_prompt_renders_each_fragment_once`.

`tests/operator_intent.rs` and `tests/what_and_how.rs`: the lists of the
fragments' renderers gain `agents/design-desk/prompt.template.md`
(`only_the_liaison_and_the_mayor_render_the_rule` becomes
`only_the_desk_the_liaison_and_the_mayor_render_the_rule`); every other
assertion is unchanged, `no_other_text_repeats_the_rule` included.

Verify: `cargo test --test design_desk --test operator_intent --test
what_and_how --test liaison --test pack`, then clippy and fmt.

Commit: `Add the design desk, the city's standing session for its change designs`.

- [ ] **Step 1: the failing tests.**
- [ ] **Step 2: `agent.toml`.**
- [ ] **Step 3: the prompt, and the fragments' comments**; expected: the tests pass.
- [ ] **Step 4: clippy, fmt, commit.**

#### Task 1.4: the desk's skill

**Covers:** 4

**Files:**
- Create: `skills/design-desk/SKILL.md`
- Modify: `skills/items/SKILL.md`, `skills/README.md`, `tests/skills.rs`

**Brief:**

`skills/design-desk/SKILL.md`, with front matter `name: design-desk` and a
description that begins "Use in the design desk's session for every act on a
design", says how the desk does its work. It defers to
`weforge-method.derivation` for the method itself (readiness, the brief, the
spec's form, the review's brief and checks, the triage) and says only what
is the desk's. Its sections, with what each carries, are the Decisions this
plan makes, rendered as instructions:

1. **Intake.** At a start and on mail naming a slug: list the
   `phase:brainstorm` beads assigned to `design-desk` in the city's scope
   (`gc bd --city <city> list --assignee design-desk --label phase:brainstorm
   --json`), capture an item for each that has none (Decisions "A design's
   thread"), claim the phase bead at its first take-up, and write `desk:
   taken in`.
2. **The thread.** The stage table, the note's form, and what each item is
   set down waiting on.
3. **Readiness.** Part 1 of the derivation skill. An unsettled principle:
   note it on the phase bead, mail the liaison with `--notify` naming the
   slug and the principle, set down waiting on `party:liaison`. A route:
   `operator-chair` goes on; `alone` and `pinch` go to the Mayor (Decisions
   "The routes").
4. **The packet.** Write the brief in the handover's form (part 1 of the
   derivation skill) to the change's scratch, cut with `gc weforge-method
   packet build` by `weforge-method.packet` with `--dest <home>`, and record
   `packet cut, <id>`. Where design kinds still refuse for want of the
   method's file (packet-builder Part 2b), set down waiting on
   `change:packet-builder`; never cut a packet by hand.
5. **The operator's window.** What is ready; sending the packet and taking
   the return (Decisions "The transport"); committing the returned spec
   unchanged on the change's branch in its worktree (Decisions "The worktree
   and the branch"); a limit note (Decisions "Limit notes"); nothing asked
   about cost. A file the designer asks for mid-session, relayed by the
   operator, is sent only where it is tracked in a public repository, headed
   with its repository, path and commit, and is noted on the phase bead so
   that the triage records it with `packet miss add` even where the spec's
   "Mid-session asks" omits it.
6. **The review.** The reviewer (Decisions "The reviewer"); the brief as part
   4 of the derivation skill gives it, with what may be read but not quoted;
   the run by `weforge-method.harnesses`, in the background, ending in
   `gc mail send design-desk --notify`; the model read back from the run's
   record; a run whose record shows the wrong family or no model does not
   count and is run again; the report kept beside the spec.
7. **The triage.** Each finding checked against the live files; taken,
   taken another way or declined, each with its reason; the spec revised to
   it, with "The outside review" before "Answered from silence"; a revision
   beyond the findings reviewed again by a model of neither the designer's
   family nor the desk's; `packet audit` and `packet miss add` as
   `weforge-method.packet` gives them, a quick fix mailed to the Mayor for
   each recall miss; the commit; `triaged, <commit>`.
8. **A question for the operator.** Decisions "A question for the operator".
9. **Approval.** One mail to the liaison with `--notify`, subject
   `spec-for-approval: <slug> @ <short commit>`, giving the slug, the home,
   the branch, the spec's path and commit, the packet, the designer's model,
   the reviewer's verified model and verdict, the triage's counts, the review
   report's path, and pointers to "Answered from silence" and "For the
   operator". The liaison answers by mail: approved at a commit, or what to
   change, which the desk does, attributing the choice to the liaison in
   "Answered from silence", and submits again.
10. **The close.** On approval: check that the approved commit is the
    branch's head; rewrite the epic's brief from the spec, as CONTRIBUTING's
    moment 1 lists its contents (`gc bd --city <city> update <epic>
    --body-file <file>`); write the design session's record (Decisions); close
    the phase bead with "Approved spec at <commit> on branch <slug> in
    <home>"; close the item; mail the Mayor with `--notify`, subject
    `spec-approved: <slug> @ <short commit>`; leave the worktree.
11. **Fresh starts.** Decisions "Fresh starts".

`skills/items/SKILL.md`: its gate reads that the item command serves the
liaison's session and the design desk's, and names the desk's one party,
`design-desk`, and that its items take no due time; every other line is
unchanged. `skills/README.md` lists `weforge-method.design-desk` in its
table and its list of the pack's skills. `tests/skills.rs`:
`the_desk_s_skill_is_present_under_its_name` checks the front matter and
that the skill names `weforge-method.derivation`, `weforge-method.packet`,
`weforge-method.harnesses`, `gc weforge-method route show`, `gc weforge-method
item boundary && gc runtime request-restart` and `--notify`.

Verify: `cargo test --test skills --test links --test pack`, then clippy and
fmt.

Commit: `Give the design desk its skill, and the items skill to its session`.

- [ ] **Step 1: the failing test.**
- [ ] **Step 2: the skill.**
- [ ] **Step 3: the items skill's gate and the README**; expected: the tests pass.
- [ ] **Step 4: commit.**

#### Task 1.5: the Mayor's fragment and the liaison's prompt

**Covers:** 5

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`,
  `agents/liaison/prompt.template.md`, `tests/fragment.rs`,
  `tests/liaison.rs`

**Brief:**

The Mayor's fragment, in "The change and its phase beads" and beside the
brainstorm's gate:

- A change whose design is to be derived opens at the desk: the Mayor makes
  the epic and phase beads as now, assigns the `phase:brainstorm` bead to
  `design-desk`, and mails `design-desk` with `--notify`, subject
  `design-ready: <slug>`. The desk claims the phase bead, closes it on the
  approved spec and rewrites the epic's brief, which the phase-closure list
  says of "the brainstorm's session".
- The brainstorm's gate applies to a hand the Mayor dispatches: the `alone`
  and `pinch` routes at the desk's mail, and a brainstorm the operator asks
  to hold in a hand of their own. A design at the desk in the designer's app
  spends no meter of the city's. An `alone` or `pinch` hand is a task the
  Mayor files under the epic and charges, whose charge names the desk as
  where its spec goes (the desk's derivation brief is on the phase bead).
- A question the desk mails for the operator is filed by the Mayor with
  `escalate`, as any proposal.
- The Mayor's mail list gains the desk: it mails the desk what the desk must
  act on (a design ready, a dispatch done, a proposal's answer), and no
  progress.

The liaison's prompt:

- "What you do": the packet bullet speaks of a formulation alone, and a new
  bullet says that the liaison approves a design's spec when the design desk
  brings it reviewed and triaged, checking it by part 5 of
  `weforge-method.derivation`, and answers the desk by mail; and that it
  shapes with the operator a principle the desk returns as unsettled, then
  mails the desk.
- "What is not yours": a design's readiness, packet, review and triage are
  the design desk's.
- `weforge-method.packet` stays named once, and the prompt still names no
  tool, host, person or path.

Tests: `tests/fragment.rs` gains `the_fragment_opens_a_derived_design_at_the_desk`
(the fragment names `design-desk`, `design-ready`, `--notify` and
`escalate`); `tests/liaison.rs`'s `the_prompt_names_its_commands_tool_and_standing_bead`
gains `design desk`; `tests/packet.rs`'s count of `weforge-method.packet` in
the prompt stays one.

Verify: `cargo test --test fragment --test liaison --test packet --test
what_and_how --test operator_intent`, then clippy and fmt.

Commit: `Open a derived design at the desk, and have the liaison approve its specs`.

- [ ] **Step 1: the failing tests.**
- [ ] **Step 2: the Mayor's fragment.**
- [ ] **Step 3: the liaison's prompt**; expected: the tests pass.
- [ ] **Step 4: commit.**

#### Task 1.6: the record and the documents

**Covers:** 6

**Files:**
- Create: `docs/adr/<NNNN>-change-designs-run-at-a-standing-desk-and-the-liaison-approves-them.md`
- Modify: `docs/adr/0044-the-liaison-s-items-are-beads-of-a-store-of-its-own-behind-one-command-and-its-note-is-removed.md`,
  `docs/adr/0048-the-liaison-cuts-a-packet-by-a-program-and-one-confined-selector.md`,
  `docs/reference.md`, `docs/roadmap.md`, `tests/pack.rs`

**Brief:**

The pack's record, Proposed, at the next free number (Global Constraints),
in the form of ADR 0048: Context, the alternatives weighed and declined with
their reasons, Decision and Consequences, as the Decisions "The records"
list them. Its Status says it amends ADR 0044 and ADR 0048. Those two gain,
under their Status, the line `Amended <date> by [ADR <NNNN>](<file>): <what
changed>`, as ADR 0033 shows: for 0044, that the item store has a second
holder, the design desk; for 0048, that a design's packet is cut by the
design desk, and the liaison cuts a formulation's. It names no model,
version, host, private repository or book.

`docs/reference.md`: a section "The design desk" after the liaison's, giving
the agent, the city's declaration (`[[named_session]] name = "design-desk"`,
`template = "weforge-method.design-desk"`, `mode = "always"`), the patch's
`args` in the liaison's form, `WEFORGE_DESK_DEVICE`, the store and its
backup order, and the skill. `docs/roadmap.md`'s current capabilities gain
the desk beside its entry for the liaison, and its entry for packets says a
design's packet is cut outside the desk's context.
`tests/pack.rs`: `the_reference_describes_the_design_desk` checks
`name = "design-desk"`, `weforge-method.design-desk`, `--store design-desk`
and `WEFORGE_DESK_DEVICE` in `docs/reference.md`.

Verify: `cargo test --test pack --test links --test skills`, then a full
`nix flake check` under the lock (Global Constraints).

Commit: `Record why change designs run at a standing desk`.

- [ ] **Step 1: the failing test.**
- [ ] **Step 2: the record and the amendments.**
- [ ] **Step 3: the documents.**
- [ ] **Step 4: `nix flake check`**; expected: pass.
- [ ] **Step 5: commit.**

### Part 2: weforge-commons, the brainstorm's moment

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, public,
default branch `main`, rig `weforge-commons` (prefix `wc`). Built by the
dispatched path: one convoy over Task 2.1, slung once Part 1 has merged, so
that CONTRIBUTING never describes a desk the pack does not have. The part
changes CONTRIBUTING's moment 2 and the sentences of moments 1 and 3 that
name the brainstorm's session. The part is done when Task 2.1 is on `main`
and the repository's checks pass there.

**Requirements**

1. CONTRIBUTING's loop says that a change whose design is derived opens at
   the city's design desk, which prepares it, has its spec reviewed by a
   model of another family and triages the review, brings the spec to the
   liaison to approve, closes the phase bead on the approved spec and
   rewrites the brief, citing weforge-method's ADR 0050 as the record.

#### Task 2.1: CONTRIBUTING's moment 2

**Covers:** 1

**Files:**
- Modify: `CONTRIBUTING.md`

**Brief:**

In "The loop", moment 2: a design to be derived is charged by the Mayor to
the city's design desk, a standing session, which tests its readiness,
carries it to its designer (in an app with the operator in the chair, or in
a hand the Mayor dispatches when no question is the operator's or the
operator's window will not come in time), has the spec reviewed by a model
of another family than its author's and triages each finding (ADR 0040),
and brings it to the liaison, who approves it on that record; the desk closes
the phase bead with the spec's commit in the reason and rewrites the brief
on the epic. A brainstorm the operator holds in a hand of their own keeps
today's form. Cite weforge-method's record as weforge-method ADR 0050
(`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, its path), by the number it took at
Part 1's merge. Moment 1's "starting the brainstorm's session" reads
"charging the brainstorm to the design desk or starting its session". No
other text changes. American English, the serial comma, no em-dashes.

Verify: the repository's `Checks:` line in its `AGENTS.md`, and every link
in the changed paragraphs resolves.

Commit: `Say that a derived design runs at the city's design desk`.

- [ ] **Step 1: the change.**
- [ ] **Step 2: the checks; commit.**

### Part 3: pentaxis93-nix-config, the input

Worked by a hand once Part 1 has merged, a task the Mayor files in the city's
scope and labels `deploy`. The part is done when the input names Part 1's
merge commit on pentaxis93-nix-config's `main`.

**Requirements**

1. pentaxis93-nix-config's `weforge-method` input names Part 1's merge.

#### Task 3.1: the input

**Covers:** 1

`docs/delivery.md`, "Procedure", step 1: edit the input's `rev` to Part 1's
merge commit, `nix flake lock --update-input weforge-method` under the lock,
and deliver as the repository's own procedure directs.

Verify: the input's `rev` and lock on `main` name the merge commit.

- [ ] **Step 1: the input, the lock and the delivery.**

### Part 4: weforge-infra, the deploy

Worked by a hand once Part 3 is done, a task the Mayor files and labels
`deploy`; where the deploy restarts Babbie, the operator's hand runs it as
`docs/delivery.md` says. The part is done when Babbie runs the build and the
city's pin is level.

**Requirements**

1. Babbie runs `weforge-item` from Part 1's merge, and the city's pin is
   level.

#### Task 4.1: the deploy

**Covers:** 1

`docs/delivery.md`, "Procedure", step 2 and step 3, with its "Readings,
deploys and lane changes" checks before and after.

Verify: `/run/current-system/sw/bin/weforge-item --version` names Part 1's
merge commit; `weforge-item --store design-desk --help` answers;
`gc weforge-method pin --check` prints `level:`.

- [ ] **Step 1: the input, the check and the deploy.**
- [ ] **Step 2: the pin and the verification.**

### Part 5: the city, the desk running

Worked by a hand in `~/cities/weforge` (Tasks 5.1 and 5.2), by the Mayor
(Task 5.3) and by the desk (Task 5.4), each task filed by the Mayor in the
city's scope and blocked by the one before. Task 5.3 waits also on
derivation-desk's merge, so that no session meets the derivation skill and
the desk in disagreement. The part is done when the desk runs, holds the
queue and has carried one design to its approval.

**Requirements**

1. The city declares the desk's named session and its patch, and its
   `AGENTS.md` describes the desk.
2. The desk's store exists, the session runs in Remote Control as
   `design-desk`, mail with `--notify` opens its turn, and this design's own
   session record is on its phase bead.
3. The designs waiting to be derived are at the desk.
4. One design has gone through the desk to the liaison's approval and its
   phase bead's close, with its record on that bead.

#### Task 5.1: the city's declaration

**Covers:** 1

A hand, in a city worktree, delivered as the city's `AGENTS.md` says (a
patch, then `main` pulled). The city's `pack.toml` gains, after the
liaison's, with a comment in the liaison's form:

```toml
# The design desk, the city's standing session for its change designs: the
# WeForge pack declares the agent, and the city declares its session.
[[named_session]]
name = "design-desk"
template = "weforge-method.design-desk"
mode = "always"
```

`city.toml` gains, after the liaison's patch, a patch in its form:

```toml
# The design desk, which pack.toml declares (design-desk). Every incarnation
# starts named and in Remote Control, so the operator's phone finds it as
# "design-desk" after a fresh start. Its model copies the liaison's until the
# city's model policy gives the desk a kind.
[[patches.agent]]
name = "weforge-method.design-desk"
option_defaults = { model = "claude-opus-5-5", effort = "high" }
args = ["--name", "design-desk", "--remote-control", "design-desk"]
env = { WEFORGE_DESK_DEVICE = "<the device the liaison sends packets to today>" }
```

The device's name is the one the liaison uses now, which the hand asks the
liaison for by mail; where it has none, the line is left out and the desk
asks the operator. `AGENTS.md`'s "Sessions" says that a change's design to be
derived runs at the design desk, `design-desk` in Remote Control, which the
Mayor charges and the liaison's approval closes, and its paragraph on the
brainstorm's gate says the gate applies to the hands the Mayor dispatches.

Verify: `gc lint .`; `gc session list` (after the reload) shows
`design-desk`.

- [ ] **Step 1: `pack.toml`, `city.toml` and `AGENTS.md`.**
- [ ] **Step 2: `gc lint .`, the patch, its merge and the pull.**

#### Task 5.2: the desk's store and its first wake

**Covers:** 2

A hand. Run `gc weforge-method item --store design-desk init`; check that
the session runs, that it appears as `design-desk` in Remote Control (the
operator confirms in one line at their next window, which nothing waits on),
and that a mail sent to it with `--notify` opens its turn and that it
answers it. Write this design's own session record, in the Decisions' form,
as a comment on design-desk's brainstorm phase bead, from the spec's "The
outside review" (its last paragraph gives the figures; the operator's two
decisions; the route `operator-chair`; the approval at the spec's commit by
the liaison on 2026-12-19).

Verify: `gc weforge-method item --store design-desk list` reads the store;
the mail's answer; the record on the bead.

- [ ] **Step 1: the store.**
- [ ] **Step 2: the session, Remote Control and the wake.**
- [ ] **Step 3: the record.**

#### Task 5.3: the queue moves to the desk

**Covers:** 3

The Mayor's, once derivation-desk has merged. For each change whose design
waits to be derived (operator-state, evocative-channels and change-path at
this plan, and any opened since), assign its `phase:brainstorm` bead to
`design-desk` and mail the desk `design-ready: <slug>`.

Verify: `gc weforge-method item --store design-desk list` shows one item per
change, each taken in on its phase bead.

- [ ] **Step 1: the assignments and the mail.**

#### Task 5.4: the first design through the desk

**Covers:** 4

The desk's own work, by its skill, on the first design it can take by
either route; the Mayor closes this task when the design's phase bead is
closed on its approved spec with its record on it.

Verify: the phase bead closed by the desk, its stage notes and its record.

- [ ] **Step 1: one design to its close.**

## What each part needs before the sling

| Part | Before it starts |
| --- | --- |
| 1 | this plan and the spec on weforge-method's `main` |
| 2 | Part 1 merged, its record's number known |
| 3 | Part 1 merged |
| 4 | Part 3 done; no reading running (`docs/delivery.md`) |
| 5 | Part 4 done; Task 5.3 also derivation-desk merged; live packets also packet-builder Part 2b (the desk holds a design on it, as its skill says) |

## The spec's completion condition, mapped

The spec's section 7 read through the triage (#4, #13, #14, #15):

| Condition | Evidence |
| --- | --- |
| 1. The agent, its prompt and skill, the prompt and fragment changes, the store's second holder, tests, documents and the record merged, `nix flake check` passing | Part 1, Tasks 1.1 to 1.6; publish's preflight at the merge |
| 2. Deployed, the pin level, the desk's store made, the session running in Remote Control and woken by mail | Parts 3 and 4; Tasks 5.1 and 5.2 |
| 3. The waiting designs at the desk, each on its own bead | Task 5.3 |
| 4. One design through the desk by either route, with its record readable on its bead, beside this design's own | Tasks 5.4 and 5.2 |
| (the triage, #5) CONTRIBUTING's moment 2 | Part 2 |

## Left to the builder

Within the spec, the triage and the Decisions above:

- The internals of the store's change below the behavior its brief gives:
  how `Store` carries its holder through `Acts`, `status` and `load`.
- The wording of the prompt, the skill, the help, the record, the
  amendments, CONTRIBUTING's paragraph and the city's comments, within what
  each brief says they carry.

## Left to the Mayor

- **Parts 1 and 2's convoys**, made with `gc weforge-method derive
  docs/superpowers/plans/2026-12-19-design-desk.md --part 1` and `--part 2`,
  and slung with the variables each prints, Part 2's after Part 1's merge.
- **A deploy phase** for the change, since Part 1 touches `src/`, with Parts
  3 and 4's tasks beneath it labelled `deploy`, and Part 5's tasks, filed in
  the city's scope in the order given, each blocked by the one before; Task
  5.3 blocked also by derivation-desk's merge; Task 5.4 assigned to the desk.
- **The route audit** Part 1's merge opens for `agents/`, and the deploy
  Part 4 needs, escalated as `docs/delivery.md` says where Babbie restarts.
- **The order against derivation-desk**, which edits
  `skills/derivation/SKILL.md` and may touch the liaison's prompt or the
  Mayor's fragment: whichever merges second applies its change to the text
  it finds.
- **The record's number**, where another change takes 0050 first.
- **The spec's two headings.** `derive` reads the spec's Intent and
  Non-goals by a level-2 heading whose text is exactly `Intent` and
  `Non-goals` (`src/derive.rs`, `read_spec`). The approved spec, following
  the numbered list of sections in part 3 of `weforge-method.derivation`,
  titles them `1. Intent` and `9. Non-goals`, so `derive` refuses it ("spec
  has no ## Intent section"). The spec was filed with no text changed, as its
  charge asked, so the choice is the Mayor's: re-title the two headings on
  the branch, a change of two section numbers and nothing else, before
  deriving; or a quick fix to `derive` that reads a heading with a leading
  section number, which every spec in the derivation skill's form needs and
  which must be installed before Parts 1 and 2 derive. The plan recommends
  both: the re-titling now, so that this change does not wait on a deploy,
  and the quick fix, so that the next design from the desk derives as
  written.

## Library

The need: at the depth of a technique, how to give an existing
single-identity component (the item store, with its one-in-hand rule, its
command, hooks, backup and sweep) a second identity without changing the
first's behavior, data or tests, and how to test that; and what the
literature says of a limit of one item in hand for a standing worker with a
queue of independent items, so that the plan's store, tests and queue
discipline can be set. The spec carries no Library section of its own; this
plan's reading is its own.

The reference library was read by a delegated reader at the depth of a
technique. The record holds the passages cited, at
`pentaxis93-library: citations/weforge-method/2026-12-19-design-desk.md`.
Where this plan's judgment rests on a passage, the text says so by the
passage's number in the record, and the judgment is the plan's own: the desk
gets a second instance of the store beside the liaison's, with its own data,
backup and onboarding, rather than one store shared by both (library record,
1); the holder enters as an explicit argument whose default is the liaison's,
and isolation is tested with two real instances in a temporary city rather
than by patching (library record, 2); the desk's pull and set-down are
explicit, with one design in hand and one visible queue and no staging queue
between (library records, 3 and 4).

The library held nothing adequate on two of the plan's questions, and the
record lists the terms searched: characterization tests as a technique (the
order "pin the existing behavior, then add the parameter" is the plan's own,
in the Global Constraints' first rule on the liaison's store), and the cost
of switching between items for a single standing worker (the desk's limit of
one rests on the approved design and the item store's rule, not on the
library).

The record lists three corrections to the catalog.

## The review's round

To be written when the plan's review by a model of another family has come
back and been triaged.
