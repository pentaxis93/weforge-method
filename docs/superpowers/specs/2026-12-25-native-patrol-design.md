# native-patrol: design

Date: 2026-12-25

Slug: native-patrol

Home: weforge-method

Status: derived alone, on the in-city route, on 2026-12-25, by a hand of the
weforge-method rig on Claude Opus 5.6 (`claude-opus-5-6`), from the change's
brief on its epic and the Mayor's charge of the same day. The operator was not
in the session. Reviewed on 2026-12-25 by Gemini Neon (`gemini-4-neon-high`),
approvable after revision; revised to the triage the same day. Returned by the
liaison the same day with four corrections, three on the clearing of the
tracking rows and one on whose decision the orders' pace is, and revised to
them. Approved by the liaison on 2026-12-25 at
5a1a1a27ea6b61c6a34d267bf266955f48801677. Corrected in the build the same day,
on the Mayor's word: the sweep's interval override is removed when the skip is
added, and restored when the skip is removed.

Amended 2026-12-25: the operator decided that Babbie is WeForge's hosting and
that no private city is stood up (weforge-commons ADR 0057).

Amended 2026-12-26: the operator decided that WeForge hosts no factory for
anyone else (weforge-commons ADR 0058), so the order that put this change
before the first client's city has no subject left.

Sources read: weforge-method at c39e5462 (including
`skills/derivation/SKILL.md`, the method followed here); weforge-commons at
b412dae; the city's repository at e29083c; Gas City at tag v1.5.1 (4f698fe2),
its `bd` and core packs whole where they bear on an order, the same files at
tags v1.5.2 and v1.5.3 where named, and on `main` as GitHub served it on
2026-12-25; the operator's standing decisions, the city's event log from
2026-12-23 21:06Z to 2026-12-25 15:24Z and its archive from 2026-12-14 to
2026-12-23, the controller's journal from 2026-12-14, and the archive the JSONL
export writes. The hand ran nothing against the planning stores to measure them.
Claims these sources do not establish are marked [unverified] and gathered under
Unverified repository claims (for the plan).

## Intent

A Gas City city keeps itself in order by orders, small programs its controller
runs by the clock. WeForge's city runs upstream's and changes a few of them.
Someone who knows Gas City and opens this city should find upstream's upkeep
there, and beside each difference a reason that is true today. Today they find
one upstream order switched off with a program of WeForge's in its place,
several settings that differ, and none of it in
[the ledger of departures](../../upstream/departures.md).

The problem is therefore small: to settle each difference, by returning it or
by writing down why it stays. The smallest change that does so is an edit to
the settings, some rows in the ledger, and one record of what waits for
upstream. This design is that change and adds no machinery.

It finds that two settings return now, one order returns when upstream releases
a fix it has already merged, and the rest stay with their reasons. One of the
two returns needs a second, later change, since rows have gathered behind it.

This grounding takes for granted that a setting upstream offers, such as an
order's interval, is a departure when it differs from upstream's default
without the city's own facts requiring it, and that naming the recipient of an
escalation is not one: upstream leaves that to each city, and its default,
`human`, is an address no session of this city reads.

## Decided and proposed

### Decided by the operator before this session

- **Upstream is the anchor** (2026-11-17). Native is the default, and a
  deviation needs a good reason, recorded. Where WeForge has rebuilt something
  upstream has, it returns to upstream's mechanism, consciously: each return is
  reviewed first, since a rebuild can hold a part upstream lacks. Reason: a
  native mechanism is one WeForge can count on without maintaining it; users
  who know upstream should meet no new mechanism for what upstream designs
  well; and changing upstream without a good reason is not professional.
- **The bridge is the example** (2026-11-17, in the same decision). Its Dolt
  push returns to upstream's `dolt-remotes-patrol`, unchanged and under its own
  name, and its Radicle mirror stays as WeForge's own, renamed for what it
  does.
