# Gas City: no controller tick starts a suspended agent's named session

For gastownhall/gascity. **Not posted.** Cold reviews on 2026-12-26 held the
filing text for its closing paragraph; it is narrowed since, and no review has
passed the text.

## Reproduction

The pack's patch carries the cases.
`TestSuspendedAgentNamedSessionOfAnotherNameIsNotStarted` reconciles a
suspended agent's `always` session with its bead asleep from before, drained,
notified without one, waiting on a restart, and made for a former agent with a
create claim, and asserts that no runtime starts.
`TestSuspendedAgentNamedSessionAwakeDecision` asks the awake set about a ready
wait, with and without the identity stamp on the bead, a prompt on a dead pane
and on a live session, work assigned to a former agent's bead, a live session
with nothing to keep it, and a session moved off a suspended agent. Without the
patch the reconciler's cases start the session on v1.5.1, and the awake set
asks for the start on the ready waits and the dead pane.

## The fix

[`nix/gascity-suspended-named.patch`](../../nix/gascity-suspended-named.patch),
and [its form on the pinned main
line](../../nix/gascity-main/gascity-suspended-named.patch). A live `always`
session of such an agent loses that wake, as one named like its agent already
did, and drains where nothing else keeps it. Starts that no tick decides are as
they were: the HTTP API's, when a wake or an assignment of work finds a named
session with no open bead; on v1.5.1, its wake of a sleeping session too; and
the making of a session's first bead where `gc` reaches no controller.

On `main` at `fc004cb5` (2026-12-26) the fault is still there, and a search of
the tracker that day found no report of it. The pinned line's patch changes the
code there without conflict; its tests are added at the end of a file that has
grown since, so they are placed again for a pull request, and they have not run
there. The pinned line's patch also makes the mend in the frozen copy of the old
algorithm that upstream's differential tests compare the awake set with.

## The issue text

> **controller: a suspended agent's named session is started**
>
> On v1.5.1, give a named session a name that is not its agent's:
>
> ```toml
> [[agent]]
> name = "helper"
> suspended = true
>
> [[named_session]]
> name = "desk"
> template = "helper"
> mode = "always"
> ```
>
> Give `desk` an open session bead left from before its agent was suspended:
> `state` `asleep` or `drained`, `configured_named_session` `true`,
> `configured_named_identity` `desk`. The controller's next tick starts the
> session. Expected: no runtime, since its agent is suspended. We saw this in a
> test that runs `reconcileSessionBeads` on that bead, not in a running city.
>
> `ComputeAwakeSet` asks a named session's suspension with
> `lookupAgent(ns.Identity)`, which finds nothing where the two names differ.
> The `on_demand` branch asks by `ns.Template`.
>
> Under any name, the awake set also asks for a start on the pending-create
> claim that `gc mail send --notify` leaves for the controller when it creates
> or reopens the session's bead, on a pending restart, on a ready session wait
> and on an approval prompt left on a dead pane.
>
> We carry a patch against v1.5.1 that asks by `ns.Template` and, for a bead
> stamped like the one above, refuses the start where the awake set decides it.
> Its code change applies to `main`. It does not reach the HTTP API's wake, or
> its assignment of work to a named session with no open bead, which on v1.5.1
> start a session themselves.
