# The Superpowers integration

Date: 2026-11-08. Status: approved by the operator on 2026-11-08, after an
outside review and one round of changes. Home: weforge-method, the WeForge pack. Slug:
`superpowers-integration`. Change 4 of the city upgrade, the arc
`gascity-adoption`, whose record is weforge's
`docs/superpowers/specs/2026-11-06-gascity-adoption-design.md`; this change
revises that record's list of changes (The arc, below).

## Intent

The city's dispatched path, `build-from-convoy`, drains a part's convoy with
Gas City's contract defaults in all three of its methodology slots: `do-work`
as the item formula, `review` as the review (one report by
`gc.implementation-reviewer`), and `fix-loop-base` as the fix loop, a virtual
contract with no concrete steps. Upstream labels each of these as a
placeholder for a methodology pack to fill. The Superpowers pack fills them
only inside `superpowers-build`, the factory the city does not run, and its
skills reach only the brainstorm and planning sessions and the `ship` skill,
which the dispatched path never runs. The pack's own README says that nothing
loads its Superpowers material. The pilot's cost rows measured
`superpowers-build`'s item formula, not the path the city runs.

The operator's charge, on 2026-11-08: the most complete and technically sound
Superpowers integration we can make, using Gas City and its methodology
contract the way they were designed to be used, not a half implementation;
WeForge is a packaged distribution and must be clean of that. Repairing the
foundational integration first makes many of the arc's specific gaps
evaporate, and solves them structurally rather than with more machinery.

After this change the WeForge pack is methodology-neutral connective tissue,
the city imports Superpowers as its methodology, and a second pack in this
repository, the Superpowers integration, supplies the one piece upstream's
design names and has not built: the continuation entry that runs Superpowers'
implement, review and repair from a convoy the Mayor made. The loop then has
one path: brainstorm and plan as hand sessions on Superpowers' skills, each
ending at a checkpoint; then the Mayor's convoy through the Superpowers
continuation to the pack's publish. The change completes on a real part run
through that path, measured per task.

## The principles this change rests on

Two principles were reached in the brainstorm, and the operator asked that
they govern this change and every change after it.

**A distribution supplies the minimum glue.** WeForge's job as a distribution
is to apply the minimum glue needed for upstream's components to work
together. Every piece of glue is a liability that grows with upstream's drift:
the more machinery at the seams, the more breaks when an upstream component
changes. The pack's founding records (ADRs 0003 to 0008) called this
repository a distribution from the start; what was not understood was
minimum glue, and the pack grew a planning dialect of its own beside
upstream's. Glue that is ours to keep is infrastructure upstream has no
equivalent of. Glue that translates upstream to WeForge's prior shape is
removed. Glue that upstream lacks and should have is staged as an upstream
contribution, so that a pin bump retires our copy.

**Users adapt to the system.** The operator's rule, from their consulting
years: users of a well-engineered system adapt to it, rather than adapting
it to themselves. For this change, every upstream default the path meets is
run as shipped and observed, and a gap between upstream's way and ours is
recorded as a finding rather than pre-empted. The approval posture is the
first place this will be tested, since Superpowers' review loop and Gas
City's `interaction_mode` are upstream's to run.

## Goals

- The dispatched path runs Superpowers' stages: its item formula with the
  TDD lane and per-task review, its code-review and gap-analysis fan-out with
  the fix lane, as upstream built them, unsimplified.
- The WeForge pack imports no methodology and names none in its neutral
  parts; a city chooses its methodology by its own imports, as upstream's
  quick starts do.
- Superpowers' roles resolve under their own names in every rig; the nine
  `weforge-method.<role>` agents that no formula targets are gone.
- The Superpowers-specific glue lives in one place, the integration pack,
  each piece written as the upstream contribution it is staged to be.
- The Method's unloaded material under `methodologies/superpowers/` is
  retired, its surviving answers carried into the integration pack or already
  upstream's.
- The path's cost per task is measured on real work, against the pilot's run
  and against a `do-work` part, before anything is lightened.

## Non-goals

- Lightening Superpowers' item formula. The per-task review pair is the costly
  half of upstream's shape; whether to offer a lighter item is decided on this
  change's measurement, by parking and recovery, not here.
