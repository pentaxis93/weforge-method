<!-- Review of the design-desk spec as exported from the Gemini app, run 2026-12-19 by Claude Opus 5.5 at high effort as a subagent of the liaison's session; the run's transcript shows claude-opus-5-5 for every step. Kept as the run returned it, except that four phrases quoted under finding 11 are withheld, per that finding. -->

# Review: design-desk spec (derived on Gemini 4 Carbon), by Claude Opus 5.5

Reviewed 2026-12-19 against the live repositories: weforge-method `main` at
8c38f373, weforge-commons `main` at f494d4c, the city at 2143479 (city.toml,
pack.toml, capacity.toml, AGENTS.md), the private pack's agent and pack files
(read only to see how a city-scope named session is declared), wf-7ckc as
`bd show` printed it today, the packet, the brief, and `gc` 1.5.1+7497 help.
Severity follows the derivation skill's scale (blocking, should-fix, minor).

## The one change

**Keep the desk's threads and record on beads, and drop the new program.**
The spec's largest piece is a new Rust program, `weforge-desk`: 14
subcommands, a ten-state machine in TOML, two JSONL ledgers, a lock, and
backup coverage it can't confirm. The city already has each of these.

- Each design already has its own thread: the change's `phase:brainstorm`
  bead, in its own record, under its own epic (weforge-commons ADR 0012,
  CONTRIBUTING moment 1).
- The single-thread discipline is already built. weforge-method ADR 0044 and
  `weforge-item` give one item in hand, take-up, set-down, `--waiting-on
  <party>`, `boundary`, `start`, backup every six hours, and a sweep that mails
  when a due time comes. The only thing that keeps the desk out of it is one
  alias check at `src/bin/item.rs:122`.
- The record of a design session (model, packet id, counts, the reviewer's
  verified model, the finding counts) can be a comment on the phase bead or
  epic. That comment outlives every session, is backed up and published, and
  both the liaison and the operator can read it.

The opportunistic limit notes from Decision 2 are the only part that wants a
non-public store. A desk store on ADR 0044's pattern holds them. This shape
follows the operator's decision of 2026-11-17 on upstream mechanisms and ADR
0012 ("WeForge's work is planned in its beads"). It also removes about a third
of the spec and two of its unverified claims (backup coverage, and the lock
semantics). Generalizing weforge-item to a second store and alias is far
smaller than a new program. Finding 4 gives the details.

The most urgent fix is smaller: finding 1. As specified, the desk session would
never be created, so nothing could wake it.

## Findings

### 1. Blocking: the desk is never declared as a named session, so it is not woken and not reachable

- **Where:** §3.2, "configure it in `<city>/city.toml` like mayor and liaison
  with args = [...]", and Part 2, "Update ~/cities/weforge/city.toml (adding
  [[patches.agent]] ...)".
- **What is wrong:** The city's named sessions are declared in the city's
  `pack.toml`, not in `city.toml`. There is a `[[named_session]]` entry for the
  Mayor, and `name = "liaison"`, `template = "weforge-method.liaison"`,
  `mode = "always"` for the liaison. A comment there says "the WeForge pack
  declares the agent, and the city declares its session." The private pack's
  session is declared the same way, with `scope = "city"`. A `[[patches.agent]]`
  only patches a template. Without the declaration there is no session aliased
  `design-desk`, so the wiring's mail (`gc mail send design-desk --notify`) has
  no recipient and Remote Control has nothing to show.
- **Why it matters:** This breaks must-be-true items 3 and 4. It is exactly the
  "tool gone dark" the brief warns of. The packet carried city.toml but not the
  city's pack.toml, so this is a packet miss to record (`packet miss add`, kind
  recall, source review-missing).
- **Change:** In Part 2, add to the city's `pack.toml`:
  `[[named_session]] name = "design-desk"`,
  `template = "weforge-method.design-desk"`, `mode = "always"`. Name it in §3.2
  and in Completion 2.
- **How sure:** High.
- **Checked against:** `~/cities/weforge/pack.toml`, `city.toml` lines 237-288,
  and the private pack's `pack.toml` and agent.toml.

### 2. Blocking: the standing decision is misquoted, and the session form is said to be "uniquely determined" by a false premise

- **Where:**
  - §2, Decided before #1: "design runs as background work at a desk of its
    own: a session that holds the design queue".
  - §3.2: "This is the sole session form on Babbie that is both woken
    automatically ... and directly reachable", and "Why this form is uniquely
    determined".
