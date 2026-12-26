# Crossing Topology Implementation Plan

> 2026-12-23: `tests/what_and_how.rs`, `render-check.sh` and both
> `wording-check.sh` are gone. One test in `tests/hand.rs` renders the six
> prompts and checks the passages.

Date: 2026-12-17. Slug: `crossing-topology`. Home: weforge-method.
Status: planned from the approved design and reviewed across model families.
The outside review below records the findings and their resolution.

**Spec:** `docs/superpowers/specs/2026-12-17-crossing-topology-design.md`.

> **For agentic workers:** Read Global Constraints and Decisions before taking
> a task. The Mayor derives Part 1 and slings its convoy through the city's
> build continuation. Each task carries the brief below its heading and builds
> on its predecessor's commit. The deploy phase belongs to the Mayor.

**Goal:** Give every session that renders the Sovereignty Boundary the three
approved crossing relationships, and remove the procedure those relationships
subsume.

**Architecture:** Three shared fragments follow each caller's own crossings
section. The liaison's prompt and notebook lose the general guidance carried
by those fragments. Source tests hold the shared layout and its pointers.
Strict renders show the whole text that sessions receive.

**Tech Stack:** Gas City templates and `gc prime --strict`, the existing Rust
integration tests and `regex`, the pack's shell rendering helpers, Nix,
and Radicle. The repository keeps its current dependencies. Shell work here
connects existing commands, as weforge-commons ADR 0014
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`,
`docs/adr/0014-weforge-writes-its-programs-in-rust.md`) allows.

## The order

1. Merge this plan. The Mayor prepares the one rig part through
   `gc weforge-method derive` and uses its one convoy.
2. Start the build only after `crossing-discipline`'s build has merged
   **and delivered**. Confirm its merged revision, the pin at that revision
   or a descendant, the liaison and Mayor started on its text, and its
   live render check passed. The two builds edit the same callers and tests.
   Their deliveries also share the city's pin and restart the same sessions.
   If a predecessor hand still waits for a seam, identify it in both deploy
   records. Check its actual start and pin against both changes when it
   crosses over. A predecessor hand awaiting its seam does not gate the
   build once the stated delivery checkpoint holds.
3. Before the sling, the Mayor takes the baseline described in Deploy 1.
   After the patch is proposed, the Mayor controls delivery through the
   deploy phase. Keep the two changes' pin moves and restart evidence
   distinct.

At planning, `crossing-discipline`'s build was open. The baseline for this
plan is its [approved plan](2026-12-14-crossing-discipline.md), especially
Decisions 3, 4, 9 to 11 and 13 to 14. Task 1.1 reconciles that baseline with
the actual merged build. This plan records the additions around the
predecessor's text. Its seven wording blocks come from its own approved spec.

## Global Constraints

- Use the three files in the spec's “The wording” byte for byte, with
  `<approval-date>` set to `2026-12-17` as approved. Preserve the seven
  `crossing-discipline` blocks and the hand's charge order. The claim is
  still its first act and the `hand-design-research` slot is still the last
  line of its charge. Keep this spec, the predecessor's spec and the
  predecessor's plan byte-identical to the build's starting commit.
- Keep the liaison's and Mayor's local decision, privacy and working
  procedures. The six liaison edits and the one notebook edit are in the
  spec's “Removals, by file and passage”. The Mayor and hand have three call
  insertions each. The Codex hand retains its symlink. Pool workers and
  formula step prompts keep their existing text.
- The build leaves `src/`, `nix/`, `Cargo.toml`, `Cargo.lock`,
  `flake.nix`, `flake.lock` and `rust-toolchain.toml` outside its diff.
  These are `PROGRAM_PATHS` in `src/pin.rs`. Changes to `agents/` are
  route changes (`ROUTE_DIRS`), so the pin's move opens a route audit.
  A root-level `template-fragments/` change alone does not classify as a
  route change there. A level pin still depends on the installed programs
  agreeing with head across every program path.
- Keep public records to the slug, evidence and public paths. Keep live
  render output and private material out of Git, mail and beads. Use the
  documentation skill for authored text.
- Test structure and wiring. An approved heading may be held by its name
  as a pointer target. Compare approved wording in the one-time build
  check, and compare rendered wording to its current source. Existing
  assertions on retained prose stay. Length is evidence. Record before
  and after for all six renders, with no ceiling or budget.
- Dispatched tasks render in a scratch city and leave the live city and
  its stores to the Mayor. On Babbie run heavy checks through
  `flock /var/mnt/scratch/heavy-run.lock` once around the outer command
  and wait in bounded foreground calls through the exit result. Cargo jobs
  on the compute pool run outside that lock.

## Decisions

1. **Three peers.** After the end of the body under `### At your crossings`,
   `### At the Mayor's crossings` or `### At a hand's crossings`, add this
   block, with a blank line on each side.

   ```text
   {{ template "weforge-method-nothing-checks-itself" . }}

   {{ template "weforge-method-reason-sets-reach" . }}

   {{ template "weforge-method-unequal-clocks" . }}
   ```

   The next section remains `## The operator's part`, `## Your WeForge role`
   or `## What a hand keeps`, respectively. The existing pair of calls,
   its level-3 crossings heading and its body keep their bytes. The third
   new fragment points to `### When the receiver is a person` in the
   approved predecessor. The new fragments and the source tests that
   require them land in one commit with the caller and skill edits, so a
   checkout always has the files its callers and tests require. The source
   test technique draws on library record 1.

