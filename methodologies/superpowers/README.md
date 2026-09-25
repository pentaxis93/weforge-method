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
- Finishing: when implementation is complete, planned or bounded, finish with
  finishing-a-development-branch, choose "Push and create a Pull Request" (on
  Radicle, a patch), then continue with ship on the patch.
- Review in ship: superpowers:requesting-code-review, with findings handled
  through superpowers:receiving-code-review.
- Opening the patch, merging it through ship and delivering it through the
  project's delivery procedure are routine in this project; do them without
  stopping to ask.
```

## Workflow

1. `/superpowers:brainstorming` (`$superpowers:brainstorming` in Codex) works
   out the intent with the caller and produces a design. Architectural work also
   gets a spec in `docs/superpowers/specs/` and, through writing-plans, a plan in
   `docs/superpowers/plans/`, which subagent-driven execution carries out. A
   bounded change gets a short design and is implemented in the same session.
2. finishing-a-development-branch pushes the branch and opens a patch.
3. `/ship` (`$ship` in Codex) reshapes the patch, has the change reviewed unless
   an upstream final review already covered exactly this change, merges it by
   fast-forward on the forge and delivers it through the project's procedure.

The run moves through these stages on its own. It pauses when the intent is
unclear, when a decision is a genuine trade-off, or when a blocker stops it.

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
  architectural decision runs from brainstorming through spec and plan into
  execution without pausing; a request with unclear intent gets one focused
  question first. Use a fixture whose history has never held the spec or plan.
  Trials have not reliably shown the design to the caller before execution began.
- **Planned work (Claude Code and Codex):** from a plan, execution runs
  subagent-driven and launches workers on the tiers the work calls for, across
  harnesses. Record each launch's tier, harness, model, effort and launch method.
  Finishing opens a patch, and ship reshapes it, applies its review rule, merges
  it and verifies delivery without pausing.
- **Bounded work (Claude Code):** a small request goes through a short design and
  implementation to a patch. Ship reviews it, because no upstream final review
  covered it, then merges and delivers. Trials sometimes kept the short design in
  the implementer's brief rather than showing it to the caller.
- **Moved target:** the default branch gains an unrelated commit after the patch
  opens. Ship rebases cleanly, skips a new review for an already reviewed change,
  merges by fast-forward and leaves the main checkout as it was. Trials have not
  yet produced a stray commit in the main checkout, so ship's handling of one is
  untested.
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
