# Whether this city should run from the installed factory

An assessment of 2026-12-26 for the Mayor. WeForge's city takes this
repository's programs from Babbie's system, so a change to them arrives by
restarting Babbie, which ends every session. The factory can also be installed
in an account and upgraded without a restart. The question is whether there is a
case to ask the operator to move the city to that road. Times are UTC.

## Recommendation

**Do not ask. Keep the decision of 2026-12-20, let a change to the programs
alone take the next restart that something else needs, with a limit of a day, and
cut the work that only a separate city needed.**

The reason: about half of the last week's restarts would have happened anyway,
the avoidable ones cost the city some 5 to 8 hours of session time in that week,
and most of that is saved by the limit above, which builds nothing. The cutover
would need a new design first, because on Babbie an installed factory does not
survive a restart as its plan assumes.

| Option | Gains | Costs |
| --- | --- | --- |
| **1. Programs take the next restart, at most a day later (recommended)** | 3 to 5 of last week's 11 restarts. Nothing to build | A merged program, and any change to the pack behind it, may wait up to a day. An urgent one still goes at once |
| 2. The cutover | 4 to 7 of the 11. No wait for programs or pack. The pack and its programs can no longer disagree | A design for the store at a boot, a cutover of the live city, one act of the operator's at a workstation, and a second update system on Babbie for good |
| 3. Leave the road as it is | Every merged program runs within hours | All 11 restarts |

Option 3 is rejected because option 1 costs only a wait. Option 2 is rejected
for now because what it gains over option 1 is one or two restarts a week.

**What would change this:**

- the programs-led restarts stay above three a week for two weeks with the limit
  in force;
- changes to the programs often prove too urgent to wait a day;
- Babbie's store comes to keep its database across a restart for another reason,
  which removes the largest cost of the cutover;
- the operator says that a second update system on Babbie no longer troubles
  them.

## What the restarts cost

**The count.** Babbie booted 15 times from 14 December to 26 December 04:26. That
is 14 deploys: the second boot of 22 December was its host's own reboot in the
same deploy. The causes are read from the locks and files of weforge-infra and
pentaxis93-nix-config between one deployed commit and the next.

| Restart | New programs | What else changed on Babbie | Led by |
| --- | --- | --- | --- |
| 14th 20:34 | yes | backup rules, Radicle's storage | both |
| 15th 16:04 | yes | nothing | programs |
| 17th 15:37 | yes | the liaison's store, a mirror, song release | both |
| 18th 18:48 | no | song release, mirrors | the rest |
| 20th 16:46 | yes | mirrors | both |
| 21st 08:04 | yes | local paths, mirrors | both |
| 22nd 16:58 | no | the restart deploy itself, Claude Code | the rest |
| 23rd 04:03 | yes | backups, mirrors, the second node | the rest |
| 23rd 17:07 | yes | a mirror, backups | programs |
| 24th 02:45 | yes | Radicle's node, a memory guard, the Gemini gate | both |
| 24th 15:45 | yes | nixpkgs, the Gemini gate | the rest |
| 24th 22:49 | yes | three shortcuts removed | programs |
| 25th 07:09 | yes | a health ping | programs |
| 25th 14:18 | yes | the store's collector, the mirrors' check | programs |
| 26th 04:26 | no | GitHub App, song release, Git settings | the rest |

So 12 restarts did bring new programs, and 11 of those 12 changed Babbie in
other ways too. Only one, on the 15th, was for the programs alone.

**How many would remain.** The last column is a judgement, from the deploys' own
tasks and commits. In the seven days to 26 December 04:26 there were 11 deploys:
four led by the programs, three by both, four by the rest. A cutover would have
spared 4 to 7. If each small change to Babbie kept its own restart, as the
present rule reads, it would have spared none of the 11.

**What each one costs.** Read for the eight unattended restarts since
23 December, from the city's usage and event logs:

- Babbie is down 21 to 30 seconds, and the deploy is confirmed 2 to 6 minutes
  after it goes down. None has rolled back.
- The Mayor, the liaison and the field-notes session wake 1.4 to 4.3 minutes
  after the boot. The first hand usually wakes 9 to 16 minutes after it.
- Between 3 and 30 sessions had worked in the last quarter of an hour, 12 in the
  middle case. For the 82 that worked again within two hours, the gap between
  their turns had a median of 21 minutes and a mean of 23. At ordinary moments
  three and six hours earlier those were 9 and 16.
- So a restart adds about 7 minutes to a session, or 1.2 hours over all of them.
  This leaves out 31 sessions that did not work again within two hours, some of
  them finished, and it does not separate the restart from starts the Mayor held
  back on purpose.
- The sessions that came back read 0.3 to 1.2 million fresh tokens in their first
  five minutes. Some of that would have been read without a restart.
- Faults have followed restarts: on 24 December the controller ran 34 minutes
  without reading the city's own store (`wm-9zkkt1`, open), and hands came back
  late that evening too.

The avoidable restarts of that week therefore cost 5 to 8 hours of session time.
The deploy's own work comes on top: two repositories' pins, and weforge-infra's
whole check for a change this repository has checked already.

