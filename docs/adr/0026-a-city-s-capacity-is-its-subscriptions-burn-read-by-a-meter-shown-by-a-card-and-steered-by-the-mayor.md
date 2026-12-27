# 26. A city's capacity is its subscriptions' burn, read by a meter, shown by a card and steered by the Mayor

Date: 2026-11-13

## Status

Proposed

Amended 2026-12-22 by [ADR 0052](0052-which-model-does-a-kind-of-work-is-a-city-s-table-resolved-by-one-program-and-refused-at-the-harness-s-doors.md): kinds of work stand in place of groups of roles, and assignment in place of the swap.

Amended 2026-12-22 by [ADR 0055](0055-ready-means-startable-and-no-open-change-is-passed-over.md): the hold is no longer a lever, since a piece that should wait records what it waits for, and the card opens with the work that can start.

Amended 2026-12-24: an allowance is a stock to spend until its reset, so the card says what is left and measures no pace.

Amended 2026-12-25: the city still aims to have each subscription at about 100 percent used at its reset, as a target the Mayor steers toward and not a rule, with no steady speed asked.

Amended 2026-12-25: the older `[groups]` table shape, its retired `gated` key, the card's `routes` array, and `route set` are removed; every table holds `[policy]` and `[kinds.*]`.

Amended 2026-12-26: a steady pace is a normal goal. It follows from the aim of nothing left at the reset, spent on the most valuable work, and no program holds an allowance to it.

Amended 2026-12-25: no second city is stood up beside WeForge's own (weforge-commons `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`, its ADR 0057), so no hosted city draws on that city's card.

## Context

A count of slots does not say how much work a city can carry. Its providers
have subscription windows, its machine has limits, and its work burns those
subscriptions at different rates. A queue can wait while a subscription has
room, or work can reach its wall while another provider has points left.
The Mayor needs the work in flight and the recorded gauges together to decide
what to start, hold or move. A count of builds the machine carries at once is
a slot count of the same kind: it guesses at the machine where the host can be
read.

Gas City's usage log records calls, not a provider's subscription gauge.
The planning stores hold work and its progress, but no edge crosses their
scopes. Neither source alone can give the Mayor the city's capacity. Keeping
the facts in a card and the decisions with the Mayor follows the pack's
principle: a program reports what it can know and the Mayor acts on it.

A provider can also cap one model's use at a share of the same subscription,
and gauge that share as a meter of its own. Such a meter is part of the
provider's capacity, not capacity beside it, and the city presses no work toward
it. Shown beside the provider's meter with points of its own left, it reads as a second subscription with room to
fill. Leaving it off the card loses what it records. The table therefore
declares such a meter within the meter it is part of, with the one use the city
puts it to, and the card shows it under that meter as a share of its own cap,
with its purpose and reset. The containing meter says what the allowance has
left.

The card first measured each meter against a straight line to its reset, with a
target, a band above and below it, and a word for each side. A meter under the
line read as having room and one over it as having none, whatever was left. So
reviews were moved off a fuller account onto an emptier one, which ran dry the
same night, and an account with plenty left was held back. The operator asked
(2026-12-24) that work go where there is room, that no account run dry while
another that could do the work has some, and that none of it hang on somebody
reading a card. So the line, its bands and its words are gone, and a program
answers which provider has room.

The target went out with them, though the operator never ended it, and the next
day an account sat nearly unused with days left while nothing in the text
called that a matter to act on. So the text names the target again (2026-12-25)
and no program does: the card already forecasts what would be left unused at a
reset, which is the distance to the target.

What the operator said on 2026-12-24 of an allowance's speed was meant for the
days of a doubled allowance. On 2026-12-26 they said that a steady pace is a
normal goal of the city. A pool renews each week and what is unused by then is
lost, while one that runs out early stops the work that needs it. So the goal is
nothing left at the reset, spent on the most valuable work, and pace is what
follows from it, with no line, band or rule to hold a speed.

The card first showed each meter's newest reading in the meter's record, which
the meter takes hourly, and marked one old only after the table's freshness
limit of two hours. A meter can move tens of points within an hour while the
city works on it, and a figure shown without its time is read as the present.
A reading an hour old shown so was acted on as the meter now, and the work
moved on it. So the card reads each meter itself when it runs (revised on
2026-12-14). Three other remedies were set aside. A shorter freshness limit
still shows a copy up to the meter's interval old. A card that wrote its own
readings into the record would make two writers of it at uneven times, and
each of its timeouts would be a failure in the record, which the wake tells
the Mayor as a stopped meter. A cache of the card's reads is a stored copy
again.

