---
name: fresh-start
description: Use when the operator calls /weforge-method.fresh-start, in the liaison's session, to restart the liaison so that a new one begins with its whole prompt.
---

# Fresh start

`/weforge-method.fresh-start` is the operator's command for a quick restart of
the liaison. It asks the controller to restart the session and does nothing
else. The controller starts a new liaison with its whole prompt, and the new
liaison reads the note that stands, if one does, and what the note points at,
marks the note read and waits for the operator.

The command is the liaison's alone, and the pack's skills reach every session.
Read `$GC_ALIAS` first. Where it is not `liaison`, say that this command is the
liaison's and do nothing else.

Otherwise run one command:

```bash
gc runtime request-restart
```

Place nothing and write no note. A fresh start is quick because it carries
nothing: whatever the conversation held that matters was placed when it was
said, by the two standing duties in your prompt. The conversation ends with the
restart.

What follows is the operator's to weigh:

- A fresh start with no note left before it begins from the stores and the
  operator's own record alone. That is right for a conversation not worth
  handing off. To hand the conversation's threads on, the operator calls
  `/weforge-method.leave-note` first.
- A note left earlier may be older than the conversation's last exchange. The
  new liaison takes up what the note points at, and what was said since is on
  its beads where it was a word.
- An item half shaped in the operator's own record stays there as it is.
