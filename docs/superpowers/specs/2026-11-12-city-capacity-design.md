# City capacity: the Mayor runs the city to its subscriptions' burn, and a card shows it

Date: 2026-11-12. Status: approved by the operator on 2026-11-12, after an
outside review and one round of changes. Revised the same day from the
plan's spike. Home: weforge-method, the WeForge
pack. Slug: `city-capacity`. A change of the cockpit milestone, beside the
city upgrade's arc and not one of its changes.

## Intent

The operator, on 12 November 2026: the limit on how fast WeForge goes used to
be how much complexity the operator could hold. The Mayor holds it now, and
"we have no way of assessing our capacity": whether, at this moment, there is
room to put one more thing into play, and when a line of work will free.
Two outcomes were asked for. Each subscription's weekly allowance is used in
full and never exceeded, about 95% at each reset, since "wasting tokens is
bad, but leaving capacity idle is also bad" and going over halts the work.
And the work in flight is something the Mayor manages explicitly and the
operator can see.

Read on Babbie and in the stores on 12 November:

- The city's capacity is written as a count, and the count is not kept. The
  operator's outline says "three projects" and, in the policy of 9 November,
  "there is no fixed count of slots". weforge-commons' CONTRIBUTING says "P1:
  in a focus slot; at most three changes". The city's scope holds six epics
  at P1, among them a deferred change, an arc's own epic and a change that
  waits with nothing slung.
- The operator paces Claude by hand, by how often they ask the Mayor for
  things, and reads its gauge on claude.ai. Nothing in the city reads it.
- An interim meter records Codex's gauge hourly, since the Mayor repaired
  its timer that afternoon. Nothing records Claude's.
- Claude's week stood at 83% used with 87% of the week gone, and a second,
  Fable-only meter at 88%. Fable's use counts inside the all-models meter,
  and was 44 of its 83 points. About half of the Fable tokens the city
  logged were the Mayor's own, from 6 to 8 November, when the Mayor ran on
  Fable and its subagents inherited the model.
- All fifteen convoy roles run on one model, `gpt-6.1-sol`. From 5 to 10
  November the implementing roles ran on Sonnet and delivered. No model
  below Sonnet has run in the city, and no model below Opus has reviewed.

This change gives the city three things. A card, in the Mayor's briefing,
that shows the work as a pipeline from a brief to a deploy and each
subscription's burn against its window. A meter that records the gauges, so
the card has something to read. And a rule by which the Mayor sets how much
runs from the burn, with a third lever beside how many lines run and how
hard each is pushed: which provider's model does a role's work.

## Principles this change applies

The arc's two principles govern it. **A distribution supplies the minimum
glue:** each piece is first sought in Gas City's own vocabulary. **Users
adapt to the system:** upstream's defaults run as shipped.

It adds one of its own: **a program reports the facts and the Mayor makes
the decisions.** The card, the gauges and the state of the routes are
printed the same way every time. What to lift, hold or swap is the Mayor's
judgement, since lines differ in weight in ways only the Mayor sees.

## Goals

- The operator can read from one block whether the city has room for
  another line, whether a brainstorm can open, what is queued for them and
  for the city, and how far each line in flight has come.
- The Mayor has the same block in front of it at every briefing, with each
  meter's burn, and steers by it.
- Every stage on the card is read from the store, and every figure from a
  recorded reading.
- Each provider's gauges are recorded hourly, Claude's among them.
- The count of slots is gone from every place it is written. The Mayor sets
  how many lines run, from the burn, under the real limits.
- The Mayor can move a group of roles between providers in one command,
  within a range the operator set for each role, and only to a model that
  has been proven on the current pins.
- A provider is added by a reader and a row of the city's table.

## Non-goals

- The cockpit's interface. This change teaches it what to show; the card is
  text in the Mayor's replies.
- Measuring which model suits which job. The operator named it a change of
  its own, with a brainstorm of its own (Left to the Mayor).
- A controller that applies the pace rule by itself. Nothing here acts on a
  threshold.
- An estimate of when a line will finish. The operator has what they need
  from each line's stage and progress.
- Burn per line. Gas City's usage log could attribute tokens to a session,
  but it under-logs Codex, and nobody asked for it.
- The operator's own sessions outside the city. They draw on the same
  Claude week, and the meter shows their sum; nothing gates them.
- Moving any role to another model. The table this change delivers leaves
  every role on the model it has.

## Anti-goals

- A meter that reaches its wall and stops the Mayor.
- A card that shows a figure nothing read, or an old one as fresh. An old
  reading is shown with its time, and a missing one as missing.
- A swap made through a model that was never proven on the current pins,
  above all at the moment a meter is running out.
- Claude's login token in any text: a bead, a mail, a log line, the readings
  file, a program's output.
- The subscriptions' burn in the city's scope, which is public on the forge.
- The Mayor calling the operator for a brainstorm. The card's Queues line is
  the signal, and the operator opens one when they choose.
- A role run on a stronger model than its range allows because stronger
  seemed safer.

## Constraints

- **Gas City enforces no slots**, and sets a role's provider and model in
  the city's configuration, by `[[patches.agent]]`, for the city or for one
  rig. `gc sling` takes no model. A change of configuration takes effect on
  `gc reload`. A session's model is part of the configuration Gas City
  records for it, so a changed model is drift, and a plain reload drains the
  sessions that drifted; `--soft` records the new configuration on each
  open session it can instead, so that it runs on as it started, and every
  session started after it starts from the new configuration. A session
  whose record it cannot write, which it names on standard error, may still
  drain, and a session whose agent the new configuration no longer has is
  left to Gas City's usual drain.