The cross-repository change to priority and the queue is proposed in
weforge-commons' ADR 0027, *A city's capacity is its subscriptions' burn, and
priority orders the queue*, in `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`. This
record decides the pack's meter, card and route tool for `city-capacity`;
the commons record owns the loop's priority rule.

## Decision

A city's capacity is its subscriptions' burn and what its machine can carry,
with no count of slots or builds. The Mayor steers it from a card. The pack
supplies `weforge-capacity`, whose `meter`, `card`, `route` and `models`
commands read one city table, `capacity.toml`, tracked in that city's
repository. The table names the freshness, providers and
readers, the Mayor's provider and a brainstorm's cost, and declares each
meter that is part of another's capacity, with its use.
Capacity classes name each provider's models. Groups name the roles that
move together, their class ranges, effort per provider, default, proving
formula and standing alternatives. These are city settings, not pack constants.

The city-scoped `capacity-meter` order runs `weforge-capacity meter` regularly,
with no work gate. Each provider has a reader. `claude-oauth-usage` reads the
provider's usage endpoint, taking the existing access token from the local
credentials file for that request alone and passing it on curl's standard
input. It neither refreshes nor writes the token. `codex-session-files` reads
the newest gauge in recent local session files. `agy-usage` reads the quota
the Antigravity CLI reports for the account, a reading that runs no agent and
spends nothing; it runs agy with its sign-in kept in agy's own file, and
itself looks only for that file's presence, never at the credential. A provider
without a reader can be named with `none`, and the card says it has no gauge.
A hosted city on an account that is already metered names that provider's
reader `none` and can use the main city's card for a single active job within
a fixed first-job allowance, with the main city's Mayor able to suspend that
rig through the hosted city's normal control path; the order of priority stays
that of weforge-commons' ADR 0027.

The meter appends the time, provider, meter, used percentage, reset and, where
known, window length and gauge time to `readings.jsonl`. A failure records
only its kind. The readings live outside git and the planning stores, in the
directory the city's table names. That directory stays fixed when a pack pin
moves, unlike the pack state directory Gas City supplies. Appends are locked
and old readings are pruned. No token, response body or gauge figure enters
an order's output or the store; the meter's output names only what it recorded
or the kind of failure.

The usage endpoint is undocumented. This dependency is taken knowingly
because it supplies the subscription gauge the Mayor needs. A change to its
response shape makes the reader record `shape`, without copying the response
into an error. A meter with no good reading then shows as missing on the card.
A previous good reading stays visible with the failure and its time, rather
than computed burn. Restoring the gauge requires adapting the
reader to the endpoint's new shape; no guessed reading substitutes for it.

`gc weforge-method capacity` runs the card. It reads the city's scope and every
rig's scope once, together with the table, readings and routes, and reads each
provider's meter itself, with the reader the meter runs, alongside the stores
and within a bound of seconds, since someone waits for the card. From these it
reports queues, the pipeline and each line's progress, what each meter has left
and until when, routes, and what is running (builds by rig, hands and brainstorms) with
no limit on it, in text or JSON. What the card shows of a meter is that meter
as it is when the card is read, or the card says it is not, and from when. Only
the card's own reading can be the meter now, and only where its gauge is from
within minutes of the card's time and its window has not reset since; any other
reading, the record's newest among them, is shown as of its time with no
forecast. A meter with nothing left is the exception: it is used up until its
reset whatever its reading's age, since use does not fall before then and an
account nobody runs on reports nothing. A read that fails or runs past its bound shows its kind beside
the record's last reading. The card makes one forecast, since it is a fact to
plan by: where the last day's use leads if it went on, the hour the meter would
be used up or what it would leave at its reset. The record's readings supply
that use, drawn across twelve hours at least so that a reading's own error of
about a point moves it little, and counted from a reset pressed inside the
window where the readings fall. They never supply a meter's present. Beside what is running it reports the
machine's reading from the host: its load against its cores, its available
memory, and whether a Nix build is running in its store. It writes nothing; the
meter alone writes the record, which the wake's sweep and the route tool read
for a meter's room by the table's freshness limit. The Mayor supplies the
heading and Room judgement. Stale and missing gauges remain explicit. A meter
within another shows its used share of its own cap and its use, indented under
the meter it is part of. A provider's shorter window that can stop its work
alone, as Gemini's five hours beside its week, is declared within the
provider's meter in the same way, and shown only when it is nearly used up.