- **What is wrong:** The 2026-12-19 amendment on wf-7ckc says "a **hand** that
  holds the design queue", and the spec changes the word without saying so. A
  Mayor-started hand is also woken by mail and reachable in Remote Control. The
  launcher starts Remote Control for Claude (pack.toml), and the city's
  AGENTS.md says "The operator opens the hand by its name in Remote Control".
  So the named session is not the only form that meets items 3 and 4.
- **Why it matters:** The record of a decision must say no more and no other
  than the decision. The choice between a standing named session and a hand is
  real and touches "Dispatch is the Mayor's". A hand is started and closed by
  the Mayor. A named session in mode "always" is kept alive by the controller.
  A reader who trusts "uniquely determined" never weighs it. The amendment does
  leave "the form of the desk" to the liaison, and the brief opened "what kind
  of session it is and who starts it", so a named session can be the right
  answer. It has to be argued as the design's choice.
- **Change:**
  - Quote the record's "a hand" in Decided before #1.
  - Move the session form into Proposed and Answered from silence, giving the
    real reason. A hand is per change and is closed on merge by
    `gc weforge-method close hand`, while the queue spans changes and outlives
    any one of them. A standing session started by the controller is
    configuration the Mayor's deploy applies, not a dispatch.
  - Delete "sole" and "uniquely determined".
- **How sure:** High on the misquote and the false premise. Medium on which
  form is better.
- **Checked against:** wf-7ckc 2026-12-19 17:00; weforge-method `pack.toml`
  `[providers.hand]`; city AGENTS.md "A hand takes its charge ...".

### 3. Should-fix: the waking table presents a mechanism that doesn't exist, and puts two new ones beside it unmarked

- **Where:** §3.5, crash row: "wake-sweep nudges/mails design-desk if an
  actionable non-operator-waiting state sits quiet past WEFORGE_WAKE_QUIET
  (15m)". Also the inbox row ("an order check (desk-inbox, or an extension of
  wake-sweep ...)") and the review row ("synchronously in bounded foreground
  calls").
- **What is wrong:**
  - **The crash row.** `WEFORGE_WAKE_QUIET` exists (city.toml line 216,
    `src/wake.rs:642`), but it measures a quiet **hand**
    (`is_hand_alias`, `src/wake.rs:1598ff`) and tells the **Mayor**. Nothing in
    the sweep reads a desk's state or mails a desk. Under weforge-method ADR
    0049, "the controller and programs notice, and the Mayor judges", and
    watchers mail "the Mayor or the liaison". A sweep case that wakes the desk
    directly is a new case, and it departs from ADR 0049.
  - **The inbox watcher.** It is also new. Its real source is `src/wake.rs`
    plus `orders/wake-sweep.toml`, and the spec rightly marks the path
    unverified.
  - **Crash recovery is already native.** Under mode "always" the controller
    restarts the session, and the fresh prompt runs the desk's start act. No
    sweep is needed.
  - **The review row.** A heavyweight Codex review of an 80 KB spec against
    live repositories routinely runs past a Claude Code foreground command's
    10-minute ceiling. "Bounded foreground calls" would cut it off. A
    background run, whose exit Claude Code reports back into the session
    natively, or the spec's own wrapper ending in
    `gc mail send design-desk --notify`, is the working path.
- **Why it matters:** Item 4 is the brief's sharpest requirement, and a plan
  will build what this table says exists.
- **Change:**
  - Crash row: say that recovery is the controller's restart of an "always"
    session plus the desk's start act, and drop the sweep.
  - Inbox row: mark it as new work in the wake program. Record it as an
    amendment to ADR 0049 in the desk's ADR, or route it as a mail to the
    Mayor. Or drop the inbox entirely, as finding 14 suggests.
  - Review row: run reviews in the background and wake on their exit.
- **How sure:** High on the sweep claim. Medium on the review timing.
- **Checked against:** `src/wake.rs`, `orders/`, ADR 0049, city.toml.

### 4. Should-fix: a new program where the existing item store and beads would do (proportion)

- **Where:**
  - Proposed #4 and §3.4, "A new Rust binary weforge-desk ... owns the desk's
    persistent store at <city>/.gc/weforge-desk/".
  - Answered from silence #1: "rather than reusing weforge-item ...
    skills/items/SKILL.md hard-restricts weforge-item to $GC_ALIAS ==
    "liaison" ... needs a domain-specific 10-state derivation lifecycle".
