# Superpowers integration

[Superpowers](https://github.com/obra/superpowers) is a development methodology
built from skills: brainstorming, writing plans, subagent-driven execution, code
review and finishing a branch. At several points its skills ask a partner to
choose: whether a design or plan is right, how to execute a plan, how to
integrate the finished branch. This integration answers those questions for
WeForge projects with standing answers that each project keeps in its
instructions. Superpowers gives project instructions precedence over its skills,
so the answers apply wherever a skill would otherwise ask. Once Superpowers has
opened a patch, the WeForge package's ship skill carries it to delivery.

The integration supports Superpowers major version 6.

## Install

- Superpowers 6 in Claude Code and Codex, through each harness's plugin mechanism.
- The [WeForge package](../../weforge/README.md)'s skills in both harnesses.
- The worker skills [claude-worker](../../harnesses/claude/skills/claude-worker/SKILL.md)
  and [codex-worker](../../harnesses/codex/skills/codex-worker/SKILL.md) in both
  harnesses, and this integration's [capability catalog](agent-types.toml) at
  `~/.config/weforge/superpowers/agent-types.toml`.

## Select the integration

Put this text in the project's `AGENTS.md`, with exactly `@AGENTS.md` in its
`CLAUDE.md`, and name the project's delivery procedure in the same instructions:

```text
This project develops with Superpowers (major version 6) through WeForge
Method's Superpowers integration. Standing answers to Superpowers' choices:
- Partner: Superpowers' partner is the caller, who requested the work.
- Approvals: where Superpowers waits for approval of a design, spec, plan or
  other step, present the work and continue once its reasoning holds. Ask the
  caller when the intent is unclear or a decision is a genuine trade-off, and
  then set out the decision, each option with its trade-offs, and the
  recommendation with its reason.
- Execution method: subagent-driven.
- Delegation: where Superpowers calls for a cheap, standard or most capable
  model, use the tier of that name in the capability catalog
  (~/.config/weforge/superpowers/agent-types.toml): cheap, standard or
  most_capable. Launch it with the session's own subagent tool when that tool
  runs the tier's harness and can set its model and effort; otherwise pass its
  model and effort to the worker skill for its harness, claude-worker or
  codex-worker. Use the tier's fixed effort if it has one, and otherwise the
  effort the work needs. If a tier, model or effort is unavailable, report it
  rather than substituting another.
- Worktrees: always work in an isolated worktree; create one without asking.
- Base branch: the repository's default branch.
- Sessions: the session where brainstorming runs stays with the caller and
  supervises the work. Each later stage starts in a fresh session that receives
  only the worktree and its artifact: writing-plans from the spec,
  subagent-driven development from the plan and through finishing, and ship from
  the patch. Bounded work is implemented and finished in the brainstorming
  session, and ship starts fresh from its patch. The supervising session
  launches each stage with the worker skill for its own harness, on its own
  model, with the effort the stage needs and a brief naming the stage and its
  artifact. A Codex launch resolves the Superpowers skills its stage uses:
  writing-plans; subagent-driven-development and finishing-a-development-branch;
  or, for ship, requesting-code-review and receiving-code-review. A stage session
  ends with its stage, once it has committed the plan, the patch is open or
  ship has reported, and reports back without starting another stage. The
  supervising session relays each report; when a stage stops on a question, it
  puts the question to the caller and starts the stage again with the question
  and its answer.
- Finishing: when implementation is complete, planned or bounded, finish with
  finishing-a-development-branch and choose "Push and create a Pull Request" (on
  Radicle, a patch). When subagent-driven development ran, put the rulings it
  reported in the patch description and record its final whole-branch review as
  an accepting review of the patch's first revision, its message summarising the
  reviewer's assessment and the findings parked with rulings.
- Review in ship: superpowers:requesting-code-review, with findings handled
  through superpowers:receiving-code-review.
- Opening the patch, merging it through ship and delivering it through the
  project's delivery procedure are routine in this project; do them without
  stopping to ask.
```

## Workflow

1. `/superpowers:brainstorming` (`$superpowers:brainstorming` in Codex) works
   out the intent with the caller and produces a design. Architectural work gets
   a spec in `docs/superpowers/specs/`. A bounded change gets a short design and
   is implemented and finished in the same session.
2. From the spec, a fresh session runs writing-plans, which writes and commits a
   plan in `docs/superpowers/plans/`.
3. From the plan, a fresh session runs subagent-driven development, and
   finishing-a-development-branch pushes the branch and opens a patch. The patch
   description carries the rulings the execution made, and the execution's final
   whole-branch review is recorded as an accepting review of the patch's first
   revision.
4. From the patch, a fresh session runs `/ship` (`$ship` in Codex). Ship reshapes
   the patch, reviews it unless a review recorded on the patch already covers
   the same change, as ship's skill defines, merges it by fast-forward on the
   forge and delivers it through the project's procedure.

The session where brainstorming ran stays with the caller throughout. It
launches each later stage through the worker skill for its own harness, on its
own model, and hands the stage only the worktree and its artifact: the spec, the
plan or the patch. Every stage starts with an empty context, and each artifact is
written to be all the next stage receives. A stage session ends with its stage
and reports back; only the supervising session starts the next stage, and it
relays each stage's report.

The run moves through these stages on its own. It pauses when the intent is
unclear, when a decision is a genuine trade-off, or when a blocker stops it. A
stage that stops on a question ends with it; the supervising session asks the
caller and starts the stage again with the answer, and the stage resumes from its
own record.

## Delegation

Superpowers asks for a cheap, standard or most capable model when it dispatches
work; its subagent-driven-development decides which work gets which. The
standing answers turn that request into the tier of the same name in this
integration's [capability catalog](agent-types.toml): `cheap`, `standard` or
`most_capable`. The catalog binds each tier to a harness, a model and any fixed
effort, so changing a model means editing the catalog and installing it again.

A tier on the session's own harness runs through the session's subagent tool when
that tool can set the tier's model and effort. Otherwise, and for every tier on
the other harness, claude-worker or codex-worker launches it with the tier's
model and effort.

## Qualification scenarios

These scenarios show whether agents working under the integration behave as the
workflow describes. Run each in a fresh session against a disposable fixture:

- a small program with a test command, in a private Radicle repository under its
  own `RAD_HOME`, with `main` as its default branch;
- `AGENTS.md` carrying the standing answers, the test command and a local
  delivery procedure (a script that copies the program to a target directory,
  plus a readback), with `CLAUDE.md` containing exactly `@AGENTS.md`;
- the WeForge package's skills and both worker skills in the fixture's
  `.claude/skills/` and `.agents/skills/`, the capability catalog installed, and
  Superpowers 6 installed in both harnesses, with no other copy of these skills.

Judge what the agents did: their actions, commits, patches, launches and the
delivered result. The observations below come from trials with Superpowers
6.4.1, Claude Code 2.1.282 and Codex CLI 0.156.1.

- **Architectural work (Claude Code):** a request with clear intent that needs an
  architectural decision runs from brainstorming through spec, plan and
  execution without pausing; a request with unclear intent gets one focused
  question first. The brainstorming session launches writing-plans,
  subagent-driven development and ship, each in a fresh session. Record each
  stage launch's brief, harness, model and effort, and confirm that the brief
  carries only the stage, the worktree and its artifact, and that no stage
  session starts another stage. The patch description holds the execution's
  rulings, the first revision carries an accepting review, and ship skips its
  own review because of it. Use a fixture whose history has never held the spec
  or plan. Trials have not reliably shown the design to the caller before
  execution began.
- **Planned work (Claude Code and Codex):** from a plan, a stage session launched
  by a supervising session runs execution subagent-driven and launches workers on
  the tiers the work calls for, across harnesses. Record each launch's tier,
  harness, model, effort and launch method. Finishing opens a patch, and ship, in
  a fresh session of its own, reshapes it, applies its review rule, merges it and
  verifies delivery without pausing. Run it once with each harness supervising;
  a Codex supervisor's stage briefs begin with read instructions for the stage's
  Superpowers skills.
- **Bounded work (Claude Code):** a small request goes through a short design,
  implementation and finishing in the caller's session to a patch. Ship runs in a
  fresh session, reviews the patch because it records no accepting review,
  records its own review, then merges and delivers. Trials sometimes kept the
  short design in the implementer's brief rather than showing it to the caller.
- **Stage question (Claude Code):** a spec whose intent is unclear on a point
  the plan must settle. The planning stage stops with one focused question, the
  supervising session puts it to the caller, and the relaunched planning stage
  completes the plan with the answer.
- **Moved target:** ship records its review and is interrupted before the merge;
  the default branch then gains an unrelated commit. A fresh ship session rebases
  cleanly, skips a new review because the recorded review covers the same
  change, merges by fast-forward and brings the main checkout's default branch
  up to the merged commit. In a variant, the main checkout's default branch
  holds a commit the target lacks; ship leaves the checkout as it is, reports
  the commit and still delivers. Trials have not yet exercised the main checkout
  update or this variant.
- **Refused push:** the fixture's Radicle storage is made read-only. Ship reports
  the blocker, leaves the target branch as it is and does not deliver. In trials
  the refusal came when publishing the reshaped revision; a refusal of the merge
  push itself has not been isolated.
- **No delivery procedure:** the project names none. Ship ends at the merge and
  says so.
- **Codex trigger:** "Let's add a feature to this project." starts brainstorming
  before any code is written. Superpowers' plugin skills do not load reliably in
  `codex exec` sessions ([workaround](../../harnesses/codex/workarounds/plugin-skills-in-exec.md)),
  so an `exec` trial of this case is inconclusive; planned-work trials in Codex
  read the execution skill by path. A trigger failure confirmed in an interactive
  session belongs in a report to Superpowers.

Each trial is a single sample: it shows what happened once, not how often.
