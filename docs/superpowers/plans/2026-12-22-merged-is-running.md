# merged-is-running: implementation plan

Date: 2026-12-22. Status: planned by the merged-is-running hand, alone, on
Claude Opus 5.6, from the spec the liaison approved on 2026-12-22 (written into
`fcc03b3e`), and amended that day after the operator decided that Babbie goes
away once their city runs on WeForge's hosting (the spec's "The amendment").
Part 1 is done, and merged with this plan. Part 2 is planned in
full here. Parts 3 and 4 are planned in full in weforge-infra, which is
private. Parts 5 to 9 have their place, their waits, and their outcomes here,
and each is planned in full when what it waits on is near.
Slug: `merged-is-running`. Home: weforge-method, the WeForge pack.

> **For agentic workers:** a task's bead carries only the text under its
> heading, since that is what `derive` puts in it, so each brief opens with a
> **Read first** line naming what it rests on. Read it before starting. Part 2
> is a hand's. Steps use checkbox (`- [ ]`) syntax.

**Goal:** what is merged is what runs, and where it is not yet, one read says
so.

**Architecture:** a stamp in what each host activates names the revision that
asks for it. A fixed, read-only reading of the hosts gives those names, and a
block on the city's capacity card compares them with `main`. Between the merge
and its running stand two roads, change-path's on Babbie for as long as Babbie
carries the operator's city, and the definition's in every hosted city, and this
change makes each plan name the other. A change to the city's own files carries what it alters and lands by
a soft reload.

**Tech Stack:** Markdown for Parts 1 and 2; Nix, bash, and `jq` for Parts 3 to
5; Rust and Nix for Part 6; Rust 1.98.1 in the pack's crate for Parts 7 and 9;
TOML for Part 8.

**Spec:** `docs/superpowers/specs/2026-12-22-merged-is-running-design.md`
(weforge-method), cited as "the spec", with its Design sections as "Design,
n".

## Global Constraints

Every brief's **Read first** line names these.

- **Nothing on the private city's road waits on this change.** Where a part
  here would touch a file that a part of `factory-definition` is changing,
  that one goes first.
- **No new program, session, store, order, or timer.**
- **What the reading claims** is the revision that asks for what runs. No text
  says that it shows a deploy, a time, or an activation that is over.
- **A deploy is a task of its own,** labeled `deploy`, which the Mayor makes
  or charges. No merge changes a machine. No deploy that restarts the
  Gazette's guest crosses its day.
- **weforge-infra is private.** Text in a public repository, a bead of the
  city's scope, and a mail name its interfaces only as far as another
  repository depends on them.
- **Heavy work on Babbie** runs under `flock
  /var/mnt/scratch/heavy-run.lock`, once around the outer command, with no
  timeout.
- **Text.** Commit subjects are one sentence with no prefix in this repository
  and in weforge-commons, and no attribution lines anywhere. No em dashes.
  American English with the serial comma (weforge-commons ADR 0037).
- **One chain, one commit.** Each task is blocked by the one before it alone,
  and ends with one commit.

## Decisions this plan makes

- **Where the detail lies.** weforge-infra's parts are planned in that
  repository, in the file of this plan's name, with this plan's part numbers.
  `derive` reads Parts 3 and 4 there. This plan holds the order of all nine.
- **Who makes the first deploy.** The spec counts the deploy of `metal-1` to
  Part 3. It is Part 4's first task, since a rig part's convoy goes to workers
  and a deploy is the Mayor's, and since Part 4 is what needs its result.
  "Part 3 delivered" is that task's close.
- **The stamp's form gains two keys:** `follows`, for a place that follows a
  trunk, and a guest's `runner`, so that a change to its memory alone reads as
  pending until it runs. The lines are the spec's.
- **A repository's name in a stamp** is its rig's. The Hub's repository shares
  its name with the city's own, so a stamp calls it `weforge-hub`, as the
  city's beads do.