- **The push and the mirror never write a hub at once** (2026-11-17), and what
  an old exception protected is looked for inside upstream's design first.
- **`dolt-health`, `beads-health` and `gate-sweep` stay at 2 minutes**
  (2026-11-17). Reason: the cost they save, with no missed problem found.
- **`order-tracking-sweep` runs every 5 minutes and the controller patrols every
  60 seconds, in the release too** (2026-11-18). Reason: the release must work
  for someone who installs it, on a modest machine, and a factory that keeps two
  of eight cores busy at idle does not.
- **The patrol and the dispatch cap return to upstream's 30 seconds and 4**
  (2026-11-20). The reference machine runs them now, as a first user's install
  would, and this city's return to both retires a workaround. Reason: the 60
  seconds are a workaround for the cost that the change city-performance
  removes. Whether the return is a target of that change or a step after it was
  left open.
- **The city follows Gas City's releases, not upstream's main line**
  (2026-12-10). It runs a release with a small patch series and sends its fixes
  upstream so that the series shrinks. Reason: following releases is the
  cleanest course and the conventional one, and testing upstream's main is
  upstream's work.
- **Less is better than more internal machinery** (2026-12-19). New machinery
  is built only where what exists cannot carry the work. Reason: internal
  machinery is expensive to maintain.
- **This change stands before the first client's city** (2026-12-21). The brief
  gives no reason for it.

### Decided by the operator in this session

None. The operator was not in the session.

### Proposed by this design

1. The bridge keeps the Dolt push until the city takes the first Gas City
   release that carries upstream's #7866. The push returns then.
2. The JSONL export's alert threshold returns to upstream's now, in the city
   and in the factory's defaults.
3. The city keeps closed order-tracking rows for 6 hours again, the factory's
   default, in place of the temporary 72. `order-tracking-sweep` is skipped
   while the rows gathered since are cleared, and then runs again.
4. The 6 hours and the reaper's age stay. They, and the pace the operator has
   decided, each have a row in the ledger. The factory's defaults keep the
   60-second patrol and the 8 dispatches until a tick fits upstream's.
5. The Dolt pack's agent `dog` sends its escalations to the Mayor, as every
   other upkeep order of the city does.

## Design

### The bridge's push

**Upstream's order does nothing in this city today.** `dolt-remotes-patrol`
runs `gc dolt sync`. Every scope of the city is on Gas City's default
transport, where `bd` runs the scope's Dolt server (`"dolt_mode":
"proxied-server"` in each scope's `metadata.json`). There, at 1.5.1, every
command of the Dolt pack that loads its `runtime.sh` and does not handle the
case itself prints `dolt lifecycle is owned by bd for proxied scopes; nothing
to do` and exits 0. `gc dolt sync --dry-run` in the city printed that line on
2026-12-25. Switching the order on in the bridge's place would report success
every 15 minutes while no store reached its remote.

**Upstream has fixed it, and no release has the fix.** Pull request
[gastownhall/gascity#7866](https://github.com/gastownhall/gascity/pull/7866),
"push bd-owned proxied scopes in gc dolt sync", names this fault and was merged
to `main` on 2026-11-17. The sync script at tags v1.5.2 and v1.5.3 does not
have it.

So the operator's decision holds, and its moment is the first release the city
takes that carries #7866. Two ways to have it sooner were weighed and left:

- **Take upstream's `bd` pack alone from a commit that has the fix.** The city
  pins that pack apart from `gc`, so this could be done today. It would run
  upstream's main line beside a released `gc`, which the decision of 2026-12-10
  sets aside.
- **Carry #7866 as a patch.** The scripts belong to the pack, which the city
  imports from upstream and not from WeForge's build, so the patch would need a
  copy of the pack of WeForge's own. That is a larger departure than the one it
  removes, for a push that works today.

Until then the bridge stays as it is, under its present name, since it still
does both jobs. Renaming it now would touch every reader of the name twice.

**What the return will meet.** These are facts for whoever does it, and not a
plan of it:

- Upstream's sync chooses a remote by itself only where its URL begins
  `file://`. The city's hubs are `git+file://`, so as they stand each database
  needs `GC_DOLT_REMOTE_<DB>=origin` in the order's environment, and one
  without it is skipped, not failed.
