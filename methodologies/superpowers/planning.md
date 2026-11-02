# Planning with Superpowers

These answers apply in this project while you use superpowers:writing-plans:

- Design research: when a skill named `library` is available, consult it once a
  design's question and constraints are clear and before settling on an
  approach. Carry its citations into the plan.
- Slug: the plan's filename stem after the date is the change's slug, read
  from the spec's `Slug:` header line.
- Planning store: when the environment sets `BEADS_DIR`, once the plan is
  approved and before execution starts, decompose it into beads under the
  change's epic, in two levels. For each repository the change lands in, the
  home included, one part: what one patch to that repository delivers. A part
  is an epic itself, created with `-t epic`, `--parent` and the change's epic's
  ID, and the label `member:<repository>`, and its description states in full
  what the part changes there and what completes it, so that someone who
  cannot read the home can work it and judge it done. Beneath each part, one
  task bead for each plan task that lands there, created with `--parent` and
  the part's ID, `--no-inherit-labels` and the slug as its one label. A blocks
  dependency, `bd dep add <later> <earlier>`, joins tasks wherever one must
  wait for another. Every bead is created with the epic's priority, `-p <N>`,
  since `bd` carries neither priority nor labels down after creation.
  Execution closes the tasks, and the ship closes a part when its patch
  merges, or, when its last task is work no patch delivers, whoever closes
  that task after the merge closes the part. Bead descriptions and every other public text name the change by
  its slug, never by a bead ID.
