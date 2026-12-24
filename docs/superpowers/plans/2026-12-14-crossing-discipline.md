# The Sovereignty Boundary, whole on both sides, and its form for a person: implementation plan

> 2026-12-23: `tests/what_and_how.rs` and the scripts beside this plan are gone.
> One test in `tests/hand.rs` renders the six prompts and checks the passages.

Date: 2026-12-14. Status: planned by the hand `crossing-discipline` the Mayor
charged on 2026-12-14, from the approved spec, against weforge-method's `main`
at `2320b54e`, after the approved wording was applied to a scratch copy of that
commit, the tests this plan gives were run on it, and the six prompts were
rendered from it through Gas City in a scratch city; revised after one outside
review, by a model of another family, whose findings are taken in (The outside
review); approved by the liaison as envoy on 2026-12-14, with two changes that
are made here (The approval).
Slug: `crossing-discipline`. Home: weforge-method, with the deploy in the city.

**Spec:** `docs/superpowers/specs/2026-12-13-crossing-discipline-design.md`
(weforge-method).

> **For agentic workers:** part 1 is a rig part built by the dispatched path
> (`superpowers-build-from-convoy` over one convoy, slung by the Mayor) from
> the build inputs `gc weforge-method derive` makes from this plan. A task's
> bead carries its brief alone, and each brief opens by sending its worker to
> this plan's Global Constraints and Decisions on weforge-method's `main`,
> which bind it. Part 2 is the deploy, the Mayor's, in the city. Steps use
> checkbox (`- [ ]`) syntax; each carries only its step's title, and the
> step's instruction is the brief above it.

**Goal:** the liaison, the Mayor and the hands hold the Sovereignty Boundary
as the operator approved it on 2026-12-14, whole on both sides, with its form
for a person directly after it, and the liaison's prompt states its purpose in
its opening.

**Architecture:** the pack keeps the boundary in the fragment it is in today,
under the same template name and heading, with the approved text in place of
the text of 2026-11-19, and gains a second fragment for the form a crossing
takes when the receiver is a person. Three texts call the two fragments one
after the other and then say what is particular to their session: the
liaison's prompt, the Mayor's fragment and the hand's prompt, which the Codex
hand reads through a link. The handover skill points at the boundary and
changes in four places. One file of tests holds the arrangement (one
definition of each passage, four callers, the order of the two calls, pointers
that land) and none of the wording. A new ADR records the decision and ADR
0029 is revised in place. Nothing of the pack's programs changes, so the
city's pin follows the merge by itself.

**Tech Stack:** Gas City 1.5.1 with the pack's series, its `text/template`
prompts and `gc prime`; Rust (edition 2024, `rust-version` 1.98) in the
pack's crate for the tests, with its existing dependencies and no new one
(weforge-commons ADR 0014): `regex`; Nix flakes; Radicle 1.10. The four
scripts this plan commits beside it are shell that glues `gc`, `grep`, `sed`,
`csplit`, `tr` and `diff` and compares what they give, which ADR 0014 leaves
to shell; they are run by hand at the build and the deploy and are no program
of the pack.

## The order

1. **Part 1, weforge-method, the two passages, their callers, the skill, the
   tests and the record.** One convoy, one patch, one delivery. It is slung
   after this plan has merged.
2. **Part 2, the deploy.** Before part 1's sling the Mayor tells the liaison
   what will restart; once the part's patch is proposed it holds the pin;
   after the merge it names a time, lets the pin move, sees the standing
   sessions onto the new prompts, and checks the prompts as the city renders
   them from the delivered pack.

**This change and `liaison-discipline` do not overlap, from this part's sling
until three things are done:** this change's pin has moved, the liaison and
the Mayor are running on the new text, and Task 2.4's check of the prompts in
the live city has passed. `liaison-discipline`, whose plan is on `main` since
2026-12-14, edits the liaison's prompt, the Mayor's fragment and ADR 0029 too;
its deploy holds the city's `pin` order while the liaison's store is made, and
uses the liaison's restart to take the old liaison's last note. Reason: two
patches over the same passages would meet at the merge; a pin held for one
change would hold the other's delivery without anyone having chosen that; and
one move of the pin that carried both would restart the liaison onto the
other change's text outside the order that change's deploy sets. Once the
three things are done none of these reasons still applies, so the rule ends
there and does not run on to the deploy's close: Task 2.3 may then wait on a
hand a person works in, possibly for days, and old and new text run side by
side safely meanwhile. Where `liaison-discipline` is slung first, the same
reasons hold the other way round, until its pin has moved, the liaison is
running on its text and its own deploy's checks of that have passed. Which
goes first is the Mayor's. Each task here names its change by content and
applies it to the text it finds (Global Constraints).

The order of the builds among the city's work is the Mayor's; this plan sets
only what each part needs before it.

## Global Constraints

Every task's brief opens by sending its worker here; these and the Decisions
bind every dispatched task.

- The spec is on weforge-method's `main` at its path once this plan merges. A
  brief that names a passage of it, as "the spec's "The wording"", means that
  passage, read there whole; the brief and the Decisions win where they are
  more exact.
- **The wording is used unchanged.** The spec's "The wording" holds seven
  blocks: the passage, the form for a person, the liaison's opening paragraph,
  the liaison's second paragraph, and the own parts of the liaison, the Mayor
  and the hand. The first three the operator approved on 2026-12-14; the rest
  are each prompt's own text, written in the same pour. All seven go into the
  pack as they stand in the spec. The two fragments take their blocks line for
  line, long lines and the opening sentence's two dashes included. The five
  blocks that go into a prompt take every word and mark, and may be wrapped at
  their file's width, which changes no word. No task rewords, tightens,
  reorders or corrects any of them: a fault a worker finds in the wording is
  written in the task's report for the Mayor and the wording stays. Reason:
  what the operator approved must be what a session meets, and the own parts
  were tried and reviewed as one text with the passages.
  `docs/superpowers/builds/crossing-discipline-plan/wording-check.sh`, run
  from the repository's root, compares all seven with the spec.
- **No program path is touched.** No task changes anything under `src/`,
  `nix/`, or `Cargo.toml`, `Cargo.lock`, `flake.nix`, `flake.lock`,
  `rust-toolchain.toml`. Reason: those are the paths by which the city's pin
  judges whether the installed programs are the head's (`PROGRAM_PATHS` in
  `src/pin.rs`); while none differs, the pin follows the merge by itself, and
  a change to one would turn this delivery of text into a deploy of the host.
  This holds also where a check complains of a file there: on `main` at
  `2320b54e`, `cargo fmt --check` reports `src/capacity/readers.rs`,
  `tests/derive.rs` and `tests/skills.rs`, and `cargo clippy --all-targets --
  -D warnings` fails in `src/city_move/`, on the compute pool's toolchain.
  Those are not this change's, and no task repairs them.
- **The live city is untouched by every dispatched task.** No test, step or
  verification runs `gc`, `bd` or any pack program against the city on Babbie
  or its stores, or edits a file of the city. Task 1.3 renders prompts in a
  scratch city that it makes in an empty directory, with every `gc` call
  under `env -i`, as its script does. Part 2 says what of the city it reads.