- **`factory-definition` gains three small parts** in Part 1 here: 18 (this
  city's own pin order), 19 (the operator's configuration names the programs'
  package), and 20 (the pin program's end). A deploy task that 18 and 19 block
  holds the first delivery of its Part 5, and its merge waits on none of them.
- **The upstream requests** are entries 11 and 12 of
  [the contributions](../../upstream/README.md), each with its document and
  its state. The Mayor posts them in their turn: 12 is ready, and 11 owes a run
  of its tests and its patch.

## Parts, in order

| Part | Where | Worked by | Waits on |
| --- | --- | --- | --- |
| 1. The two roads name each other | weforge-method | this plan's hand | nothing; done |
| 2. The record | weforge-commons (rig) | a hand | nothing |
| 3. The stamp and the standing | weforge-infra (rig) | the dispatched path | change-path's Part 1 deployed |
| 4. The reading live, and the diary's end | weforge-infra (rig) | the Mayor and a hand | Part 3 merged |
| 5. The reading on the other two hosts (optional) | weforge-infra (rig) | a hand, and a deploy of each | Part 3 merged |
| 6. Each machine its own programs | weforge-infra (rig) | the dispatched path, and a deploy | Part 3 merged |
| 7. The Live block | weforge-method (rig) | the dispatched path | Part 3 merged; factory-definition's Part 3 and workflow-deep-dive's Part 1 merged |
| 8. The city's `[live]` line | the city | a hand | Task 4.1 closed; Part 7 merged and delivered; a rollback's target that knows the table |
| 9. The effect of a change to the city | weforge-method (rig), and the city | the dispatched path; the Mayor for its live landing | factory-definition's Part 5 merged |

### Part 1: weforge-method, the two roads name each other

Done on 2026-12-22 by this plan's hand, and merged with this plan. What it
changed:

- `factory-definition`'s design and plan, in the five points of the spec's
  Design, 1, and the build inputs of its Parts 5 and 6. Its new Decision "The
  pin until the cutover" and its Parts 18 to 20 hold the second point.
- The beads made from that plan, open and unclaimed, which read as it does.
- change-path's design, which gains one dated note on how long its Decision 2
  holds and what of its text ends with Babbie. It is in weforge-infra and merges
  there with that repository's plan.

The operator's decision of 2026-12-22 took the cutover of Babbie's city out of
`factory-definition`, and with it three of the five points. That plan's "The
re-cut of 2026-12-22" and the spec's Design, 1, say what stands.

### Part 2: weforge-commons, the record

**Waits on:** nothing
**Weight:** routine

The rule that binds every member: what runs is read from what runs it, and no
current document states it. By a hand of the rig, which the Mayor starts with
`gc weforge-method hand weforge-commons merged-is-running`. It is done when the
record is on `main`.

**Requirements**

1. weforge-commons holds the decision as an accepted record, and its index
   lists it.

#### Task 2.1: the record and its index

**Covers:** 1

**Files:**
- Create: `docs/adr/<the next free number>-what-runs-is-read-from-what-runs-it.md`
- Modify: `README.md` (the index of records)

**Brief:**

**Read first:** this plan's Global Constraints; the spec's Design, 2 and 3,
and The records.

Take the next free number in `docs/adr/` after `rad sync --fetch` and `git
fetch`. It was 0044 on 2026-12-22. The record, with that number in its title
and the day's date:

```markdown
# <number>. What runs is read from what runs it

Date: <date>

## Status

Accepted

## Context

A merge and its running are two facts. Where the second was written down by
hand, in a status diary, a bead, or a mail, it went stale, and sessions acted
on lines that no longer held. A README said for weeks that a guest had not been
deployed which had been. A merged fix that did not run yet was found again as a
fault.

A revision written on a machine by whoever deploys would be a third fact beside
the two. A failed write, a rollback, or an activation by another hand leaves it
wrong.

## Decision

What is activated on a WeForge machine, guest, or factory carries the full
commit it was made from, as part of what is activated, so that an activation or
a rollback brings it along and nobody writes it.

Whoever wants to know what runs reads, there, the revision that asks for it,
and compares that with canonical `main`. The reading says which revision asks
for what runs. It does not say when that was activated, or that an activation
is over.

No current document, prompt, or instruction states what is deployed. A dated
record of a delivery, in an evidence file, a plan, or a bead, is history and
may. Where a place cannot be read yet, what proves a delivery is its record,
and a document may go on saying what runs there until it can be read.

## Consequences

- A deploy is done when its own outcome is recorded and the reading shows its
  commit, or one that contains it. Where the reading cannot answer, the check by
  hand that the project's delivery document gives is the second thing.
- A new kind of machine or service carries its revision before it is relied
  on. A service that follows its trunk by itself
  ([ADR 0002](0002-a-service-follows-its-trunk-when-four-tests-hold.md)) is told
  of by its own health check until it does.
- NixOS has a field of its own for this, `system.configurationRevision`. It is
  not used on WeForge's hosts, because its value enters the system itself: every
  commit would make a new system, even one that only edits a document. The
  revision lies beside the system in the profile that is activated.
- A document that states what is deployed is changed when it is found: a rule
  it holds goes to the guide it belongs to, an act still owed goes to the
  planning store, and what was done is left to its record.
```

In `README.md`, one row at the head of the index of records, in the form of
the rows below it: the number linked to the file, the title, `Accepted`.

Verify: `cargo test`, which checks the records and the links.

Commit: `Record that what runs is read from what runs it`.

- [ ] **Step 1: take the number, write the record and the index row.**
- [ ] **Step 2: run the checks**; expected: pass.
- [ ] **Step 3: commit.** The hand proposes the branch, and it merges by the Mayor's form for a hand's branch.

### Part 3: weforge-infra, the stamp and the standing

**Waits on:** change-path Part 1 closed
**Weight:** complex

Planned in full in weforge-infra, in the file of this plan's name. The stamp in
the profile that is activated on every host, the reading's second word on
`metal-1`, and the one command that asks every declared host and prints the
spec's lines. It changes no guest and deploys nothing. Its merge waits for the
restart batch under way, like every merge to that repository.

Outcome: the command prints one answer, in which a host that does not answer
reads `unread`. The lines' form, which Part 7 reads, is on `main`.

### Part 4: weforge-infra, the reading live and the diary's end

**Waits on:** Part 3 merged
**Weight:** routine

Planned in full in weforge-infra, in the same file. The deploy of `metal-1`,
labeled `deploy`; the reading held against evidence it does not use; the
launch procedure that the diary's section holds given a home of its own, with
its six links; the diary ended, paragraph by paragraph; and the README and the
guides without a sentence that says what is deployed. Its last task holds the
reading against the next deploy, and the part stays open for it.

Outcome: what `metal-1` and its guests run is read with one command, and no
document of that repository says it.

### Part 5: weforge-infra, the reading on the other two hosts

**Waits on:** Part 3 merged

Optional: without it the two read `unread`, and nothing else is worse. The
fixed reading's account and its one word `standing` on `compute-1` and
`reference-1`, and what the documents still say of the two removed. The liaison
agreed to it at the spec's approval, and the operator is told and can correct
it. Its plan settles first whether three hosts answer in the card's 20 seconds
from Babbie under load. *Deploys:* each host, when its own changes in flight
allow.

Outcome: every host WeForge declares is on the reading, with its revision.

### Part 6: weforge-infra, each machine its own programs

**Waits on:** Part 3 merged

It rests on nothing that the operator's decision changed (the spec's Design, 4).
Babbie goes on restarting for the pack's pin, and by the count there about half
of the crate's own changes would no longer restart it. The same division spares
the seed, the Gazette and the other guests each other's changes, and the
operator's city when it is a guest of the same host.

