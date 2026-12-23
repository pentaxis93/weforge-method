# design-desk: design

Date: 2026-12-19

Slug: design-desk

Home: weforge-method

Status: derived on 2026-12-19 with the operator in the chair, from the liaison's
brief of 2026-12-19 (the second derivation), in the Gemini app on Gemini 4
Neon. Reviewed on 2026-12-19 by Claude Opus 5.5 (the run's record shows
`claude-opus-5-5` on every turn) against the live repositories. Triaged by the
liaison, who took all twenty findings; the triage's changes are written into
this text. Approved by the liaison on 2026-12-19. Amended on 2026-12-23, on the
Mayor's word, to agree with derivation-desk: the in-city route, what the
returned text is kept for, the review's brief and report, the operator's
question and the triage. Corrected on 2026-12-23, by the Mayor's mail of that
day, after the built change's review: the close runs no `bd sync`, since the
bridge publishes the store and proxied mode refuses the command; the reviewer's
command follows `skills/harnesses`; and the clean start report's summary says
that every hand's bead has a session or names its wait. Corrected again on
2026-12-23, by the Mayor's mail of that day, after a second review: the close of
the brainstorm's bead is the hand's last act, and each of the liaison's replies
stands on that bead, under a fixed first line, before it is mailed, where the
hand reads it at a start.

Sources read at commits 8c38f373 (weforge-method, including
`skills/derivation/SKILL.md`), f494d4c7 (weforge-commons), 21434796
(weforge-city), the Gas City CLI help (1.5.1+7497), and the city's standing
decisions (read 2026-12-19T21:28:11Z); the review read the same commits and the
city's capacity state. Claims about the repositories, tools or host that these
sources do not establish are marked [unverified] and gathered under Unverified
repository claims (for the plan), so that the plan checks each against the
live system before building.

## Intent

The liaison serves one item at a time so that its conversation stays clear for
the operator's intent. Until now every change's design has passed through that
conversation: the liaison judged readiness, cut the packet, handed it to the
operator, received the returned spec, ran the review by another family, triaged
the findings and approved the spec. On busy days design waited behind unrelated
items, and heavy review and triage crowded the conversation kept for intent.

This change moves the operational work of a change's design onto the
brainstorm hand the Mayor already starts for each change, without building a
standing desk session, a new daemon or a new store. Each change's brainstorm
hand judges readiness, cuts and delivers the packet for the Gemini app, waits
across days without tripping the city's watch, takes back the exported spec,
runs a review by another family in the background under the city's model
policy, triages the findings, writes a durable session record as a structured
comment on the brainstorm phase bead, and sends the finished spec to the
liaison for approval. The liaison keeps only the approval of the finished spec,
because a spec binds the city, and the operator works directly with any
design's hand when they have a window.

## Decided and proposed

### Decided by the operator before this session

1. **A hand per design** (2026-12-19, recorded in the brief and reflected in
   the 2026-12-19 amendment to how a design is made). Each change's brainstorm
   hand is that design's desk; no standing desk session is built. Reason: less
   is better than building more internal machinery; the city already runs each
   brainstorm in a hand.
2. **Change designs only** (2026-12-19, in the first derivation). The desk's
   work is the designs of changes. The daily circle's packet for the Gemini
   app, and the landing of what comes back, stay where packet-builder designs
   them. Reason: separation of concerns and of privacy (design never needs to
   reach into a private repository for the circle's sake), a daily time-tied
   job kept apart from asynchronous design, and packet-builder's loop left
   untouched.
3. **Option D for the cost record** (2026-12-19, in the first derivation). The
   core workflow asks the operator for no cost input. Returning a spec is only
   handing back the spec; an absent note on the app's limits is the normal
   state, not a gap. The record takes what it can gather automatically, and the
   operator may add a note on the app's limits whenever one catches their eye.
   Reason: the city cannot act on the app's limit data automatically; it is
   advisory for the operator's own choice of model, and manual input on every
   session costs attention and never reaches full compliance.
4. **The principle of less internal machinery** (2026-12-19, standing
   decision, kind building internal machinery). Less is better than building
   more internal machinery. Where the work can be carried on what the city
   already has (its hands, beads, mail, existing programs and upstream
   mechanisms), it is carried there; new machinery (a program, a standing
   session, a store or a state machine) is built only where what exists cannot
   carry the work, and the design says why. It holds in general and is weighed
   by its reason, not applied as an absolute rule. Reason: internal machinery
   is expensive to maintain; everything the city builds must be kept working by
   its own sessions for its whole life, so a design is weighed by what it
   serves, how it connects, what it will cost and how long it lives, not by its
   build alone.
5. **How a design is made** (standing decision, 2026-12-16, amended
   2026-12-19). The decision of 2026-12-16, as the record words it: "A design
   whose principles are settled is made as a derivation-based design session
   on Gemini 4 Neon in the Gemini app, with the operator. The liaison sends a
   packet: the background, the operator's decisions with their reasons, the
   rules the design must obey and the code that enforces them, and the
   instruction to derive what can be derived and to list every answer that
   rests on no decision. A model of another family reviews the spec against
   the live repository; the liaison triages the review and approves the spec.
   In a pinch, when the operator's window will not open before the design
   holds up work that waits on it, the same session runs on Babbie as a city
   hand on Neon through the Antigravity CLI. This replaces the envoy brainstorm
   on Claude or Fable. Reason: Neon handles heavy design as well as Fable, at
   no practical cost in the app; derivation from settled principles is the
   envoy's real work and is done better in one pass; the operator is usually
   present for the few questions that are theirs; and the Anthropic allowance
   is kept for the Mayor and the liaison."

   The amendment of 2026-12-19, which leaves the rest standing, moves the work
   to a desk of its own that cuts the packets, receives what the app returns,
   runs and triages the review by another family, and records each session's
   model, its cost against the app's limits as the operator sees it, and the
   review's findings as the measure of quality; the operator works with the
   desk directly when they have a window; the liaison keeps the approval of a
   finished spec, since a spec binds the city; and a question in a design that
   no decision of the operator's settles goes to the operator, never answered
   by the desk's guess. Reason: the liaison's discipline serves one item at a
   time, so design passing through the liaison's context waits on every busy
   day; given a place of its own, design proceeds in the background without
   confusing the foreground while Gemini does the heavy lifting.
6. **The operator's decisions made in a derivation session** (standing
   decision, 2026-12-16). A decision the operator makes in a derivation session
   stands as theirs as the spec records it, with its recorded reasons, without
   later confirmation or restatement; the review by another family checks that
   the record says no more than the option chosen. Reason: reasons are
   articulated in the flow of the session and cannot be reconstructed
   afterwards; trust is built into the process.
7. **Who reviews a piece of work** (standing decision, 2026-12-11;
   weforge-commons ADR 0040). Every review of code, a plan, a spec or a
   handover is done by a model of another family than its author's, at the
   tier its kind of work takes, routed by capacity, and counts as another
   family's only where the run's own record shows the model that ran rather
   than the model requested. Reason: a mind of another family catches blind
   spots; dropping a single named provider gives flexibility in managing
   capacity and removes a special rule.
8. **How the city treats the operator's time** (standing decision,
   2026-12-09). Nothing the city asks of the operator needs an answer sooner
   than 24 hours, and the city never tracks when they are awake or asleep.
   Reason: humans and agents work on different time frames, and that
   asynchrony is fundamental.
9. **The operator's answer to an open question in an envoy brainstorm**
   (standing decision, 2026-12-12, narrowed by the 2026-12-19 amendment). The
   24-hour hold on spec approval is waived: the liaison approves once the
   review by another family has come back and been triaged. For design-desk,
   the 2026-12-19 amendment narrows open questions so that a question in a
   design that no decision of the operator's settles reaches the operator and
   is never answered by a guess. Reason: waiting on approval loses work time;
   for design questions, a desk's guess must not stand in for the operator's
   intent.
10. **A mechanism upstream Gas City already has** (standing decision,
    2026-11-17). Upstream Gas City is WeForge's anchor. Native is the default,
    and a deviation needs a good reason, recorded; existing rebuilds revert
    consciously after review. Reason: native mechanisms need no maintenance by
    WeForge, match what upstream users expect, and avoid unjustified
    divergence.
11. **Work in motion: the fewest arcs at once** (standing decision,
    2026-11-17, replaced 2026-11-18) **and what may stop work** (standing
    decision, 2026-11-28). Capacity is never left idle; within that, finish
    active arcs before starting new ones. The city has no holds: only a real
    dependency stops work, recorded so that every wait names something
    checkable. Reason: convert subscriptions into progress while keeping
    attention whole and avoiding stalls from holds that outlive their reasons.