- The bridge holds parts upstream's order lacks: it makes a new scope's hub and
  points the store at it, keeps the hub's git repository small, clears the spool
  files Dolt leaves, and publishes the named scopes to their forge.
- `bridge.lock` covers the hubs' one writer, and the host's backup takes the
  same lock ([ADR 0020](../../adr/0020-the-bridge-mirrors-a-scope-s-hub-to-its-forge.md)).
  Upstream's order takes no such lock, so a backup could read a hub while it is
  written.
- The mirror records the Dolt commit it published beside the hub's git commit.
  Once another program pushes, a push can fall between those two reads.
- Upstream's sync works through the scopes one after another, calls `gc bd`
  several times for each, and calls `gc rig list --json` on every run, which
  WeForge's recurring programs avoid because it is slow.
- Upstream's order sets no timeout, so the controller ends it after 300 seconds,
  whatever the script allows a push. The bridge has 20 minutes. Of its 160 runs
  in the event log read here, six took longer than 300 seconds and the longest
  621, with its other work in that time. The order needs a `timeout` in the
  city's override.
- `gc dolt sync --dry-run` classifies each scope without pushing, so upstream's
  reading can be compared with the bridge's results before the push changes
  hands, with one of the two pushing at any time (library record, 2).

### What returns now

**The JSONL export's threshold.** `jsonl-export` alerts and holds back its push
when a scope's count of records changes by more than a percentage between two
runs: 20 upstream, 100 here. It was raised on 2026-11-08 because one build had
grown a scope from 404 records to 567, by 40 percent, and sent an alert. At 100
the check cannot see a loss at all, since a count cannot fall by more than 100
percent: a scope that lost nine tenths of its records would be exported without
a word. That was not weighed when it was raised.

At 20 a false alert is cheap. The script commits the export all the same, so
the next run compares with the new count, sends one mail for the event, and
pushes again on that next run. It is also rare: over the 1,164 exports of the
14 days to 2026-12-25, the largest change in any scope's export was 10.0
percent, measured by the file's size. A small scope can still pass 20 percent
in one large build, and the mail then says what happened.

The variable is removed from the city's settings and from
`factory/defaults/city.toml`. The recipient beside it stays.

**The city's 72 hours for order-tracking rows.** The city set this on
2026-12-23, in place of 6 hours, until the build that prunes beside the orders'
pass and not inside it. The `gc` the city runs is that build: its version names
`orders-lane`, whose history watchdogs have a goroutine of their own. The
reason has ended and the setting returns to `6h`, which the factory's defaults
already have.

Two programs delete those rows. The controller's own prune takes at most 100
every 15 minutes. `order-tracking-sweep` also deletes every row past the age
each time it runs, one at a time and with no limit, since upstream's order
passes `--confirm`. While 6 hours was in force the order did most of the work.
From 17 to 22 December the city fired 5,600 to 6,700 orders a day, and the
controller's prune took 1,316 to 1,474 rows of each day's, about 15 a run. No
backlog was left from that time, so the order took the rest, about four fifths.
Its runs show it: a median of 44 to 70 seconds then and 22 now, when no row is
old enough to delete, which comes to about 2 seconds a row.

At 15:48Z on 2026-12-25 the store held 13,656 closed rows, by the liaison's
count. They grow by about 7,000 a day until the first reach 72 hours, on 26
December, so the return makes up to 20,000 old enough at once. There are two
ways to clear them:

