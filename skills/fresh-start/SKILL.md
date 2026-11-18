---
name: fresh-start
description: Use when the operator calls /weforge-method.fresh-start, in the liaison's session, to restart the liaison so that a new one begins with its whole prompt.
---

# Fresh start

`/weforge-method.fresh-start` is the operator's command for a quick restart of
the liaison. It asks the controller to restart the session and does nothing
else. The controller starts a new liaison with its whole prompt. Every start is a
first start, this command's own included: the new liaison reads the notebook's
index and then the note by its id, as `leave-note`'s section on keeping the note
says, writes its first note and waits for the operator.

The command is the liaison's alone, and the pack's skills reach every session.
Read `$GC_ALIAS` first. Where it is not `liaison`, say that this command is the
liaison's and do nothing else.

Otherwise run one command:

```bash
gc runtime request-restart
```

The command itself places nothing and writes nothing, since the liaison's note is
current as of its last finished turn. A fresh start is quick because it carries
nothing: whatever the conversation held that matters was placed when it was
said, by the three standing duties in your prompt, and what is in motion is in
the note the liaison keeps at each natural pause. The conversation ends with the
restart.

What follows is the operator's to weigh:

- A fresh start with no leave-note before it begins from the stores, the
  operator's own record and the notebook, and from the note the liaison last
  kept. That is right for most restarts. The leave-note is for the longer
  goodbye, since the note at each pause already carries the threads; to make a
  conversation ready to be left after heavy planning, the operator calls
  `/weforge-method.leave-note` first.
- The note the new liaison reads is current as of the last finished turn of the
  conversation before it, and what was decided since is on its beads. When that
  session left no note of its own, the new liaison says so in its first line.
- An item half shaped in the operator's own record stays there as it is.