- A second methodology. Upstream has four methodology packs built to one
  template and one test; none is more finished than Superpowers, and all four
  lack the continuation entry alike. Methodology agnosticism is the pack's
  posture after this change; a second methodology is a future version's work.
- Removing or forking `superpowers-build`. It is upstream's factory and stays
  installed as upstream ships it; it is not WeForge's loop, and the city's
  documents stop presenting it as a supported path.
- The Mayor's prompt and fragment, the phase beads, the build inputs derived
  from the Method's documents, bead IDs in build artifacts, and the
  weforge-commons record amending ADR 0013. These are the Mayor's change, now
  fifth (The arc, below).
- Parking, recovery, resume, stopping a build, the effort target, clean close,
  the public steps: unchanged in substance, re-ordered and re-homed below.
- Filing anything upstream. Contributions are prepared here and filed by the
  operator's hand (the arc's convention).

## Anti-goals

- More machinery at the seam. A piece that re-describes what upstream already
  does, or overrides it where upstream has a default, fails this change even
  if it works.
- A pack that binds itself to Superpowers: an import of the methodology in the
  WeForge pack, a re-export of its roles, a copy of its routes.
- A probe run as the proof. The completion drill is real work from the store.
- Pre-empting upstream's defaults. A gap found by running them is a finding
  for the change that owns it; a default changed before it has run is the
  habit this change exists to break.

## Constraints

- Gas City 1.5.1; gascity-packs at `0b0d962` for the gascity, roles and
  Superpowers packs. A pin bump is a reviewed deploy. Upstream's `main` on
  2026-11-07 (`2a3b142`) still has no `build-from-*` extension in any
  methodology pack, and the Superpowers formulas' check paths are still
  `.gc/scripts/checks/<script>`.
- A rig's formula layers are the city's, then the rig's own imports in the
  sorted order of their binding names, each with its transitive imports
  first; the pack must be imported into every rig beside `gc` (delivery.md).
  With the integration pack bound as `weforge-superpowers`, a rig's four
  layers sort `gc` < `superpowers` < `weforge-method` < `weforge-superpowers`,
  so both WeForge packs win over Superpowers' and gascity's, and the
  integration pack would win over the neutral one on a shared path; the two
  packs therefore never ship the same relative asset path. A formula's
  `extends` and its `../assets/` paths
  resolve through the same layers, which is why `superpowers-development`,
  extending `do-work`, inherits the pack's stacked `prepare-worktree` in a
  rig (verified on the compiled formula in weforge-commons).
- Upstream's continuation contract: `build-from-convoy` extends
  `build-from-convoy-base`, which extends `build-from-review-base`. The
  base's drain steps hardcode `do-work` and `do-work-item`; its selector
  variables (`implementation_formula`, `implementation_item_formula`,
  `code_review_formula`, `review_fix_formula`, `implementation_target`) are
  read only by prompts. Filling the slots means overriding the drain steps
  and the review step, as upstream's README says: "extend the matching
  `build-from-*-base` formula and override selector defaults, routes, drain
  item formulas, or review expansions instead of copying the suffix graph."
- Superpowers' fix loop lives inside its review expansion:
  `superpowers-code-review` fans out `request-code-review` and
  `gap-analysis-review`, fans in at `process-code-review` routed to the
  implementation target, and loops under `implementation-review-approved.sh`
  until `code_review.verdict=done`. `superpowers-fix-loop` extends
  `fix-loop-base` with variable defaults alone.
- The stable override interface (gascity README) and ADR 0018's one listed
  exception, the pointer on `build-from-review-base`'s publish stage, stand.
- Public text names the change by its slug; store identifiers stay in the
  store. This document names findings by their titles.
- The checks: `nix flake check` for the pack; `gc lint .` and the city
  starting, syncing and its Mayor reading the stores for the city;
  `gc doctor --check weforge-method:formulas-win` in every rig.

## Approaches

Five choices were laid out in the brainstorm and settled there.

