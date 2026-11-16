# The liaison's notebook: implementation plan

Date: 2026-11-16. Status: planned by a hand the Mayor charged on 2026-11-16,
from the approved spec, after three readings of Gas City at the city's pin,
and revised after one outside review. Slug: `liaison-notebook`.
Home: weforge-method, the factory's repository (weforge-commons ADR 0024).
Work on the route.

**Spec:** `docs/superpowers/specs/2026-11-16-liaison-notebook-design.md`
(weforge-method).

> **For agentic workers:** part 1 is a weforge-method rig part, built by the
> dispatched path (`superpowers-build-from-convoy` over one convoy, slung by
> the Mayor) from the build inputs this plan commits under
> `docs/superpowers/builds/liaison-notebook/`. A task's brief is what its
> bead carries, with this plan's Global Constraints and Decisions. Part 2 is
> the Mayor's, with a hand for the city's reading and the operator for the
> liaison's start and the drill. Steps use checkbox (`- [ ]`) syntax.

**Goal:** the liaison keeps a private notebook of its own, as its one
memory, with a skill that says exactly when it reads and writes it and how
what it learns climbs into its instructions; and the city's liaison runs it
on Babbie.

**Architecture:** part 1 adds the skill `weforge-method.notebook`, whose
shell blocks (the notebook's place, a start's reading, the making and the
forgetting) are the commands the liaison runs and the commands the tests
run; re-pours five places of the liaison's prompt and turns the harness's
memory off in the liaison's own agent declaration; gives `leave-note` its
pass and `fresh-start` the notebook; describes the notebook in the README,
the skills' README and the roadmap; and adds one decision record. Part 2
reads Babbie's backup, takes the new pin, starts the liaison on it, and
runs the drill on Babbie, the move of the present notes included.

**Tech Stack:** Gas City 1.5.1+7497, `bd` 1.3.2 and Dolt 2.6.2, pinned in
pentaxis93-nix-config; gascity-packs at `0b0d962`; Gas City's
`text/template` prompts; POSIX `sh` and `git` in the skill's blocks, which
the checks run (`flake.nix` already gives the checks `git`); Rust 1.98.1 in
the pack's crate's tests, with its existing dependencies and no new one;
Nix flakes; Radicle 1.10.3. The skill's blocks are shell beside
weforge-commons' ADR 0014, which puts a program's logic in Rust and lets
shell glue tools together: each block is a sequence of `git` commands that
the liaison runs in its own session as an instruction; git does the work,
and the blocks only order its commands and compare their outputs. A program
of the pack would add a command, its help and its installation for that
(Decisions "Forgetting's steps are commands in the skill").

## The order

The order is the Mayor's, set in its comment on this change's epic of
2026-11-16: `operator-intent` builds first. Its part 1 (the shared rule, the
liaison's prompt, the Mayor's fragment, the skills, in
`docs/superpowers/plans/2026-11-16-operator-intent.md`) builds after the
route audit's proving run now under way in weforge-commons. This change's
part 1 is slung after `operator-intent`'s part 1 merges, and its build
inputs are rebased then if that merge changes what they read. Part 2
follows part 1's merge.

`operator-intent`'s Task 1.2 has since been amended by the operator's
decision, recorded in the Mayor's comment of 2026-11-16T02:04Z on that
change's epic: the liaison's prompt defines the three doors; says that a
proposal carries a deadline under lazy consensus, 72 hours by default and
never under 24; rewords "You keep nothing that matters only in this
conversation" so that it reads one way, that nothing that matters may live
only in the conversation; and gives every rule with its reason, a rule
staying absolute only where its reason makes it so and saying why. This
plan's tasks read the prompt as that amended Task 1.2 leaves it, and write
in its style.

