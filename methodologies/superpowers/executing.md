# Executing with Superpowers

These answers apply in this project while you use superpowers:executing-plans
or superpowers:subagent-driven-development:

- Planning store: when the environment sets `BEADS_DIR`, execution runs from
  the plan's beads under the change's epic. `bd ready --parent <epic>
  --exclude-type epic` shows the change's tasks that nothing blocks, and
  `--parent <part>` in its place shows those of one repository's part. A part
  is a container: execution claims and closes the tasks beneath it, and the
  ship closes the part when its patch merges. When the part's patch has
  merged and its last open task is work no patch delivers, such as a step on
  a machine, the session that closes that task closes the part, and the epic
  after it when that part was the epic's last open part, as ship.md's
  Planning store answer describes. The session running the plan claims
  each task's bead with `bd update <id> --claim` as the task starts, and
  closes it with `bd close <id> --reason "<what was done>"` once the task is
  complete as the skill defines it. Under subagent-driven development that
  session is the controller, and the implementer's brief carries the bead's
  ID. Work noticed along the way, by the session or an implementer, is filed
  at once with a `discovered-from` dependency on the bead being worked:
  for the change's own work, beneath its part at the epic's priority,
  `bd create "<title>" --parent <part> --no-inherit-labels -l <slug> --deps discovered-from:<id> -p <N>`,
  and otherwise `bd create "<title>" --deps discovered-from:<id> -p <N>` at
  the priority the store's `PRIME.md` gives new work. When implementation shows
  the plan was wrong, change the beads, adding, re-parenting or closing them
  with a reason, rather than working around them.
