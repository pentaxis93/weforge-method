# 33. A session's continuity is Gas City's, and the city lists each departure from upstream with its reason

Date: 2026-11-18

## Status

Proposed

Amended 2026-12-14 by [ADR 0044](0044-the-liaison-s-items-are-beads-of-a-store-of-its-own-behind-one-command-and-its-note-is-removed.md): The liaison uses its item store for continuity across starts.

It supersedes and amends no record.

## Context

A session in the city can end at any moment: the host restarts, a process
crashes, a context fills, or someone asks for a fresh start. Gas City designs
for that. Whatever session starts next takes up the work from the stores: the
work is carried on the hook, a session leaves a handoff mail to itself, every
start of a session primes it, and a session starts fresh and does not depend
on a resumed conversation. The mechanisms are upstream's own, and Gas Town's
crew uses them so.

The city had left that design in places. A hand's charge lived only in its
conversation, so a hand that started again had nothing. The hands were kept out
of two of the settings file's hooks, one on a misreading of what the hook does
and one that protected nothing. The Mayor and the liaison resumed their
conversations, which is upstream's default and not Gas Town's practice. Each
carve-out had a reason when it was made, and some of the reasons were real. Of
the protections they gave, most live inside upstream's architecture already,
and the rest need only a small, named piece of glue.

The operator decided on 2026-11-17 that the city's sessions keep their
continuity the way upstream Gas City designs it, with the hands first and then
the Mayor and the liaison. The operator's reason is that a departure from
upstream's fundamental architecture cripples Gas City in ways the city would
pay for dearly later, and that fixing it will never be cheaper than now. Where
an old carve-out protected something real, the answer is to find that
protection inside upstream's architecture, since the need may have been right
and the method less than the best.

## Decision

A session's continuity is Gas City's:

- the work is on the session's hook, assigned to it, and a hand takes its
  charge from the hook;
- a session leaves a note to itself in mail, and the next start reads it;
- every start of a session is primed, and a session starts fresh;
- a departure from upstream is kept only with its reason in
  [the ledger of departures](../upstream/departures.md), where each entry says
  what departs, where it lives, why, and what would retire it.

The first entries of the ledger are the departures this change keeps: a hand a
person works in claims its hook and then waits for the person; the liaison's
note as a plain mail, with its fresh start a separate command; the hand's
launcher; the close's release of the work assigned to a hand's alias; and the
Mayor's record of a charge as bead metadata.

## Consequences

The hand's launcher is a program of the pack, the command of a provider the
pack declares, and it names the session and starts Remote Control, which
Gas City's one argument list per agent does not allow. The hand command's close
releases the beads assigned to the hand's alias and removes the charge's
metadata, since upstream's close releases work by a session's id and names.
The liaison keeps its note as a plain mail and starts fresh by a separate
command, so that the operator chooses when a conversation ends. The ledger is
the place a reader finds every such difference, and the other designs of the
arc add their departures to it.

The pack's `README.md` and `AGENTS.md`, which said that a hand waits for its
charge in its first message, say that it takes its charge from its hook.
weforge-commons describes a hand's charge as a first message, and changes
after the pack's delivery. The pin of the city moves with the pack's delivery,
and a hand without assigned work restarts with it.