- **No test freezes approved text** (the operator's decision of 2026-11-19). No
  new or changed test compares prose with a stored copy or asserts a sentence
  or a phrase of a fragment, a prompt, a skill, a record, the README or the
  roadmap. A test of the machinery that carries text is wanted: that a
  passage has one definition, which texts call it and in what order, that a
  pointer names a place read from the fragment. A layout test may anchor on a
  section's heading in a prompt, as the tests do today, and the boundary's
  own heading is held as a name (Decision 9). A phrase that an existing test
  asserts stays where its sentence is unchanged, also in a test a task edits
  or renames; where a task changes the sentence, it removes that phrase from
  the test and writes none in its place (Decision 9).
- **Nothing private, no store IDs.** Every commit message, text, comment and
  report is public. It names the change by its slug, `crossing-discipline`,
  never by a store ID, names no book and nothing of a reference library but
  the fact that one was consulted, holds nothing of the operator's own record
  and nothing of a person's own pack. Nothing a task writes loosens a rule
  that keeps what is private out of public text.
- **Every text a task writes itself is written with the pack's documentation
  skill** (`weforge-method.documentation`), in the style of the text it joins,
  each rule with its reason, from the spec's passages and this plan's
  Decisions and nothing beyond them. Such text holds no em-dash. This covers
  the two fragments' comments, the liaison's pointer in `## Your mail`, the
  two sentences of the Mayor's section on the liaison, the handover skill's
  changes, the new record and ADR 0029's revision. It does not cover the seven
  blocks.
- The tests read the texts as written, not as rendered, in
  `tests/what_and_how.rs`'s style. A new or changed test is seen failing
  before its text changes.
- A decision about the pack is a record in weforge-method's series in
  `docs/adr/`, Proposed until a release contains it (ADR 0001), naming no
  model or version; its number is the next free one at the build (0044 at this
  plan's writing, 0045 if `liaison-discipline`'s record has landed). A record
  another one changes gains `Amended <date> by [ADR NNNN](<file>): <what>.`
  under its Status.
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows.
- On Babbie `cargo` is the compute pool's client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/crossing-discipline/target`. A tool call
  ends after ten minutes, so `nix flake check` is started detached, under the
  host's lock for heavy jobs, by a command that writes its own outcome
  (`setsid -f nohup sh -c 'flock /var/mnt/scratch/heavy-run.lock nix flake
  check; echo "nix flake check exited $?"' < /dev/null >
  /var/mnt/scratch/crossing-discipline/<task>-check.log 2>&1`). It has passed
  only when the log's last line is `nix flake check exited 0`: a log without
  that line is a run still going or one that was cut off, and is no pass.
  `free -m` first, and stop below 1 GiB available. A single `cargo test` needs
  no lock.
- Each task ends with `cargo test` passing for the tests it names. For
  formatting, run `cargo fmt` and then put back every file it changed that the
  task does not name (`git checkout -- <file>`), whatever is under `src/`
  above all; a file the task does change is committed as `cargo fmt` leaves
  it, its older lines included, so that `cargo fmt --check` reports no file
  the task changed. `cargo clippy --all-targets` prints no warning that names
  a file the task changed. The whole crate's `fmt` and `clippy` are not this
  change's to make clean (the constraint on program paths above says why).
- The build runs on `main` as it stands at the sling. Another change may have
  landed on a shared file first (the liaison's prompt, the Mayor's fragment,
  ADR 0029, the README, the roadmap, `tests/liaison.rs`): a brief names its
  change by content, and the task applies it to the text it finds. Text this
  change does not name is left as it is found.
- Historical records under `docs/superpowers/` and `docs/evidence/` keep their
  words; only the texts a task names are written.
- A part's blockers form one chain: each task is blocked by the one before it
  alone.
- **Model.** Every implement task of part 1 is implemented on Codex's GPT-6.2
  Sol and reviewed on Claude Opus, the city's routes for implement and review
  in weforge-method as `gc weforge-method route show` gave them on
  2026-12-14T22:56Z; a task's own line says so. The lines record the routes
  at this plan's writing: the sling follows the routes as they stand then.

## Review Focus

What the spec implies that no test catches by itself; each line is the
reviewer's of the task that owns it.

1. **The wording is the spec's.** `wording-check.sh` prints that all seven
   blocks are the spec's and in their place, and the reviewer reads the diff
   of the two fragments and of each own part against the spec's blocks once by
   eye (Task 1.1).
2. **No instruction said twice in other words, in the text a task writes.**
   The test finds a clause of a passage copied elsewhere; it does not find
   the same instruction in other words. The liaison's `## Your mail`, the
   Mayor's section on the liaison and the handover skill are read for a
   sentence that restates what a passage already says, and such a sentence is
   cut. The three own parts are the spec's, poured with the passages, and the
   hand's repeats the boundary's test for when to ask on purpose; a reviewer
   who finds another restatement there reports it, and the wording stays
   (Tasks 1.1, 1.2).
3. **Nothing else of the three prompts changes.** The liaison's other
   sections, the Mayor's fragment from `## Your WeForge role` on (but the two
   sentences Decision 7 names), and the hand's other sections read as they did
   (Task 1.1).
4. **The claim is still a hand's first act,** and nothing in the hand's new
   section asks it to read before the claim (Task 1.1).
5. **The handover skill copies nothing private.** Its fourth way's condition
   stays inside the skill's two existing routes, and no sentence can be read
   as leave to copy what a private home holds or to point at it (Task 1.2).
6. **The thin handover is there.** The skill's added way says what the
   spec's "The handover skill" asks of it; the test holds only that a way was
   added (Task 1.2).
7. **The record stands on its own.** A reader who finds the boundary in the
   hand's prompt finds its reason in the new record without ADR 0029, and
   ADR 0029 no longer gives a reason for the hand's prompt not rendering it
   (Task 1.3).

---

## What the plan established

Read and run on 2026-12-14 by this plan's session, on Babbie. The working
files are under `/var/mnt/scratch/crossing-discipline/plan/` on the city's
host; the five files a task or the Mayor uses are committed beside this plan
in `docs/superpowers/builds/crossing-discipline-plan/`.

1. **`main` has moved since the spec was written.** The spec's branch is 17
   commits behind `main` at `2320b54e` and merges into it without conflict.
   The hand's prompt was rewritten on `main` in the meantime. Every path,
   heading and test this plan names was read at `2320b54e`.
2. **The hand's prompt is one file.** `agents/hand-codex/prompt.template.md`
   is a symbolic link to `../hand/prompt.template.md`, and `tests/pack.rs`
   holds that the two read alike. The spec's "both copies" are therefore one
   text edited once; a walk of the pack's files still reads it at both paths,
   so the passages have four callers by path.
3. **The approved wording fits the machinery.** The seven blocks were applied
   to a scratch copy of `main` as Decisions 1 to 6 lay them out, and
   `what_and_how.rs`, the test file committed beside this plan, was run on it
   with `tests/hand.rs` and `tests/liaison.rs` edited as Task 1.1 says: its
   nine tests pass, as do the tests of `hand`, `liaison`, `fragment`,
   `skills`, `operator_intent`, `pack`, `charge` and `links`. It was then seen
   to fail on three wrong texts: a fifth caller that renders the boundary by
   `templateFirst`, a pointer at the boundary's heading with the wrong level,
   and a pointer in the liaison's mail at a label of the other passage. The
   file is clean under `cargo fmt` and `cargo clippy`. `wording-check.sh`
   passes on the scratch copy, passes with an own part wrapped at another
   width, and fails with two of the liaison's paragraphs swapped and with two
   paragraphs of an own part joined.
