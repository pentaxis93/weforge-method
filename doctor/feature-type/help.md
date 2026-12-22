A feature's record is an epic: a bead that holds its parts and tasks. A bead
of type `feature` is a piece of work, which `bd`'s ready list hands to whoever
asks for work. This check names each bead of that type in the city's scope and
each rig's, open or closed.

Where the bead records a feature, make it an epic:
`gc --city <city> bd update <id> --type epic`, with `--rig <rig>` after `bd`
for a rig's bead. Where it is one piece of work, make it a `task`.

A scope that could not be listed is named as `unread:`.
`weforge-settings feature-type --city <city>` prints the same lines.