- **What is wrong:** The reasons given for rejecting the existing mechanisms
  are weak.
  - **The alias restriction** is one comparison at `src/bin/item.rs:122`.
  - **Most of the ten states** are "waiting on" a party or a pointer
    (`waiting_principles` on the liaison, `packet_ready`, `in_app` and
    `waiting_operator_triage` on the operator, `waiting_liaison_approval` on
    the liaison). `item set-down --waiting-on <pointer-or-party>` already
    models that.
  - **The phase lives elsewhere already.** A design's phase is already the
    `phase:brainstorm` bead's status, so a second state machine in TOML
    duplicates it.
  - **Backup.** The JSONL ledgers' backup is unverified (§13 claim 7), while
    beads are backed up and, in the city store, published.
- **Why it matters:**
  - The standing decision of 2026-11-17 makes upstream's own mechanism the
    default and requires a recorded good reason to deviate.
  - ADR 0012 puts the work's planning in beads.
  - A new program adds a deploy, a PROGRAMS bump, docs in four files, and a
    second place where a design's state can disagree with its bead.
- **Change:**
  - **Thread state:** the phase bead (its assignee, status, and a label or note
    for the sub-state), plus a desk store on ADR 0044's pattern for the
    in-hand rule. Either generalize weforge-item to a store per alias, or let
    the desk keep items in its own prefix.
  - **Session record:** a structured comment on the phase bead at close. The
    review's findings and the model already sit in the spec's "The outside
    review" and Status line.
  - **Limit notes:** a note act in the desk's private store.
  - **Outbox and inbox:** keep them as plain directories if the transport
    needs them.
- **How sure:** Medium-high. This is a judgment, but each existing piece was
  read.
- **Checked against:** weforge-method ADR 0044; `commands/item/help.md`;
  `src/bin/item.rs`; weforge-commons ADR 0012; wf-7ckc 2026-11-17 16:35.

### 5. Blocking: "No changes to weforge-commons ADRs or CONTRIBUTING.md required" is false, and several readers of the changed flow are missing

- **Where:** §5.3, "No changes to weforge-commons ADRs or CONTRIBUTING.md
  required: CONTRIBUTING.md moment 2 already states ..."; §3.8.2, "[unverified]
  exact Mayor template file path in weforge-method (e.g., agents/mayor/ ...)".
- **What is wrong:** Each of these says the opposite of what the desk does.
  - **CONTRIBUTING moment 2** says the brainstorm runs "in a fresh session",
    with the Mayor "making the epic and phase beads and **starting the
    brainstorm's session**". Under the desk, the Mayor charges a standing
    session and starts nothing.
  - **The derivation skill, part 1**, names who prepares a design: "the
    liaison, or the Mayor".
  - **The derivation skill, part 5**, has the triage done by "whoever approves
    the spec (the liaison ...) checks each finding". The brief moves triage to
    the desk and keeps approval with the liaison, so the skill and the desk's
    prompt would contradict each other.
  - **weforge-method ADR 0048** is titled "The liaison cuts a packet by a
    program ...".
  - **The city's AGENTS.md** says a brainstorm "runs in an empty hand of the
    change's home rig", which the Mayor charges and starts.
  - **The Mayor's text is not where the spec guesses.** It is in
    `template-fragments/weforge-method-mayor.template.md`, not `agents/mayor/`
    (weforge-method has only `agents/hand`, `hand-codex`, `liaison`). That
    fragment holds "The brainstorm's gate is yours ... when the brainstorm's
    provider's meter has a brainstorm's cost to spare" (capacity.toml
    `brainstorm_cost = 2`), and the spec doesn't say whether that gate still
    applies to a desk design.
- **Why it matters:** The brief puts the derivation method out of scope, so the
  spec cannot edit the skill. It must still name the conflict and leave it to
  the skill's own change. Otherwise a reader acting alone will build a desk
  that the method text, the contribution guide and the Mayor's fragment all
  contradict.
- **Change:**
  - Records (§5): amend ADR 0048 (who cuts), and add a weforge-commons
    CONTRIBUTING change for moment 2 as its own part.
  - Name the derivation skill's parts 1 and 5 as needing their own change,
    filed with the Mayor.
  - Add the Mayor fragment's real path and the city AGENTS.md to the readers
    changed (§3.8), and say whether the brainstorm gate applies to the desk.
- **How sure:** High.
- **Checked against:** CONTRIBUTING.md lines 83-99; SKILL.md lines 46-48 and
  360-365; ADR 0048; the city's AGENTS.md lines 45-82; the Mayor fragment lines
  73-90 and 192-201.

### 6. Should-fix: Decided before #10 presents a design choice as the operator's

- **Where:** "Named sessions that the operator reaches from their phone start
  under Gas City with explicit --name and --remote-control arguments **and
  wake_mode = "fresh" backed by externalized state so context restarts never
  lose threads**".
