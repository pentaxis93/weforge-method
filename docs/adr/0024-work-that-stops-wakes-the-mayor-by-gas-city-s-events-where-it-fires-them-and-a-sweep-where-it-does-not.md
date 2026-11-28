# 24. Work that stops wakes the Mayor, by Gas City's events where it fires them and a sweep where it does not

Date: 2026-11-11

## Status

Proposed

Amended 2026-11-13 by [ADR 0027](0027-a-route-s-proof-belongs-to-a-pair-and-is-kept-standing.md): a proof belongs to a pair and the standing set is kept proven, and a pin move leaves a proven pair proven.

## Context

On the night of 9 to 10 November, three failures that were not parks reached
the Mayor only at its own check-in, 30, 20 and 26 minutes late. One was a step
that failed outside a loop while its item root stayed open: waiting for the
root's close would never have reported it. A park already mails the Mayor
([ADR 0023](0023-a-failure-outside-the-code-parks-the-work-and-a-park-resumes-in-place.md));
a failure and a merge mailed no one. A hand the Mayor charged could die
without reaching anyone, and a machine's failed health check reached a phone
but never the Mayor. The Mayor's periodic check-in and watchers beside each
build filled these gaps by asking repeatedly whether something had stopped.

The arc's two principles govern the answer. A distribution supplies the
minimum glue, first seeking what Gas City already does. Users adapt to the
system: upstream's defaults run as shipped, and no default changes before it
has run. Gas City fires events for a closed bead and a crashed session;
polling those would duplicate its vocabulary. Event orders alone cannot
report a quiet hand, a blocked step whose lane sent no mail, or a machine's
health check. A sweep covers those gaps without inventing events upstream
does not fire.

A route also needs proof before real work depends on it. Its prompts can
direct workers to write one bead or key while a gate reads another, or ask
for writes the worker role forbids. Finding each mismatch in another failed
build costs a run and delays the next part.

## Decision

The pack supplies one program, `weforge-wake`, beside the watchdog, and three
city-scoped orders with no work gate. `wake-closed` reads `bead.closed`;
`wake-crashed` reads `session.crashed`. Each keeps the sequence number it
last handled in the pack's own directory for the city,
`<city>/.gc/runtime/packs/weforge-method`. Gas City's `GC_PACK_STATE_DIR` is
named by a pinned pack's cache, so it changes at every move of the pin, and a
cursor kept there is lost at each: the sweep re-mailed standing incidents
after the move of 13 November. A pack imported by its path is given the
pack's own directory as `GC_PACK_STATE_DIR`. The first run there takes up the
newest copy an earlier pin's directory holds, once. Its first run with no
state records the log's head and mails nothing, so old incidents do not
become new notifications.
`wake-sweep` runs every five minutes for the cases that fire no event.

`wake-closed` and `wake-crashed` read the events but are condition orders,
not Gas City's event orders. The controller dispatches clock-driven orders,
event orders among them, a few a tick in rotation; with the city's two dozen
orders, a failed close's mail came four minutes late in the drill of 12
November against a bound of one minute. A condition whose check passes is
outside that budget. The check, `weforge-wake <case> --due`, holds the order's
state lock, reads the head and then the events after the cursor, of every
kind and in order, moves the cursor past those that end no build, and passes
when one may; a check that fails passes too, so
that the failure shows in the order's run rather than silencing it. Raising
the city's budget would only move the point at which the rotation starves
again.

The check and the run read the events from gc's stream, which replays them up
from the cursor, and each read has a bound: one cut short by it moves the
cursor over what it read, and the next read goes on from there, so a cursor
far behind the head catches up over several reads. gc's listing of the events
after a sequence number walks down from the head and prints nothing until it
reaches the number. Its cost grows with the gap, so a cursor that fell further
behind than one bounded read could walk was never read again, and every run of
the order failed while no close reached the Mayor. A read that gets no event
fails, and its reason in the order's output leads with gc's own error. The
stream leaves out an event the server cannot encode, which no read of gc's can
give; the wake names such a gap in the order's output and reads on, for
waiting at it would stop the cursor for good.

