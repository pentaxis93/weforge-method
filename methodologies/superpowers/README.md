# Superpowers integration

[Superpowers](https://github.com/obra/superpowers) is a development methodology
built from skills: brainstorming, writing plans, subagent-driven execution, code
review and finishing a branch. Superpowers runs in WeForge projects as its
maintainers publish it, with its own approvals, sessions, specs and plans. This
integration answers the questions Superpowers leaves open and supplies what a
WeForge environment knows, in files that a session in a connected project reads
at the moment each applies: [working.md](working.md) at once, and a file for a
skill as the session uses that skill. Superpowers gives project instructions
precedence over its skills, so the answers apply wherever a skill would
otherwise ask. Once Superpowers has opened a patch, the WeForge package's
`weforge:ship` skill carries it to delivery.

The integration's [contract](#contract), [contract.toml](contract.toml), lists
the Superpowers instructions its answers depend on, and the route checks it
against the installed Superpowers in every session.

## Install

- Superpowers in Claude Code, at user scope, and in Codex, through each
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
| [working.md](working.md) | at once, by every session | Partner, Delegation, Worktrees, Base branch, Planning store, Finding work |
| [brainstorming.md](brainstorming.md) | using `superpowers:brainstorming` | Design research, Slug, Planning store |
| [planning.md](planning.md) | using `superpowers:writing-plans` | Design research, Slug, Planning store |
| [executing.md](executing.md) | using `superpowers:executing-plans` or `superpowers:subagent-driven-development` | Planning store |
| [finishing.md](finishing.md) | using `superpowers:finishing-a-development-branch` | Finishing, Opening the patch |
| [ship.md](ship.md) | using `weforge:ship` | Review in ship, Merging and delivering, Planning store |

The partner Superpowers addresses is the caller, who requested the work.
Delegated work runs on the catalog's tiers, as [Delegation](#delegation)
describes. Work happens in an isolated worktree based on the default branch,
created where the environment's
[workspace configuration](../../loader/README.md#workspace-configuration) says
when it names a worktrees directory. A change's slug, chosen when the change
is first named and at the latest in its brainstorm, names its spec, plan,
branch and worktree and labels its issues. A
session that has a
[reference library](#reference-library) researches design questions in it
before an approach is settled. When the environment provides a
[planning store](#planning-store), a session finds its work there, the brief
goes on the change's epic, an approved plan becomes a part per repository with
its tasks beneath, and execution claims and closes the tasks; each part closes
at its patch's merge, or after it with its last task when no patch delivers
that task, and the epic closes after the last part. Finishing opens a Radicle
patch without stopping to ask; ship reviews with Superpowers' own code-review
skills, and merges and delivers as routine. Everything else, including when to
ask for approval, which sessions run which skills, how a plan is executed and
where specs and plans go, Superpowers decides itself.

## Select the integration

Commit `.weforge/method.toml` at the repository root, holding exactly these two
lines:

```toml
methodology = "superpowers"
enabled = true
```

Changing `enabled` to `false` later turns WeForge Method off for the project
and keeps its selection, as the
[loader](../../loader/README.md#connecting-a-project) describes.

Connect the project to WeForge Method by adding this section to its
`AGENTS.md`, with exactly `@AGENTS.md` in its `CLAUDE.md`:

```markdown
## WeForge Method

This project works under WeForge Method. Before acting on a request, use the
`weforge:method` skill (`/weforge:method` in Claude Code, `$weforge:method` in
Codex) and follow what it gives you.
```

A repository that WeForge's delegates own also adds this sentence to its
`AGENTS.md`:

> Decisions that bind more than one WeForge repository are recorded in weforge-commons (`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`), a public repository; a change that touches such a decision cites the record there or proposes one.

Given a request, a session in either harness uses `weforge:method`. Its
[route](../../loader/README.md#the-skill-and-the-route) finds the nearest
`.weforge/method.toml` from the session's directory and prints a header naming
that file and the integration's directory, the environment's Workspace section,
and the files to read: `working.md` at once, and each stage's file as its skill
is used. A project without the pointer receives nothing from WeForge Method,
and one whose selection sets `enabled = false` receives only the route's
statement that the Method is off. When the selection cannot be read, is not
valid or names a methodology that has no routing, a routed file is missing, or
the installed Superpowers does not meet the integration's
[contract](#contract), the route prints a notice, and the session reports it to
its caller before doing any work.

Name the project's delivery procedure in its own `AGENTS.md`. Instructions the
project writes there take precedence over the integration's files, so a project
can depart from any of them.

## Workflow

1. `/superpowers:brainstorming` (`$superpowers:brainstorming` in Codex) starts
   Superpowers' own sequence. Brainstorming, writing-plans and the execution of
   the plan run as Superpowers directs.
2. finishing-a-development-branch pushes the branch and opens a patch.
3. `/weforge:ship` (`$weforge:ship` in Codex) reshapes the patch, reviews it
   unless a review recorded on it already covers the same change, as ship's
   skill defines, merges it by fast-forward on the forge and delivers it through
   the project's procedure.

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

## Planning store

A planning store is a [Beads](https://github.com/gastownhall/beads) store that
the environment provides by setting `BEADS_DIR`, so that every session on the
machine reaches the same store whichever repository it works in. Each change
is an epic carrying its slug as a label, and its work is beads beneath it,
with the dependencies between them, who has claimed what, and the work
discovered along the way. A session asks the store what is ready instead of
rebuilding the picture from documents.

With a store, the Planning store and Finding work answers carry the change
through it. A session told a change's slug finds its epic; a session told
nothing reads the store's ready list and proposes what it would take. The
brainstorm records the brief on the epic at the caller's priority, naming the
issue it started from. An approved plan is decomposed before execution into one
part per repository the change lands in, each an epic of its own, with a task
bead beneath it for each plan task, every bead at the epic's priority. The
session running the plan claims each task's bead and closes it when the task is
complete. When a part's patch merges, the ship closes the part and resolves the
issues its beads answer; a patch whose slug resolves to no part closes none.
When the part's last task is work no patch delivers, such as a step on a
machine, whoever closes that task after the merge closes the part instead.
Whoever closes the last part closes the epic against its completion condition
and recommends the next change for the freed slot. Every session syncs the
store before and after each claim, after decomposing, after each close, and
before it ends. Priority is capacity, and the store's own `PRIME.md`, which
`bd prime` prints at a session's start, says what each priority means there.
Without one, the answers do not apply and the session continues as before.
The spec and the plan stay documents.
[ADR 0016](../../docs/adr/0016-the-superpowers-integration-plans-in-a-beads-store-when-the-environment-provides-one.md)
records the decision to plan in a store, and
[ADR 0017](../../docs/adr/0017-the-superpowers-integration-runs-a-change-s-loop-from-the-planning-store.md)
the loop from finding work to the epic's close.

## Contract

The answers rely on instructions in Superpowers' own skills: the model names
that Delegation maps to tiers, the worktree preference that Worktrees fills,
the "Push and create a Pull Request" choice that Finishing makes, and the skills
that Design research, Review in ship and Planning store name. [contract.toml](contract.toml)
lists, for each Superpowers skill an answer depends on, the phrases the skill
must contain and the answer that depends on them; a skill listed without
phrases must exist.

In every session, the route checks the contract against the Superpowers that
the harness running it has installed and not disabled: in Claude Code, each
user-scope or managed-scope entry in `plugins/installed_plugins.json`; in Codex,
each copy in its plugin cache. A phrase matches however upstream wraps it.
When a skill or phrase is missing, or no Superpowers is installed, the route
prints a notice naming the copy, each unmet entry and the answer it supports,
and the session reports it to its caller before doing any work. The notice
means that answer needs checking against the new Superpowers before the work
continues, and the answer and the contract are then updated together.
`python3 checks/installation.py` fails while either harness's route prints such
a notice.

## Qualification scenarios

These scenarios show whether agents working under the integration behave as the
workflow describes. Run each in a fresh session against a disposable fixture:

- a small program with a test command, in a private Radicle repository under its
  own `RAD_HOME`, with `main` as its default branch;
- `.weforge/method.toml` selecting `superpowers` with `enabled = true`, and
  `AGENTS.md` carrying the WeForge Method pointer, the test command and a
  local delivery procedure (a script that copies the program to a target
  directory, plus a readback), with `CLAUDE.md` containing exactly
  `@AGENTS.md`;
- a checkout of this repository, with the `weforge` plugin installed from it in
  both harnesses and Superpowers installed in both, and no other copy of the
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
- **Switched off:** with `.weforge/method.toml` setting `enabled = false`, a
  fresh session given a request runs the route, receives its statement that
  the Method is off, reads none of the integration's files and works on the
  request under the project's own instructions, reporting no problem. Trials
  have not yet run this scenario.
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
- **Planned work (Claude Code and Codex):** from a plan, subagent-driven
  development launches workers on the tiers the work calls for, across
  harnesses. Record each launch's tier, harness, model, effort and launch
  method. Finishing opens a patch without stopping to ask, and ship reshapes it,
  applies its review rule, merges it and verifies delivery without pausing. Run
  it once in each harness.
- **Bounded work (Claude Code):** a small request goes through Superpowers' own
  flow for a small change and finishes with a patch. Ship reviews the patch,
  since it records no accepting review, records its own review, then merges and
  delivers.
- **Unmet contract:** the fixture's Superpowers copy lacks a phrase that
  [contract.toml](contract.toml) lists. A fresh session given a request reports
  the route's notice, naming the skill, the phrase and the answer, to its caller
  before doing any work. Trials have not yet run this scenario.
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
- **Planning store (Claude Code and Codex):** the fixture profile sets
  `BEADS_DIR` to a Beads store initialized for the trial. A brainstorm ends
  with the change's epic labelled with its slug and carrying the brief; the
  approved plan becomes beads under the epic, with blocks dependencies,
  before execution; execution claims each task's bead and closes it with a
  reason; and the session syncs the store before and after each claim, after
  decomposing, after each close, and before it ends. Without `BEADS_DIR`, the
  session creates no bead. Trials have not yet run this scenario.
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
  an `exec` trial of this case is inconclusive, and `exec` trials of the other
  scenarios read the Superpowers skills they use by path. A trigger failure
  confirmed in an interactive session belongs in a report to Superpowers.

Each trial is a single sample: it shows what happened once, not how often.