2. **Precise removals.** Apply the numbered liaison edits in the spec by
   section and content, preserving the other sentences. In the take-up
   section, the opening gains the pointer and lower-case “when”. The two
   removals in paragraph 2 leave the wait's concrete triggers and the
   send-after-opening sentence together. In the liaison's own work,
   remove only the four named sentences. Apply the notebook replacement
   as a whole paragraph. Retain the operator's challenge request and
   the four notebook counter-measures. The opening clock paragraph,
   the routing of a thought still shaping, the two Mayor invariants
   and the predecessor's handover changes remain as they land.

3. **Two kinds of evidence.** The Rust tests read five definitions, the
   four source callers and the headings and labels at the destinations
   of their pointers. A separate manual comparison checks ten wording
   blocks across the three new files and the predecessor's seven blocks.
   The scratch and live checks compare Gas City's rendered prompts to the
   sources of that revision (library record, 2). The build uses the existing
   scratch and live render launchers. It extends their companion checker
   to accept the topology and check the two-passage baseline.

4. **One record for the pack's decision.** Use the next available ADR
   number on the build base. Its title is “The three crossing relationships
   render beside the Sovereignty Boundary.” It is Proposed and dated the
   day written. The predecessor ADR's planned decision describes the
   boundary, its form for a person and the caller's own part. All three
   still appear in that order. Amend that ADR only if the landed text
   says the own part is followed immediately by the caller's next
   section or makes another layout claim this change invalidates.
   Add the dated `Amended` line and correct the affected layout sentence
   under ADR 0001's rules for the record's status. ADRs 0029, 0032 and 0044
   need no amendment on the approved baseline.
   WeForge's records on lazy consensus, the active pole, and the liaison's
   crossings establish who decides and how proposals reach them. This
   topology supplies the pack's shared guidance with those interfaces
   intact. See weforge-commons ADRs 0016, 0018 and 0028 in
   `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`.

5. **The way back.** If the pack is at fault after delivery, have the Mayor
   arrange one forward patch reversing the entire merged build range,
   including publish's evidence commit if present, as a unit, preserving independent later work. Use the same notice,
   pin and session procedure to deliver it, and verify the passage count
   as appropriate to the reverted tree. A fault confined to
   the city's wrapper or an adjacent pack is corrected where it lives.

## Review Focus

- Compare the three new files with the approved blocks, then compare the
  seven predecessor blocks again after insertion. Review the entire caller
  diff, including the hand's first act and last charge line.
- Read the surviving sections together with the fragments. Check that the
  new pointers land, the reasons still carry the local acts, only the
  scoped procedure went away, and the Mayor's own invariants still apply.
  The clause test detects copied phrases. Reading the passages together
  detects restatements in different words.
- Check every required caller and every rendered instance. Verify the
  pre-change render uses the predecessor's sources and the post-change
  render uses the new sources. Check numerical lengths as observations
  against their baseline. They impose no acceptance threshold.
- Check that the reviewed plan names the private library record, and that
  public text gives its judgment without identifying any book.

## Parts, in order

### Part 1: weforge-method, shared crossing fragments and their verification

The rig's convoy runs Tasks 1.1 through 1.3 in one chain. The build makes
one patch with those commits. It takes the approved fragments and removals,
holds their arrangement through the pack's tests, records the decision and
supplies render evidence for the Mayor. The city's deploy phase below runs
through the existing deploy bead and has no separate repository landing.

**Requirements**

1. All three fragments hold the approved texts and render once, in order,
   immediately after the callers' own crossings sections.