**Which methodology.** The operator asked whether upstream had built another
methodology out better, so that WeForge might adopt it instead of finishing
Superpowers. Read from the repository: four methodology packs (Superpowers,
Compound Engineering, BMAD, gstack) built in one push to one template, each
with a compatibility ledger and one shared test that all pass; upstream's own
audit names each pack's remaining gap, and Superpowers' is the smallest. None
extends a `build-from-*-base`, so the gap this change fills is the same for
every pack. The methodology upstream has exercised most is its own default,
`build-basic`, whose parts are what the city's continuation has been running.
Compound Engineering was weighed for its one-lane item and rejected for now:
a second methodology import is a future version's work. Superpowers stays,
for fit: the interactive half of the loop already runs on its skills, every
record of this arc was made that way, and the operator knows it at the
keyboard.

**The weight per task.** Superpowers itself prescribes two reviews per task
(`subagent-driven-development`: "fresh subagent per task + two-stage review,
spec then quality"), and the Gas City pack transcribed it faithfully. At the
keyboard a subagent is a tool call inside the controller's process; in Gas
City each becomes a bead claimed by a role session booting cold, reading its
context, writing a schema-valid artifact and validating it, and each fan-out
is wrapped in control beads. The 4× the pilot measured is Gas City's per-hop
price times Superpowers' faithful hop count, not Superpowers' reviewing: the
TDD lane is five beads in one session and nearly free; the per-task review
pair is seven beads across four hops. What upstream bought is durability
(a lane survives its session), observability (every verdict an artifact),
model routing by configuration and provider neutrality. Three options were
weighed: upstream's item formula unchanged; a lighter item with the TDD lane
durable and the review pair removed; or both, selectable. The operator chose
the first, to run it as upstream intends and measure before deciding on
data: the pilot's measurement came from the city's first days, with every
reviewer on Opus at effort `max`, the account's weekly limit mid-run and the
compute host's disk full. The contract's item-formula selector makes the
later comparison a one-word change on the sling.

**Where the methodology lives.** Two options: the city imports Superpowers at
city scope and in every rig and the pack becomes neutral; or the pack keeps
its import and re-exports the roles under `weforge-method.*`, shadowing the
formulas' targets. The operator chose the first as the cleanest, orthogonal
design, and raised it to the principle above.

**The integration pack's home.** Three options: a second pack in this
repository at `methodologies/superpowers/`, replacing the unloaded material,
which is the self-contained integration ADRs 0003 and 0005 describe, in Gas
City's form; a repository of its own, the purest separation at the price of a
new member, pin and delivery procedure; or the city's own `formulas/`, which
is not distributed. The operator chose the first: one shared method
repository is enough for WeForge for now.

**The arc's order.** The loop change, on inspection, is the Mayor's change:
its list is the fragment, the prompt, the phase beads, the build inputs, the
artifacts and the commons record. Clean close writes the closure into the
fragment, and parking and recovery write the Mayor's resume rules there, so
both would build on the fragment as it stands. Three options: move the loop
change, reframed under the principle, to right after this one; keep the
order; or split a small Mayor change out and leave the rest. The operator
chose the first: the basics are made clean before more is built around them.

## Design

### The pack's root

`pack.toml` loses `[imports.superpowers]` and imports nothing, as upstream's
self-contained packs do. With it go the nine `weforge-method.<role>` agents in
every rig and their three model pins in `city.toml`. Everything that stays is
neutral: `publish` and its two pointers (written for `build-base`'s and
`build-from-review-base`'s publish stages, which every methodology inherits),
the stacked `do-work`, the merge check, the bridge, the hand, the channel, the
watchdog, the `formulas-win` check and the four skills. The README, the
roadmap and ADR 0019's wording are brought to the principle: the pack names no
methodology in its neutral parts; it says that a city imports its methodology
beside the pack, and that the Superpowers integration is the pack beside it
in this repository. A new record, ADR 0022, states the principle and that a
methodology integration is a pack beside the neutral one; it amends ADR 0004
(upstream methodologies are dependencies: of the integration pack, not of the
WeForge pack), ADR 0018 (the pack's import surface) and ADR 0019 (the pack
is the Method in the city: the Method is now two packs).

Glue the principle sorts as ours to keep: the forge adapter and merge check
(Radicle delivery, which upstream's GitHub-shaped `publish` cannot do), the
bridge, the hand, the channel, the watchdog, the skills, the city's
escalation overrides and `.mcp.json`. Glue the principle sorts as necessary
and staged for upstream: the stacked worktree in `do-work`, the pointer on
the unlisted publish stage, and the `formulas-win` check, which exists only
because a rig's layer order is undocumented. Glue the principle marks for the
changes that own it: the Mayor's fragment and the city's prompt (the Mayor's
change); the bridge's second, undocumented job of reclaiming claims (parking
and recovery; one order, one job); the `publish` prompts' size, to be re-read
against what the stacked worktree made unnecessary (clean close); and
`move-parts`, a migration command that retires when every member is a rig
(the public steps).

### The Superpowers integration pack

`methodologies/superpowers/` becomes a Gas City pack: a `pack.toml` with no
imports, `formulas/`, `assets/` and `docs/`. The city imports it beside
`weforge-method`; its binding name must sort above `superpowers` so that its
formulas and assets win in a rig, and the builder chooses it under that rule
(`weforge-superpowers` sorts correctly). It carries three things.

**The continuation formula.** A cataloged formula extending
`build-from-convoy-base` that runs Superpowers' stages from a convoy, written
as the Superpowers pack would write it so that the pack's copy is the
upstream patch: upstream's naming (`superpowers-build-from-convoy`), its
`[catalog]` and `[metadata.gc.methodology]` blocks, and its selector defaults
(`implementation_target = superpowers.implementer`, `implementation_formula =
superpowers-implementation`, `implementation_item_formula =
superpowers-development-item`, `code_review_formula = superpowers-review`,
`review_fix_formula = superpowers-fix-loop`). Its steps are
`superpowers-build`'s lower half re-homed on the base's anchors: `implement`
drains `superpowers-development` and `implement-same-session` drains
`superpowers-development-item`, under the base's conditions and with the
shared drain's `on_item_failure = "skip_remaining"`; `review` expands
`superpowers-code-review` with the same `expand_vars` as `superpowers-build`
gives it, routed to `superpowers.code-reviewer`; `repair-review` is inherited,
since the expansion carries the fix lane and loops to approval, and the base's
prompt records `not_needed` on an approved review, which the base's finalize
and the pack's publish pointer both require (`gc.build.repair_status` of
`not_needed` or `approved`); `finalize` keeps the base's prompt and contract
and overrides only its route, to `superpowers.finisher`, as upstream's
contract allows ("override selector defaults, routes"); `prepare-convoy`,
`prepare-review` and `publish` are inherited, so the pack's publish pointer
serves it unchanged. One seam is the continuation's to close: the expansion
records its verdict as `code_review.verdict=done` on its target and
`gc.build.code_review_status=approved` on the root, while the base's
`repair-review` reads the review verdict and report path from the root in
the base's vocabulary; the continuation's `review` step prompt has the lane
that finalizes the expansion record that vocabulary on the root, and the
drill proves it. Upstream's own prompts are reused wherever they do not name
their formula; where one does, the continuation's copy under its own
`assets/workflows/` is the minimal edit. The Mayor slings
`<rig>/gc.run-operator <convoy> --on superpowers-build-from-convoy` with the
flags the fragment gives today. Through the layers, `superpowers-development`
inherits the pack's stacked `prepare-worktree`, so a chained task starts from
its blocker's commit without any change to Superpowers' formulas.

**The check-path shadow.** Superpowers' formulas gate their steps on
`.gc/scripts/checks/<script>`, relative to the step's work directory, which
nothing creates; gascity's own formulas use `../assets/scripts/checks/<script>`,
which resolves through the layers to gascity's asset. Only weforge-commons
has hand copies today. The integration pack shadows the formulas the
continuation reaches that carry such a path (`superpowers-development`,
`superpowers-development-item`, `superpowers-code-review`,
`superpowers-task-review`; `superpowers-review` names no check and needs no
shadow) with copies whose only change is the check path, each headed like the
pack's `do-work` copy with its upstream commit and the rule that it is
brought into step at each pin bump. The hand copies in weforge-commons'
`.gc/scripts/` are removed when the shadow lands. The shadow is the second
staged contribution.

Once neither pack imports anything, this repository no longer names the
gascity-packs commit its copies are tied to; today `pack.toml`'s import pin
is what the `do-work` copy's test reads. The brainstorm's call, following
upstream's own convention for vendored material (`vendor/superpowers/upstream.toml`
records source, commit and paths): each pack keeps a record of its own,
`upstream.toml` at the pack's root, naming gascity-packs' repository, the
commit its copies are taken from, and for each copied file its path and the
SHA-256 of upstream's pristine file at that commit. Each copy's header names
the commit, and each copy differs from upstream by one stated substitution
(the check path for the integration pack's four; the `prepare-worktree`
prompt's path for the root pack's `do-work`). The tests apply the inverse of
that substitution to the copy after its header and require the digest to
equal the recorded one, so that a copy holds no unintended difference; a
repository-level test requires the two records to name the same commit, so
that a pin bump cannot move one pack without the other. delivery.md's pin
step for the gascity packs says to re-read the copies against upstream at the
new commit and rewrite both records from the cache. A flake input on
gascity-packs, which would let `nix flake check` diff the copies against
upstream itself, was weighed and not taken: it adds machinery for a check a
pin bump makes a few times a year, and the digests give the same guarantee.

