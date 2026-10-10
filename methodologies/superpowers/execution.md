# Executing a plan with Superpowers

These answers apply in this project while you use
superpowers:subagent-driven-development:

- Sessions: subagent-driven development starts in a fresh session that
  receives only the worktree and the plan, launched by the session where
  brainstorming ran, which supervises the work. The same session finishes with
  finishing-a-development-branch, ends once the patch is open, and reports back
  without starting another stage. When the stage stops on a question, the
  supervising session puts the question to the caller and starts the stage
  again with the question and its answer.