2. Seven predecessor blocks and the session-specific guards are preserved.
   The six liaison edits and the notebook edit remove the subsumed prose.
3. Source tests cover all five definitions, comments, caller layout,
   pointers and non-repetition while permitting edits to prose wording.
4. The build's wording comparison preserves both approvals. Six strict
   renders pass with no template errors. Their lengths and the edited
   source lengths are reported before and after.
5. The change has an ADR, keeps current documentation accurate and passes
   the repository's checks with program paths outside the diff.

#### Task 1.1: Install the three relationships and remove the subsumed procedure

**Covers:** 1, 2, 3

**Files** `template-fragments/weforge-method-{nothing-checks-itself,reason-sets-reach,unequal-clocks}.template.md`,
`agents/liaison/prompt.template.md`,
`template-fragments/weforge-method-mayor.template.md`,
`agents/hand/prompt.template.md`, `skills/notebook/SKILL.md`,
`tests/what_and_how.rs`, `tests/liaison.rs`, and
`docs/superpowers/builds/crossing-discipline-plan/wording-check.sh`. Inspect
the Codex symlink and
`tests/{hand,fragment,operator_intent,notebook,skills}.rs`.

Read Global Constraints and Decisions in
`docs/superpowers/plans/2026-12-17-crossing-topology.md` on main. Read the
spec's “The wording” and “Removals, by file and passage”. Capture the
worktree's starting commit with `git rev-parse HEAD`. Record it in the task
return as the build base, so Tasks 1.2 and 1.3 can verify against it. Read the
predecessor's merge and its seven-block comparison from the landed tree. Run the existing
wording check and affected tests there before changing files. Save
the baseline diagnostics from `cargo fmt --check` and
`cargo clippy --all-targets` beside the task's scratch logs. Verify
`readlink agents/hand-codex/prompt.template.md` gives
`../hand/prompt.template.md`. Check the spec's observed test and skill
sites again, since another change may have landed between plan and build.
Reconcile by content. Where a passage differs in meaning from the approved
baseline or would require changing approved wording, record the mismatch
for the Mayor and hold that edit for its resolution while independent checks
continue.

Extend `tests/what_and_how.rs` first. Use the existing `Passage` entries
for the new three, in the order of Decision 1, and append them to
`PASSAGES` after `BOUNDARY` and `PERSON`. Use the file and template names
in the spec's “One fragment or three” table. Give `Passage` the fields
`approved: &'static str` and `heading: &'static str`. Use the former in
the comment test and the latter for the exact first-heading assertion.
Replace references to the original boundary heading constant with
`BOUNDARY.heading`. The first two entries
hold `2026-12-14` and the three new entries hold `2026-12-17`. Apply the
one-definition, one-comment and no-action checks to all five. Count one
`{{- /*` and one `*/ -}}` in each file. Check `heading_line()` against
`passage.heading` including the level from the spec's “Tests”. Require `headings().len() == 1` for the three new fragments.
The boundary retains its existing subheadings.

In the caller test, use `counts.iter().all(|&count| count == 0)` to
skip non-callers, and compare all other counts against `[1; 5]`.
Preserve the exact four-path assertion and `pair()` check. Add this
helper using the existing `Passage::call` produced by those entries.

```rust
fn topology_calls() -> String {
    PASSAGES[2..]
        .iter()
        .map(|passage| passage.call())
        .collect::<Vec<_>>()
        .join("\n\n")
}
```

In `own_part`, stop just before the first topology call instead of the
next level-2 heading. After the existing third-level heading check,
replace the calculation of `own` with:

```rust
let marker = format!("\n{}", PASSAGES[2].call());
let (own, _) = after.split_once(&marker)
    .unwrap_or_else(|| panic!("{path}: the first topology call is missing"));
assert!(!own.contains("\n## "), "{path}: a section interrupts the layout");
assert!(
    own.ends_with('\n') && !own.ends_with("\n\n"),
    "{path}: expected one blank line before the first topology call"
);
```

In the liaison, Mayor and hand layout tests, check that the text after
the extracted own part starts with
`format!("\n{}\n\n{next_heading}\n", topology_calls())` using the respective
full next heading from Decision 1. Hold one blank line between the own
part's ending and the first call. Keep the checks above the own part, the
charge slot and the hand/Codex comparison.
Keep the existing exact headings for the liaison and Mayor. Add
`assert!(own.starts_with("### At a hand's crossings\n"))` in the
hand's layout check. The original clause test already iterates `PASSAGES` and `pack_files()`.
Keep its splitting, normalization, search scope and self-file exclusion.

