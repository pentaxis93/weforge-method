---
name: fresh-start
description: Use in the liaison's session when it chooses a fresh start or the operator calls /weforge-method.fresh-start, to restart at a boundary with no item in hand.
---

# Fresh start

Choose a fresh start from the evidence of your session's load, as your prompt
gives it. The operator may also call `/weforge-method.fresh-start`. Before you
go, leave in the conversation the line your prompt gives, in every case.

The command is the liaison's alone, and the pack's skills reach every session.
Read `$GC_ALIAS` first. Where it is not `liaison`, say that this command is the
liaison's and do nothing else.

Close or set down the item in hand with its record current. Then run this line.
The controller starts a new liaison only when the boundary check can read the
store and finds nothing in hand. A restart in the middle of an item can lose it.

```bash
gc weforge-method item boundary && gc runtime request-restart
```

The restart ends the conversation. The new liaison begins with its whole
prompt, reads the notebook's index, and runs `gc weforge-method item start`
to return any items left in hand to queued and print the list. It takes up one
queued item by the order, or waits for the operator if none is queued. If it
cannot read the list, it tells the Mayor and the project and takes up nothing. Its first
line says it is back and what it took up. It uses the operator's own record
and the notebook as the prompt directs.