`policy room` answers which provider takes a kind of work now, of another family
than its authors', by the same readings: the one with the most left. A session
that needs a reviewer asks it, and the route tool chooses a build's providers by
the same measure. A Codex run past the account's allowance is paid from its
credits, which the city never spends, so `policy run` and the hand command ask
the account itself before they start one, and `route assign` and `route prove`
where the work they route would run there. Each refuses while the answer says
ordinary use is not allowed, though no other provider could take the work, since
work that waits costs less than money spent. Where there is no answer the run
goes on, since most runs are within the allowance.

A provider can be capacity the city reads and does not spend. Gemini's quota
serves the operator's own work first: the city shows it so that what it runs
there is budgeted against a gauge, and routes no work to it. The table marks
such a provider by naming no model of it in any class. Its meters are on the
card with their burn, its harness is not read, since it has no pair to prove,
and the wake's sweep never reports its room, since room the city may not fill
is no reason to open the Mayor's turn. A meter of it that stops is still
told, as any meter's is: the budget of the city's runs there is the Mayor's,
and it is read against that meter. Naming its models in the classes is what
would make it a route.

`gc weforge-method route` shows, sets and proves group or role routes within
the table's ranges. A normal swap needs a standing proof for the pair
([ADR 0027](0027-a-route-s-proof-belongs-to-a-pair-and-is-kept-standing.md)).
The tool keeps `routes.json` and renders `routes.toml`, the fragment the city
includes, outside git beside the readings. A writer replaces the fragment
whole by rename, with every role's default beneath the overrides. A reader
uses the saved state without regenerating the fragment, since a read must
leave even overrides made outside the tool intact. The city cannot load
without the fragment, so writers never remove it. They lock the route state
through their reload so concurrent swaps cannot lose each other's work.
The tool calls `gc reload --soft` to preserve running sessions, warns when
configuration drift could not be accepted and sessions may drain, and records
the swap and reason on the city's capacity bead. A failed reload leaves the
written routes in place for recovery.

The Mayor has three levers. Lift starts a queued line's plan or slings its
build. Hold or push waits at a part's close or slings its successor. Swap
moves a group to another provider with room, using the route tool. A running
build is never stopped to save an allowance; a hold takes effect at a part's close. The
Mayor's own provider's points have an order: the Mayor's running first, the
operator's sessions next, and convoy work and hands last. The latter yield
first by swapping where a proven route exists, or waiting where none does.
The Mayor opens a brainstorm when its provider has the table's brainstorm cost
left, and looks more closely first when that account would be used up before its
reset or the meter within it for design is near its cap. It starts no new work
on its own provider once that is used up.

The city aims to leave nothing of a subscription at its reset, spent on the most
valuable work, since using the tokens is what the city is for, an allowance
unused then is lost and one that runs out early stops the work that needs it. A
pool is therefore spent at about what is left divided by the time left, worked
out again as things change. Ahead of that, only the most important work is
taken, closing first; behind it, more is opened; between pools, a piece goes to
the one with the most left for its time. It is a target the Mayor steers toward
with judgement, not a rule or a gate. The Mayor steers by which ready work goes
first and which provider it runs on, never by holding or stopping work, and room
is a reason to start ready work, never to invent work. The margin kept below the
target is the Mayor's: running to zero is acceptable in the last night before a
reset and not earlier, and an account's paid credits are never spent.

The `models-current` doctor check warns when a provider offers a newer model
in a family, the resolved configuration names a model outside the table, or
the locally cached model list is stale. A table change that introduces a
model is a route act under ADR 0027, not an automatic upgrade.

## Consequences

The Mayor can choose work from each meter's burn, read when the card runs and
dated where it cannot be, and from progress, without a second
controller or a patch to city configuration for each swap. A hold or swap
reason names the meter and whether it has room, never its figures, because the
store is public. The card's facts do not themselves decide how hard the city
runs.

The city must supply its table and include an already rendered routes
fragment. The readings and routes directory must survive pack pin moves.
Provider readers and the usage endpoint remain dependencies to maintain;
explicit missing and stale states keep a failed dependency visible.

The pack supplies the program, commands, order and check. The city's
configuration and the Mayor's capacity instructions are delivered by their
parts of city-capacity, and the commons record carries the shared loop change.
