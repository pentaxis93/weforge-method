# Shipping with Superpowers

These answers apply in this project while you use weforge:ship:

- Specs and plans: Superpowers' specs and plans are the working files of one
  change, committed on the work's branch at `docs/superpowers/specs/` and
  `docs/superpowers/plans/`. They do not reach the default branch: when ship
  reshapes the patch, deferred work they name becomes issues, the patch's
  commits are rewritten without them, and the patch description names the
  revision that holds them.
- Review in ship: superpowers:requesting-code-review, with findings handled
  through superpowers:receiving-code-review.
- Merging and delivering: merging the patch through ship and delivering it
  through the project's delivery procedure are routine in this project; do
  them without stopping to ask.
- Sessions: ship, the weforge:ship skill, starts in a fresh session that
  receives only the worktree and the patch, launched by the session that
  supervises the work. It ends once it has reported, and reports back without
  starting another stage. When it stops on a question, the supervising session
  puts the question to the caller and starts ship again with the question and
  its answer.
