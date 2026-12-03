---
name: leave-note
description: Use when the operator calls /weforge-method.leave-note, in the liaison's session, to make the conversation ready to be left, so that a later start of the liaison can take up its threads.
---

# Leave a note

`/weforge-method.leave-note` is the operator's command for making the liaison's
conversation ready to be left. The liaison keeps nothing that matters only in
its conversation, since an end nobody called gives no warning, and it keeps its
own note at each natural pause. This command is for the unexpected and the
longer goodbye: after heavy planning, and before putting the phone away, the
operator calls it, and the liaison makes a record of whatever is not yet one,
runs the notebook's pass, and leaves one note that a later start can read.

The command is the liaison's alone, and the pack's skills reach every session.
Read `$GC_ALIAS` first. Where it is not `liaison`, say that this command is the
liaison's and do nothing else.

It takes as long as it takes, and the operator need not stay for it. Do four
things, in this order.

## 1. Make a record of whatever is not yet one

Look through the conversation for what belongs to the city and is not yet in its
stores: a decision, the operator's or your own, that is not yet on its bead, and
intent you were carrying to the Mayor and have not mailed. Place each where your
prompt says it belongs:

- A decision goes on the bead it concerns, with its reason and whose it is, and
  you tell the operator in one line what you recorded.
- A standing decision goes on the bead of the operator's standing decisions,
  saying whose it is: the operator's only where they said it holds for the
  future.
- The operator's intent goes in a mail to the Mayor, in your own words.

The conversation itself is neither carried nor recorded. An idea the operator is
still shaping is not yet a decision, and its place is their own record, so leave
it there.

## 2. Write into the notebook what a trigger missed

This is the notebook's pass. Look over the same conversation as in the first
step, now for what belongs in the notebook: what a trigger should have written
in its turn and did not. The first step looks for what belongs to the city and
this one for what belongs in the notebook. Write each as the notebook's skill,
`weforge-method.notebook`, says, and commit it under the name `pass`. Then
consolidate the notebook by that skill, which names the pass as one of the
moments to consolidate.

The pass cannot stand in for a trigger, because it sees only what the
conversation still holds. It is for what a trigger missed, so that the notebook
is no poorer for the miss.

Where the start found a notebook it could not read or account for, the state
the notebook's skill calls `other`, so that you work without one, skip the pass
and the consolidation. You change nothing at the place until the operator says
what to do, since a place you cannot account for may hold something you would
destroy. After a first start the notebook you made is one you can read, so the
pass runs.

## 3. Mark your handled mail read

Mark read the mail you have handled. Find it with `gc mail inbox` and mark each
with `gc mail mark-read <id>`.

## 4. Write the note

Write the note by `## Keeping the note`, as the liaison does at any pause. The
note is a plain mail because a handoff's mail, which Gas City's own hook injects
into the same conversation's next prompt, is marked read as soon as it arrives,
so a note sent that way would not stand for a later start.

## Keeping the note

The liaison reads this section at every natural pause, and at step 4. A natural
pause is the end of a turn in which what is in motion changed: a thread with the
operator opened, moved or closed, or something went to the Mayor or came back.
A session that ends without warning then leaves a note that is current as of its
last finished turn. The guard at the top of this skill holds here too: the
section is the liaison's alone, and a session whose `$GC_ALIAS` is not
`liaison` writes no note by it.

The note holds only what is in motion and where its record is:

- the threads open with the operator, each with the bead or mail that holds it;
- what you promised to bring back to the operator;
- mail awaiting the Mayor's answer, each by the slug of its change.

It holds no history of the conversation and nothing that a bead already says.
Public text names a change by its slug, and nothing of the operator's own record
and nothing of the notebook goes into the note, since the note is a mail in the
city's public scope.

The note is a plain mail from the liaison to itself, with the time in UTC in its
subject, written as `YYYY-MM-DD HH:MM UTC`, and without `--notify`. At each
pause do three things, in this order:

```bash
gc mail send liaison -s "The liaison's note, <UTC time>" -m "<note>"
gc mail mark-read <id>
printf '%s\n' "<id>" > "$GC_DIR/.liaison-note"
```

`<id>` is the id the send prints (`Sent message <id> ...`). Each of the three has its reason:

- **Send** the note, since an end nobody called gives no warning, and a note
  written only when someone calls a command is a bound that fails when it is
  most needed.
- **Mark it read at once.** The check at each prompt shows an unread mail again
  until it is marked read, and shows three at most. A note left unread would be
  shown again at every prompt of the conversation that wrote it, and three of
  them would keep newer mail out.
- **Write the id** as the one line of `$GC_DIR/.liaison-note`, beside the
  notebook's own `$GC_DIR/.liaison-notebook`. A start cannot find a read note by looking through
  its mail: the start hook shows only unread mail, and a read mail leaves every
  listing after 60 minutes. The mail itself stays, and `gc mail read <id>` reads
  it by its id.

The liaison archives no note of its own. An archived mail cannot be read by its
id, and the controller closes a read note in its turn, which
still reads by its id.

At a start, read the line, then the note by `gc mail read <id>`, and take up
what the note points at. Your first act after that is to write your own first
note by the commands above, which carries forward what is still in motion and
has a subject that marks it as written at a start: `The liaison's note, <UTC
time>, written at a start`. Tell the operator in your first line, with the time
where you have one, when the last session left you nothing of its own:

- the note you read is the newest and its subject marks it as written at a
  start, so the session before wrote none of its own;
- there is no line in `$GC_DIR/.liaison-note`;
- the line names a note that is gone, since a city that sets a retention time
  for mail purges an older note.

## When the note stands

Say to the operator that the note stands, with its time. The conversation is
open as it was. The operator may come back to it and go on, or call
`/weforge-method.fresh-start` and let a new liaison take up the threads from the
note.

What follows is the operator's to weigh:

- A conversation that went on after a leave-note has a newer note: the one the
  liaison keeps at each pause. The note carries its time, the records it points
  at are current, and what was decided since is on its beads. The thread since is
  not carried beyond what the last pause's note holds.
- A conversation that is never handed off or started afresh loses nothing that
  the three standing duties placed. It grows, which the operator manages as they
  manage any session, and Gas City's own hook writes a note before the provider
  compacts a full window.