12. **Single model authority, public text and test style** (standing
    decisions: 2026-11-19 no frozen-prose tests; 2026-11-27 American English and
    weforge-commons ADR 0037; 2026-12-11 latest model version; 2026-12-12
    public text carries engineering reasons only, never personal details;
    2026-12-13 `capacity.toml` is the one place that sets models; 2026-12-19
    serial comma; weforge-commons ADRs 0006, 0008 and 0012). Public text uses
    American English and the serial comma, names changes by slug and never by
    store ID, carries no private material or personal details, puts no model
    override outside `capacity.toml`, and adds no test that freezes prose
    wording.

Two decisions given after the derivation session and before this spec was
filed bear on it, and the spec follows them:

13. **A question in a design that only the operator can answer** (standing
    decision, 2026-12-19 23:15Z). Such a question waits for the operator's word
    with no deadline: it is made ready in the queue with the hand's
    recommendation, and the operator takes it when they come. It does not pass
    on the operator's silence under weforge-commons ADR 0016. Only that design
    holds. Where it holds up waiting work, the pinch route of how a design is
    made (2026-12-16) releases it: the design is derived in the city, its
    answers are labeled as answered from silence, and they come to the operator
    afterwards to correct. Reason: nothing is decided in the operator's name by
    their silence, and no clock runs on them (the queue is the buffer); with a
    hand per design the cost of waiting is contained to the one design, and the
    pinch route releases the one case that would hurt.
14. **The model of a design in the Gemini app** (standing decision, 2026-12-19
    23:20Z). The trial of Gemini 4 Carbon beside Neon is concluded: designs in
    the Gemini app run on Gemini 4 Neon, as the decision of 2026-12-16 says, and
    Carbon is used only where specific evidence justifies it. Reason: Neon is
    the more refined, post-trained version of Carbon, which is bigger, rougher
    and more expensive; on the paired trial of 2026-12-19 the two reached the
    same design, with Neon's tighter, more robust where things fail, and more
    honest about what it could not see.

### Decided by the operator in this session

1. **App-first route even with no open operator questions**
   - Question put: none put as a formal choice. After the initial grounding,
     the operator corrected the routing assumption carried from
     `skills/derivation/SKILL.md` part 1, which routed designs with no open
     operator question to run alone in the city.
   - Options, as put: none put formally.
   - Choice: a design goes to the Gemini app whenever the operator can carry
     it, even when no open question is the operator's. A design is derived
     alone in the city only in a pinch, when it holds up waiting work and the
     operator's window will not open in time.
   - Reason: the Gemini app costs the city nothing and the operator's part is
     mostly passive, while a derivation in the city burns the city's tokens
     (Antigravity is over its quota).
   - Since the session: nothing changed.
2. **Background execution of reviews by another family**
   - Question put: none put as a formal choice. After the initial grounding
     proposed running the review's command in a foreground call inside the
     hand's turn, the operator corrected that mechanism.
   - Options, as put: none put formally.
   - Choice: run the review in the background and let its exit wake the hand.
   - Reason: reviews take longer than a foreground command allows.
   - Since the session: nothing changed.
3. **The reviewer taken from the review's route**
   - Question put: none put as a formal choice. The operator set the rule for
     choosing the reviewer during the grounding's confirmation.
   - Options, as put: none put formally.
   - Choice: take the reviewer from the review group's current route, skipping
     the author's family. If the hand revises a spec beyond the findings, the
     second review excludes the hand's family as well.
   - Reason: the meters are the Mayor's to judge.
   - Since the session: the triage binds the rule to the city's model policy,
     which replaces the review group's route as the place a reviewer is routed
     from (Design, section 5). The rule's substance (route first, the author's
     family skipped, the meters the Mayor's) is unchanged.
4. **A structured bead comment weighed before a new file store; the
   publicity of notes on the app's limits**
   - Question put: none put as a formal choice. The initial grounding
     contrasted keeping the session record on the brainstorm bead with a new
     city-local file under `<city>/.gc/`, on the assumption that raw notes on
     the app's limits might be private.
   - Options, as put: none put formally; the grounding contrasted bead and spec
     storage with a new city-local append-only file.
   - Choice: weigh a structured comment on the brainstorm bead for the session
     record before any new file store, by the smallest-change test; notes on
     the app's limits are not private.
   - Reason: less internal machinery (the smallest-change test), and notes on
     the app's limits carry no privacy restriction that would force them out of
     the city's store.
   - Since the session: nothing changed.

### Proposed by this design