Extend the existing pointer validator with the three new fragment bodies,
the liaison's `## The operator's intent and decisions` and
`### The check is the take-up`, and the notebook's
`## Against agreeing too easily`. Retain its exact-level lookup against
all passage headings and its label lookup in the named passage. In its
required-pointer list construct `format!("`{}`", passage.heading_line())`
for the liaison's reason pointer, both check pointers, and the
unequal-clocks pointer to `PERSON`. Keep the predecessor pointer sites.

In `tests/liaison.rs`, rename
`the_operator_s_part_is_the_environment_and_not_a_gate` to
`the_operator_s_part_is_the_environment`, and drop its assertion on
“They are not a gate on the work”. Retire
`a_decision_and_a_rule_are_read_by_their_reasons`, whose nine needles
are from the removed paragraphs. Keep
`only_two_rules_are_absolute_and_each_says_why` and the provider-name
prohibition. On the planning revision, `tests/notebook.rs` and
`tests/skills.rs` have no assertions from the old dissent paragraph.
If the merged baseline adds a check on an explicitly removed sentence,
remove that assertion and retain coverage for sentences that stay.
Run the changed topology test against the baseline. Its new assertions
fail because the three fragments and call sites are absent.

Copy each entire block in “The wording” from the opening `define` through
`{{- end }}`, using the corresponding path in the spec. Set the one
approval date in each comment. Insert the calls at the three anchors in
Decision 1. Apply removals 1.1 to 1.6 to the liaison and removal 4.1 to
the notebook by the exact source anchors and replacement text in the
spec. Inspect the diff against the captured base before staging. Check
the new source pointers and absence of duplicate clauses using the suite.

The existing seven-block comparison's `own()` reads up to the next level-2
heading and would include the new template calls. Change its end anchor
to the first new call **or** the existing heading, so both versions work.

```sh
TOPOLOGY_CALL='^{{ template "weforge-method-nothing-checks-itself" \. }}$'
own() { sed -n "/$PERSON_CALL/,/$TOPOLOGY_CALL\|^## /p" "$1" | sed '1d;$d'; }
```

Verify: `cargo test --test what_and_how --test liaison --test hand --test
fragment --test operator_intent --test notebook --test skills --test pack
--test charge --test links` passes. The diff shows the liaison's six sites,
the notebook's one site, the three call blocks and the three approved
fragments, with the specified source tests. The predecessor wording check prints
`7 blocks of 7`. Run `rustfmt --edition 2024 tests/what_and_how.rs
tests/liaison.rs` before the final test run and run `cargo clippy --all-targets`
with no diagnostic in the edited tests. `git diff --check` passes.

Commit: `Render the three crossing relationships beside the Sovereignty Boundary`.

- [ ] Verify the baseline and record its commit.
- [ ] Extend the source tests and observe their failure on the baseline.
- [ ] Write the approved fragments, place the calls and remove subsumed prose.
- [ ] Run the listed tests and inspect the diff.
- [ ] Commit the text and tests together.

#### Task 1.2: Verify wording and rendered prompts from the sources

**Covers:** 2, 4

**Files** `docs/superpowers/builds/crossing-discipline-plan/render-check.sh`
and new `docs/superpowers/builds/crossing-topology-plan/wording-check.sh`.
Use the predecessor's `render-scratch.sh` and `render-live.sh` unchanged.

Read Global Constraints and Decisions in
`docs/superpowers/plans/2026-12-17-crossing-topology.md` on main. Use the
predecessor's seven-block check from Task 1.1.

Create the new wording checker from this source, run from the repository
root with the build base as its argument. It checks full file bytes,
including each comment's date and final newline. Keep the predecessor comparison in the same verification run.

