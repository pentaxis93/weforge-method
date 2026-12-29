# 69. The forge program merges only reviewed work

Date: 2026-12-25

## Status

Proposed

It carries out, for this repository, weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), its ADR 0040, and reads the reviews its ADR 0023 records.

## Context

Nothing unreviewed is to land. `merge` checked the head and the checks' result
and never asked for a review, so only instructions kept unread work from a
default branch. The operator decided on 2026-11-18 that a program holds a
hand's review round, and not an instruction.

A review asked for at the very same head would ask again after every clean
rebase, which changes the head and not the work. The base a patch's revision
names is its publisher's choice, so it cannot say what a merge would bring, and
a reviewer shown only what follows a chosen base has not read what comes before
it.

The check alone would have stopped most merges then in use: a hand's branch the
Mayor merged had its verdict in mail or a note, not on the patch, and the move of
a city's pin recorded none. The move brings in no authored work, since it names a
commit already on its source's default branch, so the reason for a review does
not reach it.

Rejected: passing a change for the files it touches, since a pin's file holds
more than the pin, and an option on `merge` that waives the review, since any
session can pass it.

## Decision

On Radicle, `merge` refuses `unreviewed` unless an accepting review that counts,
one by the factory or a delegate, is on a revision that makes the same change as
the merge would bring to the default branch, and no rejecting review that counts
is on such a revision. The change is the added and removed lines, without line
numbers or blob IDs. A revision's change is read from the default branch, and an
accept counts only where the change from the revision's own base is the same.

A program that moves a pin records, with `unread`, when `merge` asks, that it
made the change and that no session read it, and the merge takes that record.

Whoever records the merge of a hand's branch names in it each model that read the
work and what it concluded.

## Consequences

Every road to a Radicle default branch through `merge` records its review
first. A proposal open when this arrives is refused until its review is
recorded. An owner's merge by hand is outside the program's gate.

The program holds that a review is on record, not who read: a city's sessions
sign with one key, so it cannot tell that a model of another family looked. The
record's text is where a later reader sees it.

On GitHub, publish records the factory's review as a comment through the same
forge contract. The merge gate described here applies to Radicle.
