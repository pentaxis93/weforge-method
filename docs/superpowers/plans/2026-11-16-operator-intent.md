# Operator intent: implementation plan

Date: 2026-11-16. Status: planned by a hand the Mayor charged on 2026-11-16,
from the approved spec, after reading Gas City's templates at the city's
pin, and revised after one outside review; amended on 2026-11-16, before
part 1's sling, with the operator's four fixes to the liaison's prompt
(The amendment), and reviewed once more. Slug: `operator-intent`.
Home: weforge-method, the factory's repository (weforge-commons ADR 0024).
Work on the route, ahead of the queue.

**Spec:** `docs/superpowers/specs/2026-11-16-operator-intent-design.md`
(weforge-method).

> **For agentic workers:** part 1 is a weforge-method rig part and part 2 a
> weforge-commons rig part, each built by the dispatched path
> (`superpowers-build-from-convoy` over one convoy, slung by the Mayor) from
> the build inputs this plan commits. A task's brief is what its bead
> carries: for part 1 with this plan's Global Constraints and Decisions, and
> for part 2 its task's section alone, which is written to stand by itself.
> Part 3 is the Mayor's, with a hand for the city's files and a hand for the
> search. Steps use checkbox (`- [ ]`) syntax.

**Goal:** a session the operator talks with carries what the operator means
and records what the operator decides, with the reason; each prompt states
what its session owns; and no live text in weforge-method, weforge-commons
or the city uses "word" or "words" for an instruction, a decision or a
say-so that carries authority.

**Architecture:** part 1 adds one fragment to the WeForge pack, the shared
rule, which the hand's prompt, the liaison's prompt and the Mayor's fragment
each render by `{{ template }}`; re-pours those three texts around the
operator's intent and decisions with each one's statement of ownership;
re-pours the three skills, the other live text, the tests and their
fixtures; and revises ADRs 0017, 0025, 0028 and 0029 in place. Part 2
re-pours and retitles weforge-commons' ADR 0028, renames its file, and
follows it in the README and CONTRIBUTING. Part 3 re-pours the city's four
lines, takes the new pin with its route audit, has the Mayor and the
liaison start on the new text, and proves the change on Babbie.