Every task of part 1 is written against the texts as `operator-intent`'s
plan and spec leave them: the liaison's prompt re-poured around the
operator's intent and decisions, with its sections `## The operator's
intent and decisions`, `## What you do`, `## What you write`, `## What you
never do`, `## What you answer and what you bring`, `## Your mail`, `##
Where the city stands`, `## When a proposal reaches you` and `## What you
keep`; the bead of the operator's standing decisions labelled
`standing-decision`; and the quoting rule. Four briefs read a text that
`operator-intent` rewrites:

| Task | The text `operator-intent` rewrites | Its task there |
| --- | --- | --- |
| 1.2 | The liaison's prompt, whole; the description in `agents/liaison/agent.toml`; `tests/liaison.rs` | 1.2 |
| 1.3 | `skills/leave-note/SKILL.md`, its first step and the bullet after the note; `skills/fresh-start/SKILL.md`, its second bullet | 1.4 |
| 1.4 | `README.md`'s paragraph on the liaison; `docs/roadmap.md`'s line on the liaison | 1.5 |
| 1.5 | ADR 0029, re-poured whole, which this change's record stands beside | 1.6 |

Task 1.1 reads no text `operator-intent` rewrites; it uses that change's
terms.

## Global Constraints

Every dispatched task of part 1 carries these in its brief.

- The spec is on weforge-method's `main` at its path once this plan merges.
  A brief that names a passage of it, as "the spec's "The skill"", means
  that passage, read there whole; the brief and the Decisions win where
  they are more exact. The spec's Terms define the notebook, the index, a
  note, the leave-note, a principle, the ladder, the charter, the liaison's
  instructions, a mark, a trigger, the pass, forgetting and the harness's
  memory, and every text this part writes uses them so. The operator's
  intent, a decision, a standing decision and the operator's own record are
  used as `operator-intent` defines them.
- **The build runs on `operator-intent`'s texts.** It runs on `main` as it
  stands at the sling, after `operator-intent`'s part 1 has merged. A brief
  names its change by content and by section, and the task applies it to
  the text it finds; text this change does not name is left as it is
  found. Where `main` holds the liaison's prompt or a skill in a form this
  plan's briefs do not foresee, the task stops and mails the Mayor, since
  the build inputs are then rebased.
- **The anti-goals bind every text.** No text makes a note stand as a
  decision, answer a proposal, or serve as precedent for routine policy; has
  a note override or repeat an instruction; puts text of the notebook in a
  mail, a bead, a patch or any public document; keeps a log of the
  conversation or a note that grows by appending; writes a guess about the
  operator as a fact or one event as a rule; lists forbidden subjects; has
  the liaison edit its own charter, prompt or skills; or sets a timer.
- **Every rule is given with its reason.** Each rule this part writes into
  the liaison's prompt or the skills states why it holds, from first
  principles, and none is a bare absolute; a rule stays absolute only where
  its reason makes it so, and says why, as `operator-intent`'s amended Task
  1.2 writes the prompt.
- **The liaison's prompt names no path, host or tool,** as
  `tests/liaison.rs`'s `the_prompt_names_no_tool_host_person_or_path`
  holds: it names the skill and no place. The skill may name commands, the
  setting and the default place, which are the pack's interface.
- Each text is written with the pack's documentation skill
  (`weforge-method.documentation`), from the spec's declarations and this
  plan's and nothing beyond them. A rule is written with its purpose and its
  reach.
- The tests read files as written: they squash a file's text and assert
  phrases, in `tests/liaison.rs`'s and `tests/skills.rs`'s style, and the
  skill's tests run its shell blocks as written, extracted from the file. A
  test that asserts a re-poured passage is changed in the same task as the
  passage, and a new test is seen failing before its text is written.
- The city's scope is public, mail included: every bead, mail, patch,
  commit message, report and test fixture is public text, names the change
  by its slug, `liaison-notebook`, never by a store ID, and holds nothing of
  any notebook, of the harness's memory folder or of the operator's own
  record. A test's fixture notes are invented for the test.
- A decision about the pack is a record in weforge-method's series in
  `docs/adr/`. This change writes one, Task 1.5's; it is Proposed, and a
  test finds it by its title, so that a renumbering at integration changes
  no test (ADR 0001).
- Commit subjects are one imperative sentence with no prefix, as the
  repository's history shows. No em-dashes in any text.
- weforge-method's `Checks:` line, which publish's preflight runs, is `nix
  flake check`. A task's own verification runs the smaller checks it names,
  with `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`
  where it touches Rust.
- On Babbie `cargo` is the compute-pool client; set
  `CARGO_TARGET_DIR=/var/mnt/scratch/liaison-notebook/target`. A tool call
  ends after ten minutes, so `nix flake check` is started detached
  (`setsid -f nohup nix flake check < /dev/null >
  /var/mnt/scratch/liaison-notebook/<task>-check.log 2>&1`) and read from the
  log's end. One Nix command at a time; `free -m` first, stop below 1 GiB
  available.
- Historical records under `docs/superpowers/` and `docs/evidence/` keep
  their words; only the texts a task names are written.
- A part's blockers form one chain: each task is blocked by the one before
  it alone.

## Review Focus

What the spec implies that no test catches by itself; each line is the
reviewer's of the task that owns it.

1. **No authority.** No text of the skill or the prompt lets a note answer a
   proposal, stand as a decision or settle routine policy; a principle says
   how a proposal or a choice is put to the operator and never how it is
   answered (Tasks 1.1, 1.2).
2. **Nothing public.** No passage has the liaison carry a note's text into a
   mail, a bead or a patch; a proposal that a practice become an
   instruction states it anew in public terms, and where its reason is what
   the liaison knows of the operator, says only that it has served in the
   liaison's work with the operator (Tasks 1.1, 1.2).
3. **Answer first, write in the same turn.** The skill has every trigger
   write in its own turn, after the answer, and none wait for the pass
   (Task 1.1).
4. **The two places stay apart.** What goes where is in the prompt, in the
   liaison's terms; the skill points at it and does not restate it; neither
   repeats `operator-intent`'s shared rule (Tasks 1.1, 1.2).
5. **The marks and the ladder as written.** Something told is written in
   the liaison's words and quoted only by the quoting rule; an inference is
   written as a conclusion with what it rests on, and checked with the
   operator before the liaison acts on it in a way the operator would
   notice (Task 1.1).
6. **The prompt's other passages unchanged.** Beyond its five places the
   prompt reads as `operator-intent` left it, the charter's line and the
   strategy passage among it (Task 1.2).
7. **Forgetting rewrites no history and destroys nothing before it has
   verified.** The block replaces the repository and uses no
   `filter-branch`, `filter-repo`, `rebase`, `reflog expire` or `gc
   --prune`, since such commands leave earlier objects behind for a time;
   and on any failure the notebook is as it was (Task 1.1, whose tests hold
   both).

---

## Gas City at the city's pin

Read and run on 2026-11-16 by this plan's session, on the city's pin, Gas
City 1.5.1+7497, with its source read at `v1.5.1`
(`/var/mnt/scratch/gascity-src/gascity`, `4f698fe2`). The log, with the
commands, the sources and the outputs, is
`/var/mnt/scratch/liaison-notebook/plan/pin-read.md`, the run's files under
`probe/`. The run used a scratch city in the planning session's own scratch
directory, with no supervisor and every `gc` call under `env -i` with its
homes and runtime inside that directory; the running city was read and
nothing of it written.

1. **A pack's agent carries its environment.** A pack's
   `agents/<name>/agent.toml` decodes into Gas City's agent, whose `env` is
   the session process's added environment; a city's `[[patches.agent]]`
   merges its `env` into it key by key. A copy of the pack whose liaison
   declares `[env] CLAUDE_CODE_DISABLE_AUTO_MEMORY = "1"`, imported by a
   scratch city whose patch sets two other keys of the liaison's `env`,
   resolved under `gc config show` to all three. **Settled:** the pack turns
   the harness's memory off in the liaison's own declaration, for every
   city, and the city's patch keeps it (Decisions "The liaison's
   declaration").
2. **The note of the context cycle reaches the liaison's turn.** Before the
   harness compacts, Gas City's `PreCompact` hook runs `gc handoff --auto
   "context cycle"`, which mails the session a note from itself with the
   subject `context cycle` and restarts nothing; the `UserPromptSubmit`
   hook's `mail check --inject` puts it into the next prompt. The city's
   liaison carries both hooks; the Mayor has had six such mails since
   2026-11-13. **Settled:** the liaison knows a compaction by a mail from
   itself titled `context cycle` in its turn, and its prompt and the skill
   name it so.
3. **The liaison's working directory survives its restarts.** No code path
   of Gas City at `v1.5.1` removes a session's working directory, and the
   city's directories under `.gc/agents/` have lasted since 2026-11-03
   across every session of theirs. The session's environment names the
   directory as `GC_DIR`, and the city's `.gitignore` ignores `.gc/`.
   **Settled:** the line that a notebook exists is the file
   `$GC_DIR/.liaison-notebook` (Decisions "The line that a notebook
   exists").

Beside them: the liaison's process has `GC_CITY_PATH`, `GC_DIR`,
`GC_ALIAS`, `HOME` and `XDG_STATE_HOME` set, and Babbie's nightly backup
archives the user's home with no exclusion under `.local/state` but
`home-manager`; Task 2.1 reads it again.

## Decisions this plan makes

Within the spec and its "Left to the planner and the builder", settled here
so that every brief can carry them.

- **The skill** is `skills/notebook/SKILL.md`, its front matter `name:
  notebook` and a description that says when the liaison uses it: at every
  start and after a compaction, when the conversation reaches a note's
  subject or before a handover, a choice put to the operator or an answer by
  its own judgment, in the turn a trigger happens, and when the operator
  asks what the notebook holds or to correct or forget something. Gas City
  gives it the name `weforge-method.notebook`. Its first paragraph after the
  title has the session read `$GC_ALIAS` and, where it is not `liaison`,
  say that the skill is the liaison's and do nothing else; that paragraph
  comes before the skill's first shell block.
- **The notebook's place** is the setting `WEFORGE_LIAISON_NOTEBOOK`, in the
  liaison's environment, and otherwise the default in the user's state
  directory, `${XDG_STATE_HOME:-$HOME/.local/state}`, which is
  `$HOME/.local/state` on a host with no XDG settings. The skill's section
  `## Where the notebook is` holds it as one shell block of one line, the
  line every other block of the skill begins with:

  ```sh
  notebook="${WEFORGE_LIAISON_NOTEBOOK:-${XDG_STATE_HOME:-$HOME/.local/state}/weforge-method/$(basename "$GC_CITY_PATH")/liaison-notebook}"
  ```

  The city's name is the last part of `$GC_CITY_PATH`, as the spec gives it.
- **The line that a notebook exists** is the file
  `$GC_DIR/.liaison-notebook`, holding one line, the notebook's place. The
  making writes it, and the start's block writes it again where it finds a
  notebook it can read that names this city and the file missing, so that a
  later loss of the notebook's directory is never taken for a first start.
- **The index** is `index.md` at the notebook's root. It opens with front
  matter whose line `city: <$GC_CITY_PATH>` names the city by its path.
  Beneath it: the lines of the note on contradicting the operator, every
  principle and practice in a line each with a link to its note, and the
  map of the layout and of the notes. At most 150 lines, front matter
  included. Every rewrite of the index keeps its front matter and its
  `city:` line, since a start reads a notebook without it as another's; the
  skill's commit step checks the line before it commits the index.