- **What is wrong:**
  - No standing decision sets `wake_mode = "fresh"` for the named sessions the
    operator reaches.
  - The 2026-12-14 decision is about when the liaison chooses its own fresh
    start.
  - The Mayor's fresh mode comes from native-continuity, per the city.toml
    comment.
  - The operator's session in the private pack runs `wake_mode = "resume"` by
    the operator's own decision of 2026-12-08.
- **Why it matters:** §3.2.3 then leans on this as "standing decision" support
  for the desk's mode. That is the record saying other than the decision.
- **Change:** Keep only "--name and --remote-control (2026-11-12, city.toml)".
  Move the fresh mode to Proposed, with its reason, which is sound: a restart
  between threads keeps each design's readings from smearing into the next.
- **How sure:** High.
- **Checked against:** wf-7ckc 2026-12-14 13:46; city.toml lines 247-254; the
  private pack's agent.toml.

### 7. Should-fix: Decided before #7 adds "orchestration", and §3.3 leans on the added word

- **Where:**
  - #7: "while orchestration, implementation, deliveries, and chores run on
    heavyweight or smaller models".
  - §3.3: "premium (Fable / Astra) is reserved strictly for brainstorm/design
    authorship, never orchestration or chores".
- **What is wrong:**
  - The 2026-12-13 entries (04:11, 05:17) say "Implementation, deliveries and
    chores". "Orchestration" isn't there, and "authorship" narrows "brainstorm
    and design work".
  - The 2026-12-05 decision (Real design work "gets Fable when it is ready")
    is cited in #7's header but not weighed. The desk's triage and revision of
    a spec happens inside the brainstorm phase.
- **Why it matters:** Heavyweight Opus may well be the right model for the
  desk. But the reason given rests on words the record doesn't hold, and the
  choice belongs under Answered from silence (#2 there) with an honest reason:
  queue mechanics and triage at heavyweight, while authorship stays with
  Gemini.
- **Change:** Restore the record's wording, and give Answered from silence #2
  its own reason.
- **How sure:** High on the wording. The model choice itself seems reasonable.
- **Checked against:** wf-7ckc 2026-12-13 04:11, 05:07, 05:16; 2026-12-05 23:31.

### 8. Should-fix: operator questions at triage wait silently on the operator, and the record that bears on them is restated as less than it says

- **Where:**
  - §3.6 Step 5.2: "sets the thread down as waiting_operator_triage, and leaves
    the single plain question ready in design-desk (sending no night-breaking
    page ...)".
  - Decided before #8, which cites "the operator's answer to an open question
    in an envoy brainstorm, 2026-12-12" but omits its content.
- **What is wrong:**
  - The 2026-12-12 decision says that in an envoy brainstorm the liaison
    "answers every question the record leaves open, and does not wait for the
    operator's answer: the design's core, a value, a taste, a price ...
    included". The 2026-12-19 amendment narrows that for designs at the desk:
    such a question "goes to the operator, never answered by the desk's
    guess". The spec should state both and the narrowing.
  - As designed, the question goes nowhere. It sits in a session the operator
    may not open, with no signal, no 24-hour floor (2026-12-09), and no pinch
    fallback, while the design holds. That is a wait on the operator that
    nobody arranged, and it is silent in the other direction from item 4.
  - Item 3 ("the queue simply holds") covers an unasked wait. This is an asked
    one, and it needs to reach the operator.
- **Change:**
  - Say how the question reaches the operator without a page. Options are a
    one-line pointer to the liaison, whose conversation is the operator's
    standing door (this is a pointer, not the design passing through), or a
    proposal through the Mayor's `escalate` (ADR 0016).
  - Say what happens when the design holds up waiting work, for example the
    pinch route, as the 2026-12-16 decision provides.
- **How sure:** Medium. It is a judgment on the mechanism. The omission in the
  restatement is certain.
- **Checked against:** wf-7ckc 2026-12-12 17:36, 2026-12-09 16:08, 2026-12-19
  17:00; `commands/escalate/help.md`.

### 9. Should-fix: the desk picks the review's provider by reading the meters, which is the Mayor's call

- **Where:** §3.3.2, "Before launching a review, the desk reads gc
  weforge-method capacity ... When Claude's meter is projected ahead of pace
  ... the desk runs the review on Codex".
- **What is wrong:** The brief's principle: dispatch needs "what the Mayor
  alone holds, such as the meters". A review is routed "by capacity like any
  other work" (2026-12-11), and the Mayor routes `[groups.review]` (default
  `gpt-6.2-sol`, standing `gpt-6.2-sol` and `claude-opus-5-5`) through the
  routes file. Re-judging the meters per run duplicates the Mayor's judgment.
  It is also the kind of pacing error the Mayor recorded on 2026-12-10, when it
  judged from the card's blended projection.