**Tech Stack:** Gas City 1.5.1+7497, `bd` 1.3.2 and Dolt 2.6.2, pinned in
pentaxis93-nix-config; gascity-packs at `0b0d962`; Gas City's
`text/template` prompts; Rust 1.98.1 in the pack's crate and in
weforge-commons' checks, with their existing dependencies and no new one
(weforge-commons' ADR 0014); Nix flakes; Radicle 1.10.3.

## Global Constraints

Every dispatched task of part 1 carries these in its brief.

- The spec is on weforge-method's `main` at its path once this plan merges.
  A brief that names a passage of it, as "the spec's "The shared rule"",
  means that passage, read there whole; the brief and the Decisions win
  where they are more exact. The spec's Terms define the operator's intent,
  a decision, a standing decision, conversation, the quoting rule, live text
  and the retired sense, and every text this part writes uses them so.
- **The retired sense.** No text this part writes uses "word" or "words"
  for an instruction, a decision or a say-so that carries authority: the
  operator's, an owner's or a caller's, or one session's to another.
  "Standing word" goes with it. Three uses are not that sense and stay: the
  capacity card's word for a meter, such as `ahead` (the fragment's "a
  meter's word", "names a meter and its word"); words as text, as in a
  session's own words or a program's; and a file's word. No test searches
  for the retired sense, and none is added: a test that did would keep its
  phrasing in the tests.
- **The anti-goals bind every text.** No rule stands beside its exception
  ("the operator's word, except what is only conversation"). No text has a
  session invent a reason the operator did not give, make a decision stand
  by its own judgment, ask the operator to confirm before it records, or
  put a transcript of the operator on a bead.
- Each text is written with the pack's documentation skill
  (`weforge-method.documentation`), from the spec's declarations and this
  plan's and nothing beyond them. A rule is written with its purpose and
  its reach; a statement of ownership names its remit. The shared rule's
  text may be tightened and may not be extended in meaning.
- The tests read the prompts as written, not as rendered: they squash a
  file's text and assert phrases, in `tests/fragment.rs`'s,
  `tests/liaison.rs`'s and `tests/hand.rs`'s style. A test that asserts a
  re-poured passage is changed in the same task as the passage, and a new
  test is seen failing before its text is written.
- The city's scope is public, mail included: every bead, mail, patch,
  commit message, report and test fixture is public text, names the change
  by its slug, `operator-intent`, never by a store ID, and quotes nothing
  of the operator's own record or of a charter.
- A decision about the pack is a record in weforge-method's series in
  `docs/adr/`. This change writes no new record: ADR 0029 as revised meets
  ADR 0001's test. ADRs 0017, 0025, 0028 and 0029 are Proposed and are
  revised in place, each keeping its date, with no note of the revision.
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows. No em-dashes in any text.
- weforge-method's `Checks:` line, which publish's preflight runs, is `nix
  flake check`. A task's own verification runs the smaller checks it names,
  with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`
  where it touches Rust.
- On Babbie `cargo` is the compute-pool client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/operator-intent/target`. A tool call
  ends after ten minutes, so `nix flake check` is started detached
  (`setsid -f nohup nix flake check < /dev/null >
  /var/mnt/scratch/operator-intent/<task>-check.log 2>&1`) and read from
  the log's end. One Nix command at a time; `free -m` first, stop below 1 GiB
  available.
- The build runs on `main` as it stands at the sling. Another change may
  have landed on a shared file first (`README.md`, `docs/roadmap.md`, the
  fragment, a skill): a brief names its change by content, and the task
  applies it to the text it finds. Text this change does not name is left
  as it is found.
- Historical records under `docs/superpowers/` and `docs/evidence/` keep
  their words; only the texts a task names are rewritten.
- A part's blockers form one chain: each task is blocked by the one before
  it alone.

## Review Focus

What the spec implies that no test catches by itself; each line is the
reviewer's of the task that owns it.

1. **One source.** The shared rule is in its fragment and nowhere else in
   the pack: no prompt, skill or record copies it, and each of the three
   prompts calls it once (Tasks 1.1 to 1.3; Task 1.3's test holds that no
   prompt repeats it).
2. **No exception beside a rule, and no rule without its purpose.** Each
   re-poured passage says what its rule is for and how far it reaches; none
   states a rule and then carves conversation out of it (every task).
3. **The quoting rule, and no invented reason.** The rule alone says that
   where the operator gave no reason the record says so and supplies none;
   no other text repeats it. Where a text tells a session to carry or write
   what the operator decided, it says to carry it in the session's own words
   and to quote only by the quoting rule, and invents no reason (Tasks 1.1
   to 1.4).
4. **The watchdog's reading stands.** The liaison writes on a proposal's
   bead only an answer or the correction of one, each complete in itself,
   since the watchdog mails each such comment to the Mayor as an answer; no
   program's behaviour changes (Tasks 1.2, 1.5).
5. **Routine policy settles no proposal.** The liaison's prompt tells
   routine policy, its own answer, apart from a standing decision, the
   operator's own, and only the second answers a proposal (Task 1.2).
6. **The fragment's other passages unchanged.** The Mayor's handoff, its
   briefing and every passage the spec does not name read as before, the
   capacity card's "word" for a meter among them (Task 1.3).
7. **The hand's limits.** The hand's prompt stays under sixty lines and
   names the Mayor once, as its tests hold (Task 1.1).
8. **Every rule of the liaison's with its reason.** Each rule of the
   liaison's prompt says why it holds, from the reasons Task 1.2 gives,
   and says what the liaison does instead where it leaves something to
   another; no rule is a bare absolute, and the four left absolute, two of
   them under `## What you never do`, say why their reason admits no
   exception (Task 1.2; the tests hold only that section's two and their
   reasons' key words).

---

## The templates at the city's pin

Read and run on 2026-11-16 by this plan's session, on the city's pin, Gas
City 1.5.1+7497, with its source read at `v1.5.1`
(`/var/mnt/scratch/gascity-src/gascity`); the log, with the commands and
their output, is `/var/mnt/scratch/operator-intent/plan/render-read.md`,
the outputs under `render/`. The run used a scratch city in the planning
session's own scratch directory, with no supervisor and every `gc` call
under `env -i` with its homes and runtime inside that directory; nothing of
the running city was read or touched.

- **The source (read).** Gas City builds one `text/template` set for each
  prompt: every imported pack's `template-fragments/`, the prompt's own pack
  root's, the city's, then the agent's own, and the prompt's body last
  (`cmd/gc/prompt.go`, `renderPromptWithMeta`). `{{ template "<name>" . }}`
  resolves against the whole set, inside a `define` as at the top level. A
  name not in the set fails the render, and Gas City prints the error and
  serves the raw text; `templateFirst` renders nothing for a missing name,
  silently.
- **The run.** A probe fragment in a copy of the pack at `71e9f98`, called
  once in each of the Mayor's fragment (inside `### Record first`), the
  liaison's prompt and the hand's prompt, rendered with `gc prime --strict`
  in all four: `mayor`, `liaison`, `weforge-method.hand` at the city and
  `r/weforge-method.hand` in a rig. Each exited 0 with the probe's line in
  place and no template error.

**Settled:** the shared rule has one source, a fragment of the pack, and
each of the three prompts renders it by `{{ template }}` (Decisions "The
shared rule's one source"). The tests assert the passage on its source and
the call in each prompt; no copy is kept and no test holds copies equal.

## Decisions this plan makes

Within the spec and its "Left to the planner and the builder", settled here
so that every brief can carry them.

- **The shared rule's one source** is
  `template-fragments/weforge-method-operator-intent.template.md`. Its first
  line is `{{ define "weforge-method-operator-intent" -}}` and its last
  `{{- end }}`. Directly after the first line, a template comment
  `{{- /* ... */ -}}` says that the passage is the pack's own, rendered by
  the pack's three texts that the operator's sessions read, the hand's
  prompt, the liaison's prompt and the Mayor's fragment, and is not
  offered to a city as interface. Then the passage, as the spec's "The
  shared rule" gives it, with no heading and no template action of its
  own. Its last paragraph names itself the quoting rule (as "This is the
  quoting rule: ..." or the like), since the prompts and skills cite it by
  that name; naming it is a tightening and extends nothing. Nothing else in the pack names it but the three calls and the
  tests, and it is listed nowhere as interface.
- **The call** is the line `{{ template "weforge-method-operator-intent" . }}`,
  alone, with a blank line above and below, once in each prompt:
  - the hand's prompt, in `## Your charge`, after the paragraph that says
    the hand reads what its charge names, and before the paragraph on the
    notes;
  - the liaison's prompt, in its section `## The operator's intent and
    decisions`;
  - the Mayor's fragment, in `### Record first`, after its first
    paragraph.
  `template` is used and not `templateFirst`: the fragment is the pack's own
  and is always in the set of all three prompts. A render that lost it does
  not drop the rule in silence: Gas City prints one `gc: prompt template`
  line to standard error and serves the prompt's raw template text, and
  `gc prime --strict` still exits 0, so the check that catches it is that
  standard error line (Task 3.3).
- **Each prompt's statement of ownership**, in its session's own terms
  (the spec's "Who owns what"):
  - the hand: it owns the work its charge names; whoever gives the charge
    owns what it asks and why, and the hand owns how the work is done and
    its record. The giver is not named, so that the hand's prompt names the
    Mayor once.
  - the liaison: the operator owns what the city is to achieve and why, and
    the decisions that are theirs; the Mayor owns how and when, and runs the
    city; the liaison owns the conversation with the operator and carrying
    their intent faithfully: what reaches the Mayor is what the operator
    meant, with no condition added and none dropped, and each decision is on
    record with its reason. That ownership is also its accountability:
    where a mail of the liaison's misstates what the operator meant, the
    liaison answers for it and corrects it.
  - the Mayor: the operator owns what the city is to achieve and why, and
    the decisions that are theirs (a priority, the route among changes, a
    proposal through the three doors, a public commitment, a cost); the
    Mayor owns how and when: which rig, which model, the order of the work
    along the route the operator set, a hold or a lift, and whatever the
    plans did not foresee.
- **The bead of the operator's standing decisions** is the one open task in
  the city's scope labelled `standing-decision`, at P2, titled `weforge: the
  operator's standing decisions`, its description saying what it holds. The
  liaison makes it once, before it records the first standing decision,
  when none is open; it is a record, not work. Each standing decision is
  one comment: a first line `kind: <the kind of question> · given
  <YYYY-MM-DD>`, then the decision and its reason. A withdrawal is a later
  comment `withdrawn: <the kind> · <YYYY-MM-DD>`; a replacement is a later
  comment of the first form; earlier comments stay, and the newest comment
  for a kind says what holds. The pack's texts call it "the bead of the
  operator's standing decisions", never "the standing bead", so that it is
  named apart from any other standing bead a person's pack keeps. The
  capacity card counts it as no line, as it counted the old label's bead.
- **The hand's own sentence** beside the rule says: the rule holds where a
  person works with the hand in its session, and a hand charged by mail
  records no decision as the operator's and tells the operator nothing; a
  decision made in a brainstorm goes on the brainstorm's phase bead as it is
  made; and a spec the hand writes states the operator's decisions with
  their reasons and quotes by the quoting rule. The prompt is 49 lines and
  `tests/hand.rs` allows at most 59: the ownership is at most two lines
  appended to an existing paragraph, the call two (itself and a blank), and
  this sentence at most five with its blank. Where the text does not fit,
  the sentence is cut; the limit is never raised, since the spec lets it
  grow only where the rule is repeated in the prompt.
- **The help for `--deadline-minutes`**, in `commands/escalate/help.md`, the
  long help of `src/bin/channel.rs` and the flag's own line there, says that
  it is used only by the operator's decision; the two help texts keep
  saying the same, and `tests/channel_command.rs`'s `HELP_SAYS` holds
  `operator's decision` in place of `operator's word`. `HELP_SAYS` is
  matched against `help.md` unsquashed, so `operator's decision` stays on
  one line there.
- **The three publish step prompts** say that delivery runs without waiting
  for the operator: `assets/workflows/publish/preflight.md` "Delivery runs
  autonomously, without waiting for the operator."; `propose.md` "Delivery
  is autonomous after the preflight policy passes, and does not wait for
  the operator."; `merge.md` "Delivery runs without waiting for the
  operator." Nothing else in them changes.
- **The three doors in the liaison's prompt** are the liaison's own text,
  written beside the fragment's and not as a second shared source. The
  templates at the pin would render either: a second fragment of the pack
  is in the liaison's set as the shared rule is. Three reasons decide it.
  The doors' one source is a record, weforge-commons' ADR 0016, which the
  Mayor's fragment cites and the `escalate` tool's description in
  `src/channel/mcp.rs` restates; a fragment would replace one of three
  restatements and reach neither the record nor the tool. The Mayor's
  list is written for the session that sends through the doors ("which
  you cannot clear"), and the liaison needs it as a test for what reaches
  it, beside a proposal's deadline. And a shared fragment would change the
  fragment's Escalation section, which this change leaves as it is (part
  1's requirement 4, Review Focus 6). So the liaison's prompt states the
  three doors as ADR 0016 has them and cites the record by its file name
  in weforge-commons, and Task 1.2's test holds that each door's key
  phrase is in both the liaison's prompt and the Mayor's fragment, so
  that the two are seen to state the same doors.
- **The records' numbers** stay: no record is added, renamed or renumbered
  in weforge-method. weforge-commons' ADR 0028 keeps its number and takes a
  new file name (part 2).

## Parts, in order

Each part's work in its repository goes on a branch named below; for the
dispatched parts 1 and 2 the dispatched path cuts each task's worktree from
the forge's default branch or from its blocker's head, and publish proposes
the part.

### Part 1: weforge-method, the shared rule and the texts that carry it

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 1.1 to 1.6 in that order,
`superpowers-build-from-convoy`, `nix flake check` at publish's preflight,
publish merging through the forge, the Mayor slinging and touching nothing
until the merge. `artifact_root=docs/superpowers/builds/operator-intent/`.
Slung after this plan's merge; it waits on no other part, and builds ahead
of `liaison-notebook`, whose plan rebases on it. It changes the channel
program's help, so its programs reach Babbie before the city's pin moves to
it (part 3). The part is done when the shared rule, the three prompts, the
three skills, the other live text, the tests and their fixtures, and the
four records are on `main`.

**Requirements**

1. The pack holds the shared rule once, as a fragment, and the hand's
   prompt, the liaison's prompt and the Mayor's fragment each render it
   and state what their session owns.
2. The hand's prompt states its ownership by the charge and gives the
   rule's reach for a hand in one sentence of its own, under sixty lines
   and naming the Mayor once.
3. The liaison's prompt and description carry the operator's intent and
   record the operator's decisions as the spec's "The liaison's prompt"
   gives them, with the bead of the operator's standing decisions labelled
   `standing-decision`.
4. The Mayor's fragment's four passages are re-poured as the spec's "The
   Mayor's fragment" gives them, its section on the liaison still its last,
   and nothing else of it changes.
5. The skills `leave-note`, `fresh-start` and `handover` speak of the
   operator's intent and decisions as the spec's "The skills" gives them.
6. The README, the roadmap, the two help texts of `escalate`, the three
   publish step prompts and the Superpowers integration's README use no
   retired sense, and the tests and fixtures that hold them follow.
7. ADR 0029 is re-poured and ADRs 0017, 0025 and 0028 are revised in
   place, all still Proposed, as the spec's "The records in
   weforge-method" gives them.
8. The liaison's prompt defines the three doors where it uses them, says
   that a proposal carries a deadline under lazy consensus, says that
   nothing that matters may live only in the conversation, and gives each
   of its rules with its reason, a rule staying absolute only where its
   reason makes it so and saying why (The amendment).

#### Task 1.1: the shared rule, and the hand's prompt

**Covers:** 1, 2

**Files:**
- Create: `template-fragments/weforge-method-operator-intent.template.md`, `tests/operator_intent.rs`
- Modify: `agents/hand/prompt.template.md`, `tests/hand.rs`

**Brief:**

The spec's "The shared rule" and "The hand's prompt" (Decisions "The shared
rule's one source", "The call", "Each prompt's statement of ownership", "The
hand's own sentence"; Review Focus 1, 3 and 7). Write the fragment as the
Decisions give it, the passage as the spec gives it, tightened only where
the documentation skill finds it loose. In the hand's prompt's `## Your
charge`: append the hand's ownership to the paragraph that says the hand
reads what its charge names, whole, before asking anything (the hand owns
the work its charge names; whoever gives the charge owns what it asks and
why, and the hand owns how the work is done and its record); then the call,
alone between blank lines; then the hand's own sentence. Nothing else of the
prompt changes. The file stays under sixty lines and names the Mayor once.

Tests in `tests/operator_intent.rs`, which reads files as written:
`the_rule_is_one_named_template` (the file begins
`{{ define "weforge-method-operator-intent" -}}`, its next line begins
`{{- /*`, it ends `{{- end }}`, and it holds no other `{{ define`, no
`{{ template` and no line beginning `#`);
`the_rule_says_what_crosses_and_how_a_decision_is_recorded` (squashed
phrases, one per declaration of the passage, as written: the operator owns
what and why; most of what they say is conversation, and they talk freely
because the session takes only what they mean; two things cross; their
intent is the goal, the constraints and the reason, carried in the
session's own words so that a session not in the conversation can act on
it; their decisions, with the list of kinds; when the session judges that
the operator has decided, the record holds what was decided, the reason,
that it is the operator's, and the date, on the bead it concerns; the
operator is told in one line what was recorded; a correction is a later
comment that holds, and the first stays; no reason given is said and none
supplied; where unsure, the session asks then, in the conversation; and the
quoting rule with its four cases);
`the_hand_renders_the_rule_in_its_charge` (the call's line occurs once in
`agents/hand/prompt.template.md`, inside `## Your charge`). In
`tests/hand.rs`: `the_prompt_states_what_the_hand_owns` (in `## Your
charge`, squashed: `owns the work its charge names`, `whoever gives the
charge owns what it asks and why`, `how the work is done and its record`);
`the_rule_s_reach_for_a_hand_is_its_own_sentence` (in `## Your charge`:
`charged by mail records no decision as the operator's`, `the brainstorm's
phase bead`, `a spec you write` or `a spec the hand writes`, and `the
quoting rule`, in the hand's words). Task 1.1's test of the rule's source
holds its last paragraph's name, `quoting rule`. The existing tests of `tests/hand.rs` stand
unchanged, the sixty lines and the one Mayor among them.

Verify: `cargo test --test operator_intent --test hand --test pack --test links`.

Commit: subject `Give the pack one passage on what crosses from the operator's conversation, and render it in the hand's prompt`.

- [ ] **Step 1: write the tests**; expected: the new ones fail, the old pass.
- [ ] **Step 2: write the fragment and the hand's three additions.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.2: the liaison's prompt and description

**Covers:** 1, 3, 8

**Files:**
- Modify: `agents/liaison/prompt.template.md`, `agents/liaison/agent.toml`, `tests/liaison.rs`, `tests/operator_intent.rs`, `tests/capacity_pipeline.rs`

**Brief:**

The spec's "The liaison's prompt", whole, and the operator's four fixes to
the prompt, which this plan's amendment adds (Decisions "The call", "Each
prompt's statement of ownership", "The bead of the operator's standing
decisions", "The three doors in the liaison's prompt"; Review Focus 2 to 5
and 8). The fixes change one sentence of the spec's: the prompt keeps what
the liaison never does only for the two rules whose reason makes them
absolute, and gives the rest as what is not the liaison's, each with its
reason. Re-pour the prompt whole. Keep its first lines (the charter's slot
and its comment) and its last passage (the strategy tool's, from
`{{- $tool := templateFirst . "strategy-tool" }}` to the closing
`{{- end }}`) exactly as they are, and keep what the liaison does, what it
leaves to others, what it brings to the operator, its mail, its tool
`alert` and its two commands.

**Every rule with its reason.** Each rule of the prompt is given with the
reason it holds, from first principles, and where it leaves something to
another session it says what the liaison does instead. A rule is absolute
only where its reason makes it so, and then it says why that reason admits
no exception. The reasons are these, from the records named, and a reason
that names no record is derived here from first principles; the builder
words them and adds none that is not here or in the spec. Four rules are
absolute by their reason: the two the operator named, under `## What you
never do`, and two the spec already states as "only" and "never", which
stay in the sections where they apply. A rule of form (a comment's first
line, the tool `alert`'s inputs) is given once with the reason of the
record it shapes, and not line by line:

| Rule | Its reason |
| --- | --- |
| A turn only when the operator speaks or mail arrives; nothing on a timer | The liaison works on the operator's clock: the operator's thinking runs over hours and days and the city's work in minutes (ADR 0029's context); the city's clocks are the Mayor's and the watchdog's |
| A proposal is taken first | So that a standing decision answers what the operator has already settled for good, and the operator is not alerted for it (ADR 0029) |
| A thought the operator is still shaping is not yet a decision; its place is their own record | It is not yet decided, so recording it as a decision would misstate the operator; the shaping is theirs, in their own record |
| Dispatch (a sling, a session's start or close, a build's stop or resume) and the opening of a change are the Mayor's | Each needs what the Mayor alone holds: the meters, the making of a change's beads, the start of a session and its own seams (ADR 0029); the liaison carries what the operator wants to the Mayor, which opens every change at its mail |
| Filing work is the Mayor's | So that one session knows what was added to the plan, as the prompt says now; work the operator names reaches the store through the Mayor |
| A bead is closed by the session whose it is | Its close says that its owner's work on it is done, which only its owner can say |
| The strategy hooks are the Mayor's to serve | The Mayor serves them at its seams (ADRs 0028 and 0029); the liaison shapes with the operator in the tool and serves none, as the strategy passage says |
| The liaison has no `escalate` tool | A proposal is how the Mayor reaches the operator; the liaison is in the operator's conversation already, and has `alert` |
| A proposal through the three doors is answered only with the operator's decision on it, or under a standing decision that names its kind; routine policy never answers one | The three doors are the decisions weforge-commons' ADR 0016 keeps for the operator, so only a decision of the operator's answers one; routine policy is the liaison's own judgment. Absolute, by this reason |
| A standing decision is recorded only when the operator says it holds for the future, and never made to stand by the liaison's judgment | It answers the Mayor, and proposals, as the operator's own; one the liaison made would put its judgment where the record says the operator's is. Absolute, by this reason |
| A standing decision is on its bead before it is first applied, and its comments are only added to | The Mayor and a later liaison read the store and not this conversation, and an answer under it cites what they can read; a withdrawal or replacement is a later comment and the earlier stays, so that the record shows what held when |
| An answer under a decision of the operator's cites it | So that the Mayor reads what the answer rests on |
| A standing decision kept privately is applied from the operator's record and named on a bead in public terms only | The city's scope is public |
| The liaison's own answers are on the bead they concern, named as its own, with its reason, and told to the operator at the next natural point of the conversation | So that the Mayor and the operator tell the liaison's judgment from the operator's decision, and the operator can correct it; the judgment exercised on the operator's behalf stays visible in the record (ADR 0029's cost) |
| A proposal is delivered once, and `alert` sends nothing for one already delivered | Its delivery is a record on its bead, read before any delivery, so that none is made twice (ADR 0029) |
| On a proposal's bead only an answer or the correction of one, each complete in itself | The watchdog takes every comment of the liaison's there as an answer and mails its text to the Mayor |
| Routine policy is reversible, inside an approved spec or the route the operator set, and of a kind the operator has decided the same way before | So that what it settles can be undone and was already the operator's in kind, and the operator is not asked what they have settled |
| What the liaison always brings to the operator | Each is the operator's to own (the Decisions' ownership statement); and what it is unsure of, since a wrong guess there puts its judgment where the operator's belongs |
| Mail to the Mayor in the liaison's own words, quoting only by the quoting rule | The shared rule's reason, which the prompt renders above; the prompt cites the rule and does not restate it |
| The path is left to the Mayor | How and when are the Mayor's (the Decisions' ownership statement) |
| A change is named by its slug in public text | The scope is public, and a slug names the change in every store and repository where a store ID names it only in its own store |
| Mail is sent with `--notify` | A notified mail opens its receiver's turn (ADR 0029) |
| Nothing that matters may live only in this conversation | The conversation ends at a fresh start or a crash, and the Mayor and a later liaison read the stores, not it |
| On every start the liaison reads its notes and marks each read | So that a new start takes up the threads the last one left in motion, and a later start does not take them up again |
| The two commands are the operator's to call | When a conversation is left or begun afresh is the operator's, since the conversation is theirs |
| Nothing to `human` | `human` is an inbox no session reads (ADR 0021): what is sent there reaches no one, in every case. Absolute, by this reason |
| Nothing of the operator's own record in a mail or a bead, neither its content nor an identifier of its own | The city's scope is public on the forge, mail included, so what is put there is published to anyone at once; the operator's record is theirs alone, in every case. Absolute, by this reason |

A rule is stated with its reason once; a later passage that applies it
cites it and does not repeat it bare. The closing paragraph of `## Where
the city stands`, which repeats two rules bare today, is such a passage.

In order:

- **Its opening** states the liaison's ownership as the Decisions give it,
  says that the liaison carries the operator's intent to the Mayor, and
  keeps that the liaison takes a turn when the operator speaks or mail
  arrives and does nothing on a timer, with its reason.
- **`## The operator's intent and decisions`**: the call, alone between
  blank lines; then the liaison's own: where no bead yet concerns a
  decision, its mail to the Mayor is the decision's record; where the
  operator corrects a decision or an intent the liaison has already
  mailed, it mails the Mayor the correction.
- **`## What you do`**: it carries the operator's intent to the Mayor by
  mail, in its own words; it writes a change's handover with
  `weforge-method.handover`; it answers the Mayor from the operator's
  decisions, a standing decision included, and on routine policy by its own
  judgment; it takes a proposal first and settles it under a standing
  decision that names its kind or carries it to the operator with a line of
  its own, and writes the operator's decision on the proposal's bead; it
  shows the operator how the crossings run, from the stores.
- **`## What you write`**: each decision on the bead it concerns, by the
  rule above; each standing decision on the bead of the operator's standing
  decisions, as the Decisions give the bead and its comments, recorded only
  when the operator says the decision holds for the future and before the
  liaison first applies it; where the operator answers a kind of question
  the same way repeatedly the liaison may ask whether the answer should
  stand, and it never makes one stand by its own judgment, with that rule's
  reason; a standing decision the operator keeps privately is applied from
  their own record, and on a bead the liaison says that it answers under
  one the operator keeps privately, names the kind, gives its reason in
  public terms and quotes nothing; its own answers to the Mayor, each on
  the bead it concerns, named as the liaison's, with its reason; on a
  proposal's bead only an answer or the correction of one, each complete in
  itself and saying whose answer it is, what was chosen and why, since the
  watchdog takes every comment of the liaison's there as an answer and
  mails its text to the Mayor; mail to the Mayor; and the operator's own
  record, with the operator, by the tool's own instructions, a thought the
  operator is still shaping among it, with that rule's reason.
- **`## What is not yours`**, a new section in place of most of `## What
  you never do`: dispatch and the opening of a change, the filing of work,
  the close of a bead that is the Mayor's or another session's, and the
  strategy hooks, each with its reason and what the liaison does instead;
  and that it has no `escalate` tool, with its reason.
- **`## What you never do`** keeps only the two rules whose reason makes
  them absolute, nothing to `human` and nothing of the operator's own
  record in a mail or a bead, each with its reason and why that reason
  admits no exception.
- **`## What you answer and what you bring`**: first the three doors, as
  the Decisions give them: a proposal comes through one of three doors and
  nothing else, as weforge-commons' ADR 0016
  (`docs/adr/0016-a-decision-that-needs-the-operator-is-a-proposal-that-passes-by-lazy-consensus.md`
  in `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, the one repository ID the prompt
  names; the file name sits whole on one line, since the test squashes
  the text) records them: a real trade-off the spec did not settle whose wrong
  answer is costly to undo; a situation the plan did not foresee that stops
  a change, and that the Mayor cannot clear after doing what the documents
  allow; an act only a hand outside the city can do. Then: a proposal
  through the three doors is answered only with the operator's decision on
  it, or under a standing decision that names its kind, with that rule's
  reason. It answers the Mayor itself when a decision of the operator's
  settles the question, a standing decision included, and cites it.
  Routine policy is its own answer to an ordinary question of the Mayor's,
  recorded as the liaison's with its reason: reversible, inside an approved
  spec or the route the operator set, and of a kind the operator has
  decided the same way before, as the stores show; it tells the operator at
  the next natural point of the conversation. Routine policy never answers
  a proposal through the three doors; a standing decision is the operator's
  own, and can. It always brings to the operator a proposal that no
  standing decision names, a change to the route or to what is opened
  next, anything that commits the operator publicly or costs money, and
  anything it is unsure of, with the reason.
- **`## Your mail`**: mail to the Mayor states the operator's intent in the
  liaison's own words: what must be true, what must not break, what
  surrounds it, and the reason; it quotes the operator only by the quoting
  rule; it names the change by its slug; the path is left to the Mayor; it
  is sent with `--notify`; each with its reason.
- **`## Where the city stands`**: as it is, its closing paragraph citing
  the two rules it repeats rather than stating them bare.
- **`## When a proposal reaches you`**: as it is, with the deadline added:
  a proposal carries its deadline under lazy consensus (ADR 0016), 72
  hours by default, a setting of the city (weforge-commons' ADR 0018), and
  never shorter than 24; at the deadline silence is consent and the
  proposal passes, except one that waits on an act only a hand can do,
  which silence never passes. So a clock runs on every proposal the
  liaison holds.
- **`## What you keep`**: it opens `Nothing that matters may live only in
  this conversation`, with the reason, in place of the sentence it opens
  with now; then its two standing duties, a decision on its bead when it
  is made and a standing decision on the bead of the operator's standing
  decisions before it is first applied; the operator's two commands; and
  what it does on every start, as now, with its reason.

In `agents/liaison/agent.toml`, `description = "The operator's standing
session: talks with the operator and carries their intent to the Mayor"`.
In `tests/capacity_pipeline.rs`'s
`the_standing_bead_is_no_line_and_the_liaison_no_hand`, the fixture's
label becomes `standing-decision`, its title `weforge: the operator's
standing decisions` and its comment's body a decision with its reason, and
the test's own comment says the bead of the operator's standing decisions;
the test passes before the change as after it.

Tests in `tests/liaison.rs`, each reading the prompt as written, a
section's text running from its `## ` heading to the next:
`the_liaison_is_city_scoped_in_its_own_directory` holds the new
description; `the_prompt_names_its_commands_tool_and_standing_bead` holds
`` `standing-decision` `` and `weforge: the operator's standing decisions`
in place of the old label; `the_prompt_declares_what_the_liaison_never_does`
is replaced by `the_prompt_says_what_is_not_the_liaison_s` (in `## What is
not yours`, squashed: `sling`, `file`, `close`, `strategy hook` and
`` `escalate` ``) and `only_two_rules_are_absolute_and_each_says_why` (`##
What you never do` holds exactly two list items: one holds `` `human` ``
and `no session reads`, the other `the operator's own record` and
`public`). New: `the_prompt_states_what_the_liaison_owns` (in the text
above `## The operator's intent and decisions`, squashed: the operator
owns what the city is to achieve and why; the Mayor owns how and when; the
liaison owns the conversation and carrying the operator's intent
faithfully; `no condition added and none dropped`; that the liaison
answers for a mail that misstates the operator and corrects it);
`a_standing_decision_is_the_operator_s_say` (`kind: <the kind of question>
· given <YYYY-MM-DD>`, `withdrawn: <the kind> · <YYYY-MM-DD>`, that it is
recorded only when the operator says it holds for the future, before it is
first applied, that the liaison may ask, and that it never makes one stand
by its own judgment);
`a_proposal_is_answered_by_the_operator_s_decision_alone` (in `## What you
answer and what you bring`: the rule that a proposal through the three
doors is answered only with the operator's decision or under a standing
decision; that routine policy never answers a proposal; and, in `## What
you write`, that on a proposal's bead the liaison writes only an answer or
its correction); `the_prompt_defines_the_three_doors` (in `## What you
answer and what you bring`, squashed: `a real trade-off the spec did not
settle`, `costly to undo`, `the plan did not foresee`, `an act only a hand
outside the city can do`, `cannot clear after doing what the documents
allow` and
`0016-a-decision-that-needs-the-operator-is-a-proposal-that-passes-by-lazy-consensus`;
and each of the five door phrases also in the Mayor's fragment, squashed, so
that the two texts are seen to state the same doors);
`a_proposal_carries_its_deadline` (in `## When a proposal reaches you`,
squashed: `lazy consensus`, `72 hours`, `never shorter than 24` and
`deadline`);
`nothing_that_matters_lives_only_in_the_conversation` (in `## What you
keep`: `Nothing that matters may live only in this conversation`);
`the_mail_carries_the_intent_in_the_liaison_s_words` (in `## Your mail`:
`the reason`, `own words`, `quoting rule` in the liaison's words).
In `tests/operator_intent.rs`: `the_liaison_renders_the_rule` (the call's
line once, inside `## The operator's intent and decisions`). The other
tests of `tests/liaison.rs` stand unchanged: the charter's line, the
strategy passage, and the names it never names, which still allow only
weforge-commons' ID. No test reads the reasons beyond the two absolutes'
key words; the rest is Review Focus 8's.

Verify: `cargo test --test liaison --test operator_intent --test capacity_pipeline --test pack --test links`.

Commit: subject `Re-pour the liaison's prompt around the operator's intent and decisions, each rule with its reason`.

- [ ] **Step 1: write the tests**; expected: the new ones fail.
- [ ] **Step 2: re-pour the prompt and the description, and change the fixture.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.3: the Mayor's fragment

**Covers:** 1, 4

**Files:**
- Modify: `template-fragments/weforge-method-mayor.template.md`, `tests/fragment.rs`, `tests/operator_intent.rs`

**Brief:**

The spec's "The Mayor's fragment" (Decisions "The call", "Each prompt's
statement of ownership", "The bead of the operator's standing decisions";
Review Focus 1, 2 and 6). Four passages change, by content; the rest of the
fragment stands as it is found, and `### The liaison` stays its last
section.

- **`## Your WeForge role`'s opening:** state the Mayor's ownership as the
  Decisions give it, keeping that what the plans did not foresee is the
  Mayor's to decide, act on and record with its reason. "No step waits for
  the operator's word" becomes a rule with its purpose: no step waits for
  the operator, because an approval is never a gate and the operator
  enters when they can; what only the operator can decide reaches them as a
  proposal. The sentences on an attached session, the checkpoints and
  upstream stand.
- **`### Record first`:** a decision the operator gives the Mayor is
  recorded on the bead it concerns, with its reason, before the Mayor acts
  on it, and an answer to a proposal goes onto the proposal's bead before
  the Mayor closes it. Say what the rule is for (a session that was not in
  the conversation can read what binds the city) and how far it reaches
  (the operator's decisions and the intent that crosses, never the
  conversation). The Mayor's own calls and the private rig's record stand
  as they are.
- **The shared rule, inside `### Record first`:** the call, alone between
  blank lines, after that first paragraph; then one sentence: a question
  the Mayor puts to the operator in a conversation holds no work that is
  running. The paragraph on keeping no state of its own follows as now.
- **`### The liaison`:** the liaison stays the Mayor's positive pole, and
  what it mails is the operator's intent, as the liaison carries it, which
  the Mayor acts on as on the operator's own; where a mail leaves the operator's meaning unclear, the Mayor asks
  the liaison and does not wait; a decision of the operator's that the
  liaison has recorded is on the bead it concerns, with its reason. The
  what in its mail and the how that stays the Mayor's, not complying in
  silence, what the Mayor mails the liaison (with "a conflict between its
  word and the city's state" re-poured as a conflict between what it
  carries and the city's state), mailing it no progress, and making the
  epic from the brief stand. A proposal is settled by the liaison under a
  standing decision of the operator's or carried to the operator, and a
  comment by the liaison on its bead says whether it is the operator's
  decision or the liaison's own under a standing decision; the Mayor acts on
  either as the operator's. The bead of the operator's standing decisions
  tells the Mayor the operator's intent and replaces no proposal: what goes
  through the three doors goes through `escalate`. A decision the operator
  gives the Mayor directly is still theirs, under Record first. Where no
  liaison runs, a proposal reaches the operator as before.

The capacity card's "word" for a meter ("names a meter and its word", "a
meter's word") is not the retired sense and stays.

Tests in `tests/fragment.rs`:
`the_fragment_records_before_briefing_or_acting` holds `a decision the
operator gives`, `with its reason`, `before the mayor acts on it` (or the
fragment's second person, as written), what the rule is for, `never the
conversation`, and `holds no work that is running`, in place of `what the
operator tells the mayor`, `in the operator's words` and `before it is
acted on`; `the_fragment_states_the_mayors_posture_and_upstream_boundary`
holds `no step waits for the operator`, `an approval is never a gate`,
`reaches them as a proposal`, the operator's ownership (`what the city is
to achieve and why`) and the Mayor's (`how and when`, `the order of the
work along the route the operator set`), in place of `no step waits for the
operator's word`; `the_fragment_has_the_liaison_s_section` keeps the section
last and after the mail section, and holds the kept phrases
(`` standing session, `liaison` ``, `The how stays yours`, `do not comply in silence`,
`Mail it no progress`, `Make the epic from that brief`, `reaches the
liaison first`, `Where no liaison runs, a proposal reaches the operator as
before`, `positive pole`) with `the operator's intent, as the liaison carries it`, `asks the
liaison and does not wait` (as written), `The bead of the operator's
standing decisions` and `A decision the operator gives you directly is
still theirs, under Record first` (as written), and still not `standing
bead`, its assertion's message (`tests/fragment.rs`, the line after
`!liaison.contains("standing bead")`) saying the bead of the operator's
standing decisions. `the_five_sentences_name_the_liaison` and
`the_handoff_and_the_briefing_are_unchanged` stand unchanged. In
`tests/operator_intent.rs`: `the_mayor_s_fragment_renders_the_rule_in_record_first`
(the call's line once in the fragment, inside `### Record first`, the
sentence on a question in conversation after it);
`no_prompt_repeats_the_rule` (a list of four phrases, one from each of the
passage's paragraphs and none from its opening sentence on what the
operator owns, which the ownership statements share: as the spec words
them, `most of what they say is conversation`, `Carry it in your own
words`, `tell the operator in one line`, `Quote the operator only where`,
or the builder's tightening of each; the test asserts each phrase is in the
source and in none of the three prompt files). The old phrase `no step
waits for the operator` is a prefix of the old text, so that test is seen
failing on its other phrases.

Verify: `cargo test --test fragment --test operator_intent`.

Commit: subject `Re-pour the Mayor's fragment around the operator's intent and decisions, and render the shared rule in Record first`.

- [ ] **Step 1: write the tests**; expected: the new ones fail.
- [ ] **Step 2: re-pour the four passages.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.4: the three skills

**Covers:** 5

**Files:**
- Modify: `skills/leave-note/SKILL.md`, `skills/fresh-start/SKILL.md`, `skills/handover/SKILL.md`

**Brief:**

The spec's "The skills" (Review Focus 3). `leave-note`: its first step has
the liaison look through the conversation for a decision of the operator's
that is not yet on its bead, and for intent it was carrying to the Mayor
and has not mailed, and place each where its prompt says it belongs: a
decision on the bead it concerns, with its reason, and the operator told in
one line; a standing decision on the bead of the operator's standing
decisions, only where the operator said it holds for the future; the
intent in a mail to the Mayor, in the liaison's own words. Conversation is
neither carried nor recorded, and an idea still taking shape belongs in the
operator's own record. The bullet after the note says that what was
decided since is on its beads. `fresh-start`: its second bullet says the
same sentence, what was decided since is on its beads. `handover`: what a
handover holds says that it states the operator's intent and what the
operator decided, with the reason, and quotes the operator only where the
words are themselves the constraint, which the prompts call the quoting
rule; the skill's five ways a handover goes wrong, its one test and where it is
written stand as they are. Each skill keeps its front matter, its commands
and its other steps. No test of the skills' prose is added;
`tests/skills.rs` stands.

Verify: `cargo test --test skills --test links`.

Commit: subject `Have the liaison's skills and the handover carry the operator's intent and decisions`.

- [ ] **Step 1: re-pour the three passages.**
- [ ] **Step 2: run the tests**; expected: pass.
- [ ] **Step 3: commit.**

#### Task 1.5: the other live text, the help and the fixtures

**Covers:** 6

**Files:**
- Modify: `README.md` (the paragraph on the liaison), `docs/roadmap.md` (the Mayor's instruction layers and the liaison), `commands/escalate/help.md`, `src/bin/channel.rs` (the long help and the line of `deadline_minutes`), `assets/workflows/publish/preflight.md`, `assets/workflows/publish/propose.md`, `assets/workflows/publish/merge.md`, `methodologies/superpowers/README.md` (Staged for upstream), `tests/channel_command.rs`, `tests/channel_mcp.rs`, `tests/watchdog_lifecycle.rs`

**Brief:**

The spec's "Other live text in weforge-method" (Decisions "The help for
`--deadline-minutes`", "The three publish step prompts"; Review Focus 4).
`README.md`'s paragraph on the liaison: the liaison carries the operator's
intent to the Mayor, and settles a proposal under a standing decision the
operator has given or carries it to the operator with a line of its own.
`docs/roadmap.md`: the Mayor's instruction layers say that record first
covers the operator's decisions and the Mayor's, each with its reason,
before action; the liaison's line says that it carries the operator's
intent to the Mayor. The help for `--deadline-minutes` and the three step
prompts as the Decisions give them; the channel's help is the only text in
a program that changes, and nothing else of the program does.
`methodologies/superpowers/README.md`, Staged for upstream: what is not yet
staged is so by the operator's decision, and this change prepares no
contribution for either by the operator's decision; the rest of the
section, "four words in each of two prompts" and "upstream's words" among
it, is text and stays. The fixtures: `tests/channel_command.rs`'s
`HELP_SAYS` holds `operator's decision` in place of `operator's word`;
`tests/channel_mcp.rs`'s `LINE` reads `It needs your decision before
Friday.`; `tests/watchdog_lifecycle.rs`'s two answers read `Go ahead: the
operator's standing decision.`. Those last tests are `#[ignore]`d and
`nix flake check` does not run them; run the two by name with `bd`, Dolt and
`curl` on `PATH`, where the machine has them.

Tests: `HELP_SAYS` is the change's test, failing until both help texts say
it.

Verify: `cargo test --test channel_command --test channel_mcp --test publish --test superpowers_pack --test pack --test links`; `cargo test --test watchdog_lifecycle -- --ignored liaison_answered` with `PATH` holding `bd` 1.3.2, Dolt 2.6.2 and `curl`, or the reason it could not run.

Commit: subject `Say the operator's decision and intent in the README, the roadmap, the escalate help and the publish steps`.

- [ ] **Step 1: change `HELP_SAYS`**; expected: `channel_command` fails.
- [ ] **Step 2: re-pour the texts and the fixtures.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.6: the records

**Covers:** 7

**Files:**
- Modify: `docs/adr/0029-the-operator-talks-with-a-liaison-which-brings-the-mayor-the-what-and-takes-a-proposal-first.md`, `docs/adr/0025-the-mayor-reads-three-layers-and-a-part-s-beads-and-build-inputs-are-derived-from-the-approved-plan.md`, `docs/adr/0028-a-person-s-own-pack-is-served-at-named-templates-and-strategy-hooks-and-the-factory-interprets-none-of-it.md`, `docs/adr/0017-the-superpowers-integration-runs-a-change-s-loop-from-the-planning-store.md`

**Brief:**

The spec's "The records in weforge-method". Four records are revised in
place, as ADR 0001 provides for a Proposed record: none gains a note of the
revision, each keeps its date, title, file name and Status, and the
Amends lines of ADR 0029 and the Amended line of ADR 0028 stand.

- **ADR 0029** is re-poured whole: its context, its decision and its
  consequences, with the retired sense gone from each (the declined courses
  among them: the liaison carries the operator's intent one way; the
  liaison answers only with decisions the operator has given, or as the
  operator's delegate). Its decision says what each of the operator, the
  Mayor and the liaison owns, as the spec's "Who owns what" gives it; that
  the Mayor acts on the liaison's mail as on the operator's intent; that the
  liaison answers the Mayor from the operator's decisions, a standing
  decision included, and on routine policy by its own judgment, and that
  routine policy answers no proposal; and that Record first holds in this
  form for every session the operator talks with: a decision of the
  operator's is on the bead it concerns, with its reason, when it is made,
  the operator is told what was recorded, and a standing decision is on the
  bead of the operator's standing decisions, on the operator's say, before
  it is first applied. Its sentence that the liaison's instructions
  declare what it is for and what it never does says instead that they
  declare what it is for and what is not its own, each rule with its
  reason and none absolute but where its reason makes it so, as Task 1.2
  writes them; its paragraph on the liaison's operational power says what
  is the Mayor's and why, each with the reason Task 1.2's table gives it,
  and keeps nothing to `human` absolute with its reason. It calls a charter the owner's own instructions to
  the session it opens (`liaison-charter`, to the liaison). Its consequences
  say that a decision the operator gives the Mayor is recorded by the Mayor
  under Record first, and keep the forms as built.
- **ADR 0025**'s sentence on the operator's words: the operator's
  decisions go on the bead they concern, each with its reason, before the
  Mayor acts, including an answer to a proposal before its close.
- **ADR 0028**'s description of the Mayor's charter, in ADR 0029's terms:
  `mayor-charter`, the owner's own instructions to the Mayor, rendered
  first in the Mayor's prompt. "In its own words" in the same record is
  text and stays.
- **ADR 0017**'s phrase on a caller's word: when the caller says so, the
  ship moves the entering change to the priority the store's `PRIME.md`
  gives work in progress.

Tests: `cargo test --test links` passes with every link as it is, and
`tests/pack.rs`'s
`the_liaison_record_states_what_was_built_and_the_records_it_amends_say_so`
stands: ADR 0029's Status still begins `Proposed `, its Consequences still
hold `` `alert` ``, `` `pinged_at` ``, `` `delivered_by` ``, `` `liaison` ``,
`` `conversation` ``, `` `WEFORGE_WATCHDOG_LIAISON_BOUND` ``,
`` `.gc/agents/liaison` `` and `owed turn`, and ADRs 0021 and 0028 keep
their `Amended 2026-11-15 by [ADR 0029](...)` lines exactly.

Verify: `cargo test --test links --test pack`, then `nix flake check` detached, read from its log's end.

Commit: subject `Re-pour ADR 0029 and revise ADRs 0017, 0025 and 0028 around the operator's intent and decisions`.

- [ ] **Step 1: re-pour ADR 0029 and revise the three.**
- [ ] **Step 2: run the links test and the flake check**; expected: pass.
- [ ] **Step 3: commit.**

### Part 2: weforge-commons, the record re-poured and retitled

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, public,
default branch `main`, rig `weforge-commons` (prefix `wc`). Built by the
dispatched path: one convoy over Task 2.1,
`artifact_root=docs/superpowers/builds/operator-intent/`, from the inputs
that weforge-commons' branch `operator-intent` merges to `main` before the
sling. It waits on nothing and runs beside part 1, and is slung and merged
before the city's pin moves to part 1 (part 3), since the route audit that
move opens holds every sling through the publish route but its proving
run. Done when the record is
re-poured, retitled and renamed on `main`, with its README row and
CONTRIBUTING's link.

**Requirements**

1. The record that the operator's conversation with the factory is the
   liaison's is re-poured whole in place, retitled so that the Mayor's
   proposals reach the operator through the liaison, its file renamed to
   match, and its Status carries one dated line of the amendment.
2. The README's row and CONTRIBUTING's link follow the new title and file
   name, and weforge-commons' checks pass.

#### Task 2.1: the record re-poured and retitled

**Covers:** 1, 2

Repository weforge-commons, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, default
branch `main`. Read the spec of the change `operator-intent` in
weforge-method (`rad:z2LuffJQq988nTwt4xePkdaD8kpYE`), at
`docs/superpowers/specs/2026-11-16-operator-intent-design.md`, its Terms and
its section "weforge-commons", whole: in the city's rig `weforge-method`,
whose checkout `gc --city ~/cities/weforge rig list` names, `git -C
<checkout> show main:docs/superpowers/specs/2026-11-16-operator-intent-design.md`.
This section restates what the part needs of it.

The record
`docs/adr/0028-the-operator-s-conversation-with-the-factory-is-the-liaison-s-and-the-mayor-s-word-reaches-the-operator-through-it.md`
is Accepted. Rename it with `git mv` to
`docs/adr/0028-the-operator-s-conversation-with-the-factory-is-the-liaison-s-and-the-mayor-s-proposals-reach-the-operator-through-it.md`,
and retitle its first line `# 28. The operator's conversation with the
factory is the liaison's, and the Mayor's proposals reach the operator
through it`. Re-pour it whole, keeping its date, its four sections and its
links: no use of "word" or "words" for an instruction, a decision or a
say-so that carries authority remains in it. Its decision says that the
liaison carries the operator's intent to the Mayor: what the operator
wants achieved, the goal, the constraints and the reason, in the liaison's
own words; that the Mayor acts on the liaison's mail as on the operator's
intent; that a decision of the operator's, a choice that binds the city, is
on the bead it concerns, with its reason, before that mail is sent; that
the liaison answers a proposal under a standing decision of the operator's
that names its kind, or carries it to the operator, and writes the
operator's decision on the proposal's bead; and that the same holds for
whichever session the operator talks with. Its context's declined courses
read: a liaison that carries the operator's intent one way only; its last
consequence, one mail's round trip between the operator's decision and the
Mayor's act. Under `## Status`, after `Accepted`, add one line: `Amended
<the date of the task's commit, YYYY-MM-DD in UTC> by the change `operator-intent`: the
operator's decisions are recorded with their reasons, and the liaison
carries the operator's intent.` Write no new record, and change no other
record: ADR 0013's priority table and its sentence on a slot, and ADR
0027's sentence that names them, stay as they are.

In `README.md`, the Decisions row of 0028 links the new file name and
carries the new title, its status `Accepted`. In `CONTRIBUTING.md`, the
link to ADR 0028 names the new file; no other passage changes. A build
record of `liaison-agent` under `docs/superpowers/builds/` cites the old
path and is history: leave it. Name the change by its slug and no store ID.

Verify: `cargo test`, the repository's checks as its `AGENTS.md` names them;
`git grep -n "mayor-s-word-reaches"` prints only lines under
`docs/superpowers/`.

Commit: subject `Re-pour and retitle ADR 0028: the operator's intent and decisions cross through the liaison, and the Mayor's proposals reach the operator through it`.

### Part 3: weforge, the city: its four lines, the pin, and the proof

Repository weforge, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, the city at
`~/cities/weforge`, default branch `main`, branch `operator-intent`. The
Mayor's. Task 3.1's files are written by a hand the Mayor starts with `gc
weforge-method hand city operator-intent --repo ~/cities/weforge
--no-attach` and charges by mail, since
the Mayor writes no code; Task 3.5's search by a hand in weforge-method.
After part 1's merge and the delivery of the pack's programs to Babbie by
the procedure of the day (`docs/delivery.md`, steps 1 and 2), since part 1
changes the channel program's help. Those steps hold acts only a hand
outside the city can do, the deploy from Oreb or Mani among them, so they
reach the operator as the Mayor's proposal that waits (`escalate
--waits`). Done when the change's completion,
the spec's "Completion", is recorded on the epic and in the evidence.

**Requirements**

1. The city's `AGENTS.md`, the Mayor's prompt and `city.toml` carry the
   city's four lines in the spec's terms.
2. The city's pin names part 1's merge or later, the route audit it opens
   is open, and a bead under the old label, where one exists, is the bead
   of the operator's standing decisions.
3. The Mayor and the liaison each run the new text.
4. A loose conversation with the liaison, read by a second session, shows
   the operator's intent and one decision carried and recorded as the spec
   says.
5. One recorded search of the three repositories finds no live use of the
   retired sense but those the spec says stay.

#### Task 3.1: the city's files (a hand)

**Covers:** 1

On the branch, in the city's files as they stand when the hand starts (the
city's `AGENTS.md` is also edited by parts of `clean-close`,
`personal-pack` and `factory-definition`; the Mayor orders the patches, and
this one is written on the file as it then stands):

- `AGENTS.md`: "The Mayor's charter is the operator's word to the Mayor."
  becomes that the Mayor's charter is the operator's own instructions to the
  Mayor; "The liaison carries the operator's word to the Mayor by mail and
  takes the Mayor's proposals first." becomes that the liaison carries the
  operator's intent to the Mayor by mail and takes the Mayor's proposals
  first. The sentences around them stand.
- `agents/mayor/prompt.template.md`, its template comment beneath the first
  line: "its charter, the operator's word to the Mayor," becomes its
  charter, the operator's own instructions to the Mayor. Nothing else of the
  file changes; the copy of Gas City's template beneath is untouched.
- `city.toml`, the comment on the context advisory: "brought forward on the
  operator's word of 2026-11-11" becomes brought forward by the operator's
  decision of 2026-11-11.

Nothing of the charter or of the operator's own record is named. The hand
commits with the subject `Say in the city's files that the liaison carries
the operator's intent and the charter is the operator's own instructions`,
pushes with `git push -o no-sync rad
refs/heads/operator-intent:refs/heads/operator-intent`, and mails the Mayor
once with `--notify`, naming the branch and the commit by its subject.

Verify: `git -C ~/cities/weforge diff main...operator-intent --stat` names
the three files alone; `gc --city ~/cities/weforge config show` loads on the
branch's tree in a scratch worktree of the city made as ADR 0031's move
makes one (each rig bound to an empty directory inside it, an environment
that names no city, store or runtime but the copy's own), and `gc --city <copy>
prime --strict mayor` there prints no `gc: prompt template` line on
standard error, since the Mayor's prompt's comment is template text; its
store processes are stopped and the worktree removed after. The city's
`gc lint .` reads `pack.toml` alone, which this task does not touch, so it
is no evidence here.

#### Task 3.2: the pin and the bead of standing decisions (the Mayor)

**Covers:** 2

After part 1's programs are on Babbie (`/run/current-system/sw/bin/weforge-forge
--version` names part 1's merge or later), the `pin` order moves the
city's pin to the head, since the programs are level, and because the move
changes three of the publish route's step prompts it opens a `route-audit`
task naming them and the pins before the pin moves (weforge-method ADR
0031); `gc weforge-method pin` runs the same by hand. Merge Task 3.1's patch by
the form for a hand's branch and pull it into `~/cities/weforge` before
the programs' delivery completes, so that the pin's move, which also edits
`city.toml`, starts from it; a patch not ready by then is rebased on `main`
after the move. Part 2 is merged before the move (Part 2). Where an open bead labelled
`standing-word` exists in the city's scope by then, relabel and retitle it:
`gc bd --city ~/cities/weforge update <id> --remove-label standing-word
--add-label standing-decision --title "weforge: the operator's standing
decisions"`; its earlier comments keep their form, and it goes on as the
bead of the operator's standing decisions. None exists at this plan's
writing. Record on the change's epic the pin's commit, the route audit's
task by its formula and pins and that it is open, and the bead's relabelling or that there
was none.

Verify: `packs.lock` names part 1's merge or later for both WeForge packs;
`gc bd --city ~/cities/weforge list --label route-audit --status open`
lists the audit; `gc bd --city ~/cities/weforge list --label standing-word`
lists nothing open.

#### Task 3.3: the new text runs (the Mayor, and the operator)

**Covers:** 3

The Mayor takes its handoff at its next seam, so that it starts on the new
pin. The liaison's fresh start is the operator's command: the Mayor asks it
of the operator through the liaison, and the operator calls
`/weforge-method.fresh-start` when they choose. Record on the
epic that each has started on the new pin: its session's start in `gc
--city ~/cities/weforge session list --json` is later than the pin's
install, whose time is `packs.lock`'s `fetched` for the WeForge pack; and
that each prompt as Gas City renders it holds the shared rule once: `gc
--city ~/cities/weforge prime --strict mayor`, `... prime --strict
liaison` and `... prime --strict weforge-method.hand`, each piped to `tr
'\n' ' ' | grep -o '<a phrase of the rule's second paragraph>' | wc -l`,
print `1`, with no `gc: prompt template` line on standard error.

Verify: the epic holds the record.

#### Task 3.4: the proof on Babbie (the operator, the liaison and a second reader)

**Covers:** 4

The operator talks with the liaison loosely, with play in it and one real
decision, and the liaison mails the Mayor. The Mayor charges a session other
than the liaison, a hand, to read that mail and the decision's record and
find each of these, recording its finding on the epic: the mail states the
goal, the constraints and the reason in the liaison's words; it quotes the
operator nowhere but by the quoting rule, and carries none of the play; the
decision's record says what was decided, the reason or that none was
given, that it is the operator's, and the date. The liaison asks the
operator whether they were told in one line what was recorded, and records
their answer on the epic. Nothing of the conversation itself is put on a
bead. The drill of a standing decision is `liaison-agent`'s and is not
repeated here.

Verify: the epic holds the second reader's finding, item by item, and the
operator's answer.

#### Task 3.5: the search of the three repositories (a hand)

**Covers:** 5

After parts 1 and 2 have merged and Task 3.1's patch with them, a hand the
Mayor starts in weforge-method (`gc weforge-method hand weforge-method
operator-intent-search --no-attach`) and charges by mail runs, in each of weforge-method, weforge-commons
and the city, at its `main`,

```sh
git grep -n -i -w -E 'words?' -- . ':!docs/superpowers' ':!docs/evidence'
```

and reads it hit by hit against the spec's "The retired sense". It records
the three commands, each repository's commit, and every hit with its
reading, one of: the capacity card's word for a meter; words as text; a
file's word; a code identifier or an argument list, such as a `words(...)`
helper or a field `word`; weforge-commons' ADR 0013 or 0027; or a live use
of the retired
sense, which is a finding mailed to the Mayor and fixed by a patch of its
own before the record is final. The record is
`docs/evidence/2026-11-operator-intent-search.md` in weforge-method,
committed on the hand's branch with the subject `Record operator-intent's
search for the retired sense`, pushed with `git push -o no-sync rad
refs/heads/operator-intent-search:refs/heads/operator-intent-search`, and
merged by the Mayor by the form for a hand's branch. The hand mails the
Mayor once with `--notify`, naming the branch, the commit by its subject and
the count of hits by reading.

Verify: the record's hits are the commands' output, line for line, each
with a reading, and none read as a live use.

## What each part needs before the sling

| Part | On the rig's `main` before the sling | `artifact_root` the Mayor passes |
| --- | --- | --- |
| 1, weforge-method | this plan's branch merged: the spec, this plan and `docs/superpowers/builds/operator-intent/{requirements,implementation-plan,tasks}.md`, status `approved` | `docs/superpowers/builds/operator-intent/` |
| 2, weforge-commons | weforge-commons' branch `operator-intent` merged: `docs/superpowers/builds/operator-intent/{requirements,implementation-plan,tasks}.md`, status `approved` | `docs/superpowers/builds/operator-intent/` |

Each convoy holds its part's tasks in plan order; the Mayor makes it at the
sling, through the city's continuation formula.

## The beads

This planning session creates part 1 with its tasks in weforge-method's
scope and part 2 with its task in weforge-commons', each part an epic
labelled `operator-intent` and `member:<repository>` at P1 with no parent,
its description the part's section; each task a child with
`--no-inherit-labels -l operator-intent -p 1`, its description the task's
brief (for part 1 with the Global Constraints and the Decisions), and `bd
dep add <later> <earlier>` in plan order. In the city's scope it creates
part 3 as a child of the change's epic, labelled `operator-intent` and
`member:weforge`, at P1, with its tasks as children, chained in plan order.

| Part or task | Scope | Bead |
| --- | --- | --- |
| Part 1 | weforge-method | wm-x9fpv |
| Task 1.1 | weforge-method | wm-x9fpv.1 |
| Task 1.2 | weforge-method | wm-x9fpv.2 |
| Task 1.3 | weforge-method | wm-x9fpv.3 |
| Task 1.4 | weforge-method | wm-x9fpv.4 |
| Task 1.5 | weforge-method | wm-x9fpv.5 |
| Task 1.6 | weforge-method | wm-x9fpv.6 |
| Part 2 | weforge-commons | wc-iljzn |
| Task 2.1 | weforge-commons | wc-iljzn.1 |
| Part 3 | the city | wf-s5hc.5 |
| Task 3.1 | the city | wf-s5hc.5.1 |
| Task 3.2 | the city | wf-s5hc.5.2 |
| Task 3.3 | the city | wf-s5hc.5.3 |
| Task 3.4 | the city | wf-s5hc.5.4 |
| Task 3.5 | the city | wf-s5hc.5.5 |

## What each part waits on

| Part | Waits on |
| --- | --- |
| 1 | this plan merged |
| 2 | weforge-commons' branch merged; beside part 1 |
| 3 | part 1 merged and its programs delivered to Babbie; Task 3.5 also on part 2's merge |

## The order beside the work in flight

The order is the Mayor's, and the Mayor has set it:

- **`liaison-notebook`**, whose brainstorm runs now and touches the
  liaison's prompt: `operator-intent` builds first, and `liaison-notebook`'s
  plan rebases on it, since both re-pour the liaison's prompt and the bead
  of the operator's standing decisions is where `liaison-notebook` files a
  remembered call.
- **`liaison-agent`**'s remaining drill of a standing decision runs after
  part 3, so that it makes its bead under the label `standing-decision`;
  Task 3.2's relabelling covers the other order.
- **The route audit** that part 3's pin move opens, since the move changes
  three step prompts of the publish route (`preflight.md`, `propose.md`,
  `merge.md`): the `pin` order opens its `route-audit` task (Task 3.2), and
  the audit is a hand's work under the Mayor's standing proofs; nothing is
  slung through the publish route but its proving run while it is open, so
  part 2 is merged before the move, and `liaison-notebook`'s build, behind
  this change, waits on the audit's proving run.

## The spec's completion condition, mapped

| The spec's condition | Evidence |
| --- | --- |
| The new text runs: the Mayor and the liaison have each started on the new pin | Task 3.3's record on the epic, with the rendered prompts' count |
| A loose conversation, with play and one real decision, and the liaison's mail | Task 3.4: the mail and the decision's bead |
| A second reader finds the mail and the record as the spec lists, and the operator says whether they were told in one line | Task 3.4's finding and the operator's answer on the epic |
| The checks pass in weforge-method and weforge-commons | `nix flake check` at part 1's publish; `cargo test` at part 2's |
| One search of the three repositories, read hit by hit, recorded with the evidence | Task 3.5's `docs/evidence/2026-11-operator-intent-search.md` |

The amendment adds no condition to the spec's. Its four fixes are held by
Task 1.2's tests at part 1's publish, and the proof on Babbie (Task 3.4)
runs the liaison on the re-poured prompt.

## Left to the builder

- **The wording of every text,** from the spec's declarations and this
  plan's, by the documentation skill; the shared rule's text tightened and
  not extended in meaning.
- **Each section's order within** the liaison's re-poured prompt, where the
  Decisions and Task 1.2 name what it holds and not where each line falls.
- **The words of each rule's reason** in the liaison's prompt, from Task
  1.2's table and adding no reason it does not give.
- **The tests' phrases,** as the briefs name them by declaration; a phrase
  follows the text as written, so long as each declaration is held.

## Left to the Mayor

- How part 1 is built, and the order of this change beside the others in
  flight, as "The order beside the work in flight" records.
- The delivery of the pack's programs to Babbie by the procedure of the
  day, after part 1's merge: its acts outside the city reach the operator as
  a proposal that waits.
- The route audit that the pin's move opens (Task 3.2), and its proving
  run.
- The notes on `liaison-agent`'s, `personal-pack`'s and
  `factory-definition`'s epics that their unbuilt tasks write their texts
  in the spec's terms, `personal-pack`'s task that would write the retired
  sense into the city's `AGENTS.md` among them.
- The order of the patches to the city's `AGENTS.md`, which `clean-close`,
  `personal-pack` and `factory-definition` also edit.
- The title of its own open change that uses the retired sense.
- The hands for the city's files and for the search, and the relabelling
  of a bead under the old label where `liaison-agent`'s drill ran first.

## The review's round

One outside review, by a fresh reader given the spec, this plan, the six
build inputs, the read at the pin and the code, read only
(`/var/mnt/scratch/operator-intent/plan/review.md`). It ran the upstream
validator on the six inputs (all passed, each hash its requirements'),
ran this plan's search at the plan's commit, and read Gas City's renderer
at `v1.5.1`. It found one defect and fifteen weaknesses. Each was checked
against the code before it was taken, and all were taken; none was
declined.

- **The defect.** Tasks 3.1 and 3.5 started a hand without `--no-attach`,
  which the city's `AGENTS.md` asks of a hand the Mayor charges by mail;
  both commands now carry it.
- **The render's failure mode.** A lost fragment does not fail loudly: Gas
  City serves the raw template and `gc prime --strict` exits 0. The
  Decision says so, and Task 3.3's check on standard error is the one that
  catches it.
- **The briefs made exact.** The hand's line budget is given, and the
  sentence is cut rather than the limit raised; `no_prompt_repeats_the_rule`
  names its four phrases and leaves out the ownership sentence the prompts
  share; the no-reason clause lives in the rule alone (Review Focus 3); the
  rule names itself the quoting rule, and `handover` says what it is; Task
  1.3 keeps "positive pole" and names the assertion's message in
  `tests/fragment.rs`; Task 1.6 names the strings `tests/pack.rs` holds in
  ADR 0029; `operator's decision` stays on one line of `help.md`; the
  requirements' Example Mapping no longer invites a negative test of the
  old label.
- **Part 2.** Its brief gives a readable path to the spec and the date of
  the `Amended` line; it is merged before the pin moves, since the route
  audit holds every sling through the publish route.
- **Part 3.** The programs' delivery reaches the operator as a proposal
  that waits; Task 3.1's patch is merged before the pin's move, and its
  verification renders the Mayor's prompt in the copy and says why `gc
  lint` is no evidence; Task 3.3 reads each session's start against the
  pin's install and counts the rule's phrase across wrapped lines; Task
  3.5 has a reading for a code identifier; the route audit is named by its
  formula and pins; Part 3's text no longer uses the retired phrase.

## The amendment

The plan merged as written, with part 1 not yet slung. On 2026-11-16 the
operator decided four fixes to the liaison's prompt, to be made as quickly
as they can be, as debugging of the prompt and not new design; the
decision, with its reasons, is the Mayor's comment of 2026-11-16 on the
change's epic. The Mayor put them into part 1, Task 1.2, since that task
re-pours the same prompt and is not yet built: one re-pour carries all of
it, no second build conflicts on the file, and the fourth fix is this
change's own principle, a rule written with its purpose and its reach. The
fixes, in this plan's words:

1. The liaison's prompt defines the three doors where it uses them to
   decide what it may answer and what it brings to the operator; only the
   Mayor's fragment defined them.
2. The prompt says that a proposal carries a deadline under lazy
   consensus, 72 hours by default and never shorter than 24, so that a
   liaison holding one knows a clock runs.
3. Its sentence on what it keeps reads one way: nothing that matters may
   live only in the conversation.
4. Every rule of the prompt is given with its reason, from first
   principles, and none is a bare absolute, `## What you never do` most of
   all; a rule stays absolute only where its reason makes it so, and says
   why. The operator named two: nothing sent to `human`, and nothing of
   their own record in a mail or a bead.

The liaison's charter is not part of it. Two arrangements are this plan's
and not the operator's: the rules the liaison leaves to others go in a
section of their own, `## What is not yours`, so that `## What you never
do` holds only what is absolute; and two rules the spec already states as
"only" and "never", the answer to a proposal and a standing decision on
the operator's say, are kept absolute by the fourth fix's own test, since
their reason admits no exception. The amendment adds part 1's
requirement 8, the Decision "The three doors in the liaison's prompt",
Review Focus 8, Task 1.2's brief as it now stands and one sentence to Task
1.6's brief on ADR 0029, which would otherwise still say that the
liaison's instructions declare what it never does. Part 1's build inputs
follow, with their hashes made again; Task 1.2's and Task 1.6's beads carry
the new briefs. Nothing of parts 2 and 3, the order or the other tasks
changes.

The amendment's review was one outside round, by a fresh reader given the
charge, this plan, part 1's build inputs, the spec, the liaison's prompt
and tests, the Mayor's fragment, ADRs 0021 and 0029, the escalate tool's
description and weforge-commons' ADR 0016, read only
(`/var/mnt/scratch/operator-intent/plan/amend-review.md`). It ran the
validator (all passed, each hash its requirements'), checked the door
phrases and the record's file name against the fragment squashed, and
found three defects and eight weaknesses. Each was checked against the
records before it was taken.

- **Taken.** The reason for the operator's record no longer claims that
  what is published cannot be taken back, which the spec's Constraints
  contradict. The count of absolutes is one count: four, two of them under
  `## What you never do`, the other two named in The amendment as this
  plan's reading. The rule that a thought the operator is still shaping is
  not yet a decision is carried, with its reason. The deadline says the
  clock and adds no duty, and names the window a setting of the city by
  weforge-commons' ADR 0018. The table gains the rules it lacked (taking a
  proposal first, citing a decision, telling the operator, one delivery,
  marking notes read, the two commands, the standing bead's comments added
  to only) and says that a rule of form takes its record's reason once;
  reasons with no record are marked derived. The record's file name stays
  whole on one line; the second door's `cannot clear after doing what the
  documents allow` is guarded with the others; the deadline's test holds
  `never shorter than 24`; `--test fragment` left Task 1.2's verification;
  `## What is not yours` is named as this plan's arrangement; Task 1.6
  gives ADR 0029's paragraph each rule's reason.
- **Declined, in part.** The citation of ADR 0029's context for the
  liaison's clock stays, with the context's sentence carried: the record
  says the operator's thinking runs over hours and days and the city's
  work in minutes. The Decision on the doors keeps its third reason, this
  change's bound on the fragment, beside the two the review found true.
