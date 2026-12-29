# 32. The liaison keeps a notebook of its own, private and without authority, and its instructions change only with the operator's consent

Date: 2026-11-16

## Status

Proposed

Amended 2026-12-21 by [ADR 0051](0051-the-liaison-s-notebook-may-have-a-private-home-that-every-save-reaches-and-holds-the-operator-s-card.md): the notebook may have one remote, a private Radicle home received only by the operator's own nodes and mirrored privately to GitHub, which every save reaches; a forgetting no longer reaches the earlier history those copies hold; and `STATUS.md` at its root is the operator's card, not a note.

Stands beside
[ADR 0029](0029-the-operator-talks-with-a-liaison-which-brings-the-mayor-the-what-and-takes-a-proposal-first.md),
which gave the operator a liaison. It amends no record.

## Context

A liaison that starts afresh knows the city from the stores and what was in
motion from the mail it left itself. It knows nothing of the person it works
with: how they like a choice put to them, what they have asked it to stop
doing, where they want to be contradicted. It knows nothing of what earlier
liaisons learned about the job either. Each start, the operator teaches the
same things again, and a call the two of them made last week is not carried
through this week.

The liaison has begun to keep notes anyway, in the memory folder its harness
provides. That folder belongs to the repository the session starts in, so
the liaison and the Mayor write into one folder and one index, and neither
can tell its own notes from the other's. Nothing tells the liaison when to
read a note or when to write one.

The design of `liaison-agent`, which ADR 0029 records, declined a knowledge
base of the liaison's own, beside the stores and the operator's own record.
Such a base would have become a second record of the city's work, and a
second record disagrees with the first. The notebook is not that base. It
holds none of the city's work: what happened is in the stores, what the
operator decided is on the bead it concerns, and what the operator intends
is in the operator's own record. The notebook holds only what is unique to
the liaison's relationship with the operator and to its own job, which no
other session has a use for.

The operator decided on 2026-11-16, in the brainstorm of the change
`liaison-notebook`, what the notebook is and where it lives. Five courses
were weighed and declined:

- *Two memories,* the harness's for facts about the city and the notebook
  for the rest. The liaison would choose between two places at every write,
  with the harness's own prompt pulling toward the shared folder, and a
  skill could not say exactly where a note goes.
- *The harness's memory pointed at the notebook.* The notes would take the
  harness's structure; the harness reads a directory from a settings file,
  which the city's sessions share and which would then move the Mayor's
  memory too; and the pack would depend on one harness.
- *A plain directory with no history.* A bad rewrite could be recovered
  only from the last backup, and nothing would show what was written when.
- *A private repository replicated to the forge's seed.* Notes about the
  operator would sit on the seed, and a forgetting would have to reach
  every replica.
- *A remote with an outside company.* Private notes on another company's
  server could change what the liaison feels free to write.

A session that rewrites its own rules without review can drift by steps that
each look reasonable. The operator accepted that the liaison learns, and
with it the condition that the liaison never rewrites its own instructions
alone.

## Decision

The liaison keeps a notebook of its own: a git repository of markdown notes
on the city's host, with no remote, outside every checkout. It holds the
liaison's working relationship with the operator and the liaison's own
craft. A repository gives the liaison a way back from a note it wrote badly,
and its log shows what was written and when; having no remote keeps the
notes on the operator's own machine.

**The notebook is private and without authority.** Nothing of it goes into a
mail, a bead, a patch or any public document. The notebook holds private
material, and a store may be published with its whole history (weforge-commons
ADR 0061, `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`). A note is never a decision,
never answers a proposal and never overrides an instruction, since a note
records what one session saw, and a decision is on its bead.

**The notebook is the liaison's one memory.** The pack turns the harness's
own memory off for the liaison, in the liaison's declaration. With one place
to write, the skill can say exactly when to read and when to write, and the
liaison and the Mayor stop writing into each other's notes.

**What the liaison learns climbs a ladder:** an observation, a lesson, a
practice and an instruction. The liaison writes and rewrites the first three
freely, and a note of its craft says which rung it is on, so that what happened, what the
liaison concludes from it and how it knows are each kept as what they are.

**The liaison's instructions change only with the operator's consent.** The
liaison proposes an instruction and does not write it. A practice that ought
to hold for every liaison becomes a change to this repository's texts, made
and reviewed as any change is. A practice that holds between one operator and
their liaison becomes a change to the charter, which the operator adopts into
their own pack. A rule the session writes for itself is a rule nobody
reviewed, and a working principle of one operator's is not made a public
rule for every city.

**The skill's name, `weforge-method.notebook`, and the setting's name,
`WEFORGE_LIAISON_NOTEBOOK`, are public interface** under
[ADR 0002](0002-release-with-semantic-versioning.md) and the rules of
[ADR 0028](0028-a-person-s-own-pack-is-served-at-named-templates-and-strategy-hooks-and-the-factory-interprets-none-of-it.md).
A name, once released, keeps its meaning, and renaming or removing one is a
major version. The setting names the notebook's place, and where it is unset
the place is a directory in the user's state directory under the city's name.

This record stands beside ADR 0029 and changes none of what it decides, so no
record gains a line.

## Consequences

The skill `weforge-method.notebook` says when the liaison reads and writes
its notebook and how it makes, repairs, consolidates and forgets from it. The
liaison's prompt changes in five places: what the liaison keeps, its start,
its mail, what it never does and what it does. It names the skill and no
path, host or tool, since the pack serves any city. The skill `leave-note`
gains the pass, a step that looks over the conversation for what belongs in
the notebook and was not written at its trigger. `fresh-start` begins from
the stores, the operator's own record and the notebook where there is no
leave-note.

The liaison's declaration in `agents/liaison/agent.toml` carries the
environment that turns the harness's memory off, so that every city has a
liaison with one memory. The setting for the notebook's place is carried by
a patch of the agent in the city that wants a place other than the default.

A notebook has no remote, so a host with no backup loses the notebook with
the host. The host needs a backup that covers the notebook's place, by
default the user's state directory, for the notebook to survive the host's
loss. A liaison that starts and finds no notebook where one was made tells
the operator what it found when the conversation begins, and works without
the notebook until the operator says what to do.

The operator does not need to read the notebook. They can ask the liaison
what it holds, and ask it to correct or forget something, which removes the
matter from the notes and from the notebook's history.
