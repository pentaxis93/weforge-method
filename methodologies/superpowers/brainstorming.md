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
  the slug. When the change has a home issue, that issue carries the slug as a
  label and as its first body line, `Slug: <slug>`. Once the slug is in Git it
  does not change. weforge-commons' `CONTRIBUTING.md` states the convention in
  full.