**The Method's answers.** The material under `methodologies/superpowers/`
(README, `contract.toml`, `agent-types.toml`, `routes.toml` and the six
answer files) is retired, since the pack now carries the integration in Gas
City's form. Most of its answers have been overtaken: the slug, the planning
store and finding work are in weforge-commons' CONTRIBUTING and the Mayor's
fragment; worktrees and the partner are the hand's; `bd sync`, `BEADS_DIR`
and the Codex tiers describe a world that is gone; the qualification
scenarios need the retired route. What survives is already upstream's or the
skills': TDD per task is `superpowers-development`; finishing opens a patch is
the hand's `finishing-a-development-branch`; ship reviews with Superpowers'
skills is the `ship` skill's own text. The retirement settles the finding on
the material by removal rather than re-pouring. The integration pack's README
says what the pack is, what it expects beside it (the `superpowers` and `gc`
imports, the WeForge pack), what it stages for upstream, and how its copies
are kept in step.

**Prepared contributions.** A `docs/upstream/` directory in this repository
holds one document per prepared contribution, in the arc's form: the failure
reproduced on upstream's own test scaffolding, the smallest fix as a patch in
upstream's style, and the issue's or pull request's text, reviewed by a cold
session; the integration pack's copy is the patch. This change writes the
directory and the documents for the two contributions it stages, the
continuation formula and the check-path fix, and records the two proposals
delivery.md and ADR 0018 already promise (listing `build-from-review-base`'s
publish stage as a stable override point; documenting the order of a rig's
layers and what the roles import carries) as entries awaiting their
documents, so that the finding on the unrecorded proposals is closed. The
stacked worktree joins the list when parking and recovery re-reads `do-work`.
delivery.md points at the directory. The operator files by hand, patches
before issues, one open contribution per upstream project at a time; the
proposed order is the continuation formula, then the check-path fix, then the
two older proposals.

