# Whether this city should run from the installed factory

An assessment of 2026-12-26 for the Mayor. WeForge's city takes this
repository's programs from Babbie's system, so a change to them arrives by
restarting Babbie, which ends every session. The factory can also be installed
in an account and upgraded without a restart. The question is whether there is a
case to ask the operator to move the city to that road. Times are UTC.

## Recommendation

**Do not ask. Keep the decision of 2026-12-20, mend the fault that keeps hands
waiting after every restart (`wm-9zkkt1`), and cut the work that only a separate
city needed.**

The reason: last week had 11 restarts, and a cutover would have spared 3 or 4 of
them. The other 7 or 8 were needed for Babbie itself. What a restart costs is
mostly hands waiting to be started again, and a known fault is one cause of that
wait. Mending it helps after every restart, needs no decision of the
operator's and adds no second road. The cutover would also need a new design
first, because on Babbie an installed factory does not outlast a restart as its
plan assumes.

The fault was found and mended later the same day, in `a49d5168`, which no
restart had yet brought to Babbie when this was merged.

| Option | Gains | Costs |
| --- | --- | --- |
| **1. Keep the road and mend the slow start (recommended)** | Every restart gets cheaper, those for Babbie itself too | The fault has to be found and mended. All 11 restarts stay, and how much shorter each gets is not known yet |
| 2. The cutover | 3 or 4 of last week's 11 restarts, about 4 to 8 hours of session time. Programs and pack arrive together, with no second repository's checks | A design for the store at a boot, a cutover of the live city, one act of the operator's at a workstation, and a second update system on Babbie for good |
| 3. Let programs wait up to a day for another restart | 2 of the 11, perhaps 3 | A merged program waits, and the pack behind it. The operator's decisions rule it out |
| 4. Change nothing | No work | All 11 restarts at their present cost |

**What would change this:**

- the slow start is mended and restarts made for the programs still cost the city
  more than a few hours a week;
- those restarts stay at four a week or more. From 14 to 26 December there were
  five, four of them in the last three days;
- Babbie's store comes to keep its database across a restart for another reason,
  which removes the largest cost of the cutover;
- the operator says that a second update system on Babbie no longer troubles
  them.

## What the restarts cost

**The count.** From 14 December to 26 December 04:26 Babbie booted 16 times, in 15
deploys: the second boot of 22 December was its host's own reboot in the same
deploy. The causes are read from the locks and files of weforge-infra and
pentaxis93-nix-config between one deployed commit and the next.

| Restart | New programs | What else it brought to Babbie | Made for |
| --- | --- | --- | --- |
| 14th 20:34 | yes | backup rules, Radicle's storage | both |
| 15th 16:04 | yes | nothing | programs |
| 17th 15:37 | yes | the liaison's store, a mirror, song release | both |
| 18th 18:48 | no | song release, mirrors | Babbie |
| 20th 16:46 | yes | mirrors | both |
| 21st 08:04 | yes | local paths, mirrors | both |
| 22nd 16:58 | no | the restart deploy itself, Claude Code | Babbie |
| 23rd 04:03 | yes | backups, mirrors, the second node | Babbie |
| 23rd 17:07 | yes | a mend of song release, a mirror, backups | mostly programs |
| 24th 02:45 | yes | a mend of Radicle's node, a memory guard, the Gemini gate | both |
| 24th 15:45 | yes | nixpkgs, the Gemini gate | Babbie |
| 24th 22:49 | yes | shortcuts and a chat client removed | programs |
| 25th 07:09 | yes | a health ping | programs |
| 25th 14:18 | yes | small changes to weforge-infra's own programs | programs |
| 26th 04:26 | no | GitHub App, song release, Git settings | Babbie |

So 12 of the 15 did bring new programs, but only the 15th brought nothing else.

