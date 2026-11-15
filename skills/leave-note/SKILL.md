---
name: leave-note
description: Use when the operator calls /weforge-method.leave-note, in the liaison's session, to make the conversation ready to be left, so that a later start of the liaison can take up its threads.
---

# Leave a note

`/weforge-method.leave-note` is the operator's command for making the liaison's
conversation ready to be left. The liaison keeps nothing that matters only in
its conversation, since an end nobody called gives no warning. This command is
for the longer goodbye: after heavy planning, and before putting the phone away,
the operator calls it, and the liaison leaves one note that a later start can
read.

The command is the liaison's alone, and the pack's skills reach every session.
Read `$GC_ALIAS` first. Where it is not `liaison`, say that this command is the
liaison's and do nothing else.

It takes as long as it takes, and the operator need not stay for it. Do three
things, in this order.

## 1. Make a record of whatever is not yet one

Look through the conversation for the operator's word that is not yet on its
bead, and for a word you were carrying to the Mayor and have not mailed. Write
each where your prompt says it belongs: the operator's word on the bead it
concerns, in their words; a standing word in the bead of the operator's standing
words; the word for the Mayor in a mail to the Mayor. A thought the operator is
still shaping is not yet a word, and its place is their own record, so leave it
there.

## 2. Mark your handled mail read

Mark read the mail you have handled, an earlier note of your own included. Find
it with `gc mail inbox` and mark each with `gc mail mark-read <id>`. Then one
note stands, the one you are about to write, and the next start does not have to
choose between two.

## 3. Write the note

Send the note to yourself as a plain mail, with the time in UTC in its subject
and without `--notify`:

```bash
gc mail send liaison -s "The liaison's note, <UTC time>" -m "<note>"
```

Write the time as `YYYY-MM-DD HH:MM UTC`. The note is a plain mail because a
handoff's mail, which Gas City's own hook injects into the same conversation's
next prompt, is marked read as soon as it arrives, so a note sent that way would
not stand for a later start.

The note holds only what is in motion and where its record is:

- the threads open with the operator, each with the bead or mail that holds it;
- what you promised to bring back to the operator;
- mail awaiting the Mayor's answer, each by the slug of its change.

It holds no history of the conversation and nothing that a bead already says.
Public text names a change by its slug, and nothing of the operator's own record
goes into the note.

## When the note stands

Say to the operator that the note stands, with its time. The conversation is
open as it was. The operator may come back to it and go on, or call
`/weforge-method.fresh-start` and let a new liaison take up the threads from the
note.

What follows is the operator's to weigh:

- A conversation that went on after its note has a note older than its last
  exchange. The note carries its time, the records it points at are current, and
  what was said since is on its beads where it was a word. The thread since is
  not carried unless the operator calls this command again.
- A conversation that is never handed off or started afresh loses nothing that
  the two standing duties placed. It grows, which the operator manages as they
  manage any session, and Gas City's own hook writes a note before the provider
  compacts a full window.