1. **No new program, standing session or store.** Carry the whole design
   workflow on what the city has: the Mayor's brainstorm hand
   (`weforge-method.hand`), a new pack skill (`weforge-method.design-desk`),
   the existing packet builder and Taildrop, the existing Google Drive
   connector, a detached background run of the existing harnesses under the
   city's model policy with `gc mail send --notify` on exit, `gc mail send
   --notify` for approval, and a structured `Design session record` comment on
   the `phase:brainstorm` bead.
2. **One wait the existing wait record carries, and the sweep's existing
   pass-over honoring it.** A brainstorm hand's wait on its owner or on the
   liaison is one key in the `weforge.wait.*` record that `src/wait.rs` owns,
   written by `gc weforge-method wait` and passed over by the sweep where it
   already passes over a proposal that waits for its owner. A wait on a
   background run is the bead `blocked` with a due time. The plan tries
   upstream's `gc session pin` and `gc session wait --on-beads` first.
3. **A `Works: alone` charge that the operator can still enter.** Charge a
   design's brainstorm hand `Works: alone` so it cuts and delivers the packet
   at once, without waiting for the operator to open it in Remote Control, and
   amend the hand's prompt so the operator can still speak to it there and give
   it decisions or a returned spec, and so a hand restarted while its bead
   waits finds the bead it holds.
4. **The hand and the reviewer on the city's model policy.** The hand runs at
   what the policy gives its kind; the reviewer's model and effort come from
   the policy, and the hand chooses only the reviewer's provider, by family.
   The design proposes, for the operator's table, a lighter tier for a hand
   that coordinates while the app designs (For the operator).
5. **A clear contract for derivation-desk.** Specify what derivation-desk must
   change in `skills/derivation/SKILL.md` without editing that skill here.

## Design

### 1. Home and scope

The change's home is weforge-method, because most of the change lands there:
the new design-desk skill; changes to `agents/hand/prompt.template.md`,
`agents/liaison/prompt.template.md`,
`template-fragments/weforge-method-mayor.template.md`,
`skills/handover/SKILL.md` and `skills/packet/SKILL.md`; and the wait record's
one new key in `src/wait.rs` and `gc weforge-method wait`, honored by the
sweep in `src/wake.rs` (weforge-commons ADR 0003). Companion changes land in
weforge-city (`AGENTS.md`, and host or city configuration only if the plan
finds the Drive connector or the Taildrop target needs it) and in
weforge-commons (`CONTRIBUTING.md`).

Scope and the public-only boundary (requirement 8): design-desk handles change
designs only; the daily circle's formulations stay with the liaison and
packet-builder. Every packet sent to the Gemini app carries public tracked
source only, and every spec derived through the app is public. A change whose
design needs private source (such as weforge-infra or weforge-internal, whose
specs stay private under weforge-commons ADR 0006) sends no private source to
the Gemini app: it runs inside the city on Babbie, reading live checkouts, or
uses the app only where public source alone suffices. This keeps requirement
8, weforge-commons ADR 0006 and weforge-method ADR 0048 without widening
private reach.

### 2. Opening, the hand's charge and model, readiness and route

**Opening the change (the liaison to the Mayor).**

- When a change's principles are settled in the operator's conversation, the
  liaison writes the handover (`weforge-method.handover`) and mails `mayor`
  with `--notify`, carrying the change's public brief, the operator's
  decisions with dates and reasons, and a note only if the design is already
  in a pinch.
- The Mayor opens the epic and the phase beads (`phase:brainstorm`,
  `phase:plan`, `phase:build`, and `phase:deploy` where needed) in the city's
  scope.
- The Mayor sends the liaison no routine mail that the brainstorm hand is
  ready. The packet reaches the operator by Taildrop and the hand's Remote
  Control name is fixed by its slug, so such a mail would only wake the liaison
  for progress news. The Mayor mails the liaison at opening only where there is
  no room to open the brainstorm or the handover conflicts with the city's
  state.

**The brainstorm's gate and the hand's model.** The hand runs at what the
city's model policy gives its kind; this spec sets no tier for it. In a table
that holds `[policy]`, `gc weforge-method hand` takes a brainstorm hand's kind
from its bead's phase (`brainstorm` is `design`). Until the policy takes
effect, rig hands run on the city's default model. The Mayor's brainstorm gate
follows the model the hand actually runs on: it reads the meter of that
provider and tier, whatever it is.

A hand that coordinates while the app does the heavy design may not need the
design kind's tier. The design proposes a lighter tier (heavyweight) for such
a hand, for the operator's table, with its reason: the heavy work runs in the
app, and the Anthropic allowance is kept for the Mayor and the liaison
(2026-12-16). Until the table says so, it is reached only by the Mayor's
one-tier move at the start (`gc weforge-method hand … --move down --reason
<text>`) where the Mayor judges it right. `capacity.toml`'s `brainstorm_cost`
and its schema are unchanged.

**Charging the brainstorm hand.** The Mayor writes the charge record on the
`phase:brainstorm` bead in the city's scope:

```text
Charge for <alias>
Works: alone
Charge: below
Design-desk brainstorm for <slug> (home: <repo>). Follow `weforge-method.design-desk`.
The change's public brief and the operator's decisions are on the change's epic in the city's scope.
```

- **Why `Works: alone` and not `Works: with a person`.** A `Works: with a
  person` hand stops at its prompt's step 2 and waits for the person to speak
  before reading what the charge names, and the Mayor answers no permission
  prompt in it. A design's hand must read the handover, check readiness, cut
  the packet and deliver it as soon as it starts, so that the packet already
  waits when the operator's window opens. `Works: alone` gives that start and
  lets the Mayor answer routine prompts in unattended steps, while the hand
  stays an interactive session the operator can open by name (`<slug> · <rig>`
  or `<slug> · city`) in Remote Control.
- **The operator's entry into a hand that works alone.** The hand's prompt
  today says a hand that works alone records no decision as the operator's and
  tells the operator nothing. The change amends it: where the operator enters
  a hand's session directly (a design's hand in Remote Control, say), the rule
  on what crosses applies to what they give there. The hand works with them,
  takes a returned spec or an answer to an open question, and records on the
  phase bead, with its reason, each decision they give in that session.
- **A restarted hand finds the bead it holds.** The hand's first step is
  `gc hook --claim --json`, and a hand's hook takes ready work only; a bead
  whose status is `blocked` is not ready. A hand restarted while its design
  waits would therefore find nothing and say it waits for its charge. The
  change amends the prompt's step 3: when the claim returns no bead, the hand
  checks the city's scope, and its rig's where it runs in a rig, for a bead
  assigned to its alias that is in progress or blocked. Finding one, it reads
  it whole with its comments, states in one line which charge it holds and
  which wait, and idles without repeating finished steps, such as cutting the
  packet again.
- **The Mayor assigns and starts.** The Mayor assigns the `phase:brainstorm`
  bead to `<alias>` and starts the hand with `gc weforge-method hand <rig|city>
  <slug> [--repo <path>] --no-attach`.

**Rig hands and city hands.** Claude opens Remote Control under `<slug> ·
<rig>` or `<slug> · city`; the phone handover uses Claude until access to a
city-launched Codex thread is verified (`commands/hand/help.md`). Today rig
hands run on Claude, and `city.toml` patches every city hand onto Codex, so a
change homed in a repository no rig holds cannot be reached from the phone.
Until the model policy takes effect, the brainstorm for such a change runs in
a rig hand: the Mayor chooses the rig, and the design is staged on a branch
there. No new mechanism is built for it. This is temporary: once the policy
lands, a hand's provider comes from the table (a `Works: alone` charge takes
the kind's provider, and a `Works: with a person` charge takes Claude), and
the staging is no longer needed. Whether a Codex hand has the Drive connector
stays [unverified].

**Readiness and route** (in the hand, by `skills/design-desk/SKILL.md`):

1. Claim the `phase:brainstorm` bead (`gc hook --claim --json`), read the bead
   and its comments, read mail with `gc mail read`, and read the change's epic
   and `skills/derivation/SKILL.md`.
2. Test that the principles are settled: every principle the design rests on
   has a cited source (an operator's decision with its date and reason, a
   standing decision, an ADR or a repository rule). A principle still
   unsettled is a question only the operator can answer: the hand does not
   guess and cuts no packet, and the question goes to the operator as section
   6 says.
3. Choose the route (the operator's decision 1 in this session):
   - **The app route** (the default): the design goes to the Gemini app
     whenever the operator can carry it, even when no open question is the
     operator's.
   - **The in-city route:** where the designer needs material that may not go
    outside the host, the hand derives the design in the city from the live
    checkouts and cuts no packet. It is not a pinch: the operator's questions
    still go to the operator.
  - **The pinch route** (the exception): where the design holds up waiting
     work and the operator's window will not open in time, the derivation runs
     in the city, as the decision of 2026-12-16 words it: on Neon through the
     Antigravity CLI. The hand starts it in the background under the same
     bounded wrapper as the review (section 5), with the bead `blocked` and a
     due time, and the hand follows `skills/derivation/SKILL.md` "With no one
     in the chair". Its answers to questions that were the operator's are
     labeled as answered from silence and come to the operator afterwards to
     correct (2026-12-19 23:15Z). Its spec enters the same review, triage,
     session record and approval below. The Mayor calls the pinch, at opening
     or later by mail with `--notify` to a hand that waits on the operator,
     where waiting work is held behind the design.

### 3. The packet out and the spec back

**Cutting the packet.**

- The hand writes the derivation brief (by `skills/derivation/SKILL.md` part
  1) to a file in the scratch directory under the change's slug, as `gc
  weforge-method close --help` describes it (`/var/mnt/scratch/<slug>/`
  [unverified] as the exact layout).
- Once packet-builder's part 2b lands, the hand runs `gc weforge-method packet
  build --kind <kind> --dest <home> --slug <slug> --question <brief-file> …`.
  Because `<home>` is declared `public = true` in `<city>/packets.toml`, the
  packet builder enforces public-only files by default, redacts store IDs from
  beads and standing decisions, embeds `skills/derivation/SKILL.md` whole with
  its commit, and refuses `--allow-private` with exit 3.
- Until part 2b lands (the pinned pack has no `packet` command, and the city
  has no `packets.toml`), the hand assembles the plain-text packet by hand by
  the same rules: public tracked files only, at pinned commits, each headed
  with its repository, path and commit; the whole `skills/derivation/SKILL.md`
  with its commit; the whole standing-decisions record with store IDs
  redacted; no private material or personal details.

**Delivering the packet to the operator.**

- The hand copies the packet's plain-text files to the operator's phone with a
  non-interactive `tailscale file cp <packet-file…> <phone-target>:`, where
  `<phone-target>` comes from the city's or host's configuration [unverified],
  never written into weforge-method. The account is not made Tailscale's
  operator; `tailscale file cp` already runs non-interactively.
- The hand notes the packet's name, its pinned commits and its path on Babbie
  in a comment on the `phase:brainstorm` bead (so the operator can also open it
  from a workstation), records the wait on its owner (section 4), and ends its
  turn. No alert is sent: Taildrop delivers the file passively, and nothing
  the operator did not ask for waits on them.

**Receiving the spec back.**

- After the derivation in the Gemini app and "Export to Docs", the operator
  opens the design's hand in Remote Control (from the phone or a workstation)
  and sends one short message naming or linking the Google Doc, with a note on
  the app's limits if one caught their eye; no cost note is asked for. From a
  workstation they may equally paste the spec or give a local file's path.
- **Why no Drive polling order.** A polling order would add internal
  machinery (unattended Drive access outside the existing connector, polling
  state, fragile title-to-slug matching and its failure watch) for a stopgap
  transport that repository mirrors will replace (ADR 0046). One line sent to
  the hand meets requirement 3 (the operator works with a design's hand
  directly), requirement 5 (the message opens the hand's turn), Option D and
  the principle of less internal machinery.
- **Reading from Drive.** The hand reads the Google Doc as plain text through
  the account's existing Google Drive connector. Whether a hand the Mayor
  starts has that connector is [unverified]; the plan checks it first and, if
  hands lack it through their launch or MCP configuration, exposes the existing
  connector to them rather than building a Drive client. A hand that lacks the
  connector says so in one line and takes the text pasted or Taildropped, or
  asks the liaison to fetch it.
- **The intake pass.** The hand first keeps the untouched text as received as
  `returned-spec-raw.txt` in the change's scratch directory, to check the
  hand's intake repairs against the text as it came back. It is not evidence
  for the operator's decisions; a transcript or another record made apart from
  the spec is. "Export to Docs" strips the
  Markdown heading marks and can drop the `$`-expansions and words of a code
  span, so the hand restores the heading levels of `skills/derivation/SKILL.md`
  part 3 and checks every code span and command against the raw export and the
  live tools, restoring what was lost, without changing any decision record or
  technical content. It then runs the privacy and style check (requirement 8):
  no personal details or motivations of the operator, no store IDs, no private
  repository paths or contents, no named library books, American English
  spelling and serial commas.
- **The app's model.** Only where neither the spec's `Status:` nor the
  operator's message names the model that ran in the app does the hand ask, in
  one line, which model it was, since the session record needs it
  (requirement 6). Otherwise it asks the operator nothing at drop-off.
- The hand commits the draft spec to
  `docs/superpowers/specs/<date>-<slug>-design.md` on the change's branch in
  `<home>`, replacing any superseded spec there, and goes on to the review.

### 4. Multi-day waits, the city's watch and turns opened on arrival

Every asynchronous wait in a design hand's life is recorded on its
`phase:brainstorm` bead, so that the city's watch tells a real wait from a
stuck or crashed hand and nothing waits silently.

**What the watch does today** (`src/wake.rs` at 8c38f373). The sweep reads a
live idle hand that works alone as quiet past the limit unless its bead waits
on what the store records (`waits_on_store`: a `blocked` status or an open
blocking edge). It reads a hand that holds a claimed bead and has no session,
or a stopped one, as gone, whatever its wait, and the boot report lists such a
hand as a failed check. A bead whose proposal waits for its owner
(`weforge.wait.proposal`, read by `wait::Record`) is passed over by every case:
the hand that holds only such beads is neither quiet nor gone, and the boot
report's list of hands with no session leaves it out.

**The waits:**

| Wait | Bead status | The wait's record | Due time | What wakes the hand | How the sweep reads it |
| --- | --- | --- | --- | --- | --- |
| On the operator's window or answer | `blocked` | the new key, value `owner` | none | the operator's message in Remote Control, or mail with `--notify` (the liaison with an answer, the Mayor calling the pinch) | passed over, live or not; the boot report gives it an informational line where the hand has no session |
| On a background run (the review, or a pinch derivation) | `blocked` | none | the run's bound plus 15 minutes | the wrapper's exit mail with `--notify` | waiting while live (`blocked`); past the due time the dated check mails the Mayor |
| On the liaison's approval | `blocked` | the new key, value `liaison` | none | the liaison's mail with `--notify` on approval or a request for revision | passed over, live or not |

**The wait record's new key.** One key in the `weforge.wait.*` record that
`src/wait.rs` owns and alone reads and writes (named here
`weforge.wait.on` [unverified] as the final name, which the plan settles),
with the value `owner` or `liaison`. `wait::Record` reads it, and the sweep
honors it at the point where it already passes over a proposal that waits for
its owner, so a hand that holds such a bead is neither quiet nor gone, live or
not. The hand writes and clears it through `gc weforge-method wait`, extended
with a form for a hand's wait (the plan settles its flags). No bare
`weforge.wait` key is added beside the namespace, since two vocabularies of
"wait" in one namespace would be misread. A background run's wait needs no key:
`blocked` already reads as waiting for a live hand, and the due time catches a
run that never returns.

**The boot report.** Because a passed-over bead leaves the boot report's list
of hands with no session, the boot report gains one informational line, kept
apart from its failed checks, for an owner wait whose hand has no session, so
the Mayor can start the hand again with `--no-attach` and restore its Remote
Control presence.

**Upstream first** (2026-11-17). Before building the key and the line, the
plan tries what Gas City 1.5.1 already has: `gc session pin <alias>` on a
waiting hand, which may bring it back after a controller start with no Mayor
step, and `gc session wait --on-beads … --note`, which wakes a session when a
bead closes. bd's human gate is not used: its stale-gate order would re-mail
at every interval through a wait of days.

**The room case.** The sweep's design room case (`room_design`) reads a
change in its brainstorm stage as a change that waits for its brainstorm and,
while the design meter reads behind, mails the Mayor that opening its design
phase is theirs. With designs waiting days on the operator, that mail would
tell the Mayor to open a phase already open. The room case passes over a
brainstorm whose bead waits on its owner.

**A guaranteed wake on mail** (requirement 5). `gc mail send --notify`
requests a recipient's turn and can request a wake for a non-running
recipient. Whether it wakes a live idle or non-running `weforge-method.hand`
(whose `agents/hand/agent.toml` sets `max_active_sessions = 0`) is
[unverified]; the plan verifies both states. If `--notify` alone does not wake
a hand reliably, the sweep's existing owed-turn rule (which opens the turn of
an idle Mayor or liaison with mail from others unread past two minutes)
extends by one rule to a charged hand.

**The departure ledger.** Any new rule in the sweep is recorded in
`docs/upstream/departures.md` with its reason and the upstream capability that
would retire it (ADRs 0033 and 0049).

**Waking from a wait.** When any wait ends, the hand clears the wait's key
(through `gc weforge-method wait`) or the due time (`bd update --due ""`),
sets the `phase:brainstorm` bead back to `in_progress`, and marks the waking
mail read once handled.

### 5. The review by another family: the reviewer and the background run

**Choosing the reviewer** (the operator's decision 3 in this session, under
the city's model policy). The hand chooses only the reviewer's provider, by
family (who made the model, weforge-commons ADR 0040). Model and effort are
never the hand's to choose.

1. The excluded families: for a first review, the author's family (Google for
   a derivation in the Gemini app or on the pinch route, and the in-city run's
   on that route); for a second review,
   required by `skills/derivation/SKILL.md` part 5 when the hand revised the
   spec beyond what the findings asked, the author's family and the hand's.
2. The provider: the review's route provider, or the provider the kind is tied
   to, unless it is in an excluded family. Where it is excluded and exactly one
   provider remains, the hand takes that one. Where more than one remains, or
   none, the hand asks the Mayor by mail with `--notify`, naming the excluded
   families, since the Mayor holds the meters; the bead waits `blocked` with a
   due time, as for a background run. The hand never reads the meters itself.
3. Model and effort come from the policy. `skills/harnesses` says which
   providers the pack starts, by `gc weforge-method policy run <kind>
   --provider <provider> -- <read-only arguments>`, which refuses model and
   effort overrides, and which are started directly, at the model and effort
   that `gc weforge-method policy resolve <kind> --provider <provider>` names.
   Which kind a spec's review takes (`review` or `critique`)
   the plan settles with the policy's owner, the Mayor.
4. While `capacity.toml` is in today's shape, the review group's current
   model is read from `gc weforge-method route show`, which reads the saved
   routes, and model and effort are passed as `skills/harnesses` says. A
   fallback to another model of the group checks first that `route show`
   reports the pair it picks as proven. No model ID is written into
   weforge-method (the decision of 2026-12-13).

**Running the review in the background** (the operator's decision 2 in this
session).

- By `skills/harnesses/SKILL.md` and the chosen harness's file: stdin from
  `/dev/null`, read-only against the live repository checkouts (never the
  packet), and no saved host harness setting changed.
- The hand writes the review's brief (the spec's path, the derivation brief,
  the operator's decisions as recorded with the standing decisions among them,
  the session's own record where one exists, and the live repositories to read
  with their paths, read as they stand when the review runs and not at the
  designer's commits) to the change's scratch directory, as
  `review-<n>-prompt.md`, each only as the derivation skill's part "What may
  go where" allows. The report gives exact evidence and stays in the change's
  scratch as a private record.
- The hand starts the review detached, without `GC_SESSION_ID`,
  `GC_SESSION_NAME`, `GC_ALIAS`, `GC_AGENT` and `GC_DIR` in its environment, as
  `close hand` starts its own child: Gas City's sweep of the process table
  ends a process that carries a closed session's `GC_SESSION_ID` as that
  session's orphan, so a review started with the hand's identity would die
  with the hand's session, and its exit mail with it. The wrapper holds:
  - a bounded timeout, so that a hung harness exits;
  - the capture of the review's final answer and its run record (including
    the output that shows the model that ran) to `review-<n>-out.md` and
    `review-<n>-meta.log` in the change's scratch directory;
  - an `EXIT` trap that runs whatever the exit code, or the timeout:

    ```sh
    gc --city "$CITY" mail send "$HAND" --from "review:$SLUG" --notify \
      -s "review $N finished for $SLUG (exit $rc)" \
      -m "exit=$rc out=$OUT meta=$META"
    ```

    `--from "review:$SLUG"` keeps the sender apart from the hand's own alias,
    so an unread-mail sweep reads it as mail from another sender.
- Before ending its turn, the hand writes a note on the `phase:brainstorm`
  bead naming review `<n>`, the provider and kind, and the scratch paths, and
  sets the bead `blocked` with its due time at the wrapper's bound plus 15
  minutes.
- When the exit mail opens the hand's turn, the hand reads the run's own
  record first for the model that ran (weforge-commons ADR 0040). A review
  whose model is of an excluded family, or cannot be shown from the record,
  does not count; the hand runs it again, or mails the Mayor where the harness
  misroutes.

### 6. Triage, the operator's questions, approval and the brainstorm's close

**Triage** (`skills/derivation/SKILL.md` part 5).

- The hand checks every finding against its evidence, the live files, the
  session's record or the brief, before deciding it: taken, taken another way
  (with the reason), or declined (with the reason). Where a finding it takes
  is that the brief frames the wrong problem, the hand corrects the brief and
  the design is derived again, with a further session record.
- The hand never reopens, or asks the operator to confirm, a decision recorded
  in the derivation session (2026-12-16).
- The hand revises the spec to the triage, writing each change into its body
  so that no section of exceptions governs it; adds `## The outside review`
  (the reviewer's model as the run's record shows it, the commits read, each
  finding and its resolution); updates `## Answered from silence` for each
  choice the triage introduced; updates `Status:`; and commits on the change's
  branch in `<home>`.