### The city

`weforge`'s `pack.toml` and `city.toml` import `superpowers` at the pinned
commit at city scope and in every rig beside `gc` and `weforge-method`, with
the same entry under `[defaults.rig.imports]`; weforge-commons' direct import
becomes the rule rather than the exception. The integration pack is imported
the same way, from the same checkout and commit as `weforge-method`, under its
binding name. The seven `weforge-method.<role>` agent patches go (the
implementer, finisher, review fixer and the four reviewers); the
`superpowers.*` patches the city already carries for every rig stay as they
are. Which provider and model each role runs on is the city's decision and
not this change's: the city's pins govern, as they stand on the day the
change lands, and this document does not name them. `gc lint .`, `gc doctor`
with `formulas-win`, and `gc agent list` showing `superpowers.*` and no
`weforge-method.<role>` in every rig are the city's checks. delivery.md's pin
step grows to the two packs, moved at the same commit; the pin is moved by the
Mayor's hand under the arc's convention, since clean close has not landed.

`superpowers-build` stays installed as upstream ships it and resolves in
every rig once the roles do. The arc record and the pack's documents stop
naming it as a supported path: WeForge's loop is one path, and the factory is
upstream's other door into the same stages.

### The Mayor's fragment

This change touches the fragment in one place: the sling names the
methodology's continuation formula. The fragment stays neutral by taking that
name from the city. The contract between the two repositories is one
sentence: the city's prompt, in its section on this city, carries the line
"Its methodology's continuation formula is `<name>`", and the fragment's
sling reads `--on <continuation>`, with the sentence beneath it saying that
`<continuation>` is the formula that sentence names. The fragment's test
pins the placeholder and the sentence; the city's prompt carries
`superpowers-build-from-convoy`. The rest of the fragment, its planning
dialect beside upstream's `gc.mayor` skill, is the Mayor's change.