- **A related gap.** When the desk (Claude) revises a spec beyond the findings
  and re-review is required (part 5), the spec now has an Anthropic co-author.
  A Claude re-review would then not be of another family.
- **Change:**
  - Take the reviewer from the review group's current route, skipping any
    model of the author's family, and fall back to the other standing model.
  - Leave meter judgment to the Mayor.
  - State that a re-review after a desk revision excludes Anthropic as well as
    Google. The way out is Codex.
- **How sure:** Medium.
- **Checked against:** capacity.toml `[groups.review]`; city.toml line 11
  (routes include); wf-7ckc 2026-12-11 15:31, 2026-12-10 16:09.

### 10. Should-fix: the in-session decisions record more than the options as put

- **Where and what:**
  - **Decision 1, Reason.** It records "Interval's principle (each note
    distinct) and the privacy wall ..." as the recommendation's reason.
    Option A's Gains, as the spec quotes them, speak of separation of concerns,
    the privacy boundary, the time-tied rhythm and the recipe loop. Interval
    isn't among them, so the recorded reason adds to what was put.
  - **Decision 2, "Options, as put", Option D.** It enumerates "packet
    bytes/tokens in, spec bytes/tokens out, model from Status:, [unverified]
    and Mid-session asks counts, and review findings". The session text quoted
    just above shows only "Automatic telemetry" in the title and the
    note-hook bullets. If that list wasn't in the option put to the operator,
    the field list is the designer's and belongs in Proposed or Answered from
    silence.
  - **Decision 1, extended in the spec's body.** §3.6 Step 2 says "If a future
    change design ever has a private home repository ..., --dest weforge-infra
    still never passes --allow-private sigil-workings", and Constraints says
    "design-desk never invokes weforge-packet with --allow-private
    sigil-workings". Option A was about the circle's formulation and landing,
    not about change designs whose home is private. packet-builder already
    decides private reach by destination (its triage N11 names "a craft design
    whose spec lands in a private repository").
- **Why it matters:** This is check 3 of the review in the method. The
  operator's decisions stand as recorded and are never re-confirmed, so what
  is recorded as theirs must be exactly what they chose.
- **Change:**
  - Decision 1's reason: keep the Gains as put, and drop Interval or attribute
    it to the designer.
  - Move the telemetry field list to Proposed, unless the session text shows
    it was put.
  - Limit the no-private-reach rule to what Decision 1 covers, and leave
    private-home designs to packet-builder's destination gate.
- **How sure:** Medium. I can't see the session text beyond what the spec
  quotes, but within the spec the record says more than its own quoted
  options.
- **Checked against:** the spec's own §2, and the packet-builder spec §2
  triage N11.

### 11. Should-fix: public text carries personal detail, and one constraint is invented

- **Where:**
  - **Personal detail.** Four phrases in Decision 1's question, gains and
    reason (withheld here, per this finding).
  - **The invented constraint.** Constraints: "zero host names (Babbie, Oreb,
    Mani), zero private repository names (sigil-workings, weforge-infra ...)
    ... in weforge-method prompts, skills, or ADRs".