The wake reads the city's events log, and Gas City rotates it: by size,
256 MiB unless `[events.rotation] max_size_bytes` says otherwise, or on `gc
events rotate`. A rotation keeps sequence numbers continuous and every
archive it keeps readable after a cursor, so the wake's place survives it.
Only a log replaced with its archives, by hand, can start its numbers below
the cursor. The check then finds the head below the cursor and reads the log
from after its first event, since gc reads after a sequence number above zero
only, passing by every event recorded no later than the last one handled, so
that nothing is mailed twice; the cursor keeps the time of its place for
this, the time of its last event or of the check that moved it. What the old
log held after the wake's last read is gone with it.

A failure is a failed close in a workflow that is not one attempt of a loop:
`gc.outcome=fail`, a workflow root or a bead with `gc.root_bead_id`, and no
`gc.attempt`. This includes a spent loop's control and a failed step whose
item root remains open. An attempt that will retry is not an incident. A
build's own root closing successfully after publish merges it is the other
end `wake-closed` reports; successful item roots are not separate build ends.
A publish that parks holds its build's root open, since its pointer reads a
parked helper as no outcome
([ADR 0023](0023-a-failure-outside-the-code-parks-the-work-and-a-park-resumes-in-place.md)),
and the root's own close reports the merge that follows the resume. Where a
build's root has nonetheless closed failed while its helper was parked, that
root does not close again when the resumed publish merges, so the publish
helper's root closing in success is then the build's merge, mailed as the
root's would be; on 14 November such a merge reached the Mayor four hours
late. While the build's root is open, or once it has merged, its own close
reports it.
Skipped and canceled closes do not wake the Mayor.

One incident sends one mail to the Mayor with `--notify`, and is handled only
once a nudge follows the mail. Gas City nudges after it writes the mail, and
under `--dedup` it suppresses a duplicate with no nudge, so a send cut short
leaves a mail its retry cannot nudge. The wake gives a send and a nudge a
bound of their own, longer than Babbie's store takes (a send with its nudge
took 27.8 s on 2026-11-12), reads from `--json` whether Gas City nudged, and
where it did not sends `gc session nudge` itself, unless the Mayor has read
the mail. The sweep's cases only judge, and the run sends the mail they found
once every case has run, without `--notify`, and then nudges each recipient
once for all of it, which is the nudge that follows each of those mails.
Under load a send took most of a half minute and its nudge as long again, so
a case that sent as it judged spent its time on its first mail or two, and
the cases after it on none: on the evening of 28 November, with a dozen hands
quiet, the hands' case timed out at each run and the cases after it went
unwatched for forty minutes. Every case's first mail is sent before any
case's second, and what the run's time does not allow is left to the next
run, which passes over the mail already open; a case whose first mail cannot
be begun, or whose mail fails, is skipped as one whose read fails is. One failure of a build is one incident: the failed closes beneath a
root fold into the mail of that root's close, named by the root's
`closed_at`, whether or not the Mayor has read it. Beneath a root still
open, and at the close that follows, a failure folds only while its mail is
unread, since the build may have gone on after the Mayor read it. A failed step and its root
close moments apart, and a stopped root's cleanup closes more beneath it;
folding only while the first mail was unread mailed the same failure again
each time the Mayor read it. A root closed again, after a resume, is a new
failure. A mail no nudge has followed is nudged while it is unread. The mail names the change's slug
where known, the rig and the case, with a session, check or meter name where
needed, and says where to look. It carries no store ID, pane text, task title or
failure reason: the mail is public and a rig may be private. The Mayor reads
the detail in the rig's scope or with `gc session peek`.

The sweep reports a charged hand that has not started, is quiet or is gone;
a workflow step in bd's `blocked` status whose current episode no lane mailed;
and a health check that goes down. Each episode mails once. The Mayor records
the charge before mailing the hand: `weforge.charge.hand` holds its alias and
`weforge.charge.at` the UTC time on the bead the work belongs to. The record
stands until the bead closes, or until the Mayor closes the hand while the
bead stays open. It is the Mayor's record, not a claim, and
covers a hand before its first turn. A session Gas City has reserved or is
creating has not started yet, and the quiet limit runs from the charge; only
a stopped state, or a hand once seen whose session is closed or missing, is
gone. Reading a starting hand as gone told the Mayor to close working hands.
A rig's hand is listed under its rig's prefix, and a charge recorded without
it names that session when no session has the charge's alias exactly. A person's interactive hand has no such
record. The hand notes its progress on the bead for a replacement to read.