- If the revision changed the design beyond what the findings asked, the hand
  starts a second review in the background, excluding the author's family and
  its own.
- Once packet-builder's part 2b is active and the packet was cut by the packet
  builder, the hand runs `gc weforge-method packet audit <packet> --spec
  <spec-path>` and logs confirmed recall or precision misses with `gc
  weforge-method packet miss add`.

**A question only the operator can answer** (requirement 7; the decision of
2026-12-19 23:15Z). A question that arises outside the app session (at the
readiness check or in triage), that is the operator's, and that no decision on
record settles, is never answered by the hand's guess.

- If the operator is speaking in the hand's session, the hand puts the
  question there (the question, why it is theirs, the options with their
  trade-offs, its recommendation first), records the answer and its reason on
  the `phase:brainstorm` bead, and goes on.
- If the hand works alone, it writes the question in that form, with its
  recommendation, on the `phase:brainstorm` bead, records the wait on its
  owner (section 4), and mails `liaison` with `--notify` a pointer
  (`operator question: <slug>`). The liaison checks whether a decision on
  record settles it; if not, it takes the pointer as an item in its store and
  brings the question, with the hand's recommendation, at the operator's next
  exchange. No alert is sent unless the operator asked for one. The question
  does not pass on silence and is never put through escalate, since silence
  must not decide a design's question. The liaison records the operator's
  answer and reason on the `phase:brainstorm` bead and mails the hand with
  `--notify`. If the operator answers in the hand's Remote Control session
  first, the hand records the decision on the bead and mails the liaison so it
  closes its item.
