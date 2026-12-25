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

In this order, continuing past a failed command once validation passes to end
everything it can:

1. Reads the build root, finds the drain bead among the beads whose
   `gc.root_bead_id` is the root, and reads its `gc.drain_manifest.v1` rows
   (each task and its item root, in order; a row gc has not yet expanded has
   no item root) and the root's `weforge.publish.helper_root`. A malformed
   manifest fails before any mutation.
2. Deletes with `gc convoy delete --force` the build root, so that the drain
   control closes and nothing above the items advances; then the publish
   helper's root when there is one; then every item root, both those the
   manifest names (in reverse order, a dependant before its blocker) and any
   other workflow bead carrying `gc.drain_control_id` of the drain, which
   catches items created before the manifest names them. A root that is already
   closed is left as it is, because a forced delete rewrites the outcome of
   beads that finished.
3. Sweeps: every bead that is not closed (open, in progress or blocked) and
   whose `gc.drain_control_id` is the drain's, or whose `gc.root_bead_id` is
   any ended root (closed by this run or already closed before it), gets
   `gc.outcome=skipped` and is closed with the reason "Stopped with its build
   by weforge-stop". Sweeping under already-closed roots lets a second stop
   after a partial failure finish closing open steps before releasing
   reservations, without rewriting beads that are already closed. A root whose
   forced delete failed is left open so a later stop can delete it and its
   steps whole.
4. Releases: only when every root, item workflow and bead under them has ended
   and every listing succeeded, each task of the manifest (and any task named
   on an un-manifested item workflow) whose `gc.exclusive_drain_reservation`
   names the drain loses that key, since only the drain's own terminal handlers
   release its reservations and gc's drain refuses a task reserved to another
   control. If anything failed to close or could not be listed, no reservation
   is released (a convoy is slung again only as a whole) and one `left:` line
   says so. A task with no reservation, or one that names another control, is
   left as it is.

Beyond that release it touches neither the part's tasks nor the input convoy:
no status, close or other key of a task.

## Output

On standard output, one line each:

```text
closed: <id> build-root|helper-root|item-root|swept
left: <id> <kind> already closed
left: <id> <kind>: <reason>
left: reservations held: not everything ended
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

`0` done; `1` one or more commands failed, with each command's message on
standard error and what was left named on standard output, after closing
everything else it could; `2` invalid arguments, or a refusal such as a bead
that is not a build root, a build with no drain, a missing city, or a rig that
cannot be told from the root's prefix.

This command retires when the city's gc carries #7944, whose run cancel walks
the item workflows.
