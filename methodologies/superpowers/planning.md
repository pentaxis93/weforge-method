# Planning with Superpowers

These answers apply in this project while you use superpowers:writing-plans:

- Design research: when a skill named `library` is available, consult it once a
  design's question and constraints are clear and before settling on an
  approach. Carry its citations into the plan.
- Slug: the plan's filename stem after the date is the change's slug, read
  from the spec's `Slug:` header line.
- Planning store: when the environment sets `BEADS_DIR`, once the plan is
  approved and before execution starts, decompose it into beads under the
  change's epic: one bead per task, created with `--parent` and the epic's ID,
  and a blocks dependency, `bd dep add <later> <earlier>`, wherever one task
  must wait for another. A task worked in another repository carries the label
  `member:<repository>`. Bead descriptions and every other public text name
  the change by its slug, never by a bead ID.