- The bead's note and the pointer mail hold only what public text may; where
  the question cannot be put so, the hand stops and asks the Mayor.
- Only that design holds. Where it holds up waiting work, the Mayor releases
  it by the pinch route (section 2).

**Approval** (requirement 1). The approval is stamped in two commits, so that
no commit has to name its own hash.

1. When triage and revision are done, the hand commits the revised spec
   (`<approved-sha>`), writes the session record (section 7), and mails
   `liaison` with `--notify`:
   - subject: `approve spec: <slug>`;
   - body: the slug, the home repository, the branch, the spec's path,
     `<approved-sha>`, the review's paths in scratch, the reviewer's verified
     model, the finding counts and a triage summary (naming any finding
     declined or taken another way), and pointers to `## Answered from silence`
     and `## For the operator`.
   It records the wait on the liaison (section 4) and ends its turn.
2. The liaison takes the approval as one item in its store, checks the spec at
   `<approved-sha>` and the triage record for discernment and public text, and
   either:
   - approves: writes its approval comment on the `phase:brainstorm` bead
     naming `<approved-sha>`, and mails the hand with `--notify` (`spec
     approved: <slug> <approved-sha>`). By `skills/derivation/SKILL.md` part 5
     and the decision of 2026-12-12, approval does not wait for the operator to
     read `Answered from silence`; the liaison brings `Answered from silence`
     and `For the operator` to them at a natural point later; or
   - asks for revision: writes the corrections on the `phase:brainstorm` bead
     and mails the hand with `--notify` (`spec revision needed: <slug>`).