4. **A clause between commas cannot be checked.** The check that no other
   text repeats a clause of a passage splits at full stops, colons and the
   like, as it does for the boundary today. Split at commas as well, it fails
   on the approved text: the hand's own part shares `and it would change the
   work` with the boundary, where the spec has it repeat the test for when to
   ask. So a copied clause that stands between commas is the reviewer's to
   find (Review Focus 2).
5. **Gas City renders the arrangement.** In a scratch city importing the
   scratch copy by path, with no supervisor and every `gc` call under `env
   -i`, `gc prime --strict` exited 0 for `mayor`, `liaison`,
   `weforge-method.hand`, `weforge-method.hand-codex` and the two hands in a
   rig. `render-scratch.sh` makes that city and renders the six, and stops if
   any does not render. `render-check.sh` then requires, for each of the six
   by name, that the prompt holds each passage's heading once, and holds,
   whole and in one piece, what its caller's source gives from its own text
   around the two calls to its next section, with each call replaced by its
   fragment's passage; and that standard error holds no template error. What
   it compares with is built from the checkout's sources, so it holds no
   wording. It passes for all six, and fails for a prompt that is missing and
   for one with a paragraph of its own part taken out. The scratch city's
   Mayor is a two-line prompt that calls the pack's fragment, so a city's own
   Mayor prompt is first rendered at the deploy.
6. **The same check reads the live city.** `render-live.sh` runs `gc --city
   <city> prime --strict <agent>` for the six, which renders each prompt of
   the running city from its delivered pack and changes nothing. Run on
   2026-12-14, before this change, the check passes for none of the six, as
   it should. A prompt rendered in the live city holds a person's own pack's
   text, so its output is kept in a private directory and only the check's
   lines are recorded. `gc prime` gives what a start of that session would
   get; it does not show what a session already running got.
7. **The delivery needs no deploy of the host.** The change touches no path
   of `PROGRAM_PATHS`, so `weforge-pin` moves the city's pin to the merge
   within ten minutes, by `docs/delivery.md`'s step 3 alone. `agents/` is one
   of the pin's route directories (`ROUTE_DIRS` in `src/pin.rs`), so the move
   opens a route audit, which is information for the Mayor and lists what
   changed between the old pin and the new head.
8. **What `gc weforge-method pin --check` says.** One line for each thing
   behind: `behind: the pin <a> is not the head <b>`; `behind: a move to <b>
   is unfinished at <step>`; `behind: the installed programs <a> differ from
   the head <b> in <paths>`; and `level: pin <b> is the head` when none is.
   Beside any of them it prints `override: <name> sets PATH` for an order's
   override that runs a program ahead of the installed one.
9. **An order can be held.** Gas City's `[[orders.overrides]]` takes `enabled
   = false` for a named order (`OrderOverride` in its `internal/config`);
   `liaison-discipline`'s deploy holds the `pin` order that way.
10. **What restarts.** The Mayor's fragment says a delivery that changes a
    standing session's launch configuration restarts it within about 30
    seconds of the pin's move, and asks for a broadcast at least five minutes
    before the time it names. This change alters the prompts of the liaison,
    the Mayor and every hand, and a skill each of them holds. An earlier
    delivery of the pack (the plan of `native-continuity`, its part 3,
    at commit `34ecf013f2b1` in this repository's history) found
    the Mayor and the liaison restarted by the pin's move and each open hand
    kept by the controller on the text it was launched with, until the Mayor
    changed it over at a seam with `gc session reset`. Which hands the
    controller keeps at this delivery was not established here.
11. **The records.** ADR 0043 is the last on `main`; `liaison-discipline`'s
    plan takes 0044 and also amends ADR 0029.
12. **The README and the roadmap.** Searched at `2320b54e` for the boundary,
    the rule of the what and the how, the liaison and the hand, and read where
    they speak of them: neither names the boundary or says which sessions
    render it, and no line was found that the change makes untrue. Their
    accounts of the liaison say it carries the operator's intent to the Mayor,
    which stays true and names one direction of two. Neither was read whole;
    Task 1.3 reads both whole.
13. **No standing check renders the prompts.** The crate's checks have no `gc`
    on their path, and the flake's own checks that run `gc` are written in
    `flake.nix`, a program path.
14. **Part 1 is in the form `derive` reads.** Its heading is `### Part 1:
    <repository>, <title>`, its prose stands before `**Requirements**` and the
    numbered list, and each `#### Task 1.<m>: <title>` names `**Covers:**`
    numbers and a `Verify:` paragraph. `gc weforge-method derive <this plan>
    --part 1 --dry-run`, run against the city, exits 0 and names one part, one
    convoy and Tasks 1.1 to 1.3 as to be made. Part 2 is the deploy and is not
    derived.

## Decisions this plan makes

Within the spec and its "Left to the plan", settled here so that every brief
can carry them. Each has its reason.

**1. The fragments' names.** The boundary stays in
`template-fragments/weforge-method-what-and-how.template.md`, defined as
`weforge-method-what-and-how`, under its heading `## The Sovereignty
Boundary`: the spec keeps them so that every pointer by name still lands. The
form for a person is `template-fragments/weforge-method-to-a-person.template.md`,
defined as `weforge-method-to-a-person`. Reason: the name says what the
passage is for, and it shares no beginning with the boundary's name, so a
pattern or a search for one never finds the other.

**2. A fragment's form.** Each file is, in order: the line `{{ define
"<name>" -}}`; a template comment opened by `{{- /*` on the second line and
closed by `*/ -}}` on a line of its own; the passage, its heading first; and
the last line `{{- end }}`. A fragment calls no template. The boundary's
passage is the spec's first block and opens with `## The Sovereignty
Boundary`; the form for a person's is the second block and opens with `###
When the receiver is a person`, a third-level heading, so that in a prompt it
reads as a part of the boundary's section. Each comment says: that the
passage is the pack's own; that it sets out the operator's thinking, which
they approved on 2026-12-14; that a change to that thinking is theirs to
approve; that its wording serves the thinking and is improved like any text;
which texts render it (the liaison's prompt, the Mayor's fragment and the
hand's prompt, the form for a person directly after the boundary); and that
it is not offered to a city as interface. Reason: the comment is where a
later editor learns whose the text is before changing it.

**3. The two calls, laid out one way.** Wherever the passages are rendered,
the file holds these five lines, the two calls each alone on its line, and
the caller's own part directly after them under a third-level heading:

```text
{{ template "weforge-method-what-and-how" . }}

{{ template "weforge-method-to-a-person" . }}

### <the caller's own heading>
```

`template` is used and not `templateFirst`, since both fragments are the
pack's own and always in the set. Reason: three files and one test must agree
on the layout, and no task can see the others' files as they will be, so it
is fixed here once.

**4. Where each caller holds them.**

- *The liaison's prompt.* Its head, after the charter's slot, its comment and
  `# Liaison`, is in order: the spec's third block (the opening paragraph,
  which states the purpose and points at `## The Sovereignty Boundary`); the
  fourth block (the ownership); the paragraph on the liaison's turns and the
  operator's clock, as it stands; then the five lines of Decision 3 with the
  heading `### At your crossings` and the spec's fifth block under it; then
  `## The operator's part`. Today's first paragraph and the sentence after it
  (that the liaison carries the operator's intent while the Mayor works
  without conversation) are replaced by the two blocks. The call of the
  boundary and `### At your crossings` leave the end of `## The operator's
  intent and decisions`, whose other text stays, so that section ends with
  its paragraph on reasons that hold in every case.
- *The Mayor's fragment.* Its first line is its own `define`; the five lines
  of Decision 3 follow at once, with the heading `### At the Mayor's
  crossings` and the spec's sixth block under it in place of today's
  paragraph; then `## Your WeForge role`.
- *The hand's prompt.* After the slot for a person's own pack, which stays
  the last line of `## Your charge`, come a blank line, the five lines of
  Decision 3 with the heading `### At a hand's crossings`, the spec's seventh
  block under it, and then `## What a hand keeps`. Nothing above the slot
  changes.

Reason: the spec's "Where it is rendered".

**5. What a pointer is, for the tests.** In the places that point at the
passages, a span of code that names a heading by its marks (`## The
Sovereignty Boundary`) is a pointer: it is a heading one of the passages
holds, at the level it claims, or a heading of its own file. In a sentence
that names a passage by its heading, a span that reads as a label (it opens
with a capital letter and holds a space, as `When you hand work on` does) is
a pointer into that passage: it is one of that passage's labels, which are
the labels of its list items and the terms it sets in bold, the boundary's
two tests among them. Headings and labels are read from the two fragments.
The places that point are the liaison's opening, its `## Your mail`, its `##
What you answer and what you bring` and its own part; the Mayor's own part
and its `### The liaison`; the hand's own part; and the handover skill's
introduction, above its first section, which names the boundary without
marks, since its reader's prompt gives the heading its level. Reason: the
spec asks that every pointer name a place the fragment really holds, read
from the fragment. A label is looked for only in a sentence that names a
passage, so that a span of code about something else, a command or another
skill's section, is not taken for a pointer; and a label is held to the
passage its sentence names, so that a pointer at the wrong passage does not
pass.

