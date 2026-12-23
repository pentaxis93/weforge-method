# 66. Proposals carry their needs, render for a phone, and support one read-only report

Date: 2026-12-23

## Status

Proposed

Amends
[ADR 0021](0021-the-mayor-s-interface-is-an-mcp-server-in-the-pack-and-healthchecks-is-its-first-carrier.md)
and
[ADR 0029](0029-the-operator-talks-with-a-liaison-which-brings-the-mayor-the-what-and-takes-a-proposal-first.md).
The liaison's and the Mayor's instructions follow weforge-commons' record from
this change, stating its rules themselves and citing no repository, since the
pack ships to any city; the operator's leave for their own city to tidy their
small things unasked is theirs, and is not shipped. The program's part, which
this record also decides, is delivered by the change after it.

## Context

weforge-commons' ADR 0053, What the city puts to the operator holds whenever it
is read
(`docs/adr/0053-what-the-city-puts-to-the-operator-holds-whenever-it-is-read.md`
in `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), gives the form of an item: its first
screen says what is asked, what it needs of the operator, about how many minutes
that takes, why it is theirs and what silence does. A proposal holds its text
as prose, so no renderer can put those facts first and nothing can count them.
In the 16 days to 2026-12-22 the city sent 39 proposals, and which causes
produced them could be read only by hand.

## Decision

A proposal's record gains five optional fields: `needs`, a word or a hand;
`takes_minutes`; `cause`, a short tag; `lapses_at`, the date it is worth
nothing, which is also the bead's due date; and `send_back`, what the operator
must return and why the city cannot read it.

A field that is not given is not written. An open proposal is found again by
the exact text of its record, so a record made before the fields is still the
same proposal. Where `needs` is absent, a record marked `unclocked` reads as a
word and any other is read from `waits`, a hand where it is set and a word
otherwise, and that reading is never written back.

The cause is kept in the record and is no label, since a proposal's slug is read
as its one label that is not `escalation`.

The renderer puts the need, the minutes, the silence line and any lapse under
the preview, gives a short reply to the liaison, or to the Mayor where none
runs, in place of the block of commands, and renders at the time of sending, so
that a moved date or a count is current. `escalate` refuses a relative day in
the ask, and `alert` one in a text that carries no proposal, since it is wrong
on any other day.

One read-only command, `gc weforge-method asked`, reads the proposals and the
times the channel already stamps on their beads, and reports what was asked of
the operator in a window beside the window before it. The counts are read on
demand and not stored or mailed: every figure comes from records that stand, so
a stored counter would be a second copy to keep true, and a report that arrives
on the city's clock would be one more thing put to the operator.

Declined: required fields, since a caller that could not send would be worse
than a line missing from a report; and a second label for the cause.

## Consequences

Until the program takes these as fields, the instructions ask in the proposal's
prose for what the operator reads of them. A proposal without them still sends,
and the report counts it as not stated.