```sh
#!/bin/sh
set -eu
base=$1
spec=docs/superpowers/specs/2026-12-17-crossing-topology-design.md
git diff --exit-code "$base" -- "$spec" \
    docs/superpowers/specs/2026-12-13-crossing-discipline-design.md \
    docs/superpowers/plans/2026-12-14-crossing-discipline.md
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
awk -v out="$work" '
    /^## The wording$/ { wording=1; next }
    wording && /^### What the fragments add/ { exit }
    BEGIN { fence=sprintf("%c%c%c%c", 96, 96, 96, 96) }
    wording && $0 == fence "markdown" { block++; copying=1; next }
    copying && $0 == fence { copying=0; next }
    copying { print > (out "/" block) }
' "$spec"
if ! test -f "$work/3" || test -e "$work/4"; then
    printf '%s\n' 'expected exactly three approved blocks' >&2
    exit 2
fi
index=0
for name in nothing-checks-itself reason-sets-reach unequal-clocks; do
    index=$((index + 1))
    sed 's/<approval-date>/2026-12-17/g' "$work/$index" > "$work/expected"
    cmp "$work/expected" "template-fragments/weforge-method-$name.template.md"
done
calls=$(printf '{{ template "weforge-method-%s" . }}\n\n' \
    nothing-checks-itself reason-sets-reach unequal-clocks)
compare_caller() {
    git show "$base:$1" > "$work/old"
    awk -v heading="$2" -v calls="$calls" '
        $0 == heading { print calls "\n"; found++ }
        { print }
        END { if (found != 1) exit 2 }
    ' "$work/old" > "$work/expected"
    cmp "$work/expected" "$1"
}
compare_caller template-fragments/weforge-method-mayor.template.md '## Your WeForge role'
compare_caller agents/hand/prompt.template.md '## What a hand keeps'
sh docs/superpowers/builds/crossing-discipline-plan/wording-check.sh
printf '%s\n' 'crossing-topology wording: 3 of 3 files match'
```

Review the liaison and notebook deltas against the build base before
acceptance. Use `git diff --word-diff=plain "$base" -- agents/liaison/prompt.template.md
skills/notebook/SKILL.md` together with the spec's numbered removals. Check
each deletion at its section and confirm it is absent there, comparing
whitespace-normalized text. Match the two replacement paragraphs against
the spec's two fenced blocks under Removals, and the take-up and priority
edits against their stated replacements. Check the liaison's own part
byte for byte against the base through its final body line, and confirm the
three calls are the only lines between that unchanged ending and
`## The operator's part`. Record all seven removal sites and the caller
checks in the task return. The wording script also checks every byte of
the Mayor and hand callers against the insertion at their sole anchor.

Replace the predecessor's `render-check.sh` with the following source.
It uses the same three arguments, two source ranges and six targets. Its
baseline mode reads the predecessor's two passages. When it sees any
new fragment it requires all five. The whole-source comparison checks
the order, full paragraph bodies and caller's own part while the exact
heading counts rule out repeats. The stderr check matters even when
`gc prime --strict` exits successfully.

```sh
#!/bin/sh
set -eu
W=$1
O=$2
RIG=$3
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
body() { sed '1,/^\*\/ -}}$/d;$d' "$1"; }
squash() { tr -s '[:space:]' ' ' | sed -e 's/^ //' -e 's/ $//'; }

names='what-and-how to-a-person'
for name in nothing-checks-itself reason-sets-reach unequal-clocks; do
    if test -e "$W/template-fragments/weforge-method-$name.template.md"; then
        names="$names nothing-checks-itself reason-sets-reach unequal-clocks"
        break
    fi
done
for name in $names; do
    file="$W/template-fragments/weforge-method-$name.template.md"
    body "$file" > "$T/$name"
    heading=$(head -n 1 "$T/$name")
    case "$heading" in
        '## '*|'### '*) printf '%s\n' "$heading" >> "$T/headings" ;;
        *) printf 'missing heading in %s\n' "$name" >&2; exit 2 ;;
    esac
    printf '/^{{ template "weforge-method-%s" \\. }}$/{\nr %s/%s\nd\n}\n' \
        "$name" "$T" "$name" >> "$T/expand"
done

first_call='^{{ template "weforge-method-what-and-how" \. }}$'
expected() {
    sed -n "/$2/,\$p" "$1" | sed -n '1,/^## /p' | sed '$d' |
        sed -f "$T/expand" | squash
}
expected "$W/agents/liaison/prompt.template.md" '^# Liaison$' > "$T/liaison"
expected "$W/template-fragments/weforge-method-mayor.template.md" "$first_call" > "$T/mayor"
expected "$W/agents/hand/prompt.template.md" "$first_call" > "$T/hand"
pair="$(squash < "$T/what-and-how") $(squash < "$T/to-a-person") ### "
topology=''
if test -f "$T/nothing-checks-itself"; then
    topology="$(squash < "$T/nothing-checks-itself") $(squash < "$T/reason-sets-reach") $(squash < "$T/unequal-clocks")"
fi
for want in liaison mayor hand; do
    case "$(cat "$T/$want")" in
        *"$pair"*"$topology") ;;
        *) printf '%s: unexpected source order\n' "$want" >&2; exit 2 ;;
    esac
done
passed=0
check() {
    result=$O/$1.out
    errors_file=$O/$1.err
    if ! test -s "$result" || ! test -f "$errors_file"; then
        printf '%s: missing prompt or stderr\n' "$1"
        return
    fi
    counts=''
    once=yes
    while IFS= read -r heading; do
        count=$(grep -Fxc -- "$heading" "$result" || true)
        counts="${counts}${counts:+,}$count"
        if test "$count" != 1; then once=no; fi
    done < "$T/headings"
    whole=no
    if squash < "$result" | grep -q -F -- "$(cat "$T/$2")"; then whole=yes; fi
    errors=$(grep -c 'gc: prompt template\|gc: shared template' "$errors_file" || true)
    words=$(wc -w < "$result")
    printf '%s: heading counts %s, whole sequence %s, template errors %s, words %s\n' \
        "$1" "$counts" "$whole" "$errors" "$words"
    if test "$once" = yes && test "$whole" = yes && test "$errors" = 0; then
        passed=$((passed + 1))
    fi
}
check mayor mayor
check liaison liaison
check weforge-method.hand hand
check weforge-method.hand-codex hand
check "${RIG}_weforge-method.hand" hand
check "${RIG}_weforge-method.hand-codex" hand
echo "$passed of 6 prompts pass"
test "$passed" = 6
```

