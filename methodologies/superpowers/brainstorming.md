# Brainstorming with Superpowers

These answers apply in this project while you use superpowers:brainstorming:

- Design research: when a skill named `library` is available, consult it once a
  design's question and constraints are clear and before settling on an
  approach. Carry its citations into the spec.
- Slug: every change has a slug, the one name that points at it in every
  tool: two or three words in kebab case that pair the change's subject with
  its point, such as `public-planning`. It names the change, not its state,
  its ordinal or its parent, and is not an action with an object, such as
  `fix-labels`; it is unique across the project's repositories and carries no
  prefix. When none was chosen before, choose it in the brainstorm. The spec
  carries the line `Slug:` with the slug in its header, takes its filename
  stem after the date from the slug, and is committed on the branch named for
  the slug. An issue the change answers carries the slug as a label. Once the
  slug is in Git it
  does not change. weforge-commons' `CONTRIBUTING.md` states the convention in
  full.
- Planning store: when the environment sets `BEADS_DIR`, record the brief at
  the brainstorm's end on the change's epic in that Beads store, carrying the
  slug as a bare label and the priority the caller gives it, with `-p`.
  `bd list --label <slug> -t epic --no-parent` finds the epic, and
  `bd create "<title>" -t epic -l <slug> -p <N> -d "<brief>"` makes it when
  there is none. The brief is the problem or request, the home, the parts in
  each repository and their order, the completion condition, and the spec's
  path on its branch. When the brainstorm started from an issue, the epic
  carries it as its external reference with `--external-ref`, in the form
  `"<repository> issue <full id>"`, the brief names it, and the session
  acknowledges the issue as the project's conventions say. When the change
  waits on another, its epic depends on the other's through `bd dep add`, this
  epic first. The brainstorm files the work it finds as beads, and the epic is
  the change's record. Every public text names the change by
  its slug, never by a bead ID.
