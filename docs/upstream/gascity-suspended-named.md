# Gas City wakes a suspended agent's named session

For gastownhall/gascity. Based on Gas City `main` at
`67a0c21ba0ca19de2e1cfdff4febe2906351aa60`.
[Patch](patches/gascity-suspended-named.patch).

## Reproduction

A controller regression test leaves a named session bead open and its
runtime stopped, then reconciles it with the configured agent suspended.
Awake-set tests cover a ready wait, a pending interaction and assigned
work on a bead from a former template. The tests also exercise a generic
rig agent on a suspended rig, a same-named agent in another rig, and an
explicit wake on a bead from a former template. The legacy reconciler
and v2 allocator share the awake set.

## Issue text

> **A controller tick can start a suspended agent's named session**
>
> Configure a named session with a different name from its template.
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
> If `desk` already has an open session bead from before the suspension,
> the next reconcile can start it. The always wake looks up the agent
> using the name `desk`. It should check the configured template
> `helper`.
>
> A pending create, restart, ready wait or other wake signal can also
> start a stopped named session through the awake set. Check the
> configured template for those wakes as well, even if an older bead
> names a former template. For a generic rig agent, use the suspension
> of the named session's rig. Preserve existing hold, quarantine and
> idle-sleep reasons. An already-running session loses its automatic
> always wake and can drain when nothing else keeps it awake.
>
> The explicit wake command should report refusals using the same
> configured template that the controller uses.
>
> This concerns starts selected by the controller's awake set. Direct
> session creation through the API is outside the patch.