The crate divided so that a machine's system holds only the programs it runs,
each package built from its own sources and tests and the shared library's; the
operator's command apart, given its commit by the launcher; and the path
patterns with a crate for each place. Its plan settles first where the shared
library's line falls, and in how many merges; that every file at a protected
path stays where it is; and that change-path's VM test and its comparison of
the confirmation pass unchanged. *Deploy:* `metal-1`, outside the Gazette's
hours. It restarts every guest that carried the crate, once. It goes by the
restart deploy, and by a workstation where either proof fails, since the part is
then a protected change.

Outcome: a change to one guest's program restarts that guest alone, shown by a
merge that has gone live so.

### Part 7: weforge-method, the Live block

**Waits on:** Part 3 merged, factory-definition Part 3 merged, workflow-deep-dive Part 1 merged

The `[live]` table in the city's settings, the block on the card and `gc
weforge-method capacity --live`, ADR 0026's dated note, and
`docs/delivery.md`'s naming of the reading. Whichever of this part and
factory-definition's Part 5 lands second adds the installed factory's row,
from the one reader of `release.toml`. Babbie's city has no installed factory and
never shows that row; its programs show in Babbie's own line, by the pin. The
row is proved in a test. It is read live on a hosted city after that city's first
upgrade to a commit that holds this part, `factory-definition`'s Task 21.2 or a
later one that the Mayor asks its owner for when that task's commit was older. The
first private city's job waits for none of it. Its plan settles
first how the block
orders and shortens its lines when many merges wait. A commit its rig does not
hold is `unknown`, as the spec has it, and so is one of a repository that has no
rig in the city; the plan says how such lines are kept from hiding the rest,
since they would stand for good. The steps of `docs/delivery.md` that ask by hand which build is
installed go only once the reading has been seen to answer them.

Outcome: the card has shown a merge that did not run yet, and then level, with
no hand between the deploy and the change of the line.

### Part 8: the city, its `[live]` line

**Waits on:** Part 7 closed

By a hand of the city, on Babbie, whose programs learn the table when Part 7 is
delivered there by the pin and a restart. One line in `weforge.toml`. It waits on the close of
Task 4.1, which its bead names by that task and not by Part 4, whose last task
comes later; on Part 7's delivery; and on one reading by the Mayor: that what a rollback would
return to knows the table too. On Babbie that is the system before the running
one, so the line waits until a second restart deploy has followed the one that
brought Part 7, or the earlier system is read to hold it. A
program that does not know a table in the settings file turns every autonomy
setting off. If such a program is ever restored, the line is taken out first,
by one commit.

When the operator's city moves, the line goes with its files, and the move says
which key asks for the reading from there.

Outcome: the block shows this city's machines.

### Part 9: weforge-method, the effect of a change to the city

**Waits on:** factory-definition Part 5 merged

`gc weforge-method effect`, a verb of the settings program over that part's
scratch copies; the Mayor's rule that a proposal to change a city's own files
carries its output; the soft landing's four steps, in the Mayor's text and the
ledger of departures with what would retire them; and a run of the four steps
in a scratch city. Its plan settles first that `gc config show` gives the same
output for two scratch copies of the same files but for the copies' own paths.
The plan of the operator's city's move may use it. After its delivery to Babbie,
by the pin and a restart, the Mayor lands the next change to the city's files by
the four steps, a task of this part in the city's scope, which closes on the
record of that landing. If Babbie has ended by then, the operator's city lands it
in its new home. On Babbie the city is still pinned, so the part's plan also
shows the command on a scratch copy of a pinned city, as the pin program makes
one.

Outcome: a change to the city's files has landed by the four steps with its
effect in its proposal, and what became of each open session is recorded.

## The spec's completion, mapped

| Condition | Where it is met |
| --- | --- |
| Every host carries a stamp; the reading of `metal-1` right after a deploy, after the next one, and after a rollback in the VM test | Part 3's tests; Tasks 4.1, 4.2, and 4.6; each other host's next deploy after Part 3's merge |
| No current document says what is deployed on a host whose reading is live, and every link to the moved procedure works | Tasks 4.3 to 4.5, and Part 5 for the other two |
| A merge to one guest's program has gone live with no other guest restarted | Part 6 |
| The card has shown a merge that did not run yet, and then level | Parts 7 and 8 |
| A change to the city's files has landed by the four steps | Part 9 |
| factory-definition's plan and change-path's design each name the other | Part 1; the note merges with weforge-infra's plan |

## Left to the Mayor

- **The two parts that keep the pin following,** 18 and 19 of
  `factory-definition`: a hand for each, at any time from this merge, and both
  before the first delivery of a weforge-method commit that holds its Part 5.
  That delivery is a task of its own, and both block it. No other delivery made
  after that merge goes ahead of it.
- **weforge-infra's branch of this slug** holds its plan and change-path's
  note. It merges once the restart batch is deployed, and Part 3 is derived
  after it.
- **A clock for nixpkgs.** The base is locked at 12 October, and moving it is a
  task of its own that waits on nothing here.
- **The two upstream requests,** entries 11 and 12, one open at a time, each
  when its state says that it is ready. Entry 11's owed run is a small task for
  a hand once heavy work is free.

## Library

The need: how a small line protocol between a host that is deployed on its own
clock and a reader in a checkout that may be older or newer is given a form
that can grow, and is tested so that a break shows on the side that made it.

- Within one version a form only gains, a reader takes what it knows and
  passes over the rest, and the form is written down (library record, 1). So
  the stamp and the lines carry a version, additions keep it, and a reader that
  meets another says `unread` and guesses nothing.
- A reader's expectations are tested against a stand-in, and the same
  expectations against the real producer, each side alone and before a deploy
  (library record, 2 and 3). So the command's test reads stand-in answers that
  hold each state, and the host's VM test gives those same states.

The passages are in the private record, `pentaxis93-library:
citations/weforge-method/2026-12-22-merged-is-running.md`, which also serves
weforge-infra's plan. The spec's own reading, on where deployed state is kept
and when parts are divided, is in its Library section and stands. The record
lists no corrections.

## The review

`gpt-6.2-sol` at high effort in Codex (its own records show the model), read-only
against the live repositories. It read Part 1 and the spec's text written after
the third reading, with fifteen findings, answered in factory-definition's plan
("The amendment of 2026-12-22"), and then this plan, weforge-infra's, and the
two upstream texts, with eighteen.

| Finding | Resolution |
| --- | --- |
| 1: conditions missing in Parts 6 to 9 | Taken |
| 2, blocking: `derive` cannot find the spec from weforge-infra's plan | It can once this branch has merged, which comes first. The tasks' reading lists are mended |
| 3 to 6, three of them blocking: the word's escape in Nix, a runner prepared for the next boot, answers cut short, and evidence that is missing | Taken: both programs are rewritten and tried again on good and bad states |
| 7, blocking: patterns that hide a pack's change | Taken for one path, whose file a program compiles in. The rest stands: no machine takes the pack from its system. A test now fails when one guest reads another's directory |
| 8: one repository pinned twice on a guest | Taken: an entry is a component that runs, and a library in the crate's lock is none |
| 9, 10: what the stamp's test and the VM tests leave unproved | Taken |
| 11, blocking, and 12: a deploy that could close on a pending guest, and a second reading with no owner | Taken: Task 4.1's close, and Task 4.6 |
| 13: obligations the diary's map left out | Taken |
| 14, blocking: public text | Taken for the diary's map and beads. The stamp's form stays, which the approved spec carries, and so does the lock's path, which the hand's own prompt carries |
| 15 to 18, one blocking: the upstream texts | Taken. Entry 11 is not ready, and says what it owes |

A second, short reading of the revisions had nine findings. Taken: a guest is
matched by its runner as well as its system, the command refuses a doubled line
and a state without its commit, the later deploy's comparison names the runner,
and the evidence file is in each list that writes it. Declined again, for the
reasons above: the patterns for the pack's own directories, which are for
machines and not for the installed factory's row, and the public text. Declined
as well: reading a crashed guest's live runner, a case in which only its memory
or shares changed and were rolled back meanwhile, which the guide states as a
limit.