### The drill

After the city's pin and imports land, the Mayor slings one real part from
the store's ready work through the new continuation: in a rig that is not
weforge-commons, so that the roles are proven to resolve everywhere; of at
least two chained tasks, so that the stacked worktree runs under
`superpowers-development`; merged through the pack's publish with no hand
between the sling and the part's close. The run records, per task: output
and cache-read tokens, wall-clock from worktree to close, beads created and
session hops, each split between the TDD lane (`prepare-worktree` through
`verify-test-passes`) and the task review with its fix hops
(`superpowers-task-review` through `close-source-anchor`); for the run, the
same for the convoy review (`superpowers-code-review`), for finalize and for
publish, apart from the drain, and sling to merge; and for each review lane,
per task and for the convoy, the required and advisory findings it returned,
so that what each review caught is on record. The step ids on the beads and
gc's usage log give these without instrumentation. The measurement is recorded in
the arc's evidence against the pilot's second run (74 to 111 minutes and
about 25 beads a task, 4.6M output tokens for six tasks) and against a
`do-work` part of the Mayor's channel (five tasks, 147 minutes from sling to
merge). Parking and recovery sets the proof run's effort target from both.

The drill runs on the models the baselines ran on. On 2026-11-08 the city
moved its reviewers and implementation roles to Codex Sol, to spend an unused
subscription rather than the Claude one; both baselines are Claude runs, with
Sonnet 5.5 implementing and Opus 5.5 reviewing. The operator's rule: two
versions of a workflow are compared on the same model or not at all, since
models of one class differ in style, habit and how they take to agentic
work, and no adjustment recovers that. So for the drill the city's
`superpowers.*` patches are set to the baselines' models, Sonnet 5.5 for the
implementer, finisher and review fixer and Opus 5.5 for the reviewers, at
the city's effort; the Mayor restores the Codex pins after the part's close.
Both are commits to the city's `main`, the one repository where the city
writes its own runtime state directly (the arc's pin convention); a drill
that parks leaves the Claude pins in place until it resolves, which the
operator has accepted. One run on Claude does not move the budget; a
comparison across providers would measure the provider.

The drill can meet bugs already filed under parking and recovery that are
not this change's: gc's dispatcher routing a drain item's workflow root to a
worker, which failed a drain twice on the `do-work` path on 2026-11-08
though the item had passed; and the reconciler losing a session created
after a supervisor restart. (The two-blocker fail-closed does not apply: it
concerns `blocks` edges between convoy tasks, which the drill's chain
satisfies, not a formula's `needs`, and the review fan-in is the same
`needs` construct `build-base` itself uses.) A drill that fails on such a
finding, and not on this change's work, is re-run once on another part. If
it fails the same way twice, the change closes on the measurement it has,
with the failure recorded as the arc's evidence, and parking and recovery
takes that finding first; the condition that no hand touches the run holds
for the run that counts.

## The arc, revised

This change takes the fourth place, and the loop change moves forward as the
Mayor's change. The list as the arc now stands, with the reasons:

1. **The cold read** (closed 2026-11-06). Unchanged.
2. **The worker's hands** (closed 2026-11-07). Unchanged.
3. **The Mayor's channel** (closed 2026-11-08). Unchanged.
4. **The Superpowers integration** (this change): the pack made neutral, the
   city given its methodology, the continuation built as upstream intends,
   measured on real work. Inserted because the arc's remaining gaps were being
   patched around a wiring that was never complete.
5. **The Mayor** (the loop change, reframed; working label `loop-in-city`):
   the Mayor's fragment cut to what upstream has no notion of (the slug across
   scopes, parts per repository, the forge's flags, lazy consensus and the
   tool, the hand, the briefing), with upstream's `gc.mayor` skill used as
   shipped for planning; the city's prompt keeping upstream's template and its
   own rigs section; the phase beads and the checkpoints; the Method's
   documents reconciled with gascity's build inputs, derived by a command
   rather than by hand; artifacts and evidence at the Method's paths, with the
   bead-ID question settled; compaction at seams; the weforge-commons record
   amending ADR 0013 with the arc layer and the phase beads; the conventions
   carried into the fragment and CONTRIBUTING. Moved forward so that clean
   close and parking and recovery design against a clean Mayor instead of
   amending the fragment as it stands. Runs upstream's way first and records
   the gaps it finds, the approval posture among them.
