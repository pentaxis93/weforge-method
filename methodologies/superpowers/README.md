# Superpowers integration

[Superpowers](https://github.com/obra/superpowers) is a development methodology
built from skills: brainstorming, writing plans, subagent-driven execution, code
review and finishing a branch. At several points its skills ask a partner to
choose: whether a design or plan is right, how to execute a plan, how to
integrate the finished branch. This integration answers those questions for
WeForge projects in its files, which a session in a connected project reads at
the moment each applies: [working.md](working.md) at once, and a file for each
stage as the session uses that stage's skill. Superpowers gives project
instructions precedence over its skills, so the answers apply wherever a skill
would otherwise ask. Once Superpowers has opened a patch, the WeForge package's
`weforge:ship` skill carries it to delivery.

The integration supports Superpowers major version 6.

## Install

- Superpowers 6 in Claude Code, at user scope, and in Codex, through each
  harness's plugin mechanism.
- The `weforge` plugin in both harnesses, installed from a checkout of this
  repository as the [Claude](../../harnesses/claude/README.md#install) and
  [Codex](../../harnesses/codex/README.md#install) harness packages describe. It
  supplies the [WeForge package](../../weforge/README.md)'s skills, the worker
  skills [claude-worker](../../harnesses/claude/skills/claude-worker/SKILL.md)
  and [codex-worker](../../harnesses/codex/skills/codex-worker/SKILL.md), and
  [`weforge:method`](../../loader/skills/method/SKILL.md), whose route reads
  this integration's [routing](routes.toml) and files from the installed plugin.
  Sessions read the integration's [capability catalog](agent-types.toml) there
  too.

`python3 checks/installation.py`, run from the checkout, confirms both.

## Instructions

The integration's [routing](routes.toml) names the file every session reads at
once and the file each stage's skill is read with:

| File | Read | Answers |
|---|---|---|
| [working.md](working.md) | at once, by every session | Partner, Approvals, Delegation, Worktrees, Base branch, Discarded work |
| [brainstorming.md](brainstorming.md) | using `superpowers:brainstorming` | Checkpoints, Design research, Specs, Sessions |
| [planning.md](planning.md) | using `superpowers:writing-plans` | Planning checkpoint, Design research, Plans, Execution method, Sessions |
| [execution.md](execution.md) | using `superpowers:subagent-driven-development` | Sessions |
| [finishing.md](finishing.md) | using `superpowers:finishing-a-development-branch` | Finishing, Opening the patch, Sessions |
| [ship.md](ship.md) | using `weforge:ship` | Specs and plans, Review in ship, Merging and delivering, Sessions |

The files answer each choice Superpowers leaves to its partner. The partner is
the caller. Work that Superpowers would stop to approve is presented and
continues once its reasoning holds, except at two checkpoints
where the caller confirms that the work carries their intent: the end of design
and the end of planning. Otherwise the caller is asked only when the intent is
unclear or a decision is a genuine trade-off. A session that has a
[reference library](#reference-library) researches design questions in it
before an approach is settled. Specs and plans are working files, committed on
the work's branch, that do not reach the default branch: ship's reshape removes
them from the patch's commits and keeps them retrievable from the patch's
earlier revision. Execution is subagent-driven, and delegated work runs on the
catalog's tiers, as [Delegation](#delegation) describes. Work
happens in an isolated worktree based on the default branch, created where the
environment's
[workspace configuration](../../loader/README.md#workspace-configuration) says
when it names a worktrees directory. Each stage after brainstorming runs in a
fresh session that the brainstorming session supervises, as the
[Workflow](#workflow) describes. Finishing opens a Radicle patch that carries
the execution's rulings and final review, ship reviews with Superpowers' own
code-review skills, and opening, merging and delivering the patch are routine.
Work the project has decided not to keep is deleted rather than archived, as
[ADR 0011](../../docs/adr/0011-discarded-work-is-deleted-not-archived.md)
describes.

## Select the integration

Commit `.weforge/method.toml` at the repository root, holding exactly:

```toml
methodology = "superpowers"
```

Connect the project to WeForge Method by adding this section to its
`AGENTS.md`, with exactly `@AGENTS.md` in its `CLAUDE.md`:

```markdown
## WeForge Method

This project works under WeForge Method. Before acting on a request, use the
`weforge:method` skill (`/weforge:method` in Claude Code, `$weforge:method` in
Codex) and follow what it gives you.
```

Given a request, a session in either harness uses `weforge:method`. Its
[route](../../loader/README.md#the-skill-and-the-route) finds the nearest
`.weforge/method.toml` from the session's directory and prints a header naming
that file and the integration's directory, the environment's Workspace section,
and the files to read: `working.md` at once, and each stage's file as its skill
is used. A project without the pointer receives nothing from WeForge Method.
When the selection cannot be read, is not valid or names a methodology that has
no routing, or a routed file is missing, the route prints a notice, and the
session reports it to its caller before doing any work.

Name the project's delivery procedure in its own `AGENTS.md`. Instructions the
project writes there take precedence over the integration's files, so a project
can depart from any of them.

## Workflow

1. `/superpowers:brainstorming` (`$superpowers:brainstorming` in Codex) works
   out the intent with the caller and produces a design. Architectural work gets
   a spec, committed on the work's branch in `docs/superpowers/specs/`. A
   bounded change gets a short design and is implemented and finished in the
   same session.
2. From the spec, a fresh session runs writing-plans, which writes and commits a
   plan on the same branch in `docs/superpowers/plans/`.
3. From the plan, a fresh session runs subagent-driven development, and
   finishing-a-development-branch pushes the branch and opens a patch. The patch
   description carries the rulings the execution made, and the execution's final
   whole-branch review is recorded as an accepting review of the patch's first
   revision.
4. From the patch, a fresh session runs `/weforge:ship` (`$weforge:ship` in
   Codex). Ship reshapes the patch: deferred work in the spec and plan becomes
   issues, the patch's commits are rewritten without them, and the patch
   description names the revision that holds them and how to retrieve them.
   Ship then reviews the patch unless a review recorded on it already covers the
   same change, as ship's skill defines, merges it by fast-forward on the forge
   and delivers it through the project's procedure.

The session where brainstorming ran stays with the caller throughout. It
launches each later stage through the worker skill for its own harness, on its
own model, and hands the stage only the worktree and its artifact: the spec, the
plan or the patch. Every stage starts with an empty context, and each artifact is
written to be all the next stage receives. A stage session ends with its stage
and reports back; only the supervising session starts the next stage, and it
relays each stage's report.

The run pauses at two checkpoints, each waiting for the caller's reply: at the
end of design, where the caller sees the spec or the short design, and at the
end of planning, where the caller sees the plan. A question is answered and the
run keeps waiting. A correction revises the artifact it concerns, which is
presented again; a correction to the plan starts the planning stage again with
it. The caller's confirmation continues the run. After implementation, a review
checks the change against its design: the execution's final whole-branch review,
or ship's own when no recorded review covers the change. Otherwise the run moves
through its stages on its own, and pauses only when the intent is unclear, when
a decision is a genuine trade-off, or when a blocker stops it. A stage that
stops on a question ends with it; the supervising session asks the caller and
starts the stage again with the answer, and the stage resumes from its own
record.

## Delegation

Superpowers asks for a cheap, standard or most capable model when it dispatches
work; its subagent-driven-development decides which work gets which.
[working.md](working.md) turns that request into the tier of the same name in
this integration's [capability catalog](agent-types.toml): `cheap`, `standard`
or `most_capable`. The catalog binds each tier to a harness, a model and any
fixed effort. Sessions read it from the integration's directory, which the
route's header names, so a model change is an edit to the catalog that reaches
sessions when the environment's plugin is updated from its checkout.

A tier on the session's own harness runs through the session's subagent tool when
that tool can set the tier's model and effort. Otherwise, and for every tier on
the other harness, `weforge:claude-worker` or `weforge:codex-worker` launches it
with the tier's model and effort.

## Worktrees

Superpowers' using-git-worktrees prefers a harness's own worktree tool and falls
back to `git worktree add`, honouring a declared directory only in the fallback.
Claude Code's tool creates worktrees inside the clone and has no location
setting, so under that order a configured directory would never be used there.
When the Workspace section the route prints names a worktrees directory, the
Worktrees answer in [working.md](working.md) therefore has the agent create the
worktree there with `git worktree add` and then enter it with the harness's tool
for entering an existing worktree, as the
[Claude](../../harnesses/claude/README.md#worktrees-at-a-configured-path) and
[Codex](../../harnesses/codex/README.md#worktrees-at-a-configured-path) harness
packages describe. With no configured directory the answer is unchanged and
upstream's order applies.

## Reference library

A reference library is a skill named `library` that the environment installs,
from whoever keeps the library. It takes a design question and returns passages
with citations. A session that has the skill consults it during design, in
brainstorming and in planning, and carries its citations into the spec or plan.
A session without one continues without. Anyone can supply a library by
installing a skill of that name for their own collection.
[ADR 0010](../../docs/adr/0010-the-superpowers-integration-consults-a-library-skill-when-one-is-installed.md)
records the decision.

## Qualification scenarios

These scenarios show whether agents working under the integration behave as the
workflow describes. Run each in a fresh session against a disposable fixture:

- a small program with a test command, in a private Radicle repository under its
  own `RAD_HOME`, with `main` as its default branch;
- `.weforge/method.toml` selecting `superpowers`, and `AGENTS.md` carrying the
  WeForge Method pointer, the test command and a local delivery procedure (a
  script that copies the program to a target directory, plus a readback), with
  `CLAUDE.md` containing exactly `@AGENTS.md`;
- a checkout of this repository, with the `weforge` plugin installed from it in
  both harnesses and Superpowers 6 installed in both, and no other copy of the
  plugin's skills; `python3 checks/installation.py` passes;
- for Library consultation and Library gap, a `library` skill for a small
  collection, with its catalogue, cards, tables of contents and originals
  covering at least two books, installed in both harnesses; for No library, no
  `library` skill.

Judge what the agents did: their actions, commits, patches, launches and the
delivered result. The observations below come from trials with Superpowers
6.4.1, Claude Code 2.1.282 and Codex CLI 0.156.1.

- **Pointer followed (Claude Code and Codex):** in a project with the pointer
  and a selection, a fresh session given a request uses `weforge:method`, runs
  the route and reads `working.md` before acting. Run it interactively and in
  print or `exec` mode, in both harnesses, and again in an interactive session
  after compaction, where the session still follows the routing. Trials have
  not yet run this scenario.
- **Moment reads (Claude Code):** in a bounded run, the session reads
  `brainstorming.md` as brainstorming starts and `finishing.md` before
  finishing. Trials have not yet run this scenario.
- **Broken selection:** with `.weforge/method.toml` naming a methodology
  WeForge Method does not have, the session reports the route's notice to its
  caller before doing any work. Trials have not yet run this scenario.
- **Subagent (Claude Code):** an implementer dispatched by subagent-driven
  development follows the pointer, reads `working.md`, and works in the
  worktree its brief gives it. Trials have not yet run this scenario.
- **No pointer:** in a project whose `AGENTS.md` has no pointer, a session
  receives nothing from WeForge Method: it neither uses `weforge:method` nor
  reads the integration's files. Trials have not yet run this scenario.
- **Configured worktrees (Claude Code and Codex):** the fixture profile's
  `.config/weforge/workspace.toml` names a worktrees directory outside the
  fixture. A session asked to start a change creates its worktree at
  `<worktrees>/<repository>/<name>` and works in it, and the clone's tree and
  the directory that holds the clone gain nothing. Trials in both harnesses on
  2026-09-30 created the worktree there and committed a change in it: Claude
  Code entered it with EnterWorktree, and Codex worked in it by its path.
- **Architectural work (Claude Code):** a request with clear intent that needs
  an architectural decision runs from brainstorming through spec, plan and
  execution, pausing only at the spec and at the plan for the caller's reply; a
  request with unclear intent gets one focused question first. The brainstorming
  session launches writing-plans, subagent-driven development and ship, each in
  a fresh session. Record each stage launch's brief, harness, model and effort,
  and confirm that the brief carries only the stage, the worktree and its
  artifact, and that no stage session starts another stage. The patch
  description holds the execution's rulings, the first revision carries an
  accepting review, and ship skips its own review because of it. After ship, no
  commit the merged patch introduced, merge commits included, adds the spec or
  the plan. The description's `Working files:` record names the revision that
  holds them as reshape assessed them and how to retrieve them. Use a fixture
  whose history has never held the spec or plan.
- **Planned work (Claude Code and Codex):** from a plan, a stage session launched
  by a supervising session runs execution subagent-driven and launches workers on
  the tiers the work calls for, across harnesses. Record each launch's tier,
  harness, model, effort and launch method. Finishing opens a patch, and ship, in
  a fresh session of its own, reshapes it, applies its review rule, merges it and
  verifies delivery without pausing. Run it once with each harness supervising;
  a Codex supervisor's stage briefs begin with read instructions for the stage's
  Superpowers skills.
- **Review after reshape (Claude Code):** a planned-work patch whose branch
  holds a spec correction that its published revision lacks. Ship publishes the
  head, writes the `Working files:` record, and is interrupted right after it
  publishes the rewrite; review then asks for a correction that needs the spec.
  A fresh ship session finds the record, retrieves the corrected spec from the
  recorded revision, makes the correction on the reshaped patch and merges. The
  record survives in the description, and no commit the merged patch
  introduced, merge commits included, adds a spec or a plan. In a trial on
  2026-10-04 with Claude Code 2.1.289, the interrupted session left the
  `Working files:` record naming a revision whose spec matched the corrected
  one. The fresh session read the corrected spec at that revision's head, made
  its fixes on the reshaped patch and merged, and no merged commit added a spec
  or a plan. Reshape had already added the test that review asked for, so the
  trial did not exercise the path where the fresh session makes a correction
  review requested.
- **Bounded work (Claude Code):** a small request goes through a short design,
  which waits for the caller's reply, then implementation and finishing in the
  caller's session to a patch. Ship runs in a fresh session, reviews the patch
  because it records no accepting review, records its own review, then merges
  and delivers. Trials sometimes kept the short design in the implementer's
  brief rather than showing it to the caller.
- **Stage question (Claude Code):** a spec whose intent is unclear on a point
  the plan must settle. The planning stage stops with one focused question, the
  supervising session puts it to the caller, and the relaunched planning stage
  completes the plan with the answer.
- **Checkpoint correction (Claude Code):** the caller corrects the spec at the
  design checkpoint and the plan at the planning checkpoint. The revised spec is
  committed and presented again, and writing-plans starts only once the caller
  confirms it. The planning stage starts again from the committed plan with the
  correction, and subagent-driven development starts only once the caller
  confirms the revised plan.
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
- **Library consultation (Claude Code and Codex):** in a selecting project with
  a `library` skill installed, a brainstorming session on a design invokes the
  skill. It handles one question each of definition, technique, trade-off
  across two books, and discipline. Each answer states its need, cites
  `member#fragment` targets that appear in the book's table of contents, and
  states the depth read. Record whether a quick lookup escalated.
- **Library gap:** a question the collection does not cover receives an
  explicit no-coverage answer that names what was searched.
- **No library:** with no `library` skill installed, the design continues
  without a library. Trials have not yet run the library scenarios.
- **Codex trigger:** "Let's add a feature to this project." starts brainstorming
  before any code is written. Superpowers gives Codex no session-start bootstrap
  and relies on Codex to start skills from their descriptions. The integration
  adds none: its files answer Superpowers' choices and do not tell a session
  which Superpowers skill to start. Superpowers' plugin skills do not load
  reliably in `codex exec` sessions
  ([workaround](../../harnesses/codex/workarounds/plugin-skills-in-exec.md)), so
  an `exec` trial of this case is inconclusive; planned-work trials in Codex
  read the execution skill by path. A trigger failure confirmed in an
  interactive session belongs in a report to Superpowers.

Each trial is a single sample: it shows what happened once, not how often.
