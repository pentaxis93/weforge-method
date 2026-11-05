# Move repository parts into a rig

For the gascity-pilot change, move a repository's open planning work from one
Beads store into another while the change's epic stays in the city scope.
Both stores must already be initialized and accessible through `bd` 1.3.2.
The command lists each store read-only, so that a dry run writes nothing to an
embedded store. A proxied store refuses strict read-only access and is listed
without it; the command still checks every relationship before it writes.

```sh
gc weforge-method move-parts --from /city/.beads --to /rig/.beads --member weforge-method --dry-run
gc weforge-method move-parts --from /city/.beads --to /rig/.beads --member weforge-method
```

Use `--dry-run` to inspect the selection and check for blocking relationships
before writing. The command selects epics labelled `member:<REPOSITORY>` whose
status is `open` or `in_progress`, together with their children that are not
closed. Run it while other sessions are not editing those stores.

The command checks every relationship touching the selection before it writes.
It preserves blocking edges within the selection, drops links to closed work,
and leaves each new part without its former epic as a parent. An open blocking
edge crossing the selection refuses the whole move; the output names both ends
of every offending edge. Identical store paths and ambiguous migration markers
also refuse the move. Other relationships crossing the selection become
`<type>: <id>` lines in the moved bead's description.

Copies keep their titles, descriptions, labels, priorities and external
references. Tasks belong to the copied part. Each copy starts open and
unassigned, and its description includes `migrated-from: <old id>`. Once the
copies and their edges exist, the command closes the originals, tasks first,
with reason `migrated-to: <new id>`. Each original epic receives the note
`<REPOSITORY>: part moved to the rig's scope as <new id>` once per moved part.

After an interruption, run the same command again. It finds existing copies by
their complete `migrated-from:` lines, reuses their edges, and finishes the
closures and epic notes without duplicating them. Closed work stays in the
original store.

Exit status is `0` for a completed move, a successful dry run, or an empty
selection; `2` for a refusal or invalid arguments; and `1` for an execution
failure. A failure can leave a partial move that the same command can resume.
