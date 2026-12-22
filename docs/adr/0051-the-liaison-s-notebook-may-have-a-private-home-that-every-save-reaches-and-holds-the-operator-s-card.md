# 51. The liaison's notebook may have a private home that every save reaches, and holds the operator's card

Date: 2026-12-21

## Status

Proposed

It amends [ADR 0032](0032-the-liaison-keeps-a-notebook-of-its-own-private-and-without-authority-and-its-instructions-change-only-with-the-operator-s-consent.md):
the notebook may have one remote, a private home of one kind, which every save
reaches; a forgetting no longer reaches every copy of its history; and
`STATUS.md` at its root is the operator's card, not a note, which the
`liaison-card` order asks the liaison each morning to rewrite.

## Context

ADR 0032 gave the liaison a notebook with no remote, so that the notes stayed
on the operator's own machine. It declined a private repository replicated to
the forge's seed, since notes about the operator would sit on the seed, and a
remote with an outside company, since notes on another company's server could
change what the liaison feels free to write.

On 2026-12-21 the operator decided that WeForge's line of work gets a status
card like their other lines. They want to ask their own assistant at any moment
what comes next across all their work, WeForge included, and get the right
answer with no step they have to remember. That assistant reads each line's
card every morning from a private GitHub repository, and WeForge was the one
line without one.

The operator decided the same day that the card lives in the liaison's
notebook, and not in a new repository. The notebook is already a second brain:
linked notes the liaison reads at every start and writes as things happen. A
repository holding only a card would not be a brain, and one beside the
notebook would duplicate it and drift. They chose it with two costs stated:
what the liaison knows of the operator sits in a private GitHub mirror that
their own assistant reads, and a forgetting no longer reaches every copy.

Three ways to have the card rewritten each morning were weighed:

- *The liaison remembers.* The liaison takes a turn only when the operator
  speaks, mail arrives or a wake it set comes due, so a card that waits on its
  memory goes stale on any day the operator is quiet.
- *An item of the liaison's with a due time.* The wake's sweep already mails
  the liaison when one comes due, but a due time fires once. The liaison would
  have to set the next one every morning, and one missed morning would end the
  prompts.
- *An order on a cron trigger that mails the liaison.* Gas City already runs
  orders on a schedule, sends mail and opens the turn mail asks for. The order
  is one file and no program.

## Decision

**The notebook may have one home, of one kind.** The home is a private Radicle
repository received only by the operator's own nodes. A private, read-only
mirror on GitHub may copy it, for the operator's own assistant to read. No
other remote is allowed, and nothing public: not the forge's seed, and no public
repository anywhere. A home is the operator's choice, and whoever keeps the
city's host sets it up. The liaison adds, changes and removes no remote.

**The home is the remote the notebook's `main` tracks, whatever its name.** The
skill reads it from the notebook's git config, so that it assumes no name that
the host's keeper has not chosen.

**A save reaches the home.** A write's save is its commit and a push to the home,
made in one step, so that the card and the notes are saved by the same act.
Before it pushes, the save checks that every address of the home, read as git
will use it after any rewrite a git config sets, is a Radicle repository's, and
that Radicle reads that repository as private. A save that does not reach
the home says `saved here only`, and the liaison tells the operator. A push
carries every commit that the home lacks, so the next save that reaches it
carries the earlier commits too.

**A forgetting replaces the home's `main`, and does not reach the earlier
history held elsewhere.** The forgetting keeps the notebook's config, and thus
its home. A fifth step pushes the one commit that it leaves to the home, by
force. The earlier commits stay in the Radicle storage of each node that
received them, and on GitHub, until they are purged there. The liaison tells
the operator so, as it tells them of backups and transcripts.

**The card is `STATUS.md` at the notebook's root, and it is no note.** It has no
front matter or marks, no line in the index, and counts toward none of the sizes
that consolidation keeps. It is the one file of the notebook that says where the
work stands, and so the one exception to the rule that the notebook copies
nothing. Its saves are named `card`. What it holds, and when it is rewritten,
are the operator's charter's, since the card is one operator's arrangement.

**The `liaison-card` order mails the liaison each morning to rewrite the card.**
It runs on a cron trigger at 04:30 UTC, mails the liaison with `--notify` under a
dedup key for the day, and does nothing until the city sets
`WEFORGE_LIAISON_CARD = "on"`. Gas City's scanner drops an order declared
disabled before a city's override could enable it, so the order is turned on by
its environment, as `benchmark` is. A city may move the hour by overriding the
order's schedule.

**The same mail asks for the check of the notebook's limits.** The operator
decided on 2026-12-21 that the morning wake also checks the limits the skill
states, an index of at most 150 lines and at most fifty notes, and that the
liaison consolidates when they are passed, since a limit works only where
something checks it without anyone remembering, and the morning wake always
happens. The check is a read-only block of the skill, with no machinery of its
own. It also names a link to a note that is not there and a note that no link
reaches, which consolidation mends, and gives the date of the last
consolidation.

**The liaison's prompt says what wakes it.** It takes a turn when the operator
speaks, when mail arrives, or when a wake it set for itself comes due, as the
operator decided on 2026-12-21; the prompt no longer says that it does nothing on
a timer. The city's watching, of builds, deadlines and stuck sessions, stays the
Mayor's and the watchdog's, and the liaison keeps no clock over the city's work.

The order's name, `liaison-card`, and its setting, `WEFORGE_LIAISON_CARD`, are
public interface under [ADR 0002](0002-release-with-semantic-versioning.md), as
the skill's name and `WEFORGE_LIAISON_NOTEBOOK` are under ADR 0032.

## Consequences

The notebook skill says where the home is, how a save reaches it, what a
forgetting reaches, and what the card is. A notebook with no remote is still a
notebook, and its saves stay local, as before. A notebook that has a remote that
its `main` does not track says so at every save rather than silently staying
local.

Where the notebook has a home, it survives the host's loss on the operator's
other nodes. What the liaison writes about the operator is read by the
operator's own assistant too, which the rule that the liaison writes only what
it would say to the operator already covers.

A city turns the order on only where its liaison keeps a card. The duty to
rewrite the card at the end of a turn that changed something is wording for the
operator's charter, and not this pack's.
