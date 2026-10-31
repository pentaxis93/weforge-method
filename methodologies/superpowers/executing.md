# Executing with Superpowers

These answers apply in this project while you use superpowers:executing-plans
or superpowers:subagent-driven-development:

- Planning store: when the environment sets `BEADS_DIR`, execution runs from
  the plan's beads under the change's epic. `bd ready --parent <epic>` shows
  the change's tasks that nothing blocks. The session running the plan claims
  each task's bead with `bd update <id> --claim` as the task starts, and
  closes it with `bd close <id> --reason "<what was done>"` once the task is
  complete as the skill defines it. Under subagent-driven development that
  session is the controller, and the implementer's brief carries the bead's
  ID. Work noticed along the way, by the session or an implementer, is filed
  at once with a `discovered-from` dependency on the bead being worked:
  `bd create "<title>" --deps discovered-from:<id>`. When implementation shows
  the plan was wrong, change the beads, adding, re-parenting or closing them
  with a reason, rather than working around them.
