# Read and answer a session's prompt

Show the sessions that wait on a prompt, and answer one. Gas City has no
command that does either, and a mail about a prompt says only that one waits in
a session, so that no pane's text or command is mailed. This is where the owner
of the prompt reads it and decides.

```sh
gc weforge-method prompt list [--json]
gc weforge-method prompt answer <alias> approve|deny --request <id>
```

Both forms take `--city <path>`, which names the city when `GC_CITY`, which gc
sets for a pack command, does not. Without either the command is refused.

## list

For each session that waits, in the order the supervisor lists them:

```text
<alias>  <kind>  <request id>
options: <the menu the prompt offers>
<the last 40 lines of the session's pane>
```

- `<kind>` is what the prompt is told by: `mayor`, `liaison`,
  `hand-alone` and `hand-with-person` (a hand by its charge's record),
  `hand-uncharged` (a hand with no bead, or whose record cannot be read),
  `pool-worker`, and `unknown` for a session the session list does not hold
  under an alias. Who is told and who answers depends on the kind:
  - A prompt in a session that works alone is the Mayor's to answer. It reads
    the command and its real target, approves what it judges harmless and within
    the work's charge, and declines anything else or brings it to the operator.
  - A prompt in a hand a person works in, or in an uncharged hand, is told to
    the liaison, and no one answers it for the person. It waits for them, and the
    liaison queues it for them.
  - A prompt in the Mayor's own session is told to the liaison, which answers
    it as the operator's envoy, by the Mayor's rule: it reads the command and
    its real target, approves what is harmless and within the work, and brings
    to the operator anything it cannot judge.
- The pane is as `gc session peek <alias> --lines 40` shows it. The command a
  prompt asks about is read there: the supervisor gives only a line that
  describes it. A pane that cannot be read is said so, and the list goes on.
- `--json` prints an array of objects with `alias`, `kind`, `request_id`,
  `options` and `pane`; `options` and `pane` are `null` where they could not be
  read.
- With nothing waiting it says so, and `--json` prints `[]`.
- Where the supervisor could not ask every session, it prints what it has and
  fails with status 1, and does not say that nothing waits.

## answer

Posts the action and the request's ID to the session's `respond` route and
prints the supervisor's answer.

- `<alias>` is the session's alias as `list` prints it.
- The action is `approve` or `deny`, and nothing else is accepted: no
  standing approval is given by this command. Anything else is refused with
  status 2 before any call.
- `--request <id>` is the request ID `list` printed. The supervisor answers
  409 when the session's present prompt has another ID or none, so an answer
  meant for one prompt never answers the next one. The command prints that as
  refused and exits 1.

The command refuses nothing by itself and answers no prompt of its own accord.
Whose prompt it is to answer is the Mayor's and the liaison's words; a person's
session is never answered by a program.

## What it changes

Nothing but the answer. `list` asks the supervisor by GET and reads the panes;
it takes no lock, keeps no state and mails no one.

## Exit status

`0` done; `1` a read or the post failed, the list is not whole, or the answer
was refused; `2` invalid arguments.