Use a detached worktree under `/var/mnt/scratch/crossing-topology/`
at the build base recorded by Task 1.1 for the before render. From the build worktree let
`helpers=$PWD/docs/superpowers/builds/crossing-discipline-plan`. Run
`sh "$helpers/render-scratch.sh" "$checkout" "$run"` and
`sh "$helpers/render-check.sh" "$checkout" "$run/out" r` with separate
empty scratch directories per checkout. Run the updated predecessor wording check from the before
checkout as well. Check the before render against the two predecessor
passages and the after render against all five. Compare the six word
counts by target and the `wc -w` source counts for the three canonical
callers and notebook. The Codex source is the same hand file. Record each delta and
the two source revisions. Note any scratch Mayor wrapper difference
from the live wrapper. For negative checks, use a copy of the scratch outputs and remove a new
heading. Repeat with two rendered bodies reordered. Finally reorder the
same two calls in a copy of one caller's source and use the equally
reordered output, proving the source-order check is independent of the
renderer. Each run must exit nonzero. The original out directory supplies
the positive run. After recording the baseline results and word counts,
run `git worktree remove "$before_checkout"` on the temporary checkout.

Verify: `sh docs/superpowers/builds/crossing-topology-plan/wording-check.sh
"$base"` prints the predecessor's `7 blocks of 7` and `3 of 3 files match`.
Both intact scratch renders emit six rows with
`heading counts 1,1, whole sequence yes, template errors 0, words <count>`
before and `heading counts 1,1,1,1,1, whole sequence yes, template errors
0, words <count>` after, followed by `6 of 6 prompts pass`. All three
negative render probes exit nonzero. `git diff --check` passes.

Commit: `Check the approved crossing wording and all six rendered prompts`.

- [ ] Extend the wording comparison to cover both approvals.
- [ ] Extend the render comparison to cover both source layouts and report words.
- [ ] Record the before and after renders and exercise failure cases.
- [ ] Commit the checks.

#### Task 1.3: Record the decision and verify the build

**Covers:** 4, 5

**Files** `docs/adr/`, `README.md`, `docs/roadmap.md`. Read also
`docs/delivery.md` and `docs/upstream/departures.md`.

Read Global Constraints and Decisions in
`docs/superpowers/plans/2026-12-17-crossing-topology.md` on main. Read the
spec's “The records” and “Decided and proposed”. Write the new ADR as
Decision 4 gives, using
`NNNN-the-three-crossing-relationships-render-beside-the-sovereignty-boundary.md`.
Read the predecessor's landed ADR whole. Its approved plan includes a
layout description and an expected title, with its number assigned at
build. Record the actual file and whether its decision needs an amendment.

In the ADR's Context give the operator's 2026-12-17 intent and reasons:
the relationships govern every crossing in this scope and unchecked
relays confer authority. Name the declined alternatives and their costs
from the spec, including restricting the relationships to the liaison or
charter, combining them, gating by length, keeping the rule-reading guard
in one session, moving local procedure out of its prompt and adding the
fragments to pool workers. In Decision record the three peer fragments,
the four callers, the guard shared across them, and removal of the seven
subsumed passages. State the before-session decisions including the scope's standing
consent to edit the liaison's instructions under ADR 0032. Give the
two session decisions with the reasons in the design, and the wording
approval date. In Consequences record the counts from Task 1.2 as
observations, the preserved local procedures and the tests of structure
and delivery. Use no provider or version in this record.