- **Leave the order on.** At 2 seconds a row it would delete for its whole 5
  minutes, be cut off, and start again, for half a day or more. In November's
  trial on a copy of the city, 13 of its runs in a row ended so, probably over a
  backlog. From 14 to 23 December, in the 39 windows where a sweep ran for 4
  minutes or more, the rest of the city was slower: `beads-health` took a median
  of 10 seconds against 3 beside a sweep of under a minute, and `wake-sweep` 45
  against 8. Whether the long sweep caused that or suffered from it, the log
  does not say.
- **Skip the order and let the controller's prune clear them alone.** Its limit
  keeps the load small, but this city has never seen it work at that limit. It
  must carry the city's whole daily rate, about five times what it did in
  December, before it gains on the backlog. At 100 rows every 15 minutes it
  takes 9,600 a day against the 7,121 the city wrote on 2026-12-24, which leaves
  about 2,500 a day for the backlog, so eight days is the best case and not the
  expected one. At 2 seconds a row a run of 100 fits its 15 minutes easily. At
  the 7 to 12 seconds a row that the city's settings record for a loaded machine
  it may not. Each row costs about 9 calls of the store. On a scratch copy of the
  city in November, a run of 100 ended inside a tick of 401 seconds.

The second is taken. The controller is near its limit, so a slow way that can
be stopped is better than half a day of a load whose effect is not known, and
one day shows whether it works. `order-tracking-sweep` joins `[orders] skip` in
the same change that sets `6h`, and the city's override of its interval comes
out with it: Gas City 1.5.1 scans no skipped order, so an override that names
one matches nothing, and it then applies none of the overrides after it.
Nothing else is lost meanwhile: the order's
other work, closing the row of a run that died, the controller also does by
itself, for rows 2 minutes old where the order waits 10.

After the first full day the worker adds up the rows the controller's journal
says were pruned and sets them against the orders fired that day. The prune
works if it took at least 1,500 more, which clears 20,000 rows within two weeks.
If it took fewer, the worker tells the Mayor that day, with the first way and
its cost as the other choice. The rows are cleared when the journal shows prunes
of fewer than 100 rows, with no error and no prune passed over. The skip then
comes out again. A new city starts at 6 hours and needs none of this.

**The dog's escalations.** `mol-dog-stale-db` still does its work in this city,
and it runs in an agent, `bd.dog`, whose environment an order's override does
not reach. Its escalations therefore still go to `human`, though the comment in
the settings says that every order's go to the Mayor. The agent's patch gains
`env = { GC_ESCALATION_RECIPIENT = "mayor" }`: in the city's settings, and in
the dog's row of `factory/defaults/claude.toml` and `codex.toml`.

### What stays, with its reason

**The orders' pace, which the operator has decided.** `dolt-health`,
`beads-health` and `gate-sweep` run every 2 minutes where upstream says 30
seconds, `order-tracking-sweep` every 5 where upstream says 1, and the
controller patrols every 60 seconds, starting up to 8 orders, where upstream has
30 and 4. The 8 is the other half of the 60 seconds: it keeps the capacity that
4 orders every 30 seconds have.

The reasons still hold when measured. Under a 60-second patrol, upstream's
intervals would run each of the four once a minute, about 3,300 more runs a day
on the 7,121 fired on 2026-12-24. Each run writes a tracking row that the store
creates, closes, and deletes, and `order-tracking-sweep` alone took a median of
44 to 70 seconds a run while rows were kept 6 hours. The controller's tick is at
its bound. What the city gives up is up to a minute and a half in noticing a
store that fails. It gives up nothing in closing a dead run's row, which the
controller does by itself.