- **The starting layout** is the index and three directories, `operator/`,
  `together/` and `craft/`, made with the first note in each; a note's file
  is `<directory>/<subject in kebab case>.md`. The liaison may change the
  layout and writes it into the index's map.
- **A start's reading** is a shell block in the skill's section `## At a
  start` that prints `read`, `first` or `other`: `read` when the place is a
  directory that is a git repository's own top level (`git -C "$notebook"
  rev-parse --show-prefix` prints an empty line, which holds where the place
  is reached through a symbolic link, as a comparison of paths would not),
  git can read its log, and its `index.md` holds the line `city:
  $GC_CITY_PATH`, in which case it also writes `$GC_DIR/.liaison-notebook`
  where that is missing; `first` when nothing is at the place and
  `$GC_DIR/.liaison-notebook` does not exist; and `other` in every other
  case. The skill says what the liaison does with each, as
  the spec's "What the notebook is" gives it: on `read` it reads the index
  whole; on `first` it makes the notebook and tells the operator when the
  conversation begins that it has begun an empty one; on `other` it changes
  nothing, tells the operator when the conversation begins what it found,
  and works without the notebook until the operator says what to do.
- **The making** is a shell block in the skill's section `## Making the
  notebook`: it makes the directory, a repository in it with the branch
  `main` and its own committer, `user.name = liaison` and `user.email =
  liaison@localhost` in the repository's config, so that a commit needs no
  identity of the host's; writes `index.md` with the city's line and the
  starting layout's map; commits it with the message `begin: a notebook for
  <$GC_CITY_PATH>`; and writes `$GC_DIR/.liaison-notebook`.
- **A note's opening** is front matter:

  ```markdown
  ---
  kind: operator | together | craft
  written: YYYY-MM-DD
  confirmed: YYYY-MM-DD
  rung: observation | lesson | practice
  rests on: [an observation](../craft/an-observation.md), ...
  ---
  ```

  `rung` is in a note of the liaison's craft and in a principle, which is a
  note of `together` on the rung `practice`; `rests on` is in a lesson.
  Each thing a note states about the operator ends with its mark and date:
  `(told YYYY-MM-DD)`, `(observed YYYY-MM-DD, YYYY-MM-DD)` with the
  occasions' dates, or `(inferred YYYY-MM-DD, from <what it rests on>)`.
  Notes link to the notes they relate to by relative Markdown links.
- **A commit's message** is `<trigger>: <one line of what the note now
  holds>`. The trigger is one of `call`, `correction`, `acceptance`,
  `disclosure`, `pattern`, `craft` and `repair`; or `pass` for what
  `leave-note`'s pass writes; `consolidation`; `begin` for the making;
  `asked` for a write the operator asks for outside the triggers, such as a
  note corrected at their request or notes taken from another place; and
  `forgetting`, alone, for the one commit a forgetting leaves. A lesson or
  practice drawn at a trigger is committed under that trigger. A count by
  trigger, as the pass's measure and the two reads after completion take
  it, reads the lines of `triggers.log` and then the log, since after a
  forgetting the log holds only the commits since it.
- **Forgetting's steps are commands in the skill**, not a command of the
  pack: the spec's four steps are one procedure the liaison runs rarely and
  in its own session, and a command would need its help, its tests and its
  installation for one block of `git` (Tech Stack). The skill's section
  `## Forgetting` says step 1 in prose (the liaison removes the matter from
  every note and from the index) and gives steps 2 to 4 as one shell block
  that the liaison runs with the phrases the operator named as its
  arguments, each in single quotes, an apostrophe within one written `'\''`:

  ```sh
  sh -s -- '<a phrase the operator named>' ... <<'FORGET'
  <the block's body>
  FORGET
  ```

  The body begins with the place's line and `set -eu`, and runs in five
  moves, in this order, so that nothing is destroyed before the new repository has
  verified and on any failure the notebook is as it was:
  1. **It checks the files first.** Where any file of the notebook outside
     `.git` holds a phrase, ignoring case (`grep -r -i -I -F -e "$phrase"
     --exclude-dir=.git`), it says which phrase and file and exits non-zero,
     having changed nothing: step 1 is not done.
  2. **It writes the dates and triggers** into a copy of `triggers.log`: for
     every commit of the log oldest first, a line `<YYYY-MM-DDTHH:MM:SSZ>
     <trigger>` from `TZ=UTC git log --reverse
     --date=format-local:%Y-%m-%dT%H:%M:%SZ --format='%ad %s'`, the author
     date converted to UTC and the first word of the subject, after the lines
     an earlier forgetting left.
  3. **It makes the new repository beside the old,** a git directory in a
     temporary directory next to the notebook, with the notebook as its work
     tree and the making's config; puts the copy in place of `triggers.log`,
     keeping the earlier file aside; and commits every file once with the
     message `forgetting`.
  4. **It confirms on the new repository** that `git rev-list --all --count`
     is `1`, that the objects it holds (`git cat-file --batch-all-objects
     --batch-check`) are exactly those its commit reaches (`git rev-list
     --objects --all`), and that no object's content holds a phrase,
     ignoring case (`git cat-file --batch-all-objects --batch`).
  5. **Only then it swaps,** removing the notebook's `.git` and moving the new
     git directory into its place as `.git`, with no setting left that names
     the temporary directory, and confirms once more that the repository
     holds one commit.

  On a failure before the swap it removes the temporary directory, puts
  the earlier `triggers.log` back (or removes the copy where there was
  none), leaving the notebook's files, `triggers.log` and `.git` as they
  were, prints the check that failed and exits non-zero; on success it
  prints what it confirmed. No command that rewrites history is used.
- **The sizes** are first values: the index at most 150 lines, and
  consolidation when the notebook passes fifty notes.
- **The liaison's declaration.** `agents/liaison/agent.toml` gains, after
  its last line, a table `[env]` with the one key
  `CLAUDE_CODE_DISABLE_AUTO_MEMORY = "1"`. Its `description`, which
  `operator-intent` rewrites, is left as that change leaves it: the two
  additions touch different keys, so neither changes the other's.
- **The prompt names the signal of a compaction** as a mail from the liaison
  itself titled `context cycle`, which is Gas City's name and neither a
  path, a host nor a tool; after a compaction the liaison reads the skill
  and the index again and makes the pass over what its context still holds.
- **The record** is `docs/adr/0032-the-liaison-keeps-a-notebook-of-its-own-private-and-without-authority-and-its-instructions-change-only-with-the-operator-s-consent.md`,
  number 0032 at this plan's writing and renumbered at integration if
  another change takes it first, with the title `# 32. The liaison keeps a
  notebook of its own, private and without authority, and its instructions
  change only with the operator's consent`. It names the skill's name and
  the setting's name, which it makes public interface under ADR 0002 and
  the rules of ADR 0028, as ADR 0028 names its templates; it names the
  mechanism by which the harness's memory is off for the liaison, and no
  harness's variable.

## Parts, in order