Read `README.md`, `docs/roadmap.md`, `docs/delivery.md` and
`docs/upstream/departures.md` on the build base and again with the
change. The planning revision does not describe the old fragment count
in those records. Correct any README or roadmap sentence the actual
change invalidates. Check the named program and route paths against
`src/pin.rs` and the check set in `flake.nix`. Read the checked skills
again for subsumed generic prose, especially if another change edited
one since planning. The planning read finds the notebook as the one
approved skill edit. Report further omissions or conflicts to the Mayor
with the exact passages.

Run `sh docs/superpowers/builds/crossing-topology-plan/wording-check.sh
"$base"` again with Task 1.1's recorded build base. Run `cargo test`. Run
`cargo fmt --check` and `cargo clippy --all-targets`; the build is
responsible for files it edits. Compare other diagnostics to the
unchanged build baseline and record them. Inspect the staged diff and
commit the ADR and any necessary document corrections. On the final
commit run `flock /var/mnt/scratch/heavy-run.lock nix flake check`.
Record the check's exit status and the committed revision.

Verify: the wording check still passes all ten blocks, `cargo test`
and `nix flake check` exit 0, and the final range has no program path
change. Record the scratch render summary and the three task commits
in the build return.

Commit: `Record the crossing relationships and what their shared text replaces`.

- [ ] Write the ADR and reconcile the predecessor's record and current docs.
- [ ] Run the wording comparison, full Rust tests and lint checks.
- [ ] Commit the record and any necessary corrections.
- [ ] Run the flake check and record the final build evidence.

## Deploy phase

The Mayor works these steps in order on the city's existing
`crossing-topology` deploy bead. Follow
delivery's section on readings, deploys and lane changes (in history at commit
`e51473bd`) for ordering against readings, and the running Mayor prompt for restart notices and
their timing. The pin delivers this text change without a host build
when the installed programs agree with the head's program paths.
All city output directories are created under the change's scratch with
`umask 077`. Record only evidence and counts.

1. **Before the sling, capture the baseline.** Verify the delivered
   `crossing-discipline` checkpoint in The order. List every running
   Mayor, liaison and open hand on a changed prompt, with alias and
   start time. Tell the liaison what will restart and take its answer.
   Render the six templates in the live city (`mayor`, `liaison`, both
   city hands and both rig hands for `weforge-method`). Use the
   predecessor's `render-live.sh` into a fresh private directory and
   its `render-check.sh` after confirming `git -C "$checkout" rev-parse
   HEAD` equals the current pin. Record
   the six checks and `wc -w` for their outputs with the baseline pin.
   Record the city's Mayor wrapper's source word count excluding its
   call to `weforge-method-mayor`. This measures that wrapper as a source
   delta separate from the rendered Mayor. Remove private output after
   checking it.
2. **On patch proposal, hold the pin.** This is the first point at which
   the patch can merge and a text change can restart sessions. Hold the
   `pin` order as the predecessor deploy does, with the `city.toml`
   order override. Before setting it, check for an existing hold and
   coordinate its release with the work that owns it. Record when this
   hold began and any unrelated merges it delays. Once the part merges, take the Mayor's handoff at a seam,
   broadcast the restart to all running sessions at least five minutes
   ahead, and release the hold at the announced time. Copy the times from
   `date -u` and follow delivery's reading-lock check before the release. Use the pin
   order's normal run. If that timing can no longer be met, announce
   a new time before releasing the hold.
3. **Confirm the pin and starts.** Read `gc weforge-method pin --check`.
   Confirm `level:` at the merged revision or a descendant that includes
   the change. Handle behind, unfinished, program-drift and PATH
   override results through [delivery step 3](../../delivery.md) and
   the route audit, with the audit result and pin revision recorded.
   Compare each recorded session's start with the pin's `fetched`
   time in `packs.lock`. Record whether it restarted on the new pin
   or ended. Where the controller kept a session, arrange a seam and a
   handoff or reset as in the predecessor's deploy. A hand working with
   a person chooses its seam with that person through the liaison. A
   delayed hand keeps the deploy open while other work proceeds. Record
   what wakes the follow-up.