**6. The liaison's pointer in `## Your mail`.** The sentence that today puts
"the test under `When you send`" to every line names instead the rule the
boundary now has, by its label and heading (`When you hand work on`, in `##
The Sovereignty Boundary`), and has the liaison put both of that rule's tests
to a mail: the cut to each line, the silence to the whole. Its reason stays:
the path a line would add is the Mayor's. The pointer in `## What you answer
and what you bring` stays as it is. Reason: the boundary's rules are headed
by role since the fourth review, and it gained a second test.

**7. The Mayor's section on the liaison.** Two of its sentences have the
Mayor ask the liaison about the operator's meaning and "not wait": the one on
a mail that leaves the operator's meaning unclear, and the clause on a
question about the operator's intent in the list of what the Mayor mails the
liaison. Each is written again to say what the Mayor's own part now says: the
Mayor asks, the city never waits on the question, and the part of a charge
that the question touches is held until the answer while the rest goes on.
Nothing else of the section changes. Reason: the spec's "The Mayor's
fragment"; left as they are, the two sentences would contradict the own part
above them in the same file.

**8. The handover skill.** Its section of ways is headed `## How a handover
goes wrong`, with no count. Reason: a count in a heading is untrue the day a
way is added, as it is today, and a test that held the heading would hold the
count. The skill changes in the four places the spec names: its
introduction's pointer names `The Sovereignty Boundary` as today and both of
the sender's tests, the cut and the silence; its second way says that what is
left out is the order in which the writer got there, and that what was
weighed and why stays in; a way is added for the thin handover, conclusions
given without the ground they stand on, so that the receiver cannot think
from them; and its fourth way gains its condition, that a pointer serves
where the receiving session can reach the home, and that where it cannot the
skill's two existing routes hold (the brief says what the session needs in
public terms of its own, or the charge goes with the person), nothing of a
private home copied and no pointer naming it. What a handover holds, and the
rest of the skill, stay.

**9. Tests of the texts.** The spec's "Tests" asks for two checks "by a few
phrases": that the liaison's opening states its purpose before its first
section, and that the hand's own part names its crossings. The operator's
decision of 2026-11-19 forbids a new test that asserts a phrase of a prompt,
and the spec does not say it sets that decision aside. So each is held by
what a test can read without wording. For the liaison: no section stands
between `# Liaison` and the passages, and the opening's first paragraph
points at the boundary by its heading, read from the fragment. For the hand:
its own part stands under a heading of its own directly after the two calls,
is not empty, and names one of the tests the boundary sets in bold, read from
the fragment; the Mayor's own part is held the same way. That the opening
states the purpose, and that the part names the crossings, are held by the
wording's comparison with the spec (Review Focus 1). One heading is held by
name: the test file keeps `## The Sovereignty Boundary` as a constant and
holds that the boundary's fragment opens with it, because the spec's "Tests"
asks that the fragment keep its heading, and that heading is a name every
pointer lands on, as the template's name is. Existing assertions of
sentences this change replaces are removed with none written in their place:
in `tests/liaison.rs`,
`the_prompt_states_what_the_liaison_owns` loses the phrase that begins `You
own the conversation with the operator and carrying`; in `tests/fragment.rs`,
`the_fragment_has_the_liaison_s_section` loses `ask the liaison and do not
wait`; and Task 1.2 names those of `tests/skills.rs`. An existing assertion
of a sentence that does not change stays, also in a test a task edits or
renames. Reason: the narrower, standing decision governs where the later text
did not take it up; the liaison as envoy, or the operator, may say otherwise
at this plan's approval.

**10. The test file.** `tests/what_and_how.rs` is replaced by
`docs/superpowers/builds/crossing-discipline-plan/what_and_how.rs`, as
written. It holds, for both fragments: one named template each, opened by its
definition and its comment, with no template action of any kind in the
passage itself; the boundary's heading by its name, and the form for a person
opening at the third level; each comment naming the operator, the thinking,
the wording and the day of the approval, `2026-12-14`, a constant that a
later approval changes with the two comments; exactly four callers by path,
where a call is any template action that names the passage and does not
define it (`template` and `templateFirst` alike), each caller rendering each
passage once, by the five lines of Decision 3, and no other definition; no
clause of six words or more of either passage in any other text of the pack,
the passage read as one text so that the clauses are the same however its
lines are wrapped; the layout of Decision 4 in each caller; the pointers of
Decision 5; and the handover skill's form. A worker who finds a fault in the
file corrects the code and says so in the task's report; what each test holds
does not change. No test looks for a retired name: the boundary keeps its
template name and heading, so the change retires none. Reason: the file was
run against the approved wording and against wrong texts (What the plan
established, 3), which no task's worker can do before the texts exist.

**11. The record.** The new record is `docs/adr/NNNN-the-liaison-the-mayor-and-the-hands-render-the-sovereignty-boundary-and-its-form-for-a-person.md`,
titled `NN. The liaison, the Mayor and the hands render the Sovereignty
Boundary, and its form for a person`, Proposed, dated the day it is written.
In the series' form it gives:

- as context: the decision of 2026-11-17 that the rule of the what and the
  how is stated once in one short passage, with its reason, and the approval
  of 2026-11-19, both taken over from ADR 0029; the cause the operator named
  on 2026-12-13, with the two specimens told in public terms as the spec's
  "The specimens" tells them; the operator's decisions 1 to 6 of the spec's
  "The operator's decisions", each with its reason, the third as the fifth
  replaced it, and the approval of 2026-12-14; that weforge-commons' ADR 0018 has an active pole bring the
  what and agents hold the how, and its ADR 0028 keeps that division at each
  crossing between the operator, the liaison and the Mayor, each cited by its
  file name in `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, and that the passage
  keeps that division and moves no decision from one side to the other; and
  the courses declined, the three ADR 0029 lists for the rule (kept in one
  owner's charter; its test kept in the handover skill alone; carried with
  the older apparatus) and the four this change declined (a skill; the form
  for a person in the liaison's prompt alone; a passage built beside or in
  place of the boundary; rendering the passage in pool workers), each with
  the reason the spec gives;
- as decision: the two fragments and what each holds, in the spec's "The
  passage" and "The human form" as thinking and not as wording; the four
  callers and that each renders the boundary, the form for a person directly
  after it, and a part of its own; that the liaison's prompt states its
  purpose in its opening; that the handover skill points at the boundary;
  that the fragments are the pack's own and not interface; and that pool
  workers and the pack's step prompts do not render the passage, with what
  would bring them in;
- as consequences: what every prompt now costs in length, as the spec states
  it; that a proposal can still reach the operator by the watchdog while the
  liaison holds it, which this change leaves as it is; and that the tests
  hold the machinery and never the words.

It does not say "every session". It names no model, no version and no book.

ADR 0029 is revised in place, still Proposed, keeping its date. Under its
Status it gains `Amended <the day> by [ADR NNNN](<file>): the rule of the what
and the how, with the courses declined for it, is recorded there, and the
hand's prompt renders it too.` Its context loses the paragraph on the
decision of 2026-11-17 and the three declined courses that concern the rule,
which the new record takes over. In its Decision, the paragraph `**The rule
of the what and the how is stated once,**` becomes one sentence that names
the new record, so that its reason for the hand's prompt not rendering the
rule goes with it; and the sentence `**The liaison brings the Mayor the
what,** by the rule of the what and the how stated once below` names the new
record in place of "below". Its paragraph on the handover skill and its
Consequences are read again whole, and any line the change makes untrue is
brought into line. Reason: the spec's "The records", and ADR 0001, which has
an unreleased record revised in place.

