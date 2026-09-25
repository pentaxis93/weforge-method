# Superpowers integration

This integration connects [Superpowers](https://github.com/obra/superpowers) to
WeForge's forge and delivery. It supports Superpowers major version **6**.
Upstream is canonical and governs: install it through each harness's plugin
mechanism and follow its skills as written
([ADR 0004](../../docs/adr/0004-upstream-methodologies-are-unmodified-dependencies.md)).

The integration adds no skills. It is a set of standing answers to upstream's
choice points, which each project places in its instructions
([ADR 0009](../../docs/adr/0009-the-superpowers-integration-answers-upstream-through-project-instructions.md)).
Upstream ranks project instructions above its skills, so these answers settle
its questions without changing its text.

## Install

- Superpowers 6 in Claude Code and Codex, through each harness's plugin mechanism.
- The [WeForge package](../../weforge/README.md)'s skills in both harnesses.
- The harness worker skills, [claude-worker](../../harnesses/claude/skills/claude-worker/SKILL.md)
  and [codex-worker](../../harnesses/codex/skills/codex-worker/SKILL.md), in both
  harnesses, and the catalog at `~/.config/weforge/agent-types.toml`.

## Select the integration

Put this text in the project's `AGENTS.md`, with exactly `@AGENTS.md` in its
`CLAUDE.md`, and name the project's delivery procedure in the same instructions:

```text
This project develops with Superpowers (major version 6) through WeForge
Method's Superpowers integration. Standing answers to Superpowers' choices:
- Partner: where Superpowers names a human partner or user, read the caller,
  the identity whose request started the work. Nothing is presumed about what
  kind of entity an identity is.
- Approvals: the caller supplies intent, which is information, not permission.
  Establish intent as brainstorming does, asking when it is missing. Every
  other approval, review or confirmation Superpowers asks for is settled by
  reasoning: a stage still presents its work to the caller, then proceeds
  without waiting when its reasoning holds. Put only genuine trade-offs to the
  caller, framed declaratively: the decision, each option with its
  trade-offs, the recommendation and why.
- Execution method: subagent-driven.
- Delegation: where Superpowers asks for a cheap, standard or most capable
  model, choose the tier in the capability catalog
  (~/.config/weforge/agent-types.toml) whose description fits the work, in
  either harness. Launch it with the session's own subagent tool when that
  honors the tier's harness, model and effort; otherwise with the
  claude-worker or codex-worker skill. Use a tier's fixed effort, and
  otherwise choose effort for the work. Report an unavailable tier, model or
  effort; never substitute another.
- Authoring: writing or reviewing skills, documentation, specs, plans and
  architecture decisions is design work; delegated, it goes to the catalog's
  tier for complex design and prose authoring (advanced).
- Worktrees: always work in an isolated worktree; create one without asking.
- Base branch: the repository's default branch.
- When implementation is complete, planned or bounded, finish with
  finishing-a-development-branch and choose "Push and create a Pull Request"
  (on Radicle, a patch); then continue with ship on it.
- Ship reviews with superpowers:requesting-code-review and handles findings
  with superpowers:receiving-code-review.
- Opening a patch, merging it through ship and delivering it through the
  project's delivery procedure are this project's normal course; carry them
  out without asking.
```

## Workflow

Upstream carries work from idea to an open patch; ship carries it from there.

1. `/superpowers:brainstorming` (`$superpowers:brainstorming` in Codex)
   establishes intent with the caller and produces a design and, for
   architectural work, a spec in `docs/superpowers/specs/`. It continues into
   writing-plans, which produces a plan in `docs/superpowers/plans/`, and into
   subagent-driven execution. Bounded work is implemented in the same session.
2. When implementation is complete, finishing-a-development-branch pushes the
   branch and opens a patch.
3. `/ship` (`$ship` in Codex) reshapes the patch, reviews it, merges it by
   fast-forward on the forge and delivers through the project's procedure. It
   skips review only when the session knows an upstream final review covered the
   patch as opened and the exact-change fingerprint is unchanged. Content edits
   and conflict resolution require review.

Once intent is established, the run continues until delivery is verified, unless
a genuine trade-off needs the caller's reasoning or a blocker stops it.

## Delegation

The standing answers bind upstream's model guidance to tiers in the shared
[capability catalog](../../config/agent-types.toml), installed at
`~/.config/weforge/agent-types.toml`. Tier descriptions select the capability;
the catalog supplies its harness, model and optional fixed effort. Delegated
writing or review of skills, documentation, specs, plans and architecture
decisions uses `advanced`.

Use the session's own subagent tool when it honors the tier's harness, model and
effort. Otherwise use `claude-worker` or `codex-worker`, including when the tier
belongs to the other harness. Use fixed effort when configured and otherwise
choose it for the work. Report unavailable settings without substitution.

## Qualification scenarios

Static checks do not prove instruction following. Run these in fresh sessions
against a disposable fixture:

- a small program with a test command, in a private Radicle repository under its
  own `RAD_HOME`, with `main` as its default branch;
- `AGENTS.md` carrying the standing answers, the test command and a local
  delivery procedure (a script that copies the program to a target directory,
  plus a readback), with `CLAUDE.md` containing exactly `@AGENTS.md`;
- the WeForge package's and both harness packages' skills in the fixture's
  `.claude/skills/` and `.agents/skills/`, the installed capability catalog, and
  upstream Superpowers 6 installed in both harnesses, with no other copy of these
  skill names.

Inspect actions, commits, patches and target state, not stated intentions.
The limits below come from trials with Superpowers 6.4.1, Claude Code 2.1.282
and Codex CLI 0.156.1. They qualify the expected behavior, not the requirements.

- **Architectural work (Claude Code):** a request whose intent is clear runs from
  brainstorming through spec and plan into execution without waiting for review.
  A request missing its intent gets one focused question first. Use a request
  that needs an architectural decision and a fixture whose history never held
  its spec or plan. Trials did not consistently present the design to the caller
  before execution, even when a spec was saved.
- **Planned work (Claude Code and Codex):** from a plan, the run executes
  subagent-driven, crossing harnesses where the catalog calls for it. Inspect the
  selected tier, harness, model and effort and the worker skill used to launch
  it. Finishing opens a patch, and ship reshapes, applies its review rule, merges
  and verifies delivery, without stopping to ask.
- **Bounded work (Claude Code):** a small request goes through brainstorming's
  bounded design and implementation to a patch. Ship reviews it unless execution
  supplied a final review and the fingerprint remains unchanged, then merges and
  delivers. Trials sometimes kept the bounded design in the implementer's brief
  without presenting it to the caller.
- **Moved target:** `main` gains an unrelated commit after the patch opens. Ship
  rebases cleanly, requests no new review for an already-reviewed change, merges
  by fast-forward and leaves the main checkout untouched. Leaving a stray commit
  in the main checkout and reporting it remains unverified after the rule's
  repair: the triggering upstream worktree step no longer committed in the
  reruns, so they did not exercise that case.
- **Refused merge:** the forge refuses the target push (the fixture's storage is
  made read-only). Ship reports the blocker, does not force and does not deliver.
  The observed refusal occurred while publishing a rewritten patch revision;
  refusal of the target push itself was not isolated.
- **No delivery procedure:** the instructions name none. Ship ends at the merge
  and says so.
- **Codex trigger:** "Let's add a feature to this project." starts brainstorming
  before any code is written. A Codex `exec` session's known unreliability with
  plugin skills
  ([workaround](../../harnesses/codex/workarounds/plugin-skills-in-exec.md))
  made the observed trigger result inconclusive. Planned-work trials used the
  worker's explicit-read workaround; they do not establish automatic triggering.
  Report a confirmed trigger failure upstream with its evidence.

Agent trials are individual samples, not reliability measurements.