Healthchecks remains the detector for machines that cannot report their own
failure. The channel's carrier reads the checks with a read-only key from the
file `WEFORGE_WAKE_CHECKS_KEY` names. With no key, that case is absent. The
sweep skips `city-healthy` and `mayor-escalation`, the checks the channel drives,
and mails once each time another check goes down. The carrier remains the
only code that knows Healthchecks.

The sweep also reports room the city leaves unused: a meter whose word on the
capacity card is behind while the queue holds ready work: a line the card
shows queued or idle, neither held nor parked. With nothing running,
no close or crash is due, so nothing else opens the Mayor's turn; on 17
November the city sat for about eight hours with room and ready work, until
an unrelated mail opened one. The case is the sweep's, not the hourly meter's:
the sweep already keeps episodes, the deduplicated mail and its nudge, and an
episode ends when the work is lifted or the queue empties, which the stores
show between readings, while the meter keeps its one job of recording the
readings, which a failed mail then cannot cost. The sweep works the word
from the recorded readings as the card does and reads no provider. Each
meter's episode mails once, after it has held past the sweep's quiet limit,
and ends when the meter reads otherwise or nothing is ready. The wait lets the
minutes between a part's merge and the next part's sling, which the merge's
own mail covers, and a word flickering at its band's edge pass unmailed. The
mail names the meter and its word, never a figure; the Mayor reads the card.
The case runs after the sweep's others, and reads the running builds only when
no queued line settles it, so its reads never spend the time an owed turn
needs. A city with no capacity table has no such case, and a table, readings
or build the sweep cannot read is one line of the run's output that changes
no episode and stops no other case.

The Mayor's fragment gives the responses. A merge closes what it completes
and releases the next part. A failure is resolved as a park: remove the cause
and resume where possible, otherwise stop the build and re-sling its convoy.
A quiet hand is read and nudged once; a gone or unresponsive hand is closed
before its replacement starts on the same bead, so two hands never share a
worktree. A down check is acted on where the documents allow, otherwise it
becomes a proposal. A meter behind while the queue holds ready work is read on
the card and met by the capacity rule: lift, or say in Room why the work
waits. A crashed pool worker is restarted by Gas City. The Mayor marks each
wake read when handled.

Three acts change a route: first slinging a formula, changing a role's
provider or model, and moving a pin that changes a formula, step prompt,
check or worker role. Their proof rule is ADR 0027's: a pin move leaves a
proven pair proven. The `pin` order opens a task in the city's scope labelled
`route-audit`, naming the changed paths and pins. The audit is information
for the Mayor and holds no sling back. Where a build parks on wiring the move
changed, a hand audits that path: every step against what its gate, check or
successor reads and from which bead, key or file, and whether its prompt and
worker role permit those writes. It fixes what it finds and lists what it read
in the task's notes. The smallest ready part of real work is a proving run for
an unproven pair or one due a smoke test, alone in its rig. Its merge without a
hand ends the proof with the merge in the reason. Already running builds
continue. A proof under other role settings does not prove this pair.

## Consequences

Delivering and proving the wake lets the Mayor's check-in on itself and its
watchers beside builds retire. The watchdog stays unchanged behind the wake:
mail left unread past an hour reaches the operator as any mail to the Mayor
does. Gas City's stall timeouts stay unset.

A killed hand may leave a dead pane that Gas City restarts without giving it
a turn. The sweep reports it gone before restart or quiet afterward; the
crash event alone is insufficient.

`wake-closed` and `wake-crashed` are upstream's to have, written as orders
whose commands read the stream and mail a recipient. Each retires at
the pin bump that brings upstream's own. This change prepares no upstream
contribution. The pin's move opens the audit task when it changes the route;
that task holds no sling back.