**How many would remain.** The last column is a judgement, from the deploys' own
tasks and commits. In the seven days to 26 December 04:26 there were 11 deploys.
Three were made for the programs, and a fourth mostly so. The other seven brought
something Babbie itself needed, and would have run without the programs. Taken
strictly, every one of the 11 changed Babbie in some way, so a cutover spares the
3 or 4 only if small changes to Babbie then wait for a larger one.

**What each one costs.** Read for the eight unattended restarts since
23 December, from the city's usage and event logs, against 16 ordinary moments
three and six hours before them:

| | After a restart | Ordinarily |
| --- | --- | --- |
| Gap in a hand's or worker's work, median (mean) | 24 min (29) | 9 min (18) |
| The same for the Mayor, the liaison and the field notes | 7 min (8) | 5 min (10) |
| Sessions at work that did not work again within two hours | 27% | 9% |
| Fresh tokens read in the first five minutes back, a session | 65,000 | 35,000 |

- Babbie is down 21 to 30 seconds, and the deploy is confirmed 2 to 6 minutes
  after it goes down. None has rolled back.
- Between 3 and 30 sessions had worked in the last quarter of an hour, 12 in the
  middle case.
- Over all the sessions that came back, a restart adds 1.2 hours by the means and
  2.1 by the medians. Two or three more do not come back within two hours. Neither
  figure separates the restart from starts the Mayor held back on purpose.
- The deploy's own work comes on top: two repositories' pins, and weforge-infra's
  whole check, about an hour and a half on 26 December.

At that rate the 3 or 4 restarts a cutover would have spared cost about 4 to 8
hours of session time in the week, beside the sessions that came back late or not
at all.

## The smaller change

The standing sessions lose almost nothing in a restart. Hands and workers do, and
one cause is on record as `wm-9zkkt1`: after a boot, the controller is slow to
read the city's own store, where new sessions are written. That bead has it for
two boots. The journal shows it at all eight:

| Boot | City's store first read after |
| --- | --- |
| 23rd 04:03 | 8 min |
| 23rd 17:07 | 7 min |
| 24th 02:45 | 6 min |
| 24th 15:45 | 15 min by the bead, then not until the supervisor was restarted at 35 min |
| 24th 22:49 | 13 min |
| 25th 07:09 | 43 min |
| 25th 14:18 | 5 min |
| 26th 04:26 | 16 min |

The rigs' stores are read about once a minute from the start. The first hand woke
9 to 16 minutes after seven of the boots, and none within 50 minutes of the one on
the 25th at 07:09.

This is not shown to be the whole cause: on the 26th a hand woke before that first
read, and a hand's start has steps of its own. But a mend reaches all of a week's
restarts, where a cutover reaches 3 or 4. It is the first thing to do whatever is
decided about the road, and it shows how much of the cost is left to save.

**Why not let programs wait for another restart.** It would have spared two of the
11: the three from the 24th at 22:49 to the 25th at 14:18 would have been one. The
23rd at 17:07 is a third if its mend of song release could wait. Against it:

- change-path's design rules it out ("No restart batching"), on the operator's
  decisions of 2026-11-16, that a deploy is on demand, and of 2026-11-28, that the
  city has no holds.
- It has been tried. `wf-mxxt` was given no restart of its own on 25 December. It
  missed the restart of the 26th, whose commit was already being checked, and now
  needs its own, since it had come to hold back a feature the operator asked for.

## What a cutover would remove and add

**It removes** the city's pin and its order, the two pins between a merge and
Babbie, the wait of the pack for its programs, and the restarts made for the
programs. An upgrade switches the account's profile at a seam and keeps the
sessions, even where Gas City itself changed.

**It adds:**

- *A design for the store at a boot.* Babbie's Nix database is in memory, and each
  boot loads it from the running system's own list ("Babbie's Nix database is in
  memory", weforge-infra's `docs/operations.md`). After a restart the store would
  not know the installed factory, although its files are there, and the next
  collection could delete Gas City, `bd` and Dolt from under the city. Tools
  installed at run time have already been lost this way (`wf-qbfd`). The old plan
  (`4a0c6b6d`, parts 7, 8, 9 and 17) has no step for this. The factory's NixOS
  module does not settle it: it registers the revision the system was built with,
  not one an upgrade moved to. Keeping the database on a disk that root owns may be
  the way, and would mend `wf-qbfd` too. It is untried, and each deploy brings a
  new system that the kept database would have to take in.
