# Brainstorming with Superpowers

These answers apply in this project while you use superpowers:brainstorming,
and in the session where it ran for as long as that session supervises the
work:

- Checkpoints: the end of design, at the committed spec or a bounded change's
  short design, and the end of planning, at the committed plan, are the two
  checkpoints where the caller confirms that the work carries their intent. At
  a checkpoint, present the artifact to the caller and wait for the reply:
  answer a question and keep waiting, revise the artifact a correction concerns
  and present it again, and continue once the caller confirms it.
- Design research: when a skill named `library` is available, consult it once a
  design's question and constraints are clear and before settling on an
  approach. Carry its citations into the spec.
- Specs: a spec is a working file of one change. Commit it on the work's branch
  at Superpowers' default location, `docs/superpowers/specs/`, where each stage
  reads it. It does not reach the default branch: when ship reshapes the patch,
  deferred work it names becomes issues, the patch's commits are rewritten
  without it, and the patch description names the revision that holds it.
- Sessions: the session where brainstorming runs stays with the caller and
  supervises the work. Each later stage starts in a fresh session that receives
  only the worktree and its artifact: writing-plans from the spec,
  subagent-driven development from the plan and through finishing, and ship,
  the weforge:ship skill, from the patch. Bounded work is implemented and
  finished in the brainstorming session, and ship starts fresh from its patch.
  The supervising session launches each stage with the worker skill for its own
  harness, on its own model, with the effort the stage needs and a brief naming
  the stage and its artifact. A Codex launch resolves the plugin skills its
  stage uses: writing-plans; subagent-driven-development and
  finishing-a-development-branch; or, for ship, weforge:ship,
  requesting-code-review and receiving-code-review. A stage session ends with
  its stage, once it has committed the plan, the patch is open or ship has
  reported, and reports back without starting another stage. The supervising
  session relays each report. It holds the design checkpoint before launching
  writing-plans, and the planning checkpoint before launching subagent-driven
  development, starting the planning stage again from the committed plan with
  any correction to it. When a stage stops on a question, it puts the question
  to the caller and starts the stage again with the question and its answer.