**12. The README and the roadmap.** Task 1.3 reads both again whole, at the
build, for any line the change makes untrue, and changes such a line and no
other. None was found at this plan's writing (What the plan established, 12),
so the task may end with both unchanged, and says in its report that it read
them. `agents/liaison/agent.toml`'s description stays.

**13. Where the prompts are rendered.** Twice. Before the patch is proposed,
Task 1.3 renders the six prompts from its own worktree in a scratch city
(`render-scratch.sh`) and checks them (`render-check.sh`), and its report
carries the check's lines: this is the evidence the build closes on. After
the pin's move, the Mayor renders the six in the live city from the delivered
pack (`render-live.sh`) and checks them with the same script against a
checkout at the pin's commit, and records the check's lines on the deploy's
bead: this is the check against what was delivered, and the first rendering
of the city's own Mayor prompt. Reason: the unit tests read the sources and a
session meets the rendering, so the rendering is checked; and no check before
a delivery removes the need to look where the thing runs (library record,
3). A standing check in the flake's checks is not added, since it would
change `flake.nix` and turn this delivery into a deploy of the host (Left to
the Mayor).

**14. The way back.** A fault found after delivery is answered by one change
on `main` that reverts every commit of part 1, from its first to the head
that was merged, and leaves later work in place. Part 1 reaches `main` as
several commits, the tasks' and publish's, so a revert of its last commit
alone would take out the record and leave the prompts in service. The revert
is delivered as the part was: the liaison told, the time named, the pin
moved, the standing sessions seen onto the old text (Tasks 2.1 to 2.3), and
`render-live.sh` exiting 0 for the six. Reason: the pin only ever follows the
default branch's head, so the way back is the way forward run again (library
record, 13).

## Parts, in order

### Part 1: weforge-method, the two passages, their callers, the skill, the tests and the record

Repository weforge-method, rig `weforge-method`. Built by the dispatched path:
one convoy over Tasks 1.1 to 1.3 in that order. The part gives the pack the
Sovereignty Boundary as the operator approved it and its form for a person as
a second fragment; has the liaison's prompt, the Mayor's fragment and the
hand's prompt render both and then say what is particular to their session;
states the liaison's purpose in its opening; brings the handover skill into
line; holds the arrangement by tests that read no wording; and records the
decision. It changes no program, so its merge is delivered by the pin alone,
and the standing sessions restart onto it (Part 2). The first task is one
commit over the fragments, their callers and the tests that bind them, since
none of those passes without the others and nothing outside the repository
depends on the layout between them (library record, 6).

**Requirements**

1. The pack holds the Sovereignty Boundary as approved, in its fragment under
   its present template name and heading, and the form for a person as
   approved, in a second fragment; each is one named template with its
   comment, and neither calls another template.
2. The liaison's prompt, the Mayor's fragment and the hand's prompt, which the
   Codex hand reads too, each render the boundary once and the form for a
   person once, directly after it, followed by a part of their own, laid out
   as Decisions 3 and 4 give; no other text of the pack defines either
   passage or repeats a clause of one.
3. The liaison's prompt opens with its purpose as approved and keeps its
   ownership in its second paragraph, and every pointer at the passages lands
   on a place they hold.
4. The Mayor's fragment's own part is the spec's, and its section on the
   liaison no longer has the Mayor ask and not wait where its own part has it
   hold the part of a charge a question touches.
5. The hand's prompt holds the passages and its own part between its charge
   and what a hand keeps; the claim stays its first act, and the slot for a
   person's own pack stays the last line of its charge.
6. The handover skill points at the boundary and both of the sender's tests,
   and its ways are as Decision 8 gives them.
7. The tests hold the machinery as Decision 10 lists it, and no test asserts
   a sentence or a phrase of either passage or of a prompt's own part.
8. A new record gives the decision with its reasons and declined courses, ADR
   0029 is revised in place to name it, and the README and the roadmap hold
   no line the change makes untrue.
9. The six prompts, rendered through Gas City in a scratch city from the
   part's own worktree, each show the boundary once and the form for a person
   once after it, and the repository's checks pass.

#### Task 1.1: the two passages, their three callers and the tests that bind them

**Covers:** 1, 2, 3, 4, 5, 7

**Model:** implemented on Codex GPT-6.2 Sol; reviewed on Claude Opus.

**Files:**
- Create: `template-fragments/weforge-method-to-a-person.template.md`
- Modify: `template-fragments/weforge-method-what-and-how.template.md`, `agents/liaison/prompt.template.md`, `template-fragments/weforge-method-mayor.template.md`, `agents/hand/prompt.template.md`, `tests/what_and_how.rs`, `tests/hand.rs`, `tests/liaison.rs`, `tests/fragment.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-14-crossing-discipline.md` on `main`); they
bind this task. Then read the spec's "The wording" whole, with its "The
passage", "The human form" and "Where it is rendered" for what each text is
for. What this task is for: a session that hands work on, or puts something
to a person, already holds these two passages in its prompt, in the words the
operator approved, and each prompt's own part says what the passages mean at
that session's crossings. The reader of every text here is a session at the
moment it hands work on. The seven blocks are used as they stand (Global
Constraints, "The wording is used unchanged"): this task places them and
writes none of them.

The tests first. Replace `tests/what_and_how.rs` with
`docs/superpowers/builds/crossing-discipline-plan/what_and_how.rs` as written
(Decision 10). In `tests/hand.rs`, in
`the_charge_ends_with_the_slot_for_a_person_s_own_pack`, the last assertion
holds today that `## What a hand keeps` follows the slot; it becomes that a
blank line and then a call of a template follow the slot (the text after the
slot starts with a newline and `{{ template "`), since the passages now stand
between the charge and that section, and the layout itself is held in
`tests/what_and_how.rs`. In `tests/liaison.rs` and `tests/fragment.rs`, remove
the two phrases Decision 9 names. Run the tests before any text changes:
`what_and_how` fails, since the second fragment does not exist, and in `hand`
the one test just changed fails, since the slot is still followed by a
section; every other test passes.

The fragments, by Decisions 1 and 2: write the boundary's file again with its
comment and the spec's first block, and create the form for a person's with
its comment and the second block.