**The patrol and the cap in the factory's defaults.** The defaults have held 60
seconds and 8 since they were written on 2026-12-22, so a city made from them
today does not run upstream's, as the decision of 2026-11-20 supposed of a first
user's install. The two decisions do not conflict once each has its time. That
of 2026-11-18 puts the 60 seconds in the release, for the sake of a modest
machine. That of 2026-11-20 says what ends them: the tick's cost being gone. It
is not gone. On the reference machine, at upstream's 30 seconds and 4, the
tick's p95 on 2026-11-28 was 38.5 seconds against a bound of 22.5. So the
defaults keep 60 and 8 now, and they are what gives way, both together, when a
reading of the reference machine at upstream's values meets the bound. The
reference machine goes on running upstream's values. A city made there from the
defaults sets the two for itself. When this city returns stays as open as the
operator left it, and is city-performance's.

**Six hours for order-tracking rows**, where upstream keeps them 7 days. At the
rate above, 7 days would hold about 50,000 rows that nothing reads: upstream
keeps every order's last ten runs whatever their age.

**The reaper's age for closing issues.** Upstream closes an issue of the city's
own scope that nobody has updated for 30 days, unless it is urgent, an epic, or
tied to open work. On 2026-12-16 that closed eighteen findings and standing
records, the operator's standing decisions among them. The script has no off
switch, so the city sets a century. This is not a matter of cost, and it stays
until upstream can leave the step out.

### What is left as upstream ships it

At 1.5.1 four of the Dolt pack's orders, `dolt-health`, `mol-dog-compactor`,
`mol-dog-doctor` and `mol-dog-phantom-db`, end at the same line as
`dolt-remotes-patrol` and do nothing in this city. They ran 1,369 times in the
42 hours read, at a median of a second or less, and 779 times on 2026-12-24,
which is 11 percent of that day's tracking rows. Skipping them would save those
rows and add three departures, `dolt-health` being one already by its interval,
and each skip would hide the day upstream makes the order work here. They stay
on. The inventory says what they do on this transport, so that
nobody counts on them.

`mol-dog-stale-db` is not one of them: its cleanup still ends orphaned test
servers on such a city.

### The ledger's text

Five rows join the table of `docs/upstream/departures.md`. Each lives in the
pack and in WeForge's city, so a setting is changed in both places, and the
ledger's "Where it lives" takes that value beside its three, as does its form
test:

| What departs | Where it lives | Reason | What retires it |
| --- | --- | --- | --- |
| The bridge pushes each scope's store to its hub, and upstream's `dolt-remotes-patrol` is skipped. | the pack and WeForge's city | On Gas City's default proxied transport upstream's order runs `gc dolt sync`, which at 1.5.1 pushes nothing and exits 0. | The first release the city takes that carries #7866 (on `main` since 2026-11-17, not in 1.5.3). The push then returns to upstream's order, and the bridge keeps the forge's mirror under a name that says so. |
| The controller patrols every 60 seconds and starts up to 8 orders a tick, where upstream has 30 and 4. | the pack and WeForge's city | A workaround for what a tick costs: each reads the stores again, and an installed city must work on a modest machine. The 8 keeps the capacity 4 orders every 30 seconds have. | The cost's removal. The defaults return to 30 and 4 when the reference machine, which runs them, keeps the tick's p95 within 75 percent of 30 seconds; this city returns with city-performance or after it. |
| `dolt-health`, `beads-health` and `gate-sweep` run every 2 minutes and `order-tracking-sweep` every 5, where upstream has 30 seconds and 1 minute. | the pack and WeForge's city | The cost they save, with no missed problem found. Upstream's intervals would add about 3,300 runs to the 7,121 the city fired on 2026-12-24, each with a tracking row the store creates, closes, and deletes. | A tick with room for them, read by the benchmark, or upstream recording an order's run without a row in the store. |
| Closed order-tracking rows are kept 6 hours, where upstream keeps them 7 days. | the pack and WeForge's city | A busy city writes about 7,000 a day, nothing reads an order's history past its last run, and upstream keeps each order's last ten runs whatever their age. | The same as the row above. |
| The reaper closes no issue for its age: `GC_REAPER_STALE_ISSUE_AGE` is a century, where upstream closes an issue of the city's scope after 30 days without an update. | the pack and WeForge's city | On 2026-12-16 the step closed eighteen findings and standing records. In a city whose records are beads, age does not say that work is finished. | An upstream setting that leaves the step out. |