6. **Parking and recovery** (working label `parking-recovery`): as the arc
   record states it, re-homed: its drain-level parts (a failure outside the
   code parks, a chained drain stops at a failed item, a failed item resumes,
   a build stops whole, the ceremony per task) land in the integration pack
   and the formulas it carries; its publish-level part (a parked merge's way
   back) in the neutral pack; the bridge's reclaim job made one order's own;
   the effort target set from this change's measurement and the pilot's; the
   lighter item formula, if the measurement warrants one, offered through the
   contract's selector. Returns after the Mayor because its rules are written
   into the fragment.
7. **Clean close** (working label `clean-close`): unchanged in substance;
   re-reads the `publish` prompts against the principle.
8. **The public steps** (working label `public-steps`): unchanged;
   `move-parts` retires with the last member registered.
9. **The proof run**: unchanged.

The arc's conventions gain the two principles of this document. The sentence
that `superpowers-build` stays supported and documented as the path with fewer
guardrails is withdrawn: it stays installed as upstream's factory and is not
WeForge's path.

## Findings this change takes

Taken under this change's epic at P1:

- weforge: nine `weforge-method.<role>` agents per rig that no formula
  targets, while `superpowers-build` targets `superpowers.*` that only
  weforge-commons has.
- weforge-method: the Superpowers material adoption is to draw on contradicts
  the pack, and the weforge-ci plan plans the retired loader. Settled by
  retiring the material; the weforge-ci plan's stale tasks are noted for that
  arc.
- weforge-method: the two upstream proposals delivery.md and ADR 0018 promise
  are recorded nowhere as made. Settled by `docs/upstream/`.

Kept for the Mayor's change under `loop-in-city`: the Mayor's prompt carries
two Mayors; build artifacts commit bead IDs into the repository.

Kept for parking and recovery under `parking-recovery`: a parked merge has no
way back; the bridge runs `bd reclaim` in every scope undocumented; the
dispatcher routes a workflow's latch bead to an implementation worker; a task
blocked on two independent tasks can never start; and, relabelled to it, the
session reconciler never started a session created after the supervisor's
restart.

Left as filed, at P3 under no working label, for the Mayor to sling as
maintenance: the hand's worktree path goes through the rig's worktrees
symlink, which Nix refuses as a flake path. It is a small bug in
infrastructure that is ours and belongs to no change of the arc.

## Parts, in order

1. **weforge-method, the pack's root made neutral.** `pack.toml` without the
   import; README, roadmap, skills README and ADR 0019's wording brought to
   the principle; ADR 0022; `docs/upstream/` with its four entries;
   delivery.md's pin step and pointer to the contributions. Checks:
   `nix flake check`.
2. **weforge-method, the Superpowers integration pack.** `methodologies/superpowers/`
   emptied of the material and given `pack.toml`, the continuation formula,
   the shadowed formulas, its README, and tests that pin the formula's
   extension, selectors, drain formulas and the shadowed check paths against
   upstream's copies at the pin. Checks: `nix flake check`; `gc lint` on the
   pack directory.
3. **weforge, the city.** The imports and pins; the Mayor's prompt supplying
   the continuation formula's name; the hand copies under weforge-commons'
   `.gc/scripts/` removed. Checks: `gc lint .`, `gc doctor`, the city starting
   and its Mayor reading the stores, `gc agent list` per rig.
