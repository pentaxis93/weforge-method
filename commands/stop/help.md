# Stop a build whole

Close a build, its publish helper and its item workflows, and release the
tasks its drain had reserved, so that the tasks and their convoy can be slung
again. Closing a build's root with gc leaves its item workflows open and every
convoy member reserved to the closed drain, which a new drain refuses.

```sh
gc weforge-method stop <build-root> [--rig <rig>] [--city <path>]
```

- `<build-root>` is the build's root bead: a workflow root that has a drain
  step under it. Anything else is refused.
- `--rig <rig>` names the rig whose store holds the build. Without it the rig
  is the one in `gc rig list` whose prefix is the build root ID's prefix, the
  part before its first `-`. None or several with that prefix is a refusal.
- `--city <path>` names the city when `GC_CITY`, which gc sets for a pack
  command, does not. Without either the command is refused.

Every `gc` call it makes names the city, and every `bd` and `convoy` call names
the rig, since an explicit city makes gc read the city's store and disables its
detection of the rig.

## What it does

In this order, stopping at the first command that fails:

1. Reads the build root, finds the drain bead among the beads whose
   `gc.root_bead_id` is the root, and reads its `gc.drain_manifest.v1` rows
   (each task and its item root, in order; a row gc has not yet expanded has
   no item root) and the root's `weforge.publish.helper_root`.
2. Deletes with `gc convoy delete --force` the build root, so that the drain
   control closes and nothing above the items advances; then the publish
   helper's root when there is one; then each item root, in the reverse of the
   manifest's order, a dependant before its blocker; a row with no item root has
   none to delete. A root that is already closed is left as it is, because a
   forced delete rewrites the outcome of beads that finished.
3. Sweeps: every bead that is not closed (open, in progress or blocked) and
   whose `gc.drain_control_id` is the drain's, or whose `gc.root_bead_id` is
   one of the roots it closed, gets `gc.outcome=skipped` and is closed with the
   reason "Stopped with its build by weforge-stop".
4. Releases: each task of the manifest, expanded or not, whose
   `gc.exclusive_drain_reservation` names the drain loses that key, since only
   the drain's own terminal handlers release its reservations and gc's drain
   refuses a task reserved to another control. A task with no reservation, or
   one that names another control, is left as it is.

Beyond that release it touches neither the part's tasks nor the input convoy:
no status, close or other key of a task.

## Output

On standard output, one line each:

```text
closed: <id> build-root|helper-root|item-root|swept
left: <id> <kind> already closed
released: <task id> <drain id>
session: <session> held <id>
```

A `session:` line names each bead it closed that carried `gc.session_name`
(else `gc.session_id`, else an assignee), so that the Mayor reads the sessions
that held claims in `gc session list`. It follows the bead's `closed:` line
for a root or a bead the sweep closed; for a bead that a forced delete closed
with its root, which has no `closed:` line of its own, it comes in the sweep,
from what the bead carried just before the delete.

## Exit status

`0` done; `1` a command it ran failed, with that command's message on standard
error, after which it stops; `2` invalid arguments, or a refusal such as a
bead that is not a build root, a build with no drain, a missing city, or a rig
that cannot be told from the root's prefix.

This command retires when the city's gc carries #7944, whose run cancel walks
the item workflows.