3. On approval the hand clears the wait, appends `Approved by the liaison on
   <date> at <approved-sha>` to the spec's `Status:` line and commits that one
   change (`<final-sha>`), rewrites the change's epic brief in the city's scope
   from the approved spec (home, ordered parts, completion condition, the
   spec's path on its branch), sends its outcome mail to `mayor` with
   `--notify`, which opens planning, and, as its last act, closes the
   `phase:brainstorm` bead with `<final-sha>` and `<approved-sha>` in its
   reason.

### 7. The session record

**A structured comment on the brainstorm bead, weighed against a new file
store** (the operator's decision 4 in this session):

| Dimension | Structured comment on the `phase:brainstorm` bead | New city-local file store (`<city>/.gc/…/sessions.jsonl`) |
| --- | --- | --- |
| Durability past the hand's close | kept in the city's store after the hand closes at merge | kept in `<city>/.gc/`, outside git and scratch |
| Readable by the liaison and the operator | directly, with `bd show` and `bd list --label phase:brainstorm` | needs the file's path and a JSONL parse |
| Privacy | notes on the app's limits are not private (decision 4); public-text rules already apply to beads | a privacy boundary the data does not need |
| Maintenance | no new file, lock, subcommand, schema migration or backup rule | a new format, a lock, backup coverage and an append writer |
| Comparison across sessions | filter comments opening `Design session record` across brainstorm beads (bd and jq) | a single-file scan |

**Decision:** the session record is a structured comment on the
`phase:brainstorm` bead in the city's scope, with a fixed opening line, as the
city's `Charge for <alias>` record has. Since notes on the app's limits are not
private, no privacy wall forces a separate file, and no storage machinery is
needed. If a query across many closed brainstorm beads ever becomes real
friction, a read-only report can read these comments without moving any data.

The comment's fixed form:

```text
Design session record
Slug: <slug>
Date: <YYYY-MM-DD>
Route: app | in-city | pinch
Designer model: <the model run in the app, or the verified model of the in-city or pinch run>
Packet: <packet name (files, estimated tokens) | hand-cut | none>
App limit note (Option D): <none | the operator's note>
Review #<n>: <verified reviewer model> (<family>) | <verdict> | blocking=<N> should-fix=<N> minor=<N> | taken=<N> other=<N> declined=<N>
Spec: <home>:<path> @ <commit>
```

- A design derived in the city from material that may not go outside the host
  has `Route: in-city` and `Packet: none`: its designer reads the live
  checkouts and no packet is cut.
- Further reviews add `Review #<n>:` lines, or a further `Design session
  record` comment where a second derivation runs.
- Under Option D, `App limit note (Option D): none` is the normal state, never
  a gap. A note the operator adds later, even after the brainstorm's close, is
  appended by the hand or the liaison as a short `Design session cost note`
  comment on the same bead (whether bd comments on a closed bead is
  [unverified] and checked by the plan).
- The comment keeps the rules of public text: the slug only, no store IDs, no
  personal details, American English and serial commas.

### 8. Readers of the changed flow, and what derivation-desk must make true

Every document or skill that describes the liaison-driven design flow must
reflect the new flow so no session follows stale instructions. The list below
is a floor for the plan, not a ceiling (an exhaustive list of readers across
the repositories is [unverified]).

- weforge-method:
  - `skills/design-desk/SKILL.md` (new): the brainstorm hand's whole
    design-desk procedure: the readiness test, the app-first route and the
    pinch, cutting and delivering the packet, the waits, the return through
    Drive and the intake pass, the reviewer's choice under the policy and the
    background wrapper, triage, the operator's questions, the session record,
    the approval's two commits and the brainstorm's close.
  - `agents/hand/prompt.template.md`: a hand that works alone works with the
    operator and records the decisions they give where they enter its session;
    step 3's search for a held bead when the claim is empty. The prompt stays
    provider-agnostic and general.
  - `agents/liaison/prompt.template.md`: `## What you do` moves the cutting of
    change-design packets to the brainstorm hand (`weforge-method.packet` stays
    the liaison's for the daily circle's formulations and other packets outside
    change designs), and says the liaison approves finished specs sent by
    brainstorm hands and brings a hand's question for the operator as an item
    at their next exchange.
  - `template-fragments/weforge-method-mayor.template.md`: the brainstorm gate
    following the model the hand runs on; the charge (`Works: alone`, the
    skill); no routine mail to the liaison that a brainstorm hand is ready; the
    pinch trigger (the Mayor releases a held design by the pinch route where
    waiting work is held behind it); the waits (starting an owner-waiting hand
    again after a city start); and answering a hand that asks which reviewer
    provider to use.
  - `skills/handover/SKILL.md`: a design's brainstorm uses `Works: alone` and
    `Charge: below`, keeping `Works: with a person` for an interactive shaping
    hand whose principles are not yet settled.
  - `skills/packet/SKILL.md`: the caller widens from the liaison alone to
    brainstorm hands cutting change-design packets and auditing and logging
    their misses; the daily circle's formulations stay the liaison's.
  - `src/wait.rs`, `commands/wait/help.md`, `src/wake.rs` (the hands case,
    the boot report and `room_design`), their tests, and
    `docs/upstream/departures.md`.
- weforge-city:
  - `AGENTS.md`, `## Sessions`: a design's hand works alone from the handover
    to the packet's delivery, waits for the operator's window, runs the review
    in the background and the triage, and closes its phase after the liaison's
    approval; the text no longer assumes every brainstorm runs interactively
    on Fable.
  - Host or city configuration, only where the plan finds it needed: the
    account's Drive connector for hands the Mayor starts, and the Taildrop
    target, declared in the city or host environment and not in
    weforge-method.
- weforge-commons:
  - `CONTRIBUTING.md`, moment 2 (the brainstorm): a derivation-based design
    runs in the change's brainstorm hand, which cuts its packet, runs the
    review and the triage, records the session on the brainstorm bead, and
    closes the phase bead once the liaison approves the finished spec.

**What derivation-desk must make true** in `skills/derivation/SKILL.md` (a
change of its own; this design does not edit that skill):

1. **Preparation and triage** (parts 1 and 5): name the change's brainstorm
   hand, not the liaison, as the session that runs the readiness check,
   prepares the brief and the packet, starts and verifies the review, triages
   the findings, revises the spec and records the session; keep the approval
   of the finished spec with the liaison.
2. **The route** (part 1): replace the rule that sends a design with no open
   operator question to run alone in the city. A design whose principles are
   settled goes to the external app whenever the operator can carry it, even
   when no open question is the operator's, and runs in the city only in a
   pinch, as the decision of 2026-12-16 words it: on Neon through the
   Antigravity CLI, when it holds up waiting work and the operator's window
   will not open in time.
3. **The reviewer** (parts 4 and 5): the reviewer's provider is chosen by
   family from the review's route or the kind's tie, skipping the author's
   family, and model and effort come from the city's model policy; the hand
   never judges the meters; and when a hand revises a spec beyond the
   findings, the second review excludes the hand's family as well as the
   author's.
4. **The operator's questions**: outside a pinch, any question no decision of
   the operator's settles reaches the operator, through the hand's session or
   the liaison's queue, and is never answered by a guess.

## Tests

By the decision of 2026-11-19, tests verify machinery, state transitions,
invariants and pointers, and never freeze the prose of
`skills/design-desk/SKILL.md`, `agents/hand/prompt.template.md`,
`agents/liaison/prompt.template.md`,
`template-fragments/weforge-method-mayor.template.md`,
`skills/handover/SKILL.md` or `skills/packet/SKILL.md`.

1. **The wait record** (`src/wait.rs`): the new key parses as `owner` or
   `liaison`, an ill-formed value reads as absent and is reported once, and
   `gc weforge-method wait`'s hand form writes it and clears it, writing
   nothing when run again.
2. **The watch** (`src/wake.rs`):
   - A live idle hand holding a `blocked` bead whose record waits on `owner`
     or `liaison`, or a `blocked` bead with a due time not yet passed, gets
     neither a quiet mail nor a gone mail.
   - A hand with no session holding a bead whose record waits on `owner` or
     `liaison` gets no gone mail; at a city start, an owner-waiting hand with
     no session appears in the boot report's informational line, not among its
     failed checks.
   - A `blocked` bead whose due time has passed draws the existing dated mail
     to the Mayor, so a lost background run never waits silently.
   - A claimed bead with no wait record and no session still draws the gone
     mail, keeping today's crash detection.
   - The room case does not tell the Mayor to open a design phase whose
     brainstorm bead waits on its owner.
   - If the owed-turn rule is extended to hands: a charged hand with mail from
     another sender unread past two minutes has its turn opened, and its own
     mail is ignored.
3. **The pack's invariants** (`tests/skills.rs`, `tests/liaison.rs`,
   `tests/pack.rs`, `tests/links.rs`, `nix flake check`):
   - `skills/design-desk/SKILL.md` passes the front matter, plugin reference
     and link checks.
   - `agents/liaison/prompt.template.md` still passes
     `tests/liaison.rs::the_prompt_names_no_tool_host_person_or_path`.
4. **The live end-to-end check on Babbie** (in Part 2, after the deploy):
   - Start a test brainstorm hand, cut a public-only packet, see Taildrop
     reach the phone, record the owner wait, and see across two sweeps (the
     hand live and idle, then its session stopped) that no quiet or gone mail
     is sent.
   - Confirm the Drive connector from a hand the Mayor started, restore the
     headings and code spans of an exported Doc, start a background review and
     see the wrapper's exit mail open the hand's turn, verify the run's model
     family from its record, write the session record on the
     `phase:brainstorm` bead, and see the `approve spec` mail open the
     liaison's turn and the `spec approved` mail open the hand's.

## The records

1. **One new ADR in weforge-method** (the next free number, 0050 at
   8c38f373), recording why design-desk runs on each change's existing
   brainstorm hand (`Works: alone`, enterable in Remote Control) with a pack
   skill and one key in the existing wait record, rather than a standing desk
   session, a Drive poller, a review daemon or a file store; the app-first
   route and the pinch as the decision of 2026-12-16 words it; the background
   review with its exit mail, the reviewer's provider chosen by family under
   the model policy (the hand's family excluded too on a second review after a
   revision beyond the findings); and the session record as a structured
   comment on the `phase:brainstorm` bead under Option D. It lists the
   alternatives declined (a standing desk session, a foreground review, a
   Drive polling order, a separate session store, a separate wait bead, a bare
   `weforge.wait` key, and meter judgment by the hand). It names no model ID or
   version.
2. **The pack's documents in weforge-method:**
   - `skills/README.md`: add `weforge-method.design-desk`.
   - `docs/upstream/departures.md`: the sweep's reading of the hand's wait (and
     the owed-turn rule for hands, if added), with its reason and the upstream
     capability that would retire it.
3. **The city's and the ecosystem's documents:**
   - weforge-city `AGENTS.md`: the brainstorm's description in `## Sessions`.
   - weforge-commons `CONTRIBUTING.md`: moment 2, the brainstorm.
4. **No change to weforge-commons ADRs or standing decisions.** Its ADRs
   (0003, 0006, 0008, 0012, 0016, 0037 and 0040) and the standing decisions of
   2026-12-19 already carry this design.

## The parts, in order

1. **Part 1 (weforge-method):** the skill, the prompt and document changes,
   the wait record's key with the sweep's reading of it, the tests and the
   ADR.
   - Adds `skills/design-desk/SKILL.md`; changes
     `agents/hand/prompt.template.md`, `agents/liaison/prompt.template.md`,
     `template-fragments/weforge-method-mayor.template.md`,
     `skills/handover/SKILL.md`, `skills/packet/SKILL.md`, `skills/README.md`
     and `docs/upstream/departures.md`; adds the ADR.
   - Adds the wait record's key to `src/wait.rs` and `gc weforge-method wait`,
     its reading at the sweep's pass-over point, the boot report's
     informational line and the room case's pass-over, with their tests
     (unless the plan finds upstream's `gc session pin` or `gc session wait`
     carries the case natively), and the owed-turn rule for hands if
     `--notify` does not wake hands on its own.
   - Waits on nothing: independent of packet-builder's part 2b and of
     derivation-desk; until part 2b lands, the skill's hand-cut packet serves.
     Changing `src/` needs a deploy on the host, and changing `agents/` opens a
     route audit.
   - Closes on `cargo test`, `nix flake check` (under `flock
     /var/mnt/scratch/heavy-run.lock`) and a review of the patch by another
     family.
2. **Part 2 (weforge-city and the deploy on Babbie):** the deploy, the city's
   documents, the connector and Taildrop wiring, and the live check.
   - Waits on Part 1's merge.
   - Deploys the updated weforge-method on Babbie by `docs/delivery.md` (`gc
     weforge-method pin --check` prints `level:`).
   - Changes weforge-city `AGENTS.md` (`gc lint .` passes).
   - Exposes the Drive connector to hands the Mayor starts and declares the
     Taildrop target, where the plan's checks find either missing.
   - Runs the live end-to-end check on Babbie.
3. **Part 3 (weforge-commons):** `CONTRIBUTING.md` moment 2.
   - Waits on Part 2's live check confirming the flow works as specified.
   - Changes `CONTRIBUTING.md` (the brainstorm) to match the live flow.
4. **derivation-desk, a sibling change in weforge-method:** already filed by
   the Mayor; it makes section 8's four requirements true in
   `skills/derivation/SKILL.md`. Neither Part 1 nor derivation-desk blocks the
   other, and both land before the whole derivation flow is called steady.

## Completion

Done when:

1. Part 1 is merged to weforge-method `main`, passes `nix flake check`, and is
   deployed on Babbie with `gc weforge-method pin --check` printing `level:`.
2. Part 2 (weforge-city `AGENTS.md` and any Drive or Taildrop wiring it needs)
   and Part 3 (weforge-commons `CONTRIBUTING.md`) are merged.
3. A real change's design has gone end to end on its own brainstorm hand
   without passing through the liaison's conversation except for the finished
   spec's approval: the packet cut and Taildropped; an owner wait across days
   or sweeps read as waiting, never quiet or gone; the spec returned from
   Google Docs and its intake pass done; the review run in the background on a
   provider of another family under the policy, its exit waking the hand, and
   the model that ran verified from the run's record; the findings triaged;
   the session record written on the `phase:brainstorm` bead under Option D;
   approval asked and given by mail with `--notify` and stamped in two
   commits; the epic's brief rewritten; and the `phase:brainstorm` bead closed
   with the spec's commits.
4. Every claim in Unverified repository claims (for the plan) has been checked
   against the live system and resolved in the plan.

## The outside review

Reviewed by Claude Opus 5.5, as the run's own record shows (`claude-opus-5-5`
on every turn), on 2026-12-19, against weforge-method `main` at 8c38f373
(the city's pin of the pack at c7eb8788 differs only in
`commands/policy/help.md`, in parts the review did not rely on),
weforge-commons `main` at f494d4c7, and the city at 21434796 with its capacity
state, the Gas City 1.5.1 and bd 1.3.2 help, and the city's standing decisions
and this change's beads. The review read two specs derived the same evening
from the same brief with the same corrections: this one, on Gemini 4 Neon, and
one on Gemini 4 Carbon. Its verdict took this spec as the base, because only it
makes the watch read a hand that waits days for the operator as waiting across
a controller start, and named what to graft from the other.