The liaison's prompt, by Decisions 4 and 6: its head in the order Decision 4
gives, the two calls and its own part moved up to follow the paragraph on its
turns, and the pointer in `## Your mail`. Its first lines (the charter's slot
and its comment) and its last passage (the strategy tool's) stay exactly as
they are, and no other section changes.

The Mayor's fragment, by Decisions 4 and 7: the two calls and the own part at
its head, and the two sentences of `### The liaison`.

The hand's prompt, by Decision 4. `agents/hand-codex/prompt.template.md` is a
link to it and is not edited.

Then run `sh docs/superpowers/builds/crossing-discipline-plan/wording-check.sh`
from the repository's root; it must print that the wording is the spec's and
in its place. Where it names a text instead, that text differs from its block
or stands elsewhere than Decision 4 puts it.

Verify: `cargo test --test what_and_how --test hand --test liaison --test
fragment --test operator_intent --test pack --test charge --test links`
passes, `wording-check.sh` prints `the wording is the spec's and in its
place: 7 blocks of 7`, and `fmt` and `clippy` are as the Global Constraints
give them.

Commit: `Pour the Sovereignty Boundary whole on both sides with its form for a person, and render both in the liaison's, the Mayor's and the hand's prompts`.

- [ ] **Step 1: put the tests in place and edit the three others**; expected: `what_and_how` and the changed test of `hand` fail, the rest pass.
- [ ] **Step 2: write the two fragments.**
- [ ] **Step 3: change the liaison's prompt, the Mayor's fragment and the hand's prompt.**
- [ ] **Step 4: run the tests, the wording's check, fmt and clippy**; expected: pass.
- [ ] **Step 5: commit.**

#### Task 1.2: the handover skill

**Covers:** 6, 7

**Model:** implemented on Codex GPT-6.2 Sol; reviewed on Claude Opus.

**Files:**
- Modify: `skills/handover/SKILL.md`, `tests/what_and_how.rs`, `tests/skills.rs`

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-14-crossing-discipline.md` on `main`); they
bind this task. Load `weforge-method.documentation`. Read the spec's "The
handover skill" and the boundary as Task 1.1 left it in
`template-fragments/weforge-method-what-and-how.template.md`. What this task
is for: a handover is the crossing where a writer most wants to pass on its
own thinking, and the skill's ways warn only against sending too much of the
wrong thing; the boundary now also asks that what is sent be whole, so the
skill is brought into line with it. The reader is a liaison or a Mayor with a
handover's draft in front of it.

Make the four changes of Decision 8 and rename the section of ways as it
gives. The copy of the charge's record, between its two markers, and every
other part of the skill stay as they are. The fourth way's condition stays
inside the skill's two existing routes (Review Focus 5).

Tests. In `tests/what_and_how.rs`, replace the test
`the_handover_skill_keeps_no_test_of_its_own` with this one, which holds the
section by its place and its form and no longer by a count in its heading:

```rust
#[test]
fn the_handover_skill_keeps_no_test_of_its_own() {
    let text = read(HANDOVER);
    assert!(
        !text.contains("{{"),
        "the skill holds template syntax, which a skill does not render"
    );
    assert!(
        !text.contains("## One test"),
        "the skill keeps a test of its own"
    );
    let ways = section(&text, "## How a handover goes wrong");
    let listed = ways.lines().filter(|line| line.starts_with("- ")).count();
    assert!(
        listed >= 6,
        "the skill lists {listed} ways: the thin handover is not added to the five it had"
    );
}
```

It asks for at least six ways, one more than the skill had, so that it fails
until a way is added and does not break when another is. Whether the added
way is the thin handover is the reviewer's to judge (Review Focus 6).

In `tests/skills.rs`, `handover_holds_the_five_ways` asserts one phrase of
each of today's five ways. Rename it `handover_holds_its_ways`, since the
count goes; keep each phrase whose way this task leaves as it is, as the
Global Constraints allow for a sentence that does not change; and remove each
phrase the skill's text no longer holds once the second and fourth ways are
written again. Write no new phrase (Decision 9). `tests/skills.rs` is one of
the files `cargo fmt --check` already reports on `main`; it is committed as
`cargo fmt` leaves it (Global Constraints). Run the changed tests before the
skill changes: the test in `tests/what_and_how.rs` fails on the old heading.

Verify: `cargo test --test what_and_how --test skills --test charge --test
operator_intent --test notebook` passes, and `fmt` and `clippy` are as the
Global Constraints give them.

Commit: `Hold a handover to both of the sender's tests, and name the thin handover among the ways one goes wrong`.

- [ ] **Step 1: change the two tests**; expected: the test of the skill's section fails.
- [ ] **Step 2: make the skill's four changes and rename its section.**
- [ ] **Step 3: run the tests, fmt and clippy**; expected: pass.
- [ ] **Step 4: commit.**

#### Task 1.3: the record, the documents, the rendered prompts and the checks

**Covers:** 8, 9

**Model:** implemented on Codex GPT-6.2 Sol; reviewed on Claude Opus.

**Files:**
- Create: `docs/adr/NNNN-the-liaison-the-mayor-and-the-hands-render-the-sovereignty-boundary-and-its-form-for-a-person.md`
- Modify: `docs/adr/0029-the-operator-talks-with-a-liaison-which-brings-the-mayor-the-what-and-takes-a-proposal-first.md`; `README.md` and `docs/roadmap.md` only where a line has become untrue; a script under `docs/superpowers/builds/crossing-discipline-plan/` only where the rendering shows it at fault

**Brief:**

Read first this plan's Global Constraints and Decisions
(`docs/superpowers/plans/2026-12-14-crossing-discipline.md` on `main`); they
bind this task. Load `weforge-method.documentation`. Read the spec's "The
records", "The operator's decisions", "The specimens", "Design" and
"Non-goals", ADR 0029 whole and ADR 0001. What this task is for: someone who
later finds the boundary in a hand's prompt, or wonders why it is three times
its old length, needs the reason in a record of its own, or the decision is
undone by a well-meant shortening; and the build closes on what a session
will actually meet, the prompts as Gas City renders them.

The record, and ADR 0029's revision, by Decision 11. Use the next free number
in `docs/adr/` at the build. Write the context from the spec in public terms:
the specimens name the pages and the kinds of session as the spec does, and
nothing of the operator's own record.

The README and the roadmap, by Decision 12.

Commit these, then render the prompts, by Decision 13. From the task's
worktree, with a directory of its own under
`/var/mnt/scratch/crossing-discipline/` for the scratch city:

```sh
B=docs/superpowers/builds/crossing-discipline-plan
S=/var/mnt/scratch/crossing-discipline/render-build
rm -rf "$S"
sh "$B/render-scratch.sh" . "$S"
sh "$B/render-check.sh" . "$S/out" r
```

The first script makes a city that imports the worktree's pack by path and
runs `gc prime --strict` for the six prompts with every `gc` call under `env
-i`, so that nothing of the running city is read; it stops if any does not
render. The second prints one line for each of the six and exits 0 only when
each holds both passages once and, in one piece, its caller's text with the
passages in place of the two calls (What the plan established, 5). Put the
second script's seven lines in the task's report, as they are; they hold no
path and nothing private.

Where either script fails, find out first where the fault is: in a text (a
caller's layout or a fragment's form), in a script, in the scratch city, or
in `gc`. A fault in a text is corrected in that text, in a commit of its own
that says what was wrong, and Task 1.1's whole verification is then run
again, its tests and `wording-check.sh`, before the prompts are rendered
again. A fault in a script is corrected in the script, in a commit of its
own, and the report says what the script got wrong. A fault you cannot place
in the pack, in `gc` or in the host, is not worked around: the task stops,
and its report says what was run and what came back.

Then the repository's `Checks:` line, `nix flake check`, by the command the
Global Constraints give, on the commit the patch will propose. It has passed
only when its log ends `nix flake check exited 0`. If a correction was
committed after it ran, it is run again.

Verify: `cargo test` passes; `render-check.sh` exits 0 and prints six lines
that each read `boundary 1, form for a person 1, passages and own part as the
sources give them yes, template errors 0`, and then `6 of 6 prompts pass`;
and the log of `nix flake check`, run on the last commit, ends `nix flake
check exited 0`.

Commit: `Record that the liaison, the Mayor and the hands render the Sovereignty Boundary and its form for a person`.

- [ ] **Step 1: write the record and revise ADR 0029.**
- [ ] **Step 2: read the README and the roadmap again.**
- [ ] **Step 3: run the tests, fmt and clippy, and commit.**
- [ ] **Step 4: render the six prompts in a scratch city and check them**; expected: `6 of 6 prompts pass`, the seven lines in the report.
- [ ] **Step 5: run `nix flake check` on the last commit**; expected: its log ends `nix flake check exited 0`.

### Part 2: the deploy (the Mayor, in the city)

The deploy phase, `Deploy: crossing-discipline`. It is not derived; its tasks
are the Mayor's, and its record is comments on the deploy's bead, each with
its time copied from `date -u` output, giving outcomes and the check's lines
and never a command's raw output. The delivery itself is
[docs/delivery.md](../../delivery.md)'s step 3: part 1 changes no program, so
no input is edited and the host is not deployed. A move of the pin is one of
the things that document's "Readings, deploys and lane changes" has settle
before a reading begins, and the Mayor follows it here as for any move.

What the deploy is for: every session that hands work on holds the new text,
and the Mayor has seen that it does. The pin's move delivers the pack; a
session holds the new text only once it has started on it.

#### Task 2.1: before part 1's sling, and when its patch is proposed (the Mayor)

Before the sling:

1. `liaison-discipline` is not inside the span The order gives.
2. The Mayor lists the sessions that hold a changed prompt: the liaison, the
   Mayor and each open hand, each with its start as `gc session list` gives
   it, and records the list on the deploy's bead by alias. This is what Task
   2.3 is checked against.
3. The Mayor tells the liaison what will restart and takes its answer, by
   its fragment's rule for a delivery that restarts standing sessions, in
   the form the running prompts give it: the city runs the pack at its pin,
   and that text, not `main`'s, is what the Mayor and the liaison hold at
   that moment.

When part 1's patch is proposed, and no earlier:

4. The Mayor holds the `pin` order: an override in the city's `city.toml`,
   `[[orders.overrides]]` with `name = "pin"` and `enabled = false`. Reason:
   its fragment asks for a broadcast at least five minutes before the time a
   restart is named for, and publish, not the Mayor, sets the moment of the
   merge that the pin would follow; held, the pin waits for the Mayor. The
   hold covers only the time in which a merge could arrive without notice:
   nothing of this part can merge before its patch is proposed, so a hold
   before then protects nothing, and the pin is the whole city's, so every
   hour it is held delays the delivery of whatever else merges. While it is
   held, the Mayor records on the deploy's bead any other merge the hold is
   delaying. The hold ends at the time Task 2.2 announces.

Recorded: the list, that the liaison answered and when, when the pin was
held, and each merge the hold delayed.

#### Task 2.2: the pin's move (the Mayor)

After part 1 has merged, and at a moment the Mayor chooses:

1. The Mayor takes its own handoff at a seam, since the pin's move restarts
   it.
2. It announces the restart to every running session by its fragment's
   broadcast, naming a time at least five minutes on, and at that time
   removes the hold on the `pin` order. The order's next run, within ten
   minutes, moves the pin.
3. It reads `gc weforge-method pin --check`, from the city, and acts on what
   the pin reports (What the plan established, 8):
   - `level: pin <b> is the head`, where `<b>` is part 1's merged head or a
     later one: the pin has moved.
   - `behind: the pin <a> is not the head <b>` alone: the order has not run
     since the hold was lifted, or the move's own check failed and left the
     pin where it was. A task labelled `weforge-pin` in the city's scope says
     which, and `docs/delivery.md`'s step 3 says what each needs.
   - `behind: a move to <b> is unfinished at <step>`: a move is under way or
     stopped at that step; the Mayor reads it again after the order's next
     run before it treats it as stopped.
   - `behind: the installed programs <a> differ from the head <b> in
     <paths>`: a program path differs, by a change merged beside this one or
     by a task of this part against its constraint. `docs/delivery.md`'s
     steps 1 and 2 then apply as for any such merge.
   - `override: <name> sets PATH`, beside any of these: an order runs a
     program ahead of the installed one; `docs/delivery.md` has it removed.
   Nothing moves the pin by hand.
4. The pin's move opens a route audit, since `agents/` is a route directory.
   It lists what changed between the old pin and the new head, which is this
   part and anything merged since the old pin. The Mayor reads it and records
   what it lists.

Recorded: the broadcast's time, the pin's commit and the time it was level,
and what the audit lists.

#### Task 2.3: the sessions on the new text (the Mayor)

For each session of Task 2.1's list the Mayor establishes one of three
things and records it, with its evidence:

- **It started after the pin's move**: its start in `gc --city <city> session
  list --json` is later than the `fetched` time `packs.lock` gives the pack.
  It holds the new text.
- **The controller kept it**: its start is unchanged. It holds the text it
  was launched with. The Mayor changes it over at a seam: the session writes
  its note, and the Mayor restarts it, as the deploy of `native-continuity`
  did with `gc session reset <alias>`; for a hand a person works in, the seam
  is picked with that person, through the liaison. Once it has started again
  it is in the first case.
- **It has ended**: its work closed since the list was made. A session
  started in its place starts on the new text.

The deploy stays open until every session of the list is in the first case
or the third. While some are still to change over, old and new text run side
by side, and that is safe for the city's work: the passages are no interface
between sessions, and a session on the old boundary and one on the new
exchange the same mails and beads (library record, 11). It is not the
change delivered, so the bead says which sessions wait and why.

#### Task 2.4: the prompts as the city renders them (the Mayor)

Against the delivered pack, in the live city, read only. `<checkout>` is a
checkout of weforge-method at the pin's commit, so that the sources the check
builds from are the delivered ones; `<rig>` is a rig of the city,
`weforge-method` in WeForge's own:

```sh
git -C <checkout> rev-parse HEAD
O=$(mktemp -d /var/mnt/scratch/crossing-discipline/render-live.XXXXXX)
B=<checkout>/docs/superpowers/builds/crossing-discipline-plan
sh "$B/render-live.sh" <city> <rig> "$O"
sh "$B/render-check.sh" <checkout> "$O" <rig>
rm -rf "$O"
```

The first line prints the pin's commit, or the checkout is not the one to
check against. `render-live.sh` stops if any of the six does not render.
`render-check.sh` exits 0 and prints six lines that each read `boundary 1,
form for a person 1, passages and own part as the sources give them yes,
template errors 0`, and then `6 of 6 prompts pass`. The Mayor records those
seven lines on the deploy's bead and nothing else of the run: the rendered
prompts hold a person's own pack's text, so the directory is private and is
removed. This is the first rendering of the city's own Mayor prompt with the
new fragment. A failing line after a build that passed Task 1.3 means the
city renders the pack otherwise than a scratch city does, in the city's own
Mayor prompt or in a pack beside this one; the Mayor finds which before it
closes the deploy, and Decision 14 is the way back if the fault is the
pack's. This check shows what a start would get; Task 2.3 is the evidence
for the sessions already running.

#### Task 2.5: the close (the Mayor)

The epic's completion holds: the liaison, the Mayor and the hands render the
boundary as approved and the form for a person after it; the liaison's prompt
states its purpose in its opening; the spec's tests pass; the six prompts,
rendered at the city and in a rig, show both passages once and in order
(Task 2.4); the change is delivered through the pin (Task 2.2); and every
session of Task 2.1's list is on the new text or has ended (Task 2.3). The
Mayor then closes the deploy's bead by the loop.

## Left to the Mayor

- Merging this plan with its spec: the branch `crossing-discipline` is 17
  commits behind `main` at `2320b54e` and merges into it without conflict.
- Which of this change and `liaison-discipline` is slung first (The order),
  and the moment of part 1's sling among the city's work.
- Filing, as one quick fix to the library, the corrections its two private
  records for this change list: six in the spec's and one in this plan's. It
  is not a part.
- The restart of the standing sessions, by the fragment's own rule, and each
  kept session's seam (Tasks 2.1 to 2.3).
- Whether to file a standing check of the rendered prompts. The scripts
  beside this plan are what one would run; as a check of the flake it would
  edit `flake.nix`, so it belongs with a change that already touches a
  program path.
- What to do about `main`'s own `cargo fmt --check` and `cargo clippy
  --all-targets -- -D warnings`, which fail at `2320b54e` on the compute
  pool's toolchain in files this change does not touch (Global Constraints).

## Answered from the spec's silence

- The second fragment's name, and that it shares no beginning with the
  first's (Decision 1).
- That the two calls are laid out one way in every caller, and the own part
  directly after them (Decision 3).
- That the spec's "both copies of the hand's prompt" are one file and a link,
  edited once (What the plan established, 2).
- What counts as a pointer for the tests (Decision 5).
- That the liaison's pointer in `## Your mail` puts both of the boundary's
  tests to a mail (Decision 6), since the passage it points at now has two.
- That the handover skill's heading carries no count (Decision 8).
- That the two checks the spec asks "by a few phrases" are held without
  phrases, and that three existing phrases are removed with none in their
  place (Decision 9), since the operator's standing decision forbids such
  tests; the liaison as envoy, or the operator, may say otherwise.
- That ADR 0029 gains a line under its Status beside its revision in place,
  and that its paragraph on the decision of 2026-11-17 moves to the new
  record (Decision 11).
- That the prompts are rendered twice, in a scratch city at the build and in
  the live city at the deploy, and by no standing check (Decision 13).
- That the Mayor holds the `pin` order from the time part 1's patch is
  proposed until the time it has announced, so that its fragment's notice can
  be given (Task 2.1), and that the two changes do not overlap from this
  part's sling until its pin has moved, the liaison and the Mayor run on the
  new text and the live check has passed (The order). The liaison as envoy
  set both spans (The approval).
- That the deploy stays open until every session that was running holds the
  new text or has ended (Task 2.3), since the spec has the standing sessions
  restart at delivery.
- That the check for a copied clause does not split at commas (What the plan
  established, 4).
- That the boundary's heading is held by name in the tests (Decision 9).
- That a block placed in a prompt may be wrapped at the file's width (Global
  Constraints).
