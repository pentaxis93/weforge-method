# Planning with Superpowers

These answers apply in this project while you use superpowers:writing-plans:

- Planning checkpoint: the end of planning, at the committed plan, is a
  checkpoint where the caller confirms that the work carries their intent.
  Present the plan to the caller and wait for the reply: answer a question and
  keep waiting, revise the plan a correction concerns and present it again,
  and continue once the caller confirms it.
- Design research: when a skill named `library` is available, consult it once a
  design's question and constraints are clear and before settling on an
  approach. Carry its citations into the plan.
- Plans: a plan is a working file of one change. Commit it on the work's branch
  at Superpowers' default location, `docs/superpowers/plans/`, where each stage
  reads it. It does not reach the default branch: when ship reshapes the patch,
  deferred work it names becomes issues, the patch's commits are rewritten
  without it, and the patch description names the revision that holds it.
- Execution method: subagent-driven.
- Sessions: writing-plans starts in a fresh session that receives only the
  worktree and the spec, launched by the session where brainstorming ran, which
  supervises the work. The stage ends once it has committed the plan, and
  reports back without starting another stage. The supervising session holds
  the planning checkpoint; a correction there starts the planning stage again
  from the committed plan with the correction, and confirmation launches
  subagent-driven development in a fresh session from the plan. When the stage
  stops on a question, the supervising session puts the question to the caller
  and starts the stage again with the question and its answer.