4. **The drill**, as above, slung by the Mayor from the store's ready work
   once the pin has moved, with the Superpowers roles on the baselines'
   models for the run and the Codex pins restored after; its measurement
   written into the arc's evidence and the change's close.

Parts 1 and 2 are one patch, so that no commit of this repository drops the
Superpowers import before the integration pack exists; their order within it
is as listed. Part 3 follows their merge and the pin's move. No part lands in weforge-commons or pentaxis93-nix-config:
the principle binds the pack, so its record is the pack's, and the programs
do not change.

## Completion

The change is complete when:

- `gc agent list` shows `superpowers.*` roles and no `weforge-method.<role>`
  in every rig, and `gc lint .`, `gc doctor` and `formulas-win` pass;
- the continuation formula resolves in every rig with Superpowers' drain,
  review and finalize and the pack's stacked `prepare-worktree`, as
  `gc formula --rig <rig> show` shows;
- the drill's part merged through the pack's publish with no hand between the
  sling and the part's close, and its per-task measurement is in the arc's
  evidence beside the pilot's run and the `do-work` part;
- the two staged contributions and the two older proposals are documented
  under `docs/upstream/`, and delivery.md points at them;
- the material under `methodologies/superpowers/` is gone and the integration
  pack stands in its place;
- ADR 0022 is in the series, and the arc record's revision is on weforge's
  `main`.

A drill whose run needed a hand, or whose roles did not resolve in the rig,
is a finding, and the change stays open until a run passes, within the rule
the drill section gives for a failure on a bug already filed under parking
and recovery.

## Left to the builder

- The integration pack's binding name, under the rule that it sorts above
  `superpowers`; `weforge-superpowers` is the proposal.
- The continuation formula's exact steps and variable blocks, taken from
  `superpowers-build`, `build-from-convoy-base` and `build-from-review-base`
  as they stand at the pin, and upstream's conventions for a cataloged
  formula.
- Which of upstream's step prompts the continuation can reuse unchanged and
  which name their own formula and need the minimal copy.
- The integration pack's doctor check, `weforge-superpowers:formulas-win` or
  its like, which verifies in every rig that the compiled Superpowers
  formulas carry the shadow's check paths; the root pack's check stays on
  the root pack's formulas.
- The form of both packs' tests, within the repository's Rust test
  conventions.
- Which ready part the Mayor picks for the drill, within the drill's
  conditions.
- The upstream documents' exact text, within the arc's form.

## Inputs

- The handover brief in the operator's outline, and the stopped brainstorm's
  finding recorded on the arc's epic.
- gascity-packs at `0b0d962`, read from the city's pack cache: `gascity/README.md`
  (the build methodology contract, the stable override interface), the
  gascity formulas and prompts (`build-base`, `build-from-convoy`,
  `build-from-convoy-base`, `build-from-review-base`, `do-work`,
  `do-work-item`, `implementation-base`, `implement`, `review`,
  `code-review-base`, `fix-loop-base`, `publish`), the Superpowers pack whole
  (README, REQUIREMENTS, formulas, agents, prompts, the vendored
  `subagent-driven-development` skill), the Compound Engineering pack's
  README, REQUIREMENTS and formulas, the BMAD and gstack READMEs,
  `docs/design/build-methodology-framework-audit.md`, and
  `contributing-to-gascity`; upstream's `main` at `2a3b142` for what has
  moved since.
- weforge-method at `9cbaffc`: README, `pack.toml`, `formulas/`,
  `assets/workflows/`, `methodologies/superpowers/` whole, `docs/delivery.md`,
  `docs/roadmap.md`, ADRs 0017 to 0021, the Mayor fragment, the hand.
- weforge at `c01030d`: the arc record, the arc's evidence, the pilot's
  evidence whole, the cold read's report, `city.toml`, the Mayor's prompt.
- weforge-commons at `298b062`: CONTRIBUTING.md, ADRs 0013, 0015 and 0016.
- The city's store: the findings under `loop-in-city`, `parking-recovery`
  and the arc's label, read by title; `gc agent list`; the compiled
  `superpowers-development` and `do-work` in weforge-commons.