The liaison triaged the review and took all twenty findings. Four (3, 12, 13
and 14) concerned the other spec alone and fell away with this one as the
base. Each of the rest is written into this text:

1. **Blocking: the reviewer routed from today's table, which the model policy
   replaces.** Taken: the hand chooses only the reviewer's provider, by
   family, and asks the Mayor where more than one remains; model and effort
   come from `policy run`; the kind is settled by the plan with the Mayor;
   `route show` serves while the table is in today's shape (Design, 5).
2. **Should-fix: the hand's own model chosen outside the table.** Taken: the
   hand runs at what the policy gives its kind; the lighter tier is the
   design's proposal for the operator's table, reached meanwhile by the Mayor's
   move; the brainstorm gate follows the model the hand runs on (Design, 2;
   For the operator).
3. **The other spec's wait bead.** Fell away.
4. **Should-fix: a bare `weforge.wait` key beside the existing wait record.**
   Taken: one key in the `weforge.wait.*` record, honored at the sweep's
   pass-over point; the due time stays for a background run; the boot report's
   informational line stays; the plan tries `gc session pin` and `gc session
   wait --on-beads` first (Design, 4).
5. **Should-fix: a hand restarted while its bead is blocked finds no
   charge.** Taken: the prompt's step 3 searches for a held bead (Design, 2).
6. **Should-fix: the pinch route restated away from the record.** Taken: the
   decision of 2026-12-16 is quoted whole; the pinch derives on Neon through
   the Antigravity CLI (Decided, 5; Design, 2).
7. **Should-fix: the pinch as a long foreground run.** Taken: the pinch runs
   in the background under the review's wrapper (Design, 2).
8. **Minor here: the detached job carries the hand's session identity.**
   Taken: the job starts without the five session variables (Design, 5).
9. **Should-fix: the exit mail's command damaged by the export.** Taken: the
   command is restored, and the intake pass checks every code span against the
   raw export (Design, 3 and 5).
10. **Minor: an operator's question reaching them by alert.** Taken: the
    liaison brings it as an item at the next exchange, by the decision of
    2026-12-19 23:15Z; no alert unless asked (Design, 6).
11. **Minor: today's route is `route show`.** Taken, with the check that a
    fallback's pair is proven (Design, 5).
12. **The other spec's public-text constraint.** Fell away.
13. **The other spec's brainstorm-close steps.** Fell away.
14. **The other spec's Gemini review model.** Fell away.
15. **Minor: the room case is a reader.** Taken: it passes over a brainstorm
    whose bead waits on its owner (Design, 4; Tests, 2).
16. **Minor: the Mayor's fragment lacks the pinch.** Taken (Design, 8).
17. **Minor: no step obtains the app's model.** Taken: the one-line ask, only
    where neither `Status:` nor the operator's message names it; `Status:`
    names Gemini 4 Neon (Design, 3).
18. **Minor: what is on record about Codex hands and the phone.** Taken:
    stated as fact; until the policy lands, a design homed in a repository no
    rig holds is staged in a rig hand the Mayor chooses, the liaison's word on
    a conflict the integration found, since the Mayor has no means today to
    start a Claude hand in the city's scope (Design, 2); the Drive connector on
    a Codex hand stays unverified.
19. **Minor: the Mayor's routine mail that a hand is ready.** Taken: the Mayor
    mails the liaison at opening only for no room or a conflict (Design, 2).
20. **Minor: upstream mechanisms to weigh first.** Taken among the plan's
    checks (Design, 4).

Also grafted from the other spec, by the review's verdict: the two-commit
approval stamp (Design, 6) and the untouched export kept as
`returned-spec-raw.txt` for the reviewer (Design, 3).

## Answered from silence

1. **A pack skill, `weforge-method.design-desk`, rather than design-only text
   in `agents/hand/prompt.template.md`.** Reason: hands that plan, build or
   deploy should not carry the design desk's instructions in every prompt, and
   a skill lets later quick fixes move by `weforge-pin` without touching
   `ROUTE_DIRS` or `PROGRAM_PATHS`. Made by: the designer.
2. **A design's brainstorm hand charged `Works: alone`, with the operator still
   able to enter it in Remote Control.** Reason: a `Works: with a person` hand
   waits for the person before reading its charge, which would hold back the
   packet; `Works: alone` starts at once and lets the Mayor answer routine
   prompts, and the prompt's change lets the operator enter at any time and
   give decisions directly. Made by: the designer.
3. **The brainstorm gate follows the model the hand runs on, and a lighter
   tier for a coordinating hand is proposed for the operator's table rather
   than set by the spec.** Reason: the hand's model is the policy's, and the
   gate must read the meter the hand draws on. Made by: the designer, revised
   in triage by the liaison (finding 2).
4. **A hand's waits recorded on its `phase:brainstorm` bead: `blocked` with one
   key of the existing wait record for a wait on the owner or the liaison, and
   `blocked` with a due time for a background run.** Reason: the wait record
   already tells the sweep that work waits for its owner and not that it
   failed, and its pass-over already keeps such a hand from reading quiet or
   gone; a due time catches a run lost to a restart, while owner waits stay
   unpressured. Made by: the designer, revised in triage by the liaison
   (finding 4).
5. **An informational line in the boot report for an owner-waiting hand with
   no session.** Reason: the Mayor can restart it for Remote Control without a
   false alarm. Made by: the designer.
6. **The spec returned by one short message in the hand's Remote Control
   session, read through the existing Drive connector, rather than a Drive
   polling order.** Reason: it keeps the operator's interaction with the hand
   direct, opens the hand's turn at once, keeps Option D, and builds no
   stopgap polling machinery. Made by: the designer.
7. **The background review as a detached shell run, with stdin from
   `/dev/null`, a bound, scratch files under the slug, no session identity,
   and an `EXIT` trap that mails the hand from a distinct sender, rather than
   a review daemon or a Gas City order.** Reason: no long-lived machinery;
   both completion and failure open the hand's turn; the run outlives the
   hand's session; an unread-mail sweep does not filter it as the hand's own
   mail. Made by: the designer, revised in triage by the liaison (findings 8
   and 9).
8. **The reviewer's provider chosen by family from the route or the kind's
   tie, the Mayor asked where more than one provider remains or none, and
   today's fallback checked as proven.** Reason: follows the Mayor's route
   without reading meters, handles a two-family exclusion on a second review,
   and writes no model into weforge-method. Made by: the designer, revised in
   triage by the liaison (findings 1 and 11).
9. **An operator's question that arises outside the app session put to them
   in the hand's session where they are there, and otherwise brought by the
   liaison as an item at their next exchange, never through escalate; the
   derivation skill's "With no one in the chair" kept for the pinch alone.**
   Reason: no guess decides a design's question, and the liaison's existing
   item store carries it. Made by: the designer, revised in triage by the
   liaison under the decision of 2026-12-19 23:15Z (finding 10).