- **What is wrong:**
  - The spec is public in weforge-method. The 2026-12-12 decision ("what public
    text says of the operator") keeps out personal details and motivations,
    and the phrases describe the operator personally.
    The derivation skill asks for the same.
  - Separately, no record forbids naming hosts or private repositories in ADRs.
    Babbie appears in at least seven weforge-method ADRs (0002, 0019, 0024,
    0031, 0034, 0036, 0039), and the spec itself names sigil-workings,
    weforge-infra and pentaxis93-nix-config throughout. The test that exists
    (`tests/liaison.rs::the_prompt_names_no_tool_host_person_or_path`) covers
    the liaison's prompt only.
- **Why it matters:**
  - A spec binds the city. An invented rule will be enforced on the new ADR
    and docs, with no reason behind it (2026-12-14: a rule binds only by a
    load-bearing reason).
  - The personal detail becomes permanent public history.
- **Change:**
  - Restate Decision 1's question and options in engineering terms: a daily,
    time-tied job against an asynchronous queue, and a private-repository
    reach. The choice and reason still stand.
  - Narrow the constraint to what exists: the liaison's prompt test, no store
    IDs, nothing private.
- **How sure:** Medium on the personal detail. High on the invented rule.
- **Checked against:** wf-7ckc 2026-12-12 01:41; SKILL.md "Write for where the
  spec lands"; `grep -l Babbie docs/adr`.

### 12. Should-fix: the fresh-restart discipline collides with the operator's live window

- **Where:** §3.4, "the desk sets <slug> down, checks desk boundary ..., and
  triggers a fresh start before taking up the next slug". §3.6 Step 3, the
  operator working in Remote Control.
- **What is wrong:** A restart ends the conversation, and the operator's Remote
  Control view of it with it. Suppose the operator opens a window while slug A
  is in hand and asks for slug B's packet, or returns slug B's spec. The spec
  doesn't say whether serving the operator needs a take-up, or whether the desk
  may restart mid-window. The liaison's own fresh-start skill says to tell the
  operator first when a conversation is under way. Meanwhile
  `gc runtime request-restart`, the actual mechanism, is never named.
- **Why it matters:** Item 3 (the operator works with the desk directly) and
  item 8 (one thread at a time) meet here, and a capable reader could resolve
  it either way.
- **Change:**
  - Say that listing, handing out a packet and receiving a return need no
    take-up.
  - Say that the desk never restarts while the operator is in a conversation
    with it.
  - Name `gc runtime request-restart` behind the desk's own boundary check.
- **How sure:** Medium.
- **Checked against:** `skills/fresh-start/SKILL.md`; `gc runtime
  request-restart --help`.

### 13. Minor: ambiguities and stale or wrong details a plan would trip on

- **The alone-change route.** §3.6 Step 1 names a state `waiting_alone_hand`
  that isn't among the ten states. It offers three alternatives joined by "or",
  then a "Refinement: Even simpler ...", which is draft reasoning left in the
  spec. Answered from silence #5 settles on the Mayor dispatching a hand. Say
  only that.
- **The hardcoded model.** The city.toml patch writes
  `option_defaults = { model = "claude-opus-5-5", effort = "high" }`, while
  Constraints say that neither the program nor the agent "hardcodes model
  names or overrides capacity.toml". Copying the liaison's patch is the city's
  present practice (weforge-method's model policy, with kinds, is mid-cutover:
  city commits afa80fa and 375480b). Say so, rather than claiming zero
  hardcoding.
- **Part 2 spans three repositories** (pentaxis93-nix-config, weforge-infra and
  the city). The method and CONTRIBUTING want one part to a repository. Split
  it, and drop the host parts if finding 14 is taken.
- **The rebase coordination is stale.** Part 1's "Coordinate rebase with
  packet-builder on Cargo.toml, tests/version.rs, docs/delivery.md ..." no
  longer applies: packet-builder Part 1 is merged on main (PROGRAMS is 22,
  weforge-packet is listed, docs say "twenty-two"). Only Parts 2a and 2b
  (wf-8arm.4, wf-8arm.5) remain, and they are city and host work. The next
  free ADR number is 0050, since 0047-0049 exist.
- **ADR attribution.** §5.1 says "per weforge-method ADR 0001 / ADR 0007".
  ADR 0001 is "record architecture decisions" and has no bearing on model
  versions. ADR 0007 is the right one.
- **The "as packet-builder already wired them" claim.** Decision 1, Option A
  says this of the circle's formulation packet. Part 2a, which wires it, is
  open, and weforge-packet isn't installed on Babbie yet. "As packet-builder
  designs them" would be accurate.
- **How sure:** High on each.
- **Checked against:** `tests/version.rs`, `docs/delivery.md`, `ls docs/adr`,
  `bd list -l packet-builder`, `/run/current-system/sw/bin`.

### 14. Minor: the transport invents a root helper where a standard setting may do, and misses a simpler return path

- **Where:** §3.6 Step 3.2, "a narrow root helper
  /run/wrappers/bin/weforge-taildrop-send ... [unverified]". Also Step 3.4,
  "Taildrop receive service lands files into ... inbox/ [unverified]".
- **What is wrong:**
  - The helper is invented, though marked unverified, as an example.
  - Tailscale's conventional way to let one user run `tailscale file cp` and
    `tailscale file get` without root is its operator setting
    (`tailscale set --operator=<user>`). Babbie's prefs currently set none.
  - Separately, the sessions on Babbie carry the account's claude.ai
    connectors by default. The private pack turns them off for its own session
    as an exception, and this review session has Google Drive. So the desk may
    be able to read the exported Doc from Drive when the operator names it,
    with no file transport and no inbox watcher at all.
- **Why it matters:** A root wrapper in host security configuration is the most
  expensive and riskiest part of Part 2. The inbox watcher is the only new
  waking mechanism (finding 3).
- **Change:**
  - Put the operator setting first as the plan's candidate, and keep a wrapper
    only if that setting is refused.
  - Name the Drive read as the first return path to check, with the chat paste
    as the fallback.
  - Drop the inbox and its watcher if either path works.
- **How sure:** Medium on the Tailscale setting (I didn't test it on Babbie).
  Low-medium on the connectors reaching a named session (I saw them in a
  session under the liaison's directory, not in a named session's start).
- **Checked against:** `tailscale debug prefs` (no operator user); the private
  pack's agent.toml env comment; this session's tool list.

### 15. Minor: completion leans on the operator's window, and the sample record reads as fact

- **Where:**
  - Completion 4: "At least one live queued change has completed a full pass
    ... operator return (or alone route where applicable) ...".
  - §3.7 sample row: `"slug": "design-desk"`, `"app_model": "Gemini 4
    Carbon"`, `"packet_bytes": 198400`, `"approved_at":
    "2026-12-19T20:15:00Z"`, and the rest.
- **What is wrong:**
  - **Completion.** The change's close then waits on an operator window or on
    a Mayor-dispatched alone derivation. Say that either route closes it, so
    the operator isn't made a gate on the desk's own completion.
  - **The sample row.** It is this session's own record (Answered from silence
    #14 backfills it). Its figures are invented: the packet is 434,224 bytes,
    and the approval and return times haven't happened. A plan that backfills
    "this session's record" may copy them. Mark it as illustrative, and take
    the backfill from the packet ledger and the review.
- **How sure:** High.
- **Checked against:** `wc -c` of the packet.

### 16. Minor: chat residue in the record

- **Where:** Decision 2, "Question put", quotes the designer's own message,
  including "Shall I record Option D as your decision ... so I can stamp the
  spec's Status: line accurately and deliver the full exportable spec
  document?"
- **Change:** Keep the question, the options and the choice. Drop the
  conversational turn.
- **How sure:** High.

## Ground truth: what held, what is false, what is invented

**Held (checked live):**

- **Repository layout and CLI.**
  - The `gc weforge-method packet build` flags (`--question`, `--kind` with its
    four kinds, `--dest`, `--slug`, `--repo`, `--out`, `--max-file-bytes`,
    `--allow-private` refused for a public destination with exit 3).
  - `packet audit <id> --spec`, `packet miss add` with source
    `designer-unverified`, and the exit codes 0/1/2/3.
  - Packet file names `<id>-packet.md` and `-part<N>.md`, ids `pkt-<date>-...`,
    and the token estimate bytes/4 rounded up.
  - `packets.toml` and `derivation_method_file`; packet-builder's Part 2a/2b
    split and the dependency of design kinds on 2b.
- **The city's configuration.**
  - The `.gc/weforge-packet` and `.gc/weforge-capacity` directories.
  - city.toml: the routes include; `CLAUDE_CODE_SUBAGENT_MODEL` set to
    Sonnet 5.5; the Mayor and liaison patches with
    `--name/--remote-control`; `WEFORGE_WAKE_QUIET = "15m"`.
  - capacity.toml: `[groups.review]` min/max heavyweight;
    `[meters."claude:Fable"]`; the model ids; `brainstorm_cost`.
- **The pack's tests, programs and documents.**
  - PROGRAMS is 22 on main, and `--version` prints
    `<program> <commit> <version>`.
  - These tests exist: `tests/liaison.rs::the_prompt_names_no_tool_host_person_or_path`,
    `tests/pack.rs::the_documents_name_every_program_the_package_installs`,
    the em-dash check in `tests/pack.rs`, and `tests/skills.rs`'s front-matter
    and plugin-name checks.
  - `ROUTE_DIRS` includes `agents/`, and `docs/delivery.md` has the count word
    and the `command -v` list.
- **weforge-item.**
  - The liaison-only gate and the exit 3 refusal of a second item in hand
    ("for that party").
  - The liaison prompt's bead-close rule (quoted correctly), and its packet
    bullet in `## What you do`.
- **The ADRs cited.** weforge-commons 0003, 0008, 0012, 0014, 0015, 0016,
  0037 and 0040 all exist and say what the spec uses them for. So does
  weforge-method ADR 0046, which is correctly restated.
- **gc.** The version string matches. `gc mail send --notify` and `--dedup`
  behave as quoted.
- **The queue.** The three briefed changes exist, each with an open brainstorm
  bead.
- **Standing decisions accurately restated:** #2, #3, #5, #9, #11 and most of
  #12; #6 apart from a word.

**False:**

- §3.2: the named session is "the sole session form ... both woken ... and
  reachable" (finding 2).
- §3.5: wake-sweep "nudges/mails design-desk" when desk state is quiet
  (finding 3).
- §5.3: no CONTRIBUTING change is needed (finding 5).
- Decided before #1: "a session" where the record says "a hand" (finding 2).
- Decided before #10: wake_mode fresh as an operator decision (finding 6).
- Decided before #7: "orchestration" (finding 7).
- Constraints: no host or private repository names in ADRs (finding 11).
- §5.1: ADR 0001 on model versions (finding 13).
- Option A: "already wired" (finding 13).

**Invented** (none presented as existing except where noted):

- **Not marked unverified:** the wake-sweep desk case in §3.5, presented as
  existing.
- **Marked as examples:** `/run/wrappers/bin/weforge-taildrop-send`, a
  `desk-inbox` order, and a "Taildrop receive service".
- **Data:** the sample ledger figures.
- **Not a fact claim:** the `weforge-desk` command set is new by design.

## What is strong and should stay

- **Grounding in packet-builder.** Carbon read packet-builder's design and
  code closely. The flags, gates, ledger, audit and miss acts, and exit codes
  are all right. It refused an interim packet cutter, which honors ADR 0046,
  ADR 0048 and packet-builder's own triage, and it sequenced live cutting on
  Part 2b as a real dependency rather than a hold.
- **The division of work.** The Mayor opens and dispatches (the alone and
  pinch routes go back to the Mayor), the desk prepares, reviews and triages,
  and the liaison approves on a compact mail. Bead closes follow ownership.
  This matches items 1, 2 and 6 and the brief's boundaries.
- **Zero unasked gates for the cost record.** It renders the operator's
  Decision 2 faithfully in mechanism: an absent note is the normal state, and
  review never waits.
- **Interval taken as an architectural figure.** One thread in hand, each
  design in its own place, a restart between designs. These are the right
  instincts, even if the store should be beads (finding 4).
- **Honesty about gaps.** The `[unverified]` marking is honest for most
  repository gaps, and §13 is a usable plan checklist.
- **Mechanical public-text checks at ingest.** Store IDs and the required
  sections (2, 8, 12, 13 and 14).
- **Verified-model readback.** The reviewer's model is read back from the run's
  record before a review counts.

## Model quality (Carbon, first design)

- **Strong where it read.** Every claim about packet-builder, the tests and
  capacity.toml checked out, including small ones (ROUTE_DIRS, the em-dash
  test, bytes/4).
- **Weak at the edges of what it read.**
  - It asserted mechanisms it had not seen: the wake-sweep desk case, and the
    "sole session form" claim.
  - It cloned the structure of the packet-builder spec's "Decided before"
    section, then drifted from the record in ways that serve its design:
    "a session" for "a hand", "orchestration" added, wake_mode fresh made the
    operator's.
  - It padded: fourteen subcommands, a ten-state machine, a sample row with
    invented figures.
  - It left draft reasoning in ("Refinement: Even simpler ...") and chat
    residue in the record.
- **Compared with earlier Neon specs.** In the specs I have seen, Neon's errors
  were more often snapshot drift. Carbon's here are more often confident
  invention and over-building. The review count (16 findings, 3 blocking) is in
  the usual range.

## Verdict

**Approvable after revision.** The outcome is right in shape, and the
boundaries hold. Three blocking findings must be fixed first:

- the session declaration (1);
- the misquoted record and the false "sole form" premise (2);
- the records the change must amend (5).

Findings 3, 6, 7, 8, 9 and 10 are should-fix, and each is a contained edit.
Finding 4 is the one I would take if only one could be taken, but it is a
judgment the liaison may decline with a reason.

## What I could not judge

- **The session's own text.** I couldn't see it, so findings 10 and 16 rest on
  what the spec quotes of it.
- **Gas City behavior I didn't run.** Whether `gc mail send --notify` to an
  alias with no named session fails or does something else (finding 1 holds
  either way). Whether the claude.ai connectors reach a named session started
  by the controller.
- **Tailscale and Babbie's network.** Whether the operator setting is
  acceptable under the host's security decisions, and whether Babbie can
  receive Taildrop files at all.
- **Cost.** Whether a standing Opus session plus Opus triage costs more than
  the liaison spends on the same work today.
- **The model policy.** Where weforge-method's model policy (kinds) will land.
  A desk role would then take a kind rather than a city patch.