- **A fragment of the configuration.** `city.toml`'s top-level `include`
  names files that every load of the configuration merges, a path relative
  to the city or absolute, in git or not. A fragment's `[[patches.agent]]`
  tables apply after `city.toml`'s, in their order, and a patch's
  `option_defaults` merge key by key, so a later table for one rig's role
  wins over an earlier one for every rig. A fragment that is absent fails
  every load: `gc config show` and `gc rig list` refuse with `loading
  fragment`, and so do the controller and every command that reads the
  configuration, while `gc lint` does not read it. An empty fragment loads,
  and the roles it would have patched run on the workspace's defaults.
- **Gas City's `opus` alias resolves to an old model** in 1.5.1, so
  `city.toml` spells every model's full identifier.
- **Claude's gauge** is served by the endpoint Claude Code's own `/usage`
  reads, `GET https://api.anthropic.com/api/oauth/usage`, with the access
  token of `~/.claude/.credentials.json` as a bearer and the header
  `anthropic-beta: oauth-2025-04-20`. It is not a documented interface. Its
  `limits` array gave, on 12 November, a row of kind `weekly_all` and a row
  of kind `weekly_scoped`, each with `percent` and `resets_at`. The scoped
  row names its model in `scope.model.display_name`, `Fable`, with
  `scope.model.id` null. `resets_at` carries fractional seconds that differ
  by up to a second from one call to the next.
  `seven_day_breakdown.window_started_at` gives the window's start, seven
  days before the reset, and `seven_day_breakdown.as_of` the time of the
  gauge. A token the endpoint refuses is answered 401, `authentication_error`.
  An order's command runs with the supervisor's environment, as the city's
  user with that user's home, and the credentials file is that user's, mode
  0600: from such an environment the endpoint answered on 12 November with
  the token given on `curl`'s standard input and in no argument. The token
  lives eight hours, and a working Claude Code session renews it in the
  last minutes of its life: on 12 November the file, written at 14:44:37Z
  with an expiry of 22:44:37Z, was not rewritten through an afternoon of
  sessions, and was rewritten at 22:40:58Z, while sessions were working,
  with an expiry eight hours on. Nothing else was seen to renew it, and
  what a session does after a stretch in which the token ran out unrenewed
  was not seen.
- **The providers' model lists** are read without spending tokens. Claude's
  models endpoint, `GET https://api.anthropic.com/v1/models`, answers the
  same token and header with every model's `id` and `created_at`. Codex
  writes its list to `~/.codex/models_cache.json` when it runs, with
  `fetched_at` and each model's `slug` and `visibility`; on 12 November it
  listed `gpt-6.1-sol`, `gpt-6-astra`, `gpt-6.1-terra` and `gpt-6-luna` as
  the newest of their families.
- **Codex's gauge** is written by Codex into each session file under
  `~/.codex/sessions`, in `token_count` events whose `rate_limits.primary`
  holds `used_percent`, `window_minutes` and `resets_at`. It moves only when
  Codex runs.
- **Gas City's usage log** misses a share of Codex's calls, so burn is read
  from the gauges and never summed from the log.
- **Babbie** carries about two rig builds at once. Its store runs one Nix
  build at a time, so two builds that reach a Nix check together wait on
  each other.
- **Codex's command override.** `city.toml` runs Codex from a scratch path,
  and the override must write its resume command whole, which fixes
  `gpt-6.1-sol` at high effort for every resumed Codex session whatever its
  role. A resumed reviewer therefore runs at high today, and a role routed
  to another Codex model would return to Sol on a resume. The override
  retires with stability-sweep-1's delivery of Codex to the supervisor's
  path.
- **Record first** (ADR 0025): nothing enters the briefing that is not a
  record first.
- **The route audit** (ADR 0024): changing a role's provider or model, or
  moving a pin that changes a formula, a step's prompt, a check or the
  worker role, makes a route new; a new route is audited by a hand and
  proven by the smallest ready part of real work, slung alone. Once clean
  close is built, an order moves the city's pin at every merge to the pack
  and opens the `route-audit` task itself when the move touches a route.
- **The Mayor reads three layers** (ADR 0025). Duties shared by WeForge
  cities are the pack's fragment; a city's facts are the city's.