Six rows join `What the city adds where upstream has nothing`, so that every
order of the pack's and of the city's own settings is found there:

| Addition | What would retire it |
| --- | --- |
| The bridge's mirror of a named scope's store to its forge, and its making and upkeep of the hubs ([ADR 0020](../../adr/0020-the-bridge-mirrors-a-scope-s-hub-to-its-forge.md)). | Dolt pushing to the forge itself. Dolt's git client rejects Radicle's URLs. |
| The backup of the liaison's item store, which is no scope of the city's and so is outside upstream's backup. | The item store's own retirement, in the row on it above. |
| The benchmark, which reads the city's pace against its bounds and tells the Mayor a breach and its end. | Upstream holding a city to such bounds and telling someone. |
| The daily mail that has the liaison rewrite its card ([ADR 0051](../../adr/0051-the-liaison-s-notebook-may-have-a-private-home-that-every-save-reaches-and-holds-the-operator-s-card.md)). | The card's own retirement. |
| The mail to the Mayor that a GitHub mirror is behind. | The mirrors' own retirement. |
| `pin`, which keeps this city's pin of the pack level with the programs installed on its host. | Nothing named; whether this city comes to run from an installed factory is open. |

In the ledger the links are relative to its own directory. The city also runs
orders of a private pack, which a public ledger does not list.

### The other texts

- `docs/upstream/inventory.md`: the Dolt pack's table says which orders do
  nothing on a proxied city at 1.5.1, and `dolt-remotes-patrol`'s row names
  #7866 and `dolt-health`'s its interval. The paragraph on the core pack's
  orders gives its three intervals and the reaper's age by a link to the ledger.
  The row on `order-tracking-sweep` adds that it also deletes closed rows past
  their age, without a limit.
- `factory/defaults/city.toml` and the city's own settings: the comments on the
  skip and on the intervals give today's reason in a sentence each. The present
  comment rests the intervals on a budget of four orders a tick, which is now
  eight, and says that a dead run holds its order until the sweep comes. The
  city's comment on `delete_after_close`, which explains the 72 hours, goes back
  to explaining 6.

## Tests

No program changes, so no test is added. The ledger's form test, which gave a row
one place, also allows the pack and WeForge's city together. `nix flake check`
holds the factory's
defaults to what a city made from them loads (`nix/template-check.py`). No test
freezes the ledger's wording or a reason's.

The proof is in the running city, as Completion says.

## The records

No ADR is added or amended. ADR 0033 already decides that a departure is kept
only with its reason in the ledger, and ADR 0020 still describes the bridge.
The return, when it comes, amends ADR 0020.

## The parts, in order

1. **weforge-method:** the ledger, the inventory, and the factory's defaults,
   the dog's rows among them, in one patch.
2. **The city's repository:** the threshold's removal, `delete_after_close =
   "6h"` with `order-tracking-sweep` skipped, the dog's recipient, and the
   comments, in one change taken up by a reload. It waits on nothing. The
   comment on the skip says what ends it.
3. **The planning store:** a bead for the bridge's return, in the city's scope,
   labeled `gc-release` as the release's own work is, holding the facts under
   "What the return will meet". The Mayor files it when the bead on the
   bridge's push closes with this design's answer. Whoever next takes a Gas
   City release checks whether it carries #7866.
4. **The city's repository, again:** `order-tracking-sweep` out of the skip and,
   in the same change, its 5-minute override back, without which it would run
   every minute. It waits on the rows being cleared, eight days after part 2 at
   best.

Parts 1 and 2 are small enough for one worker and need no further split. Part 4
is as small, and has a bead of its own, due first a day after part 2 for the
reading of the prune's pace.