- *The cutover itself*: a rehearsal, the city's files rewritten, one supervisor
  exchanged for another under live sessions, and the machine's old modules removed.
- *One act of the operator's.* The restart's confirmation waits for today's
  supervisor by name, in files that only a workstation may deploy.
- *Two revisions on one machine.* Babbie's GitHub minter and sender, the compute
  pool and the Gazette go on taking packages of this repository through
  weforge-infra, which may name another revision than the city's.

**Is it a second update system in the sense of the decision? Yes.** The operator
was asked on 2026-12-20 whether the programs should stay in Babbie's system or
leave it and be updated by a road of their own. They chose that the programs stay.
The recorded reason is the recommendation's, since they gave none of their own: one
road for every change to Babbie, no second update system, and a system that rolls
out and back whole. The installed factory would be a second road, and would carry
Gas City, `bd`, Dolt and the harnesses too. The old plan also had a timer follow
`main` every ten minutes, which is very near the option they declined. Without the
timer, someone runs the upgrade after each merge, which is milder and still a
second road.

**Rolling back whole would end.** Babbie's system and the factory would each roll
back whole, but apart. A deploy of Babbie that fails its health check returns by
itself. An upgrade is checked before the switch, and going back after it is a
command that also waits for a seam.

**Root.** The upgrade itself needs none: it builds through the Nix daemon and moves
a profile of the account's own. Keeping the factory known across a restart is the
machine's work, and can be done without undoing `wf-npne.16`, as long as root
trusts no list of store paths that the sessions' account can write.

## What to cut

With no cutover and no second city, these serve nothing here:

- `wf-akhz.25`, the definition proved on a first private city, with
  `wf-akhz.25.1` and `wf-akhz.25.2`, and part 21 of the definition's plan;
- `wf-8wc7.5.5`, the charter through the pack's own line on that city;
- `wm-5k3dri`, the end of `weforge-pin`, and part 20 of the plan, since this city
  goes on using it.

**What is lost, and where it would come back.** The flake's account check runs an
upgrade and its rollback in a virtual machine, with a stand-in for the harness. So
two things stay unproved: a city on a real Claude or Codex login (`25.1`), and an
upgrade of a live city (`25.2`). This city needs neither. The roadmap's first
release would hand the factory to other people and does need them. A scratch city
on Babbie, as the old plan's Task 7.4 had it, can show both then. Name that among
the release's work when it is planned, and do not keep these beads for it.

**What stays:** the definition, its installer, its template and its upgrade, which
that release offers. weforge-infra also holds work for a hosted city (`wf-dt3j`);
whether it still serves anything was not judged here.

## How it was read

- Boots: `journalctl --list-boots`, and each boot's kernel line for its system.
- Deploys: `journalctl --user -t weforge-restart-confirm` from 23 December, and the
  restart batches' tasks before it. The commits of the 14th and 15th are inferred
  from the tasks and the pins that followed.
- Sessions: `.gc/usage.jsonl` and `.gc/events.jsonl` in the city, a session counted
  by its alias. It was at work if it called a model in the 15 minutes before
  Babbie went down. Antigravity's sessions are not in that log.
- The city's store: the first line `beads cache: reconciled rig=wf` in
  `gascity.service`'s journal after each boot.
- The Nix database: `/nix/var` is on Babbie's root, a tmpfs, and the database was
  created six seconds after today's boot.

- The outside reading: Gemini (`gemini-4-neon-high`, by its transcript) read this
  against its sources twice on 26 December. The first reading changed the
  recommendation, which had been to let programs wait for another restart. The
  second approved it.

Nothing was built or changed on Babbie for this.