## What a cutover would remove and add

**It removes** the city's pin and its order, the two pins between a merge and
Babbie, the wait of the pack for its programs, and the programs-led restarts. An
upgrade switches the account's profile at a seam and keeps the sessions, even
where Gas City itself changed.

**It adds:**

- *A design for the store at a boot.* Babbie's Nix database is in memory, and
  each boot loads it from the running system's own list ("Babbie's Nix database
  is in memory", weforge-infra's `docs/operations.md`). After a restart the store
  would not know the installed factory, although its files are there, and the next
  collection could delete Gas City, `bd` and Dolt from under the city. Tools
  installed at run time have already been lost this way (`wf-qbfd`). The old plan
  (`4a0c6b6d`, parts 7, 8, 9 and 17) has no step for this. The factory's NixOS
  module does not settle it either: it registers the revision the system was built
  with, not one an upgrade moved to.
- *The cutover itself*: a rehearsal, the city's files rewritten, one supervisor
  exchanged for another under live sessions, and the machine's old modules
  removed.
- *One act of the operator's.* The restart's confirmation waits for today's
  supervisor by name, in files that only a workstation may deploy.
- *The programs' input stays.* The GitHub App's minter and the song release on
  Babbie, the compute pool, the Gazette and the reference machine take programs
  from this repository through weforge-infra. They could then run at another
  revision than the city's.

**Is it a second update system in the sense of the decision? Yes.** The operator
was asked on 2026-12-20 whether the programs should stay in Babbie's system or
leave it and be updated by a road of their own. They chose that the programs
stay. The recorded reason is the recommendation's, since they gave none of their
own: one road for every change to Babbie, no second update system, and a system
that rolls out and back whole. The installed factory differs from the option they
declined, since only its owner's command moves it, but it is a second road, and
it would carry Gas City, `bd`, Dolt and the harnesses too.

**Rolling back whole would end.** Babbie's system and the factory would each roll
back whole, but apart. A deploy of Babbie that fails its health check returns by
itself; an upgrade is checked before the switch, and going back after it is a
command that also waits for a seam.

**Root.** The upgrade itself needs none: it builds through the Nix daemon and
moves a profile of the account's own. Keeping the factory known across a restart
is the machine's work, though. If a root service loaded a list that the sessions'
account can write, that would open again what `wf-npne.16` plans to close, so the
design has to avoid it.

## The smaller change

A change to the programs alone waits for the next restart that something else
needs, and goes by itself once it has waited a day or is urgent. The Mayor does
this already for one delivery (`wf-mxxt`), without the limit.

Applied to last week, counting from when each deploy ran: the restart of the 23rd
at 17:07 would have joined the one of the 24th at 15:45, and the three from the
24th at 22:49 to the 25th at 14:18 would have been one. That spares three of the
four led by the programs, and one or two of the three led by both.

It touches two rules:

- `docs/delivery.md` says the Mayor holds no ready change back for a batch. That
  sentence would change.
- The operator decided on 2026-11-28 that the city has no holds, because stalls
  came from holds that outlived their reasons. A limit of a day is what keeps
  this wait from doing that. This is a reading of their decision. The Mayor
  records it as one, so that they can correct it.

Apart from that, each restart that remains gets cheaper if hands wake sooner.
What holds the first of them for 9 to 16 minutes was not traced here; `wm-9zkkt1`
explains one case.

## What to cut

With no cutover and no second city, these have no city to run in:

- `wf-akhz.25`, the definition proved on a first private city, with `wf-akhz.25.1`
  (a scratch city on each provider) and `wf-akhz.25.2` (an upgrade at its owner's
  command);
- `wf-8wc7.5.5`, the charter through the pack's own line on that city;
- `wm-5k3dri`, the end of `weforge-pin`, since this city goes on using it. Part 20
  of the definition's plan goes with it, as does part 21 with `wf-akhz.25`.

What is lost: no live city will have shown an upgrade. The flake's account check
runs one, and its rollback, in a virtual machine. The first person to install the
factory for a real city would be the first live proof.

What stays: the definition itself, its installer, template and upgrade. The
roadmap's first release offers them to others, and that does not depend on this
city. weforge-infra also holds work for a hosted city (`wf-dt3j`); whether it
still serves anything was not judged here.

## How it was read

- Boots and systems: `journalctl --list-boots` and each boot's kernel line.
- Deploys: `journalctl -t weforge-restart-deploy`, `journalctl --user -t
  weforge-restart-confirm`, and for those before 23 December the restart batches'
  tasks. The commits of the 14th and 15th are inferred from the pins that
  followed.
- Session gaps: `.gc/usage.jsonl` and `.gc/events.jsonl` in the city, a session
  counted by its alias. A session "worked" if it made a model call in the 15
  minutes before Babbie went down. Antigravity's sessions are not in that log.
- The store: `/nix/var` is on Babbie's root, a tmpfs, and its database was
  created at 04:26:32 today, six seconds after the boot.

Nothing was built or changed on Babbie for this.