- That the plan's four scripts are shell: they glue tools and compare what
  they give, which weforge-commons' ADR 0014 leaves to shell.
- That the way back is a revert of the whole part, which the pin follows
  (Decision 14).

## Library

The need: what published books advise on testing a text-and-template
arrangement without freezing its wording, on ordering a change's tasks so
that every commit passes when the tests bind several files, and on verifying
a delivered change in the running system, a restart of long-running processes
included, to settle this plan's test design, task order and deploy phase.
Citations: the library was read by a delegated reader, and the record holds
the passages cited, at pentaxis93-library:
`citations/weforge-method/2026-12-14-crossing-discipline.md`. The library
holds no book on tests of text or templates, so the test design rests on the
spec and on the operator's decision of 2026-11-19; two passages on tests of
structure and of outcomes bear on it by analogy (library record, 1, 5). The
one commit of Task 1.1 rests on a passage's condition for when a change needs
no state kept for a transition (library record, 6). The deploy's tasks before
and after the pin's move, its record against the pack's commit, the check
where the thing runs and the way back rest on passages 3, 10, 11 and 13.
Nothing in the library covers announcing a restart to sessions or confirming
each came back; those are the Mayor's fragment's. The record lists one
correction to the catalogue.

## The outside review

Reviewed on 2026-12-14 by a model of another family than the plan's author:
Codex 0.177.1, in its read-only mode, whose own record of the run names the
model `gpt-6.2-sol` at reasoning effort `high`. It read the plan against the
spec, `main` at `2320b54e`, the test file and scripts beside the plan, the
scratch copy with the wording applied and its rendered prompts, and the plan
of `liaison-discipline`. It would have held the plan back, on the build's and
the deploy's instructions and not on the wording, which it found in the
rendered prompts as approved and in order. Each finding was checked against
the files before it was taken. Its answer is on the city's host at
`/var/mnt/scratch/crossing-discipline/review/review-plan-1.md`.

