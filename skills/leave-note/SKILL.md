---
name: leave-note
description: Use when the operator calls /weforge-method.leave-note, in the liaison's session, to make the conversation ready to be left, so that a later start of the liaison can take up its threads.
---

# Leave a note

`/weforge-method.leave-note` is the operator's command for making the liaison's
conversation ready to be left after heavy work or a longer goodbye. An
end nobody called gives no warning, so put what matters where a later
liaison can read it. Make the records still owed, run the notebook's pass,
and capture what is still in motion.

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
- The operator's intent goes in a mail to the Mayor.

The conversation itself is neither carried nor recorded. An idea the operator is
still shaping is not yet a decision, and its place is their project or their
own record, so leave it there.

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

## 3. Capture what is in motion

Look over the conversation for what will outlast it and has yet to become an
item. Use `gc weforge-method item capture` as `weforge-method.items` gives it,
so a later liaison can take the thread up from its record. Record any new
arrival on an existing item's record when it belongs there.

Put nothing of the notebook into an item, since the notebook's lessons are
private.

## 4. Mark your handled mail read

Find handled mail with `gc mail inbox` and mark each with
`gc mail mark-read <id>`. Do this last, since an unread mail is the record
of its arrival until anything it leaves in motion is on an item's record.