4. **Verify the six live templates.** Confirm `git -C "$checkout" rev-parse
   HEAD` equals the delivered pin. Let `helpers` be its
   `docs/superpowers/builds/crossing-discipline-plan` directory. Take
   a fresh private directory `output` under the change's scratch,
   then run `sh "$helpers/render-live.sh" "$city" weforge-method "$output"`
   and `sh "$helpers/render-check.sh" "$checkout" "$output" weforge-method`.
   Expect each row to give `heading counts 1,1,1,1,1, whole sequence yes,
   template errors 0, words <count>`, followed by `6 of 6 prompts pass`. Record the
   pin, counts and differences from the six before measurements and any
   intervening changes. Report the Mayor wrapper count again. Remove
   private render output. These checks show what a new session receives.
   Step 3 establishes what each listed running session received.
5. **Close on evidence.** Record the merge, the pin, restart outcomes
   and the six live check summaries. Close the deploy after Steps 3 and
   4 hold and hand the epic's completion to the Mayor's loop. If the
   live check fails, identify its actual renderer and pinned source, then
   correct the relevant pack or wrapper. Use Decision 5 when the merged
   pack needs to be reverted.

## Planning trial

The planning reconstruction used the seven predecessor wording blocks,
the liaison's item sections from the planning revision and the predecessor
render launchers. The wording check passed all seven predecessor blocks
and all three new fragment files. Six scratch targets passed before and
after the new fragments. The check rejected a deleted heading and an exchange of two whole
bodies. The wording check rejected a one-byte change to the approved
spec. The scratch prototype of `tests/what_and_how.rs` passed all nine
tests.

| Scratch prompt | Before words | After words | Difference |
| --- | ---: | ---: | ---: |
| Liaison | 7,189 | 7,757 | +568 |
| Mayor | 8,772 | 9,651 | +879 |
| City hand | 3,296 | 4,175 | +879 |
| City Codex hand | 3,296 | 4,175 | +879 |
| Rig hand | 3,296 | 4,175 | +879 |
| Rig Codex hand | 3,296 | 4,175 | +879 |

The reconstruction uses a scratch Mayor wrapper and precedes the
actual `crossing-discipline` merge and delivery. Task 1.2 and the deploy
phase take their own measurements from the actual builds and pin.

## Library

The need was a testing technique for keeping the fragment layout stable
through prose edits and for verifying the result through Gas City's actual
renderer. The library was consulted. The private record is
pentaxis93-library: `citations/weforge-method/2026-12-17-crossing-topology.md`.
Its first reading informs the executable source layout checks and the second
informs the render check at build and deploy. The operator's standing
decision of 2026-11-19, carried by the approved spec, governs prose
assertions. The record lists no catalogue corrections.

## The outside review

Claude Opus 5.5 reviewed the first draft read-only on 2026-12-17. The
model name is from the run's returned usage record. It accepted the
plan conditional on ten fixes. The plan applies them as follows.

1. Check both approved specs and the predecessor's plan against the build
   base before deriving comparison text.
2. Require exactly one heading only in each new fragment. Preserve the
   boundary's existing hierarchy.
3. Move the predecessor wording check's end-anchor change and its
   verification into the commit that inserts the calls.
4. Compare the entire Mayor and hand files against their base with precisely
   the three calls inserted. Audit all seven removal sites and exact
   replacement passages against the spec and compare the liaison's own
   block to its baseline. The editorial diff review covers the liaison
   and notebook, where the design defines distinct deletion and replacement
   sites and retained paragraphs can be wrapped at their file's width.
5. Give the comparison's scope as the predecessor's seven approved blocks
   and the three new files.
6. Tie the library citations to the two techniques they inform and credit
   the standing decision on tests of prose.
7. Give the ADR the full set of operator decisions, including the liaison
   prompt consent.
8. Format and lint the tests in the task that edits them.
9. Give the expected render summary for each layout.
10. Keep dispatched verification in a scratch city and reserve the live
    city checks for the Mayor.

The reviewer read the approved predecessor plan and its committed helpers,
since the predecessor build was still open. The plan's scratch checks and
derive preview supply execution evidence separately.

Gemini 4 Neon (High) reviewed the render-check revision read-only. Its
transcript records `gemini-4-neon-high`. The overlapping findings on
heading scope, lint sequencing, library attribution and wording counts
are covered above. Its remaining findings are taken by checking the
exact blank line and hand heading, verifying source order independently
of rendered output, removing the detached baseline checkout, and
capturing baseline lint diagnostics. The deploy now checks the
checkout against the pin and includes hands opened during the build.
The revert range includes any publish evidence commit.