- **The programs are Rust** (weforge-commons' ADR 0014) and reach Babbie by
  the delivery procedure, apart from the pack's text, which reaches the city
  by the pin.
- **Public text names a change by its slug.** Bead IDs stay in the store.

## Approaches

Each was laid out in the brainstorm and settled there.

**How it is built.** *Instructions only:* the fragment gains the card's
template and the rule, and the Mayor fills the card by reading the stores
and the gauges by hand. It needs no code. Every card costs a dozen store
reads and differs a little from the last, nothing records the gauges
between cards, the Mayor would handle Claude's token, and a swap stays a
patch to `city.toml`. *A program reports the facts and the Mayor decides:*
chosen. One program records the gauges, prints the card and swaps a route;
the fragment gives the Mayor the target, the levers and the gate. *A
controller:* an order holds and lifts lines and swaps routes by itself. It
spends the fewest of the Mayor's tokens, takes away the discretion the
operator asked the Mayor to have, fixes a rule before a week of readings
exists, and acts unattended when it is wrong. Nothing in the chosen way
blocks it later.

**A count or the burn.** *A count the operator sets,* as before: simple,
and wrong whenever lines differ in size, so capacity idles or a meter
overruns. *A ceiling the operator sets with the Mayor free beneath it:* a
guard against the Mayor taking on more than it can coordinate, at the cost
of a number to keep, which would seldom bind while Babbie's limit is
tighter. *No count; the Mayor sets it from the burn:* chosen, reversing the
operator's decision of 7 November at their word: the count "was only ever a
poor substitute" for a plan "based on actual burn rate".

**A role's class.** *One class per role:* a role could not move to a
cheaper or a stronger model without a decision each time. *A minimum, with
the Mayor free above it:* the operator added the maximum, having seen
models reach for the strongest by habit. *A range, a minimum and a
maximum:* chosen.

**Where a proof stands.** The route rule proves a route at the moment it
changes. *Leave it so:* the alternate is unproven exactly when the Mayor
needs it. *Prove every model in every range after every pin move:* many
runs for models the Mayor may never use. *Keep a standing set proven by
use,* one model on each provider for each group of roles: chosen.

## Design

### The pipeline

A change's life has seven stages. The first is the operator's alone and is
not on the card.

| Stage | What it means | Whose move |
| --- | --- | --- |
| shaping | an idea in the operator's outline, with no brief yet | the operator's |
| briefed | the handover brief is written; no brainstorm has begun | the operator's |
| brainstorm | the operator and a session are designing it | the operator's |
| queued | the spec is approved and nothing in the city is working it | the Mayor's |
| plan | a session is writing its plan | the city's |
| build | its parts are being built | the city's |
| deploy | its deploy tasks are being worked, or wait | the city's |

**A line** is an open epic in the city's scope that is neither deferred
nor at P4 and has phase beads beneath it: children labelled `phase:<name>`,
the name one of brainstorm, plan, build and deploy. An arc's epic, a
milestone's and a part have none and are not lines. A change need not have
every phase: a sweep has no brainstorm, and a change that deploys nothing
has no deploy.

**The Mayor opens a change when it writes the handover brief**: the epic
with its slug, and the phase beads beneath it, each blocked by the one
before. Until then an idea is shaping. This is the moment the fragment
already gives the Mayor for making a change's epic; this change fixes it at
the brief, so that "briefed" is a record.

**A line's stage** is the first of its phase beads, in the order
brainstorm, plan, build, deploy, that is not closed, read with that bead's
status:

| First phase bead not closed | Its status | Stage |
| --- | --- | --- |
| brainstorm | open | briefed |
| brainstorm | in progress | brainstorm |
| plan | open | queued, "waits for its plan" |
| plan | in progress | plan |
| build | open | queued, "planned, waits to build" |
| build | in progress | build |
| deploy | open | deploy, "waits" |
| deploy | in progress | deploy |

A line with every phase bead closed holds no stage and is not listed: its
epic stays open only for its follow-up checks, which are the Mayor's.

A phase bead goes to in progress when its work starts, set by whoever
starts it: the brainstorm's and the plan's by their hand, on its charge;
the build's by the Mayor at the first part's sling or its first hand's
charge; the deploy's by the Mayor when its first task starts. Who closes
each phase bead is unchanged.

**Progress** is shown for a line in build and for a line in deploy. In
build it is the line's parts closed of its parts, as a bar with one cell
for each part, filled when closed and scaled to ten cells beyond ten.
While parts are being built, the tasks closed of those parts' tasks follow
the bar. Parts come first because the plan fixes their number, where a
part's tasks grow as its build files what it finds, and a count that grows
reads as work undone. A change with one part shows that part's tasks in
the bar. In deploy the bar is the deploy tasks closed of them: a deploy
task is a task of the change, in any scope, that carries the label
`deploy`, which its plan gives it, since nothing else in the store marks
one. A part is what CONTRIBUTING calls one: in a rig's scope, an epic that
carries the slug and `member:<repository>`; in the city's scope, a child
of the change's epic that is not a phase bead and has tasks of its own or
carries a `member:` label. Read against every scope on 12 November, the
rule found the parts of every open change planned since loop-in-city. Three
older beads stand for parts without being parts by it: two changes planned
before it gave a part in the city's scope as tasks directly beneath the
epic, and one as a single task with no `member:` label. Their stores are
brought level before the card reads them (Left to the Mayor).

After the count a line that nothing is working says why, in one of three
words. `parked`, when a bead of the change is in the `blocked` status,
which is how a lane holds a step it could not finish (ADR 0023); the card
ties a parked step to its change as the wake's sweep does. `held:` and the
reason, when the Mayor holds the line: it records the reason on the epic as
`weforge.capacity.hold`, and resuming the line unsets it. `idle`, when no
task of the change is in progress in any scope and neither of the others
holds. A parked build is never shown as idle.

### The card

The card is given by the Mayor at the top of every briefing, again in a
reply when something on it has changed (a line's stage, a meter's word, a
route) and whenever the operator asks. It is not on every reply.

```
Capacity · Thu 12 Nov, 16:50Z
Room      lift next: none, both builds running · brainstorm: yes, by holding the city's Claude work
Queues    for you: 0 briefed · for the city: 1 queued
Pipeline
  briefed     0
  brainstorm  1  city-capacity
  queued      1  github-adapter       planned, waits to build
  plan        0
  build       4  loop-in-city         ▮▮▮▮▮▮▯▯▯  6 of 9 parts
                 stability-sweep-1    ▯▯         0 of 2 parts · 2 of 5 tasks
                 clean-close          ▯▯▯▯▯▯▯    0 of 7 parts · idle
                 gazette-perspective  ▮▮▯        2 of 3 parts · held: its live day
  deploy      0
Burn      used / window gone → at reset · to spare
  Claude  84% / 88% →  95% ·   0   on pace   resets Fri 14:00Z
  Fable   88% / 88%        ·   7   gated     resets Fri 14:00Z
  Codex   18% / 13% → 138% · -43   over      resets Wed 18:44Z
Routes    implement: Sol (Sonnet unproven) · review: Sol (Opus unproven)
Limits    builds 2 of 2: weforge-method, weforge-infra · hands 0 · brainstorms 1
```

The lines and stages come from the stores of 12 November as the brainstorm
read them; the Burn rows are that day's readings with the projection worked
by hand; the hold on gazette-perspective and the Routes line show the form,
not a recorded state.

**Room** is the Mayor's line, the one judgement on the card. It answers
two questions in one line each: whether the city can lift another line
from its queue, and whether a brainstorm can open, each with its reason or
the time it changes. A brainstorm draws on two meters at once, the premium
model's own and its provider's, so its room is the lesser of the two
meters' points to spare. Where the provider's meter has none and the city's
own work on it can be held to make some, the Mayor says that, as the
example does. The program prints everything below the Room line.

**Queues** counts the two queues by whose move they are. The operator reads
"0 briefed" as room to shape the next idea, and "queued" as what the city
will work next, which is also where the roadmap stands.

**Pipeline** lists every stage in the lifecycle's order, with its count
and its lines by slug. A stage with no line shows its zero, so the shape
stays the same from card to card.

**Burn** has a row for each meter a reader returned. `used` is the newest
reading. `window gone` is the share of the meter's window that has passed.
`at reset` is the projection: the reading plus a rate carried to the reset.
The rate is the mean of two. One is the window's own, the reading over the
time gone, which is exact from the start since a window opens with nothing
used. The other is that of the last 24 hours of readings. Either alone
misleads. The last day's rate, carried over the six days that remain early
in a week, turns one busy day or one quiet one into six, and falls to
nothing in the hour an idle gauge's last movement leaves the day. The
window's own rate is slow to show what changed yesterday. Until 24 hours of
the window have passed the two are one rate. `to spare` is the target less
the projection, in points. The word after it is chosen from the projection
by bands the city sets:

| Word | Projection against the target | Start value, target 95 |
| --- | --- | --- |
| `over` | past the wall | above 100 |
| `ahead` | above the target's band | above 97 |
| `on pace` | within the band | 90 to 97 |
| `behind` | below the band | below 90 |
| `early` | less than a tenth of the window has passed; no projection is shown | |

The bands choose a word and nothing else. They are the city's settings,
given here as start values and tuned from the record. The gauges report
whole points, so a projection made before a tenth of the window has passed
would move by more than five points on rounding alone, and is not shown.
From then on it is shown, however early: a provider burning at well over
its pace on a window's first day is what the card is there to show, as
Codex's row does.

A reading's age is
the age of the meter's run that recorded it, not of the gauge's own
timestamp: Codex's gauge stands still while Codex is idle, and an idle
gauge read this hour is a fresh reading. A meter whose newest recorded
reading is older than two hours shows that reading with `as of` and its
time, and no projection, spare or word: a figure something read, shown as
old as it is. Claude's row can be in that state after a quiet night, when
its token has run out and no session has renewed it (The meter).

A meter of a premium model is marked `gated`: the Mayor steers it only at
the brainstorm's gate. It is used an episode at a time, so no rate is
carried forward for it. Its row shows no projection and no word, and its
`to spare` is the target less the reading.

The target and the bands apply to a provider's longest window, which for
both providers today is the week. A reader may return a shorter window as
well, as Codex's `secondary` would be. It gets a row with its figures and no
word but `over`, since all that matters of a short window is that it does
not reach its wall.

**Routes** names, for each group of roles, the model it runs on and, in
brackets, the standing alternate with whether it is proven. It tells the
Mayor at a glance whether the third lever is there to pull.

**Limits** shows the limits no meter shows: which rigs have a convoy's
build running, against the number Babbie carries; how many charged hands
are at work, whatever their charge, read from the charge's record, since a
hand's work takes Babbie's store as a convoy's does; and how many brainstorms
are in progress, which is the operator's own time.

### The meter

`weforge-capacity meter` records the gauges. A city-scoped order,
`capacity-meter`, runs it on a cooldown of an hour with `no_work_gate =
true`, beside the bridge and the wake. Each run asks every provider in the
city's table for its meters through that provider's reader, and appends one
line per meter to the readings file: the time, the provider, the meter's
name, its percent used, its reset, its window's length where the reader
knows it, and the gauge's own timestamp where it has one. A reader that
fails appends a line with the time, the provider and the kind of failure,
and nothing from the response.

The readings file is on the machine, outside git and outside the store, in
a directory the city's table names, beside the routes file. The state
directory Gas City gives a pack's order and command is named by the pack's
cached copy, so it moves at every move of the pin; the city's directory
stays where it is, and the meter, the card and the route tool read the same
one. It is the record of the gauges, as
Gas City's usage log is the record of its calls, and the card's Burn rows
enter the briefing from it. The run drops readings older than eight weeks.

Two readers exist at first.

- `claude-oauth-usage` asks the endpoint named under Constraints and
  records each row of `limits`: `weekly_all` as Claude's meter, and each
  `weekly_scoped` row under its scope's model's display name, `Fable` on
  12 November. Its reset is `resets_at` to the second, its window's length
  the reset less `window_started_at`, and the gauge's own timestamp
  `as_of`. It reads the access token from the credentials file and uses it
  once, on `curl`'s standard input. It never refreshes the token, never
  writes it and never puts it or the response's body in an error. A refused
  token, answered 401 or 403, is a failed reading of the kind `unauthorized`,
  recorded as such. A Claude session's work is the only renewal seen, so
  through a stretch with no session past the token's eight hours every run
  is expected to fail that way, and the first run after a session has
  worked to read again; the first such stretch shows it. In that stretch Claude's gauge can move only by the
  operator's use elsewhere. A response without the fields it reads is a
  failed reading of the kind `shape`.
- `codex-session-files` reads the newest `rate_limits` event among Codex's
  recent session files, as the interim meter does, and records `primary`,
  and `secondary` where present. An event whose reset has passed is read as
  a window with nothing used.

A provider with no reader yet is listed with the reader `none` and shows on
the card as having no gauge. Adding a provider is a reader in the program
and a row in the city's table.

### The card's program

`weforge-capacity card`, run as `gc weforge-method capacity`, prints the
card from the Queues line down, and with `--json` the same facts as data,
which is what the cockpit's interface will read. It reads the city's scope
and each rig's through `gc bd`, the readings file, the city's table and
the routes. No edge crosses scopes, so the card cannot know which rigs hold
a line's parts without asking; it asks each rig once, for all the lines
together. It writes nothing.

### The Mayor's rule

The fragment gains a section, Capacity. The fragment is the pack's and
serves every WeForge city, so it names no provider, no model and no figure:
it speaks of the Mayor's own provider, a gated meter, the target and a
brainstorm's cost, and the city's table says what those are. It says:

- **There is no count of slots.** Capacity is each meter's window and the
  machine. How many lines are in plan, build and deploy, and how hard each
  is pushed, is the Mayor's to set.
- **The target** is the city's, from its table: each meter the Mayor steers
  ends its window at the target, and none reaches its wall.
- **The levers** are three. Lift: start a queued line's plan or sling its
  build. Hold or push: when a part closes, sling the next or record a hold.
  Swap: move a group of roles to another provider's model with the route
  tool. A build that is running is never stopped for pace; a hold takes
  effect at a part's close.
- **Reading the card.** A meter behind pace has room: lift from the queue,
  lowest priority number first. A meter ahead has none: hold at the next
  part's close, or swap the work toward a provider with points to spare.
  Where the standing alternate is unproven and its audit is read, the Mayor
  does not wait for a proof: it slings the next smallest ready part as that
  alternate's proving run, which moves the work and proves the pair at
  once. When the queue is empty the Mayor says so in Room and does nothing
  else; the operator opens the next brainstorm. A city with one provider
  has no swap, and its card has no Routes line.
- **The points of the Mayor's own provider are kept in an order.** The
  Mayor's own running comes first and is never given up. The operator's
  sessions come second. The city's convoy work and its hands come last:
  when that provider runs ahead, they yield first, by a swap to another
  provider where a proven route exists and by waiting where none does. When
  its meter reaches the target with time left before the reset, the Mayor
  starts no new work on it until the reset, and says so in Room.
- **The brainstorm's gate.** Every brainstorm opens through the Mayor, as
  now. The Mayor opens one when the gated meter and its provider's meter
  each have a brainstorm's cost to spare, or the provider's can be given it
  by holding the city's own work there, which yields to the operator's
  sessions by the order above. Otherwise it tells the operator there is no
  budget and when there will be, the reset at the latest. A brainstorm's
  cost is the city's figure, from its table. A brainstorm that is running
  is never cut short. The Mayor holds the whole capacity, the gated meter
  included, and this gate is its lever on that meter.
- **Who initiates.** The operator opens a brainstorm; the Mayor does not
  call for one. A brainstorm is made by an active and a receiving pole, and
  the active one begins it. While the operator shapes every change, that is
  the operator; a project led by an agent will have that agent in the
  place.
- **Premium models.** No convoy role runs on one. The Mayor may send a
  design-grade composition to a premium model's subagent, choosing among
  the providers' by which meter has points to spare. Research and other
  fan-out run at middleweight at most.
- **Record first** names the readings file beside the stores as what the
  briefing is read from. A reason the Mayor writes to the store, for a hold
  or a swap, names a meter and its word and never its figures, since the
  city's scope is public.

The fragment's briefing section gains the card as its opening, above the
position header. Its section on a new route is rewritten as Standing
proofs, below, has it. Its text on opening a change gains the moment, the
brief, and the phase beads' statuses. Two places that still assume a count
are rewritten: Record first's reading of "the change epics at P1" becomes
the lines, every open change with phase beads, in priority order; and the
position header's "the change in the slot" becomes the lines in flight.

### The city's table

A city keeps its capacity facts in one file of its repository,
`capacity.toml`: the target and the bands, Babbie's limits, the providers
and their readers, the classes with each provider's model, and the groups
of roles with their ranges, each group's formula and its standing set. It
is where every model the city uses is named by class. `city.toml` keeps the
few literals Gas City reads there: the providers' defaults, the subagents'
model, the Mayor's patch and, while it stands, Codex's resume command.

The weforge city's table says: the target is 95; the Mayor's own provider
is Claude; the gated meter is Fable's; and a brainstorm's cost is two of
Fable's points, the operator's figure, until the record says otherwise.
This brainstorm cost under one in its first ninety minutes.

The classes, as the operator gave them on 12 November:

| Class | Claude | Codex | Use |
| --- | --- | --- | --- |
| premium | Fable (`claude-fable-5-2`) | Astra (`gpt-6-astra`) | the operator's brainstorms, on Fable; the Mayor's design-grade compositions, on either. Never a convoy role |
| heavyweight | Opus (`claude-opus-5-5`) | Sol (`gpt-6.1-sol`) | convoy roles; long orchestration is always Opus |
| middleweight | Sonnet (`claude-sonnet-5-5`) | Terra (`gpt-6.1-terra`) | convoy roles, research and other fan-out |
| lightweight | Haiku (`claude-haiku-5-5`) | Luna (`gpt-6-luna`) | janitors, and coding that is defined in advance |

Long orchestration is outside the table: the Mayor, every hand, and the
sessions that brainstorm, plan and decompose stay on Opus, whose window of
a million tokens keeps one price, where Codex's models cost more past
256,000.

The groups and their ranges:

| Group | Roles | Minimum | Maximum | Runs on today |
| --- | --- | --- | --- | --- |
| implement | `gc.run-operator`, `gc.implementation-worker`, `gc.publisher`, `superpowers.implementer`, `superpowers.finisher`, `superpowers.review-fixer` | middleweight | heavyweight | Sol, high effort |
| review | `gc.implementation-reviewer`, `gc.design-implementation-reviewer`, `gc.design-test-risk-reviewer`, `gc.quality-judge`, `gc.review-synthesizer`, `superpowers.code-reviewer`, `superpowers.code-quality-reviewer`, `superpowers.plan-reviewer`, `superpowers.spec-reviewer` | heavyweight | heavyweight | Sol, medium effort |
| janitor | `dog` | lightweight | middleweight | Sonnet, high effort |

The range says where the Mayor may place a group. Whether it can yet is the
proof's question. The ranges are a conservative reading of the city's
records, made by two researchers on 12 November:

- Sonnet ran the implementing roles from 5 to 10 November and completed 39
  of 40 items on the plain path and 13 of 20 on the Superpowers path. Each
  failure is recorded as the environment's or Gas City's, none as the
  model's, and Opus approved nine of its eleven reviewed tasks at the first
  round. That is evidence it worked, not that it is as good: the work, the
  pins and Gas City all changed between the periods.
- Reviews ran on Opus and then on Sol. No lighter model has reviewed, and
  the records cannot say whether either misses defects. The review is the
  gate, so its range stays at heavyweight.
- The janitor's load is the smallest measured, its thresholds are fixed in
  its formula and its tool guards what it removes. Lightweight is plausible
  and untried.
- Four roles have never run: the review-fixer, the two design reviewers and
  the quality judge. No formula on the build's path routes to them. They
  carry their group's range and need no proof until one does.

Each group also names its effort on each provider, as today: Sol at high
for implementing and at medium for reviewing, and Claude's models at high.
A proof is of a group on a model at that effort.

**Models stay current.** The operator's rule is to run each family's
newest model. The table spells full identifiers, since Gas City's alias
cannot be trusted, and a doctor check of the pack,
`weforge-method:models-current`, warns when a provider offers a newer model
of a family than the table names, and when the city's resolved
configuration names a model the table does not hold. It reads Claude's
newest models from the models endpoint named under Constraints, the newest
of a family being the one with the latest `created_at` among the
identifiers that name it, and Codex's from the list Codex keeps, among the
models it lists as visible. That list is only as fresh as Codex's last run,
so the check warns when its `fetched_at` is more than fourteen days old. A
newer identifier is a change to the table, and so a new route.

### The routes and their tool

The models the groups run on today are `[[patches.agent]]` tables in
`city.toml`. They move to a routes file, which `city.toml` includes and
which the route tool alone writes. The file is on the machine and outside
git, so a swap needs no patch. Since an absent fragment fails every load of
the configuration, the file is written before `city.toml` names it and is
never removed while it does: the tool writes it whole, by rename, with an
entry for every role of every group, from the table's defaults, which are
the models of the table above, when it is absent, and before it runs any
command that loads the configuration. `city.toml` keeps the patches of the
roles outside the table.

`weforge-capacity route`, run as `gc weforge-method route`, has these
forms.

- `route show` prints each group: the model it runs on, its range, and
  every model in the range with whether it is proven on the current pins
  and by which merge.
- `route set <group|role> <model> --reason <text> [--rig <rig>]` moves a
  group, or one role, to a model, for the city or for one rig. It refuses a
  model outside the range, and a model not proven on the current pins,
  saying what would prove it. While Codex's command override names a model,
  it refuses any other Codex model, saying why. It writes the routes file,
  reloads the city with `gc reload --soft`, so that sessions already
  running keep their model and are not drained, records the swap with its reason as a comment on the
  city's capacity bead, a standing bead in the city's scope labelled
  `capacity`, and prints the routes as they now stand. The Mayor names each
  swap in its next briefing.
- `route prove --rig <rig> <group>=<model> [<group>=<model> …]` sets the
  named groups to the named models in one rig, for one proving run. Gas
  City sets a model for a role and not for a sling, so a proof takes a rig:
  while it is open, every new session of those roles in that rig runs the
  proof's models, and the Mayor slings nothing there but the proving part.
  The command opens the run's `route-proof` task, which names the rig, the
  formula, the pairs and the pins, and prints what the Mayor slings. A
  proof is the one swap that needs no earlier proof; it still refuses a
  model outside the range, and refuses while the rig has a proof open.
- `route proved <task> --merge <commit>` and `route failed <task> --reason
  <text>` end a proof: they close its task with the merge or the reason,
  remove the rig's entries the proof wrote, so the rig runs the city's
  routes again, and reload.

The entries a proof writes name its task. `route show` and the card's
Routes line warn when the routes file holds a proof's entries whose task
is no longer open, which is what a proof closed by another hand, or
abandoned, would leave: a rig still on the proof's models.

### Standing proofs

The route rule of ADR 0024 is amended in four places.

1. **What makes a route new.** A formula the city has never run; a pin move
   that changes a formula, a step's prompt, a check or the worker role; and
   a change to the table that names a model or a version it did not hold.
   Moving a group between two models that are proven on the current pins is
   not a new route.
2. **A proof belongs to a pair,** a group on a model at its effort,
   through one formula, on the pins current when its run merged. It covers
   the roles of the group that the formula routes to, and holds in every
   rig on those pins. Each group in the table names the formula whose
   proofs gate its swaps, which in the weforge city is the continuation
   formula the Mayor slings. Each act above opens a `route-audit` task, as
   now, and leaves every pair unproven: a pair is proven when a
   `route-proof` task that names it was opened after the newest
   `route-audit` task and closed on a merge. That is the whole test, and
   `route show`, `route set` and the card read it. The audit is done once
   per act, by a hand, and reads the path for every model within the
   ranges of the roles on it. The city's records show what to read for:
   Codex's models refuse a step whose prompt and worker role disagree,
   where Claude's do what the step says.
3. **A proving run** is the smallest ready part of real work, slung alone
   in its rig with the named pairs, as now. `route prove` opens its
   `route-proof` task; the part's merge with no hand ends it, by `route
   proved`, with the merge in its reason. One run proves a pair of each
   group it exercises, so a part's build proves one implementing pair and
   one reviewing pair together. The first proving run after an act is of
   the pairs in use, and its close closes the audit's task. While a proof
   is open nothing else is slung in its rig; work in the other rigs, on
   proven pairs, goes on. A proving run that fails leaves its pairs
   unproven: a seam between a prompt and a role is a finding for the pack,
   whose fix is a new act, and a model that could not do the work is
   recorded on the proof's task.
4. **The standing set.** For each group the table names one model on each
   provider. After an act the Mayor proves the standing set's other pairs
   with the next smallest ready parts, one run at a time. A proving run is
   work the city was going to do, so a proof costs only that its part is
   slung alone. A model outside the standing set is proven when the Mayor
   wants it.

In the weforge city the standing set starts as Sol and Sonnet for the
implementing group and Sol and Opus for the reviewing group, so one run
beside the run in use restores it. The janitor's pair is proven by one
completed run of its order with nothing escalated.

An act unproves every pair, and not only the pairs of the group whose
prompt or check changed. The outside review asked for the narrower rule.
It would need a list of which files bear on which group, and a file
missing from that list would leave a proof standing that should have
fallen, with nothing saying so. Clean close declined the same kind of list
for the pin, for that reason. What the breadth costs is one more proving
run of real work after an act.

While Codex's command override stands, a proof of a Codex pair is of the
pair as the city runs it: started at the table's effort and, where a
session is resumed, at high. The proof's task says so. The override's
retirement changes what runs and is an act; the Mayor opens its
`route-audit` task when stability-sweep-1 delivers it.

While the pack changes daily, an act will often be recent and an alternate
unproven. The card's Routes line says so, which is the point: the Mayor
knows before a meter runs out whether the swap is there.

### The records

Two records join this repository's series: that a city's capacity is its
subscriptions' burn, read by a meter, shown by a card and steered by the
Mayor, with the readers and the undocumented endpoint as a dependency taken
knowingly; and that a route's proof belongs to a pair and is kept standing,
amending ADR 0024.

One record is proposed in weforge-commons, on its branch `city-capacity`:
the store no longer writes capacity as a count. It amends ADR 0013. P1 no
longer means a focus slot and has no limit; priority orders the queue. Its
table:

| Priority | Meaning | Who sets it |
| --- | --- | --- |
| P0 | Broken and preempting everything | The operator, or a session at once, saying so |
| P1 | On the route to the next milestone | The Mayor, by the route the operator set |
| P2 | Beside the route | The Mayor, or the operator |
| P3 | Filed and waiting | The default for a new epic or standalone bead |
| P4 | Parked | The operator |

CONTRIBUTING's section "Priority is capacity" is rewritten to it, and its
loop gains the brief as the moment a change's epic is made.

## Parts, in order

The program must be on Babbie before a prompt or an order calls it, so
weforge-method has two parts with the delivery between them.

1. *weforge-method, the program.* `weforge-capacity` with `meter`, `card`
   and `route`; the `capacity-meter` order; the commands `capacity` and
   `route` with their help; the `models-current` check; the two records;
   the README and the roadmap. Dispatched.
2. *pentaxis93-nix-config.* The `weforge-method` input. A hand.
3. *weforge-infra.* The pin and the deploy, as the delivery procedure has
   them on the day. A hand.
4. *weforge, the city.* `capacity.toml`; in `city.toml`, the include of the
   routes file, the groups' patches removed, the meter order's settings,
   the comment on the Mayor's premium models rewritten to Fable or Astra at
   its choice, and the comment that still calls the implementing roles
   Sonnet's removed; `AGENTS.md`'s Sessions lines on the brainstorm's gate.
   Then the first runs: the routes file written, `route show` read, and the
   table's arrival, which names models the routes did not hold, opening its
   `route-audit` task. A hand, with the Mayor.
5. *weforge-method, the fragment.* The Capacity section, the briefing's
   opening, Standing proofs in place of the section on a new route, the
   brief as the moment a change opens, the two places that assume a count,
   and the hand's prompt on its phase bead. Dispatched, once part 4's audit
   is read, as the proving run of the pairs in use, Sol for both groups;
   its merge closes the audit's task.
6. *weforge-commons.* The record, from its proposal on the branch, and
   CONTRIBUTING. Dispatched after part 5, as the standing set's other
   proving run: implementing on Sonnet and reviewing on Opus.

## Completion

The outline's rule is that work completes on its test and a production run
is a follow-up check. The change is complete when:

- over 24 hours in a row the order ran each hour and recorded a line for
  every meter the two readers return: for Codex's a reading in every hour,
  an idle gauge's unchanged reading among them; for Claude's a reading, or
  a failure of the kind `unauthorized` in an hour after its token ran out
  with no Claude session since;
- the Mayor's briefing opens with the card, its Room line above the
  program's output, and every line on it is a change with phase beads;
- no document says the city has a count of slots: the record and
  CONTRIBUTING are on weforge-commons' `main`, and the outline's capacity
  line is rewritten;
- part 5 merged with no hand on Sol and part 6 on Sonnet and Opus, each
  `route-proof` task closed on its merge, and `route show` lists the four
  pairs of the standing set as proven;
- the Mayor then moved the implementing group to Sonnet and back with
  `route set`, and each swap is on the capacity bead with its reason;
- the two records are in this repository's series.

The follow-up checks, dated in the outline when the change completes: at
the first reset of each subscription that follows a full window under the
rule, the Mayor reads the meter's last reading before the reset. Between
90% and 100% with no halt passes. A window that ends lower with an empty
queue is the queue's finding, not the rule's.

## Left to the Mayor

- **The card by hand, from the day this spec is approved.** The Mayor gives
  the card in the form above at its briefings, placing each line by its own
  reading of the stores, before any part merges.
- **The interim meter.** The Mayor gives it Claude's reader as this spec
  describes it, the token never printed, so the hand-filled card has both
  gauges; it retires when part 3's deploy brings the order.
- **The stores brought level.** Phase beads for the open changes that
  predate them; priorities by the new table, the deferred change and the
  arc's epic among them; the capacity bead. The three older beads the part
  rule does not find (The pipeline): stability-sweep-1's city part given as
  tasks beneath the epic gains a part that carries `member:weforge`, with
  its tasks moved beneath it; its single-task part and github-adapter's
  city part given as tasks gain the `member:` label of their repository or
  a part of the same form. The open changes' deploy tasks gain the label
  `deploy`.
- **Whether a command renews Claude's token without spending tokens.** The
  spike could not run it, since a command that might renew the token is
  one it may not run. The smallest run that settles it: after a stretch
  with no Claude session, once the meter has recorded `unauthorized`, run
  `claude auth status` once, and read whether the credentials file's
  modification time and `expiresAt` moved, and whether the next run of the
  meter reads. If it renews the token, the order may run it first, by a
  change to the meter's order; the meter itself never renews it.
- **The outline.** The Current focus capacity line and the question of 6
  November with its answer are rewritten to this change, and the two
  follow-up checks dated. The change's own item still says "slots the Mayor
  fills", "equal tiers" and a proposed home, and is rewritten. The rule for
  a Current focus, in How we use this outline, states capacity as a number
  of projects for every area; it is reconciled with an area whose queue and
  capacity are read from a store.
- **The route audit of Codex's override.** When stability-sweep-1 retires
  the command override, the Mayor opens the `route-audit` task that act
  calls for (Standing proofs).
- **The change that measures models.** The operator wants a first-class way
  to learn which model suits which job, and to stay current, as a line of
  its own. The Mayor writes it into the outline for the operator to shape,
  beside `#method-experiments`, which already separates a comparison of
  models from a comparison of methods. Whether reviewers can run lighter
  and whether Terra, Haiku and Luna do the work are its questions; until it
  answers them the ranges above stand. Terra and Luna cannot be routed at
  all while Codex's command override stands.
- **The bands and a brainstorm's cost** are tuned from the readings, by a
  patch to the city's table with the reason.

## Left to the builder

The plan's spike, in a scratch city on the city's pins, settled the rest of
what this spec left open; its answers are stated above, and the plan makes
the builder's decisions. Two points it could not run:

- **A soft reload with a model changed.** Read in Gas City's source and not
  run, since a controller for a scratch city is a supervisor's. The first
  run that changes a model, the standing set's proving run in part 6, shows
  it: a session open before `route prove` keeps its model, and a session of
  a proved role started after it runs the proof's model.
- **The endpoint's answer to a token past its life.** Not measured, since
  an old token cannot be kept without writing it. A token the endpoint
  refuses is answered 401, and the reader takes 401 and 403 alike as
  `unauthorized`; the first quiet stretch records the answer, as the
  completion condition requires.

## Inputs

- The handover brief, in the operator's outline under the change's item,
  and the brainstorm's exchange of 12 November with the operator, whose
  decisions this spec states.
- This repository: the Mayor's fragment as loop-in-city's part 5 left it;
  the orders and `src/wake.rs` for an order's program; the README; ADRs
  0024 and 0025; the spec of clean close, The pin follows the pack.
- The city: `city.toml`, `AGENTS.md`, `.gc/usage.jsonl`, and the stores of
  12 November.
- weforge-commons: `CONTRIBUTING.md`, Priority is capacity, and ADRs 0013,
  0014 and 0018.
- The interim meter at `/var/mnt/scratch/archive/capacity/`, a Codex
  session file, and Claude Code 2.1.312's usage endpoint as it answered on
  12 November.
- The two researchers' reports of 12 November on each role's load and on
  how builds went on each model, kept with the brainstorm's session.
- The plan's spike of 12 November, its log and results under
  `/var/mnt/scratch/city-capacity/plan/`: a scratch copy of the city with
  its routes in an untracked fragment, Gas City's source at v1.5.1, the
  endpoint, the providers' model lists, and the stores read against the
  part rule.