10. **The session record as a `Design session record` comment on the
    `phase:brainstorm` bead, and a late Option D note as a `Design session
    cost note`, rather than a JSONL store.** Reason: weighed by the
    smallest-change test; notes on the app's limits are not private, bead
    comments outlive the hand and are readable by the liaison and the
    operator, and no storage or backup machinery is added. Made by: the
    designer.
11. **The app route kept for designs that need public source only, and a
    design that needs private source (weforge-infra, weforge-internal) kept on
    Babbie.** Reason: reconciles requirement 8 with weforge-commons ADR 0006 and
    weforge-method ADR 0048 without exposing private repositories to the
    external app. Made by: the designer.
12. **The brainstorm hand runs `packet audit` and `packet miss add` for
    change-design packets once packet-builder's part 2b lands.** Reason: keeps
    the packet's audit beside the session that cut it and triaged the review,
    off the liaison's conversation. Made by: the designer.
13. **Delivery in three ordered parts (weforge-method, weforge-city with the
    deploy, weforge-commons), independent of packet-builder's part 2b and of
    derivation-desk.** Reason: only a real dependency stops work; hand-cut
    packets serve until part 2b lands. Made by: the designer.
14. **The approval stamped in two commits (`<approved-sha>`, then
    `<final-sha>` carrying the approval line), with the hand writing the
    line.** Reason: no commit has to name its own hash, and the spec says who
    writes the line. Made by: the liaison in triage, grafted from the Carbon
    derivation.
15. **The untouched export kept as `returned-spec-raw.txt`.** Reason: the
    hand's intake repairs are checked against the text as it came back, before
    the intake pass touched it; it is not evidence for the operator's
    decisions. Made by: the liaison in triage, grafted from the Carbon
    derivation, and narrowed on the Mayor's word of 2026-12-23.
16. **No routine mail from the Mayor to the liaison that a brainstorm hand is
    ready.** Reason: the packet reaches the operator by Taildrop and the
    hand's name is fixed, so the mail would only wake the liaison for progress
    news (requirement 1). Made by: the liaison in triage, grafted from the
    Carbon derivation (finding 19).
17. **The pinch derivation run in the background under the review's
    wrapper.** Reason: a whole derivation over live repositories runs longer
    than a review, which already outruns a foreground command. Made by: the
    liaison in triage (finding 7).
18. **The room case passes over a brainstorm whose bead waits on its owner.**
    Reason: otherwise it tells the Mayor to open a design phase already open.
    Made by: the liaison in triage (finding 15).
19. **A design homed in a repository no rig holds is staged in a rig hand the
    Mayor chooses, until the model policy takes effect.** Reason: it carries
    the case on what exists and lasts only until the policy's step 6.4;
    leaving such a design unreachable from the phone would break requirement
    3, and a means to start a Claude hand in the city's scope would be
    machinery the policy is about to make unnecessary. Made by: the liaison,
    on a conflict with the live system found while the triage was written in
    (finding 18).

## Non-goals

- Redesigning packet-builder, which the brainstorm hand calls as designed once
  its part 2b lands.
- Writing or editing `skills/derivation/SKILL.md`, which the sibling change
  derivation-desk owns.
- Moving the daily crafting circle's formulation packets or landings away from
  the liaison and packet-builder (the operator's decision: change designs
  only).
- Building a standing desk session, a Drive polling daemon, a review service,
  a session-record store, or a wait bead beside the phase bead.
- Making the host account Tailscale's operator, or automating the Gemini app
  or the Google Docs interface.
- Changing `capacity.toml`'s schema, setting a model or tier outside the
  city's model policy and its table, or giving brainstorm hands the reading or
  judging of subscription meters.

## Constraints

- **The liaison's boundary.** No change's design passes through the liaison's
  conversation except the approval of its finished spec and, where a hand
  works alone, a question only the operator can answer, which the liaison
  brings as an item.
- **Less internal machinery.** Prefer existing hands, beads, mail, programs
  and upstream Gas City mechanisms over new machinery, and record any
  departure in `docs/upstream/departures.md`.
- **No silent waits and no false alarms.** An owner wait of days reads as
  waiting, never quiet or gone; every arrival (a returned spec, a finished
  review, an approval) opens the hand's turn; a background run carries a due
  time.
- **Review by another family.** The reviewer's provider is chosen by family
  (skipping the author's family, and the hand's too on a second review after a
  revision beyond the findings), its model and effort come from the city's
  model policy, and the model that ran is verified from the run's own record
  (weforge-commons ADR 0040).
- **Option D and the operator's time.** Never ask the operator for cost input,
  never treat an absent note on the app's limits as a gap, never model the
  operator's waking hours, and never put on them what they did not ask for.
- **Public text and privacy.** Packets carry public tracked source only;
  specs filed in public repositories are public and permanent; no private
  repository material, no personal details or motivations, no store IDs, no
  named library books, American English spelling, serial commas, and no em
  dashes in newly written prose.
- **No frozen-prose tests.** Tests verify machinery, invariants and pointers,
  never wording.

## For the operator

1. **The tier of a design's coordinating hand.** Under the model policy a
   brainstorm hand takes the design kind's tier, the premium one. A design's
   hand coordinates while the app does the heavy design, so the design
   proposes the heavyweight tier for it in the table, with this reason: the
   heavy work runs in the app, and the Anthropic allowance is kept for the
   Mayor and the liaison (2026-12-16). The table is the operator's; until it
   says so, the Mayor may move a hand one tier down at its start where it
   judges that right.

## Unverified repository claims (for the plan)

1. Whether upstream Gas City 1.5.1's `gc session pin` brings a waiting hand
   back after a controller start, and whether `gc session wait --on-beads`
   carries any of the hand's waits without a change to the sweep.
2. Whether `gc mail send <hand-alias> --notify` wakes a live idle or a
   non-running `weforge-method.hand` session, given `max_active_sessions = 0`
   in `agents/hand/agent.toml`, and whether the sweep's owed-turn rule skips
   hands or self-sent mail today.
3. Whether a hand the Mayor starts (`gc weforge-method hand … --no-attach`)
   has the account's Google Drive connector, and how a Codex hand behaves with
   Drive.
4. The scratch directory's layout under a change's slug, as `gc
   weforge-method close --help` documents it.
5. The Taildrop target for the operator's phone, and where the city or host
   configuration declares it for a non-interactive `tailscale file cp`.
6. The read-only flags and run-record fields of each harness under `policy
   run` (`skills/harnesses/`), and which detachment (`nohup`, `setsid` or
   `systemd-run --user`) cleanly outlives a hand's turn on Babbie.
7. Whether bd comments on a closed bead (for a late Option D note).
8. Which provider the design kind resolves to under the policy's final table
   for a `Works: alone` hand, and so whether a design's hand stays reachable
   from the phone under it.
9. The final name of the wait record's new key and the flags of `gc
   weforge-method wait`'s form for a hand's wait.
10. The complete list of readers across weforge-method, weforge-city,
    weforge-commons and any private repository (weforge-infra,
    weforge-internal) that describe brainstorm hands, `Works: with a person`
    or the liaison's design duties.

## Mid-session asks

None.

## Left to the plan

- Check every item in Unverified repository claims (for the plan) against the
  live repositories and Babbie before writing code.
- Decide from live trials whether upstream's `gc session pin` or `gc session
  wait` replaces or complements the wait record's key and the boot report's
  line, and whether the owed-turn rule needs a rule for charged hands beside
  `--notify`.
- Settle with the Mayor, the model policy's owner, which kind a spec's review
  takes (`review` or `critique`).
- Verify the Drive connector on hands the Mayor starts (and Codex and Claude
  hands' Remote Control), and decide any minimal host or city configuration
  Part 2 needs.
- Fix the detached wrapper's command, its bound and the scratch layout, and
  verify reading the model that ran from each harness's run record.
- Fix the wait key's name and the `wait` command's form, the sweep's test
  cases, the ADR's number, and the exact changes to
  `skills/design-desk/SKILL.md`, `agents/hand/prompt.template.md`,
  `agents/liaison/prompt.template.md`,
  `template-fragments/weforge-method-mayor.template.md`,
  `skills/handover/SKILL.md`, `skills/packet/SKILL.md`, weforge-city
  `AGENTS.md` and weforge-commons `CONTRIBUTING.md`.
- Sequence Part 1's changes to `agents/` with any change in flight that
  touches `agents/liaison/prompt.template.md` or
  `agents/hand/prompt.template.md`, and hand section 8's four requirements to
  derivation-desk.