## Completion

- `gc config show` in the city shows `delete_after_close` at `6h`, no
  `GC_JSONL_SPIKE_THRESHOLD`, and the Mayor as `bd.dog`'s recipient.
- For a day after the reload, no run of `bridge` or `jsonl-export` is recorded
  as failed, or as skipped or partial, without its cause found, and each scope's
  hub holds what the store last pushed.
- Over that day the orders keep their pace: `beads-health` fires at least 400
  times, where it fired 492 times on 2026-12-24. The benchmark reports no breach
  of the tick that began with the reload.
- The rows are cleared, `order-tracking-sweep` is out of the skip, and over its
  next full day it fails no more than four times and never three times in a row.
  At 6 hours it failed one to four times on every full day from 15 to 22
  December, mostly at its timeout, and never more than twice in a row.
- The bead for the bridge's return exists, and the ledger names what retires
  each departure.

## The outside review

Gemini Neon (`gemini-4-neon-high`, as the run's record shows) reviewed the spec
at a551a4a7 on 2026-12-25, against weforge-method at that commit,
weforge-commons at b412dae, the city's repository at e29083c, Gas City 1.5.1's
source, and private repositories of the host's. Its verdict was approvable after
revision, with one blocking finding, four that should be fixed, and four minor.
It named nothing for the elegance gate to cut. It could not check #7866's number
and dates or the dry run of 2026-12-25, which the hand had read from GitHub and
run in the city.

1. **Blocking: the return to 6 hours would set off an unlimited prune in
   `order-tracking-sweep`.** Taken. The order is skipped while the controller's
   limited prune clears the rows. The spec had said that the prune was limited,
   which is true of the controller's alone.
2. **Should fix: `mol-dog-stale-db` still escalates to `human`.** Taken, by the
   agent's patch.
3. **Should fix: the return's facts lacked the order's 300-second timeout and
   its call of `gc rig list --json`.** Taken.
4. **Should fix: the stores' present places were laid to weforge-commons'
   ADR 0012 alone.** Taken. Constraints cites its CONTRIBUTING.md too.
5. **Should fix: four public orders were in no row of the ledger.** Taken, as
   four rows and a sentence on the private pack's.
6. **Minor: one of the four intervals is the Dolt pack's, and the comment on the
   72 hours was not listed.** Taken.
7. **Minor: the four orders that do nothing cost tracking rows too.** Taken. The
   decision stands with the cost stated.
8. **Minor: the completion's count for `beads-health` left no room for
   chance.** Taken, at 400 a day.
9. **Minor: a British spelling.** Taken.

In checking the first, the hand found that the controller closes a dead run's
row by itself, and corrected what the longer interval was said to give up.

The liaison read the revision at 26f389b5 and returned it with four corrections,
all taken:

1. The sweep deletes most rows in ordinary running, where the spec had said next
   to none.
2. Eight days is the best case, and the way of clearing and the time to judge it
   were to be weighed again. The way stayed, and is judged after a day and not
   after two weeks.
3. The completion's bar on the sweep's failures would have failed on an ordinary
   day.
4. The orders' pace is the operator's decision, on three dates, the first of
   them supplied by the Mayor, where the spec had given it as the hand's. The
   liaison also asked which gives way, the factory's defaults or the decision of
   2026-11-20. The spec answers it under What stays, with its reason.

## Answered from silence

1. **The bridge's push waits for a release.** It is not taken from upstream's
   main line or carried as a patch. The hand's, from the decisions of
   2026-11-17 and 2026-12-10.
2. **The bridge keeps its name until the push leaves it.** The hand's: it still
   does both jobs.
3. **The export's threshold returns to 20.** The hand's: it was raised for a
   nuisance, and the raise removed the check on loss.
4. **The factory's defaults keep the 60-second patrol and the 8 dispatches until
   the reference machine's tick fits upstream's values.** The hand's, from the
   decisions of 2026-11-18 and 2026-11-20 and the reading of 2026-11-28. What
   retires the four intervals is the hand's too, since no decision says.
5. **Six hours stays the age for tracking rows, and the city returns to it with
   `order-tracking-sweep` skipped until the rows are cleared.** The hand's, on
   the review's finding, weighed again on the liaison's: the store is spared
   half a day or more of unbroken deleting, for a skip added and later
   removed.
6. **The four orders that do nothing here stay on.** The hand's: a skip would be
   a departure that hides upstream's own repair.
7. **An escalation's recipient is a setting and not a departure.** The hand's.
8. **The return of the push is a bead and not a part of this change.** The
   hand's: its moment is upstream's release, and this change would stay open
   until then.
9. **`bd.dog`'s recipient is the Mayor.** The hand's, on the review's finding,
   as the city's other orders already have it.
10. **The ledger lists the pack's and the city's own orders that upstream lacks,
    and not a private pack's.** The hand's, on the review's finding.
11. **The prune's pace is judged after its first full day, and the bar is 1,500
    rows more than the city wrote that day.** The hand's: a day is enough to
    read the pace, and that margin clears the rows within two weeks. Below it
    the Mayor chooses.

None of these was judged the operator's. The first and the fourth bear on
decisions of theirs and are under For the operator.

## Non-goals

- The watch over sessions and stopped work, which native-watch settled.
- Planning, build, publish, close, and the sweep of what a merge leaves,
  `prune-branches` among it, which are native-pipeline's.
- Gas City's own patches and `gc`'s speed, which are city-performance's.
- The controller's nudge settings, which move no order.
- Dolt's resending of most of a store on a push to a git remote, which is a
  finding to file with Dolt.
- The growth of a proxied store's history, which upstream leaves to `bd`.

## Constraints

- Every scope's store reaches its hub, and only the scopes `publish_stores`
  names reach a forge.
- No age closes this city's work.
- The controller's tick stays inside its bound. Nothing here adds an order or
  shortens an interval.
- Where a repository's planning store lives is weforge-commons' to decide and
  does not change. Its ADR 0012 decided one public store, and its
  CONTRIBUTING.md, "Reading the planning store", describes the city's and the
  rigs' scopes as they are since 2 November 2026.

## Library

The need: when to adopt a supplier's mechanism in place of one's own, and how to
change over without losing what the old one did. The record is
`pentaxis93-library:
citations/weforge-method/2026-12-25-native-patrol-design.md`. Conforming to a
supplier's model is sound where the model is good enough for the need (library
record, 1). Here that sets the bridge's moment: upstream's order meets the need
from the release that carries its fix and not before. The change-over's
comparison before the push changes hands rests on (library record, 2). The
record lists no corrections to the catalog.

## For the operator

Your decision that the bridge's push returns to upstream's own order cannot take
effect yet. In a city like this one, upstream's order reports success and pushes
nothing. Upstream merged a fix on 2026-11-17, the day of your decision, and has
not released it: 1.5.3, the newest release, does not have it. The bridge keeps
pushing until the city takes a release that does, and the return is on record as
work that waits for it.

Your decision of 2026-11-20 took a first user's install to run upstream's
30-second patrol and 4 dispatches. Since 2026-12-22 a city made from the
factory's defaults runs 60 seconds and 8, as your decision of 2026-11-18 put the
60 in the release. This design keeps them there until the reference machine
shows that a tick fits upstream's values, and then both return in the defaults.

Nothing is asked of you.

## Unverified repository claims (for the plan)

None is relied on by the parts above.

## Mid-session asks

None

## Left to the plan

There is no plan session: the Mayor charges the parts from this spec. Left to
whoever builds them:

- The exact wording of the comments and of the inventory's sentences.
- Whether the city's change goes before or after the patch in weforge-method.