| # | Finding | What was done |
| --- | --- | --- |
| 1 | The way back reverted "part 1's merge", which on a part of several commits is its last commit alone and would leave the prompts in service | Taken: the way back is one change that reverts every commit of the part, delivered and checked as the part was (Decision 14) |
| 2 | The deploy could close with sessions still on the old text, and forbade restarting a hand a person works in, which is not the plan's to decide; `gc prime` shows what a start would get, not what a running session got | Taken: a list of the running sessions before the sling, evidence for each after the pin's move, a kept session changed over at a seam, and the deploy open until each is on the new text or has ended (Tasks 2.1, 2.3, 2.5) |
| 3 | `liaison-discipline` could interfere at delivery though the builds ran one after the other: its deploy holds the pin and uses the liaison's restart, and one move of the pin could carry both | Taken: the two changes do not overlap through the pin's move and the restart, in the span The approval then set, and the Mayor's handshake is in the form the running prompts give (The order, Task 2.1) |
| 4 | The render check could pass on incomplete evidence: failed renders went on, the count was printed and not required, any third-level heading stood for the own part, and a literal action in a person's own pack could fail it | Taken: the scripts stop on a failed render, the six are required by name, each prompt must hold in one piece its caller's text with the passages in place of the calls, built from the sources, and the test for leftover actions is gone; tried on a missing and on a damaged prompt (What the plan established, 5 and 6) |
| 5 | The pin's part gave no way to honour the five-minute notice when publish sets the merge's moment, read every waiting pin as a program mismatch, and assumed the route audit held only this part | Taken: the `pin` order is held until the announced time, from the moment The approval then set, the pin's own lines say which state it is in, and the audit is recorded for what it lists (Tasks 2.1, 2.2) |
| 6 | Task 1.1 said only one suite fails before the texts change, and Task 1.2 must edit a file that already fails the formatter under a rule that forbade both repairing and reporting it | Taken: the red results are stated as they are, and a file a task changes is committed formatted, with nothing under `src/` (Global Constraints, Task 1.1, Task 1.2) |
| 7 | Task 1.3 took any render failure for a fault in a text, and a detached `nix flake check` gave a log and no outcome | Taken: the worker first places the fault, with what each case needs, and the check writes its own exit status, which alone is a pass (Global Constraints, Task 1.3) |
| 8 | The tests counted only `template` calls, pooled both passages' places without their heading levels, did not hold the boundary's heading though the spec keeps it, and the scratch copy's test differed from the one to install | Taken: any action that names a passage counts, a passage holds no action, a heading pointer is held to its level, a label to the passage its sentence names, the boundary's heading is held by name, and the installed file is the one that was run, on right and on wrong texts (Decisions 5, 9, 10) |
| 9 | The skill's test passed with the thin handover missing, since the skill already lists five ways, and the plan both kept phrase assertions and forbade them | Taken: the test asks for one way more than the skill had, the reviewer judges that it is the thin handover, and an assertion of an unchanged sentence stays (Task 1.2, Review Focus 6, Global Constraints) |
| 10 | The check for a copied clause depended on how lines are wrapped and missed a clause between commas; the wording's check found a block anywhere in its file | Taken for wrapping and for placement: the passage is read as one text, and each block is held to its place and its paragraphs. Not taken for commas: split there, the check fails on the approved text, where the hand's own part repeats a clause of the boundary on purpose; that case is the reviewer's (What the plan established, 3 and 4) |
| 11 | The record's brief left out the operator's first decision, which the spec asks for and on whose reason the thin handover rests | Taken: decisions 1 to 6 (Decision 11) |

The revision to this review has not itself been reviewed. Its test file and
scripts were run again as What the plan established tells.

## The approval

The liaison, as envoy, read the plan whole at `3754b745` and approved it on
2026-12-14, its answer on the plan's phase bead, with two changes, both made
in this text:

- **The order's span.** The two changes do not overlap from this part's sling
  until its pin has moved, the liaison and the Mayor are running on the new
  text and Task 2.4 has passed, and not until the deploy's close. Reason: the
  order's three reasons are spent by then, and Task 2.3 may wait for days on
  a hand a person works in; a rule carried past its reason would hold the
  other change back for no gain.
- **The pin's hold.** It begins no earlier than when part 1's patch is
  proposed and ends at the announced time, and the Mayor records any other
  merge it delays. Reason: the pin is the whole city's, and nothing can merge
  before the patch is proposed.

It let stand the tests without phrases (Decision 9), since the operator's
decision of 2026-11-19 settles them and the spec's "by a few phrases"
described how such checks are done today; the deploy staying open until every
session is on the new text (Task 2.3); and the revert of the whole part
(Decision 14). It read the Model lines as a record of the routes at this
plan's writing, the sling following the routes as they stand then. It ruled
that the revision is not reviewed a second time: each finding was checked
against the files, the test file and the scripts were run again on right and
wrong texts, and what risk remains is in instructions that each task's own
review and Task 2.4 test where they run.