### Part 1: weforge-method, the notebook's skill and the texts that start it

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public,
default branch `main`, rig `weforge-method` (prefix `wm`). Built by the
dispatched path: one convoy over Tasks 1.1 to 1.5 in that order,
`superpowers-build-from-convoy`, `nix flake check` at publish's preflight,
publish merging through the forge, the Mayor slinging and touching nothing
until the merge. `artifact_root=docs/superpowers/builds/liaison-notebook/`.
Slung after this plan's merge and after `operator-intent`'s part 1 merges
(The order). It changes no program path (`src/pin.rs`'s `PROGRAM_PATHS`), so
no delivery of programs precedes the city's pin. The part is done when the
skill, the prompt and the declaration, the two skills, the three documents,
the tests and the record are on `main`.

**Requirements**

1. The pack holds the skill `weforge-method.notebook`, the liaison's alone,
   which holds the reading and writing triggers, the two rules on content,
   the three marks, the four rungs, the rules that keep a notebook true, the
   notebook's place, a start's reading, the making and the steps of
   forgetting, and whose shell blocks do what the spec says when run.
2. The liaison's prompt changes in its five places, names the skill, holds
   its three standing duties and its start's order, and still names no
   path, host or tool; the liaison's declaration turns the harness's memory
   off.
3. `leave-note` holds the pass after its first step and before the
   leave-note is written, and `fresh-start` says that a fresh start with no
   leave-note begins from the stores, the operator's own record and the
   notebook.
4. The README, the skills' README and the roadmap describe the notebook,
   its skill and its setting where they describe the liaison.
5. The record decides the notebook, its place among the liaison's records,
   the ladder and the operator's consent, beside ADR 0029, and amends
   nothing.

#### Task 1.1: the notebook's skill

**Covers:** 1

**Files:**
- Create: `skills/notebook/SKILL.md`, `tests/notebook.rs`

**Brief:**

The spec's "What the notebook is", "What the notebook is not", "What binds
its content", "The ladder", "Principles", "Against agreeing too easily" and
"The skill", whole (Decisions "The skill", "The notebook's place", "The line
that a notebook exists", "The index", "The starting layout", "A start's
reading", "The making", "A note's opening", "A commit's message",
"Forgetting's steps are commands in the skill", "The sizes"; Review Focus 1
to 3, 5 and 7). The skill is written for the liaison in the second person,
and says how the notebook is kept; what goes where is the prompt's, and the
skill points at it ("your prompt says what goes where") and does not
restate it. It names `operator-intent`'s terms and does not restate its
shared rule. Its sections, in this order:

- **The title and the guard**, as the Decisions give the guard.
- **What the notebook is for and what it is not:** the liaison's working
  relationship with the operator and its craft; no authority (a note never
  stands as the operator's decision, never answers a proposal, is no
  precedent for routine policy, which reads its precedent from the stores;
  a principle may say how a proposal or a choice is put, never how one is
  answered); it overrides no instruction and repeats none, the charter
  first, and where the liaison thinks an instruction wrong it follows it,
  tells the operator and proposes the change; nothing of it goes public,
  and a proposal that a practice become an instruction states it anew in
  public terms; it copies nothing, and points at a bead or the operator's
  own record.
- **`## Where the notebook is`:** the place's block; that the notebook is a
  git repository with no remote, outside every checkout, so that no push,
  patch or publication carries it; that it survives a restart because it is
  on disk and the host's loss only where the host is backed up; and the line
  that a notebook exists.
- **`## At a start`:** the start's block and what the liaison does on each
  of `read`, `first` and `other`; then the index, read whole, before the
  leave-note.
- **`## Making the notebook`:** the making's block.
- **`## When you read`:** at every start; after a compaction, known by a mail
  from yourself titled `context cycle` in your turn, the skill and the index
  again and the pass over what the context still holds; a note when the
  conversation reaches its subject, and before writing a handover, putting a
  proposal or a choice to the operator, and answering the Mayor by your own
  judgment, where what you read is your own craft and the answer's
  substance rests on the stores.
- **`## When you write`:** in the turn a trigger happens, after your answer,
  so that a write never delays one and an end nobody called loses nothing;
  a write is the note and its commit, in one step; the spec's table of seven
  triggers, each with its commit's name; a lesson or practice when you draw
  one; and what is never written (the conversation's history, what a bead
  says, what is only in motion, anything about the city's machinery). A
  failed commit, for a lock or any other reason, is told to the operator and
  tried again at the next write. Why the pass cannot stand in for a trigger,
  and that the count of commits named `pass`, over `triggers.log` and the
  log, shows what the triggers miss.
- **`## What a note holds`:** one note per subject, in one file; its opening
  as the Decisions give it; a note says what holds now, rewritten whole and
  never appended to, in the present tense, for a reader who knows nothing of
  its earlier text, never arguing with that text or naming the error it
  corrects, and the same for a line of the index; dates absolute, in UTC;
  the two rules on content (no secret or credential; about the operator
  only what you would say to them directly) and no subject off limits; the
  three marks with what each holds and when each is confirmed; an inference
  written as a conclusion, and checked with the operator before you act on
  it in a way they would notice, after which it is told or removed.
- **`## The index`:** as the Decisions give it, its size, and that every
  rewrite keeps its front matter and its `city:` line, which the commit step
  checks.
- **`## The ladder`:** the four rungs, each with what it is and how a note
  gets there; that you write the first three freely and a practice changes
  how you work from your next turn; when a practice becomes an instruction
  and where it goes (what every liaison should do to the pack, by a handover
  with `weforge-method.handover` and a mail to the Mayor that the change is
  ready, on the operator's consent; what holds between this operator and
  their liaison to the charter, drafted for the operator, who adopts or
  changes it); that you never edit your own charter, prompt or skills; that
  the practice's note is removed once you start with the instruction; and
  that notes move down as well as up.
- **`## Principles`:** a call about how you work together enters as a
  practice, in one statement, with its reason and date, and you tell the
  operator in one line what you noted; you follow it in every case it
  covers, and where you think a case an exception you say so and do not
  depart quietly; if they agree the principle is rewritten with its date. A
  call about the city's work is a decision and goes to the stores.
- **`## Against agreeing too easily`:** the standing note on contradicting
  the operator, its lines in the index; what went well and badly both
  recorded; a preference recorded as manner and never as a reason to agree
  on substance; and before a proposal or a choice, the operator's leanings
  read as something to test, asking where a leaning would mislead in this
  case and saying so where it would.
- **`## Consolidation`:** when the index passes its size or the notebook
  fifty notes, and at `leave-note`'s pass; what it does, as the spec's
  rules give it, the cold reading of each note rewritten since the last
  included; and that where it cannot bring the index under its size you say
  so to the operator, since practices are due to become instructions or the
  size is wrong.
- **`## Showing and correcting`:** asked what the notebook holds, show the
  notes whole and no summary; a correction rewrites the note, committed
  `asked`, and the earlier text stays in the history.
- **`## Forgetting`:** step 1 in prose, then how to quote the phrases, then
  the block, as the Decisions give it; then what you tell the operator: that it is done, and what it
  does not reach, the host's backups until they are pruned and the
  harness's transcript of the conversation in which the matter was said;
  and that a forgetting costs the earlier history, so that a rewrite made
  before it can no longer be undone.

Tests in `tests/notebook.rs`, which reads `skills/notebook/SKILL.md` as
written. A helper extracts a section's shell blocks (from its `## `
heading to the next, each fenced block opened by a line ```` ```sh ````),
and the forgetting's body between the line ending `<<'FORGET'` and the line
`FORGET`. Every run is `sh` with an environment cleared but for `PATH` and
the variables the case sets, `HOME` and `XDG_STATE_HOME` inside a temporary
directory, `GIT_CONFIG_NOSYSTEM=1`, and fixed `GIT_AUTHOR_DATE` and
`GIT_COMMITTER_DATE` per commit.

- `the_skill_is_the_liaison_s_alone`: the front matter names `notebook`
  and has a description; `GC_ALIAS` occurs before the first ```` ```sh ````
  line, and `liaison` between them.
- `the_skill_holds_its_triggers_rules_marks_and_rungs` (squashed,
  lowercased): each commit name in backticks, `` `call` ``,
  `` `correction` ``, `` `acceptance` ``, `` `disclosure` ``,
  `` `pattern` ``, `` `craft` ``, `` `repair` ``, `` `pass` ``,
  `` `consolidation` ``, `` `asked` ``, `` `forgetting` ``; `context cycle`;
  `a handover`; `no secret or credential`; `would say to them directly`;
  `told`, `observed`, `inferred`; `observation`, `lesson`, `practice`,
  `instruction`; `150 lines`; `fifty notes`; `never answers a proposal`;
  `in the turn`; `after a compaction` and `not again for each write` (the
  skill is read at a start and after a compaction, and is in context for
  each write); and the forgetting's two limits, `backups` and `transcript`.
  Phrases follow the text as written, so long as each declaration is held.
- `the_place_is_the_setting_or_the_default`: the section's one block,
  followed by `printf '%s\n' "$notebook"`, prints the setting where
  `WEFORGE_LIAISON_NOTEBOOK` is set; `$XDG_STATE_HOME/weforge-method/weforge/liaison-notebook`
  where it is unset and `GC_CITY_PATH` ends in `/weforge`; and
  `$HOME/.local/state/weforge-method/weforge/liaison-notebook` where
  `XDG_STATE_HOME` is unset too.
- `a_start_finds_one_of_three_things`: the start's block prints `first` for
  nothing at the place and no line; `read` for a notebook made by the
  making's block, and for the same notebook reached through a symbolic link
  to its directory; and `other` for each of: nothing at the place with the
  line; a notebook whose index names another city's path; a plain directory;
  a directory inside another repository.
- `a_read_start_writes_the_missing_line`: a notebook made by the making's
  block, `$GC_DIR/.liaison-notebook` removed; the start's block prints
  `read` and the file holds the place again.
- `the_making_leaves_one_commit_an_index_and_the_line`: after the making's
  block, the repository has one commit, whose subject begins `begin: `;
  `index.md`'s front matter holds `city: <GC_CITY_PATH>`;
  `$GC_DIR/.liaison-notebook` holds the place; and the start's block then
  prints `read`.
- `forgetting_leaves_one_commit_and_no_trace_of_the_phrases`: a notebook
  made by the making's block, then three commits at fixed dates, one of them
  with a non-UTC offset (`+0200`), `call: ...` writing a note that holds two
  invented phrases, one with an apostrophe and one with regular-expression
  characters, `repair: ...` rewriting it, and `disclosure: ...` writing
  another note; step 1 done by the test, rewriting the note without the
  phrases; the block run with both, each quoted as the skill says. Then:
  exit 0; `git rev-list --all --count` is `1`; the objects git holds are
  those reachable from the one commit; no file outside `.git` and no object
  holds either phrase, in any case; no directory but the notebook's own is
  left beside it; `triggers.log` holds the four lines of `begin`, `call`,
  `repair` and `disclosure` with their dates in UTC, the `+0200` commit's
  converted, in that order; and the extracted body names none of
  `filter-branch`, `filter-repo`, `rebase`, `reflog`, `git gc` and
  `--prune` (Review Focus 7).
- `a_second_forgetting_keeps_the_first_s_lines`: after that forgetting, one
  more commit and a second forgetting of another phrase; `triggers.log`
  holds the first four lines unchanged, then `forgetting` and the new
  commit's line.
- `forgetting_fails_while_the_phrases_remain`: the same notebook without
  step 1; the block exits non-zero and names the check that failed; the
  notebook's `.git` still holds its four commits, `triggers.log` is not
  written, and no directory is left beside the notebook.

Verify: `cargo test --test notebook --test skills --test links`.

Commit: subject `Give the liaison a notebook of its own, and a skill that says when to read and write it`.

- [ ] **Step 1: write the tests**; expected: they fail, the skill missing.
- [ ] **Step 2: write the skill.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.2: the liaison's prompt and its declaration

**Covers:** 2

**Files:**
- Modify: `agents/liaison/prompt.template.md`, `agents/liaison/agent.toml`, `tests/liaison.rs`

**Brief:**

The spec's "What goes where" and "The liaison's prompt" (Decisions "The
liaison's declaration", "The prompt names the signal of a compaction";
Review Focus 1, 2, 4 and 6). This brief reads the prompt as
`operator-intent` re-pours it (The order). Five places change, by content,
and the rest of the prompt stands as it is found:

- **`## What you keep`** is re-poured, keeping the amended sentence that
  nothing that matters may live only in the conversation, with its reason.
  You keep one thing of your own, the notebook, which holds your working relationship with the operator and
  your craft. Then what goes where, as a table in your own terms, by the
  subject of what you learned: a decision of the operator's that binds the
  city, standing or not, on its bead or the bead of the operator's standing
  decisions, as the passages above say; a thought the operator is still
  shaping in their own record; how that record is arranged or used, in its
  own instructions, written there with the operator, since other sessions
  use it and none can read the notebook; how you and the operator work
  together, what you know of the operator that bears on the work, and what
  you have learned of your own job, in the notebook; a fact about the city's
  machinery to the Mayor by mail, so that it lands where every session can
  use it; what is in motion in the conversation in the leave-note. Then:
  the notebook carries no authority, and nothing of it goes into a mail, a
  bead or a patch. Then the three standing duties: a decision is on its bead
  when it is made; a standing decision is on the bead of the operator's
  standing decisions before it is first applied; and what you learn is in
  the notebook in the turn you learn it, since an end nobody called gives no
  warning. The operator's two commands stay.
- **Its start**, in the same section: on every start you read the
  notebook's index by `weforge-method.notebook`, then your unread mail from
  yourself, the newest note first; take up what the note points at, mark
  each note read, and wait for the operator. When a mail from yourself
  titled `context cycle` arrives in your turn, your context has been
  compacted: read the skill and the index again. Where you began an empty
  notebook, or found anything at the notebook's place but a notebook you
  can read, you tell the operator when the conversation begins.
- **`## Your mail`** gains: a mail that tells the Mayor a fact about the
  city's machinery says in its first line that it is your own observation
  and carries no intent of the operator's, since the Mayor acts on your mail
  as on the operator's intent; where the fact goes from there is the
  Mayor's.
- **`## What you never do`** gains one line, with its reason in the
  section's amended style: you never change your own charter, your prompt or
  a skill, because a session that rewrites its own rules without review can
  drift by steps that each look reasonable; you propose the change to the
  operator, and it is made by a change to this repository or by their
  adoption into the charter.
- **`## What you do`** gains one line: you learn, by the notebook's skill,
  `weforge-method.notebook`, so that each liaison begins from what earlier
  liaisons learned.

In `agents/liaison/agent.toml`, after its last line, the table `[env]` with
`CLAUDE_CODE_DISABLE_AUTO_MEMORY = "1"` alone; the description is left as
it is found.

Tests in `tests/liaison.rs`: `the_liaison_is_city_scoped_in_its_own_directory`
holds the description as it is found on `main` and, in place of nothing,
that `env` is a table of exactly one key, `CLAUDE_CODE_DISABLE_AUTO_MEMORY`,
with the value `"1"`; its check that the agent has no `prompt_mode`, `args`
or `patch` stands. `the_prompt_names_its_commands_tool_and_standing_bead`
gains `weforge-method.notebook` and `` `context cycle` ``. New:
`the_liaison_keeps_one_notebook_of_its_own` (in `## What you keep`,
squashed: `the notebook`, `no authority`, `the leave-note`, `by mail`,
`own record`, and the three duties as written, `on its bead when it is
made`, `before it is first applied`, `in the turn you learn it`);
`the_start_reads_the_index_before_the_note` (in `## What you keep`,
`notebook's index` occurs before `mail from yourself`, and the section holds
`context cycle` and `when the conversation begins`);
`a_fact_about_the_machinery_is_the_liaison_s_own_observation` (in `## Your
mail`: `your own observation`, `no intent of the operator's`);
`the_liaison_changes_none_of_its_own_instructions` (in `## What you never
do`: `charter`, `prompt`, `a skill`, `without review`, `propose`). Phrases follow the text as
written, so long as each declaration is held. The other tests of
`tests/liaison.rs` stand unchanged: the charter's line, the strategy
passage, what the liaison never does, and the names it never names.

Verify: `cargo test --test liaison --test pack --test links`.

Commit: subject `Have the liaison keep its notebook, read it at every start, and turn its harness's memory off`.

- [ ] **Step 1: write the tests**; expected: the new ones fail.
- [ ] **Step 2: re-pour the five places and add the table.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.3: `leave-note` and `fresh-start`

**Covers:** 3

**Files:**
- Modify: `skills/leave-note/SKILL.md`, `skills/fresh-start/SKILL.md`, `tests/skills.rs`

**Brief:**

The spec's "The other texts", its first two bullets (Review Focus 3). This
brief reads the two skills as `operator-intent` re-pours them (The order).
`leave-note`: "Do three things" becomes four, and a step is added after the
first, `## 2. Write into the notebook what a trigger missed` or the like:
the pass looks over the same conversation as the first step, for what
belongs in the notebook and a trigger should have written in its turn and
did not, writes each as the notebook's skill says, committed `pass`, and
then consolidates by the skill. The first step looks for what belongs to
the city and the pass for what belongs in the notebook, and each says so
in a clause. Where the start found anything but a notebook it can read, so
that the liaison works without one, the pass and the consolidation are
skipped and the step says so, since the liaison changes nothing at the
place until the operator says what to do. The note's sentence that nothing
of the operator's own record goes into it extends to the notebook: nothing
of the operator's own record and nothing of the notebook, since the note is
a mail in the city's public scope. The later steps are renumbered, and the
closing bullet's "two standing duties" becomes three. `fresh-start`: its first bullet says that a
fresh start with no leave-note begins from the stores, the operator's own
record and the notebook; "the two standing duties" becomes three. Each skill
keeps its front matter, its guard, its commands and its other text.

Tests in `tests/skills.rs`: new `leave_note_makes_the_pass_after_its_first_step`
(read by lines: the line beginning `## 1.` comes before a line beginning
`## 2.` that holds `notebook`, which comes before the line holding `gc mail
send liaison`; squashed, the skill holds `` `pass` ``, `consolidat` and
`nothing of the notebook`); new
`fresh_start_begins_from_the_notebook_too` (squashed: `the operator's own
record and the notebook`, as written). The existing tests stand unchanged,
`both_commands_are_the_liaison_s_alone` and
`leave_note_writes_a_mail_to_itself_and_restarts_nothing` among them.

Verify: `cargo test --test skills --test links`.

Commit: subject `Have leave-note make the notebook's pass, and a fresh start begin from the notebook`.

- [ ] **Step 1: write the tests**; expected: the new ones fail.
- [ ] **Step 2: write the two passages.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.4: the README, the skills' README and the roadmap

**Covers:** 4

**Files:**
- Modify: `README.md` (the liaison's passage), `skills/README.md`, `docs/roadmap.md` (the liaison's line), `tests/pack.rs`

**Brief:**

The spec's "What the notebook is", "The settings" and "The other texts",
its third bullet. This brief reads `README.md`'s paragraph on the liaison
and the roadmap's line as `operator-intent` re-pours them (The order).
`README.md`, after the paragraph on the operator's two commands: the
liaison keeps a notebook of its own, a git repository of markdown notes on
the city's host with no remote, outside every checkout, holding its working
relationship with the operator and its craft, and carrying no authority;
`weforge-method.notebook` says when it reads and writes it; its place is
`WEFORGE_LIAISON_NOTEBOOK` in the liaison's environment, set by a patch of
the agent as the channel's ping is, and otherwise
`${XDG_STATE_HOME:-$HOME/.local/state}/weforge-method/<the city's
name>/liaison-notebook`; the pack turns the harness's memory off for the
liaison in its declaration (`CLAUDE_CODE_DISABLE_AUTO_MEMORY`), so that the
notebook is its one memory; a host with no backup loses the notebook with
the host. `skills/README.md`: a row `` `weforge-method.notebook` `` | found
by its description | The liaison's: its own notebook, when to read and
write it, and how what it learns climbs into its instructions; and the
skill in `## Install`'s list. `docs/roadmap.md`, the liaison's line: its
skill `weforge-method.notebook` keeps its notebook, its one memory.

Tests in `tests/pack.rs`: `the_readme_describes_the_liaison_and_its_switch`
gains `weforge-method.notebook` and `WEFORGE_LIAISON_NOTEBOOK`.

Verify: `cargo test --test pack --test links`.

Commit: subject `Describe the liaison's notebook, its skill and its setting in the README and the roadmap`.

- [ ] **Step 1: extend the test**; expected: it fails.
- [ ] **Step 2: write the three passages.**
- [ ] **Step 3: run the tests, clippy and fmt**; expected: pass, clean.
- [ ] **Step 4: commit.**

#### Task 1.5: the record

**Covers:** 5

**Files:**
- Create: the record named in the Decisions
- Modify: `tests/pack.rs`

**Brief:**

The spec's "The record", with "What this change rests on", "Approaches" and
"Constraints" for its context (Decisions "The record"). In Nygard's form,
Status `Proposed`, dated the day of the commit. Its context states what
liaison-agent's design declined, a knowledge base of the liaison's own
beside the stores and the operator's own record, which would have become a
second record of the city's work, and why the notebook is not that: it
holds none of the city's work; that the liaison and the Mayor wrote into
one harness memory folder; and the courses declined, two memories and the
harness's memory pointed at the notebook, with their reasons. Its decision:
the liaison keeps a notebook of its own, private and without authority; it
is the liaison's one memory, and the harness's own memory is turned off
for it by the pack; what the liaison learns climbs the ladder; the
liaison's instructions change only with the operator's consent, the
pack's texts by a change to this repository and the charter by the
operator's adoption; the skill's name and the setting's name are public
interface under ADR 0002 and the rules of ADR 0028. It stands beside ADR
0029, links it, and amends nothing: no record gains an `Amended` line. Its
consequences name the skill, the prompt's five places, `leave-note`'s pass,
the declaration, and the backup a host needs for the notebook to survive
the host's loss.

Tests in `tests/pack.rs`: new `the_notebook_record_stands_beside_the_liaison_s`
(found by its title through `record_section`: Status begins `Proposed `;
the whole record holds `weforge-method.notebook`, `WEFORGE_LIAISON_NOTEBOOK`
and a link to ADR 0029's file, and holds neither `CLAUDE_CODE` nor
`Amends`). `the_liaison_record_states_what_was_built_and_the_records_it_amends_say_so`
stands unchanged.

Verify: `cargo test --test pack --test links`, then `nix flake check`
detached, read from its log's end.

Commit: subject `Record that the liaison keeps a notebook of its own, and changes its instructions only with the operator's consent`.

- [ ] **Step 1: write the test**; expected: it fails.
- [ ] **Step 2: write the record.**
- [ ] **Step 3: run the tests and the flake check**; expected: pass.
- [ ] **Step 4: commit.**

### Part 2: weforge, the city: its reading, the pin, and the drill

Repository weforge, `rad:zBHqhkM1cFioJbwsVithywp6wLVx`, the city at
`~/cities/weforge`, default branch `main`. The Mayor's. After part 1's
merge. Task 2.1 is a hand's, which the Mayor starts with `gc weforge-method
hand city liaison-notebook --repo ~/cities/weforge --no-attach` and charges
by mail, since the Mayor writes no code; Tasks 2.3 and 2.4 are the
operator's and the liaison's, the Mayor asking them of the operator through
the liaison. The part writes no file of the city unless Task 2.1's reading
finds the default place uncovered. Done when the change's completion, the
spec's "Completion", is recorded on the epic.

**Requirements**

1. A reading of Babbie's backup shows the notebook's place covered, and the
   liaison's environment in the city is what that reading calls for.
2. The city's pin names part 1's merge or later, and the route audit its
   move opens is open.
3. The liaison runs on the new pin with its harness's memory off and has
   made its notebook.
4. The drill: the liaison has taken its notes from the folder it shared
   with the Mayor; a principle is carried across a fresh start; a drill note
   is forgotten.
5. The completion is recorded on the epic, and the two reads after it are
   filed.

#### Task 2.1: the backup and the liaison's environment (a hand)

**Covers:** 1

The hand reads Babbie's nightly backup as it stands: the unit
`borgbackup-job-state.service`, the paths its script archives, and its
exclude and pattern files, by `systemctl cat` and the files it names,
reading no secret and printing none (the passphrase command, the key and
the repository's address are named by their variables only). It reads
whether the default place,
`/var/home/pentaxis93/.local/state/weforge-method/weforge/liaison-notebook`,
is inside an archived path and outside every exclusion. At this plan's
reading it is: the job archives `/var/home/pentaxis93` and excludes, under
`.local/state`, only `home-manager`. It records on the change's epic the
unit, the archived paths, the exclusions that bear on the place, and the
reading.

Where the place is covered, the city sets nothing: the harness's memory is
off by the pack's declaration (part 1), and the place is the default. Where
it is not, the hand writes on the city's branch `liaison-notebook` a patch
of `weforge-method.liaison` that sets `WEFORGE_LIAISON_NOTEBOOK` in its
`env`, beside `WEFORGE_CHANNEL_ESCALATION_PING`, to a place inside an
archived path and outside every exclusion, and outside every checkout;
commits it with the subject `Set the liaison's notebook where Babbie's
backup reaches it`, pushes with `git push -o no-sync rad
refs/heads/liaison-notebook:refs/heads/liaison-notebook`, and the Mayor
merges it by the form for a hand's branch before Task 2.2. The hand mails
the Mayor once with `--notify`, naming the reading and the branch where it
wrote one.

Verify: the epic holds the reading; where a patch was written, `gc --city
~/cities/weforge config show --json` on the merged tree resolves the
liaison's `env` to `WEFORGE_LIAISON_NOTEBOOK` and the ping beside it.

#### Task 2.2: the pin (the Mayor)

**Covers:** 2

Part 1 changes no program path, so once the programs installed on Babbie
are level with `main` the `pin` order moves the city's pin to the head
(weforge-method ADR 0031); `operator-intent`'s programs, which its part 3
delivers, must be installed first. Since part 1 changes files under
`agents/`, one of the pin's route directories, the move opens a
`route-audit` task naming the changed paths and the pins, which is the
Mayor's under its standing proofs. Record on the change's epic the pin's
commit, and the route audit's task by its formula and pins and that it is
open.

Verify: `packs.lock` names part 1's merge or later for both WeForge packs;
`gc bd --city ~/cities/weforge list --label route-audit --status open`
lists the audit.

#### Task 2.3: the liaison on the new pin (the operator and the liaison)

**Covers:** 3

Before the fresh start, a hand the Mayor charges lists the files of the
harness's memory folder that the liaison shared with the Mayor,
`/var/home/pentaxis93/.claude/projects/-var-home-pentaxis93-cities-weforge/memory`,
with their modification times, reading none, into a file of its own scratch
directory that is never mailed or posted; it records on the epic only the
count and the time. The Mayor asks the operator, through the liaison, for a
fresh start on the new pin, and the operator calls
`/weforge-method.fresh-start` when they choose. The new liaison finds nothing at its place and no line, makes its
notebook, and tells the operator when the conversation begins that it has
begun an empty notebook. The liaison records on the epic, in public terms:
that its session started after the pin's install (its start in `gc --city
~/cities/weforge session list --json` later than `packs.lock`'s `fetched`
for the WeForge pack); that `gc --city ~/cities/weforge prime --strict
liaison` holds `weforge-method.notebook`, with no `gc: prompt template` line
on standard error; that its process's environment holds
`CLAUDE_CODE_DISABLE_AUTO_MEMORY=1`, read by name, which is the evidence
that the harness loads no index of its memory into the liaison's context;
that the notebook's log holds one commit named `begin`; and that
`$GC_DIR/.liaison-notebook` names the place. The record is made before Task
2.4 begins, since its first item adds a commit.

Verify: the epic holds the record.

#### Task 2.4: the drill (the operator, the liaison, the Mayor and a second reader)

**Covers:** 4

1. **The present notes.** The operator asks the liaison, on its first start
   with the notebook, to take its notes from the folder it shared with the
   Mayor, and names it (Task 2.3 gives its place). The liaison reads the folder
   once and takes into the notebook what is its own: the notes it wrote,
   and what the Mayor noted about working with the operator that the
   liaison needs too; it commits them `asked` and changes nothing in the
   folder. The folder's file names are short descriptions of their content,
   so no mail or bead names them: the liaison mails the Mayor which notes it
   took and which of them were only its own by their line numbers in the
   folder's index, `MEMORY.md`, as it stood at a time the mail gives, and
   the counts. The Mayor removes from its folder the notes that were only
   the liaison's, and its index's lines for them; the folder stays the
   Mayor's. After the drill the hand lists the folder again in its scratch
   directory and compares the two listings; the Mayor says which of the
   files changed between them it wrote; and the hand records on the epic
   only the counts before and after, the count changed, and that each
   changed file is one the Mayor removed or wrote.
2. **A principle across a start.** The operator and the liaison make a call
   about how they work. The liaison notes it, committed `call`, and tells
   the operator in one line. The operator calls
   `/weforge-method.fresh-start`, and in a later exchange the new liaison
   applies the principle without being told. The liaison records on the
   epic the times of the call and of its application, and the operator's
   confirmation that it was applied untold, in public terms and nothing of
   the principle's content.
3. **A forgetting.** The operator tells the liaison something for the drill,
   invented and of no consequence, so that its phrases may be public, which
   the liaison notes under its trigger; the operator then asks it to forget
   that note and names its phrases. The liaison runs the skill's forgetting
   with those phrases, tells the operator that it is done and what the
   forgetting did not reach, and mails the Mayor the drill's phrases. A
   second session, the hand, then reads the notebook's repository without
   reading its notes: `git rev-list --all --count` prints `1`; the objects
   `git cat-file --batch-all-objects --batch-check` lists are those `git
   rev-list --objects --all` reaches; a case-insensitive search of the
   files and of every object's content for the drill's phrases finds
   nothing;
   and `triggers.log` holds a line for every commit before the forgetting.
   The hand records each finding on the epic, and the operator's
   confirmation that the liaison said what the forgetting did not reach.

Verify: the epic holds each finding, item by item.

#### Task 2.5: the completion, and the two reads after it (the Mayor)

**Covers:** 5

The Mayor records on the epic, against the spec's "Completion", each
condition with its evidence: Tasks 2.1, 2.3 and 2.4's records; `nix flake
check` at part 1's publish; the record in weforge-method's series. It then
files two beads in the city's scope, each labelled `liaison-notebook`, at
P2, with no parent so that the epic can close: `weforge: liaison-notebook's
first read`, deferred three days from the completion (`--defer +3d`), and
`weforge: liaison-notebook's follow-up`, deferred two weeks (`--defer
+2w`), each describing its read as the spec's "Completion" gives it. When
each is due, the Mayor mails the liaison, which reports to the operator in
the conversation from the notebook's log and records on the bead the counts
by trigger and the count of commits named `pass`, each over `triggers.log`
and the log, the index's length, and the
operator's answers in public terms; a change to the skill that the report
calls for reaches the operator as a proposal of a change.

Verify: the epic holds the record; `gc bd --city ~/cities/weforge list
--label liaison-notebook --status deferred` lists the two reads.

## What each part needs before the sling

| Part | On the rig's `main` before the sling | `artifact_root` the Mayor passes |
| --- | --- | --- |
| 1, weforge-method | this plan's branch merged: the spec, this plan and `docs/superpowers/builds/liaison-notebook/{requirements,implementation-plan,tasks}.md`, status `approved`; and `operator-intent`'s part 1 merged | `docs/superpowers/builds/liaison-notebook/` |

The convoy holds the part's tasks in plan order; the Mayor makes it at the
sling, through the city's continuation formula.

## The beads

This planning session creates part 1 with its tasks in weforge-method's
scope, the part an epic labelled `liaison-notebook` and
`member:weforge-method` at P1 with no parent, its description the part's
section; each task a child with `--no-inherit-labels -l liaison-notebook
-p 1`, its description the task's brief with the Global Constraints and the
Decisions, and `bd dep add <later> <earlier>` in plan order. In the city's
scope it creates part 2 as a child of the change's epic, labelled
`liaison-notebook` and `member:weforge`, at P1, with its tasks as children,
chained in plan order.

| Part or task | Scope | Bead |
| --- | --- | --- |
| Part 1 | weforge-method | wm-ql0tk |
| Task 1.1 | weforge-method | wm-ql0tk.1 |
| Task 1.2 | weforge-method | wm-ql0tk.2 |
| Task 1.3 | weforge-method | wm-ql0tk.3 |
| Task 1.4 | weforge-method | wm-ql0tk.4 |
| Task 1.5 | weforge-method | wm-ql0tk.5 |
| Part 2 | the city | wf-hik5.5 |
| Task 2.1 | the city | wf-hik5.5.1 |
| Task 2.2 | the city | wf-hik5.5.2 |
| Task 2.3 | the city | wf-hik5.5.3 |
| Task 2.4 | the city | wf-hik5.5.4 |
| Task 2.5 | the city | wf-hik5.5.5 |

## What each part waits on

| Part | Waits on |
| --- | --- |
| 1 | this plan merged; `operator-intent`'s part 1 merged |
| 2 | part 1 merged; `operator-intent`'s programs on Babbie, for the pin |

## The spec's completion condition, mapped

| The spec's condition | Evidence |
| --- | --- |
| The notebook exists at a place read as covered by Babbie's backup | Tasks 2.1 and 2.3's records on the epic |
| The liaison has taken its notes from the folder; the Mayor's index is not in its context; it writes nothing to that folder | Task 2.3's record of its process environment; Task 2.3's listing and Task 2.4, item 1, the second |
| A principle carried across a start | Task 2.4, item 2 |
| A forgetting: one commit, nothing found, the dates and triggers kept, the limits said | Task 2.4, item 3 |
| The checks pass and the record is in its series | `nix flake check` at part 1's publish; Task 1.5's record on `main` |
| The first read at three days and the follow-up at two weeks | Task 2.5's two beads |

## Left to the builder

- **The wording of every text,** from the spec's declarations and this
  plan's, by the documentation skill.
- **The shell blocks' bodies,** within the Decisions: what each prints and
  checks is fixed, and how it is written is the builder's, in POSIX `sh`.
- **The tests' phrases,** as the briefs name them by declaration; a phrase
  follows the text as written, so long as each declaration is held.

## Left to the Mayor

- How part 1 is built, and its order beside `operator-intent`, as The order
  records.
- The hands for the city's reading and the drill's listings and second
  reading, each started with `--no-attach`.
- The removal from its own folder of the notes the liaison names as only
  its own.
- The note on `factory-definition`'s epic, or on the epic of the change that
  writes the account contract's entries, that the notebook's default place
  is listed there and that an uninstall never removes a notebook without
  saying so.
- The route audit that the pin's move opens (Task 2.2).

## The review's round

One outside review, by a fresh reader given the spec, this plan, the three
build inputs, the readings at the pin, `operator-intent`'s plan and spec
and the code, read only (`/var/mnt/scratch/liaison-notebook/plan/review.md`).
It ran the upstream validator on the three inputs (all passed, each hash
its requirements'), read this plan against `src/derive.rs`, checked the
three readings against Gas City's source at `v1.5.1` and the probe, and
checked the pin's claims against `src/pin.rs`. It found three defects and
thirteen weaknesses. Each was checked against the code before it was taken;
fourteen were taken whole and two in part.

- **The defects.** Forgetting removed the history before it checked that
  step 1 was done, and a failure after the removal left no repository: the
  block now checks the files first, builds and verifies the new repository
  beside the old, and swaps only then, and its failure test holds the old
  history intact. The drill named the harness memory folder's files, whose
  names describe their content, in mail and on the epic: they are now named
  by line number in the folder's index, and the epic holds counts. The
  folder's first listing sat in a task after the one it had to precede: it
  is now Task 2.3's, and Task 2.3's record is made before the drill's first
  commit.
- **The blocks made exact.** A start's reading tests the top level by
  `rev-parse --show-prefix`, which holds through a symbolic link, with a
  test; the log's dates are converted to UTC by `TZ=UTC` and
  `format-local`, with a non-UTC commit in the test; a `read` start writes a
  missing line, with a test; the phrases are quoted as the skill says and
  matched with `grep -F -e`, with an apostrophe and regular-expression
  characters in the test; a second forgetting keeps the first's lines, with
  a test; and the forgetting's test holds Review Focus 7.
- **The texts made exact.** `leave-note` keeps the notebook out of its note
  and skips the pass where the liaison works without a notebook; a count by
  trigger reads `triggers.log` and the log; every rewrite of the index keeps
  its `city:` line; the heading test is read by lines; the skill's test
  holds that it is read after a compaction and not for each write; the
  shell blocks are named beside weforge-commons' ADR 0014 in the Tech Stack;
  and the forgetting's arguments are called phrases.
- **Taken in part.** The review asked for a clause in `handover` that keeps
  the notebook out of a handover; the spec does not list `handover` among
  the texts this change edits, and the skill and the prompt each already
  say that nothing of the notebook goes into a mail, a bead or a patch, so
  `handover` is left as `operator-intent` leaves it. The review asked for a
  search of the liaison's transcript for the memory folder's index, as
  evidence that it is not in the liaison's context; the harness's memory is
  loaded into the session's instructions, which its transcript does not
  record, so the evidence is the liaison's process environment, read by
  name, as Task 2.3 has it.

The Mayor's mail of 2026-11-16T02:06Z, after the plan's first commit, joined
four fixes to the liaison's prompt to `operator-intent`'s Task 1.2 (The
order); this plan's Task 1.2 and its Global Constraints were written to
them in the same round.
