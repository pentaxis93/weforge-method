# Model policy: each kind of work runs on its tier, by one table the city sets

Date: 2026-11-19. Slug: `model-policy`. Home: weforge-method, the WeForge pack,
with a city's own setting in that city. A change of the factory release.
Designed by an envoy brainstorm on 2026-11-19: the liaison sat in the
operator's chair, answered where the operator's decisions answered, carried the
rest to the operator, and approved the design section by section. Status: the
design is approved by section and two outside reviews are taken in, one on
Opus and one the operator ran on another provider's model; the operator's
approval of this spec follows.

## Intent

Which model does a piece of work is a question of money: how fast a
subscription's allowance burns. The operator's aim, in the liaison's words, is
to keep the heavier, costlier models for complex work where they really add
value, and to run routine work on suitably cheaper ones, so that a given budget
produces as much as possible. The aim is spending it intelligently, not
stretching it.

Nothing in a city holds that today. Read in WeForge's own city on 2026-11-18
and 2026-11-19:

- `capacity.toml` names four classes of model for each provider and groups of
  the convoy's roles with a band of classes each. A meter for the premium model
  is marked for design use, and nothing enforces the mark.
- `city.toml` gives a subagent that names no model a middleweight one. A
  subagent that names its model keeps it. The Mayor's and the liaison's own
  agents belong to no group.
- Through that gap the liaison ran two outside reviews on the premium model on
  2026-11-18, and the Mayor started a plan's session on it. Each was put right
  by hand, afterwards.
- A hand starts on the city's default model, whatever its work, and is moved to
  another by hand.
- A group of roles resolves to one model, for the city or for a rig, which the
  Mayor moves between providers. One subscription fills while the other idles:
  Codex stood unused for most of a week.

This change makes the choice of model one policy that each city sets for
itself. A city's table says which tier each kind of work takes and why. One
program turns a kind of work into a provider, a model and its effort, and every
place a model is chosen asks it: the start of a session, the start of an agent
inside a session, and the assignment of a build's roles. A request for more
than its kind takes is refused, and everything that ran is reported.

When the change is done:

- No agent of a city's configuration runs on a model written by hand, and no
  session names a model to get it. Work names its kind.
- A session the city starts runs on its kind's tier from its first moment: a
  brainstorm, a plan, a build and a deploy each on their own.
- An agent that a session starts runs on its kind's tier, and one that says
  nothing about itself runs as research.
- For each build, implementing and reviewing run on two providers where the
  city has two, chosen by which subscription has room, each at its kind's tier.
- The Mayor can move a piece of work one tier up or down, with a reason that is
  recorded.
- A city made from the pack's template has a policy from its first day, in
  which nothing takes the premium tier until its owner writes that it should.

## The operator's decisions

The design rests on these. Each is the operator's, recorded by the liaison or
the Mayor at the time given, in UTC.

On 2026-11-18:

1. **One policy for the agents of every session**, hands included, since a hand
   may start research agents too (about 18:55). Reason: model choice is a money
   question, every developer holds strong preferences about it, and without an
   objective method each session decides for itself.
2. **Enforced, not only written, and a setting each city sets**, with a
   cautious shipped default (about 18:55). Reason as for 1, and that each
   person's preference differs.
3. **In the release** (about 19:51). No reason was given beyond the intent's
   own.
4. **For this city**: the premium model needs a strong reason, and for the
   operator that is design (about 18:27). Research and other fan-out run on
   middleweight models and never on the premium one by default (the operator's
   rule of 2026-11-11). Turning an approved spec into a plan is the heavyweight
   class's work (about 19:59). A spec's outside review runs on a heavyweight
   model and never the premium one.
5. **Work points to a tier, and the providers share each tier by their
   capacity**, so that every subscription fills together (about 22:58). A group
   no longer resolves to one model swapped whole between providers. Two limits
   stand: a session tied to one harness stays on it, and a session keeps its
   provider for its life. Reason: swapping whole groups fills one meter while
   another idles.
6. **Two models handle a piece of code over its life** wherever the city's
   providers allow (about 22:58 and 23:10). With two providers, implementing
   and reviewing run on different ones; with three or more, two of them handle
   each piece; with one, the city works as it does and nothing breaks. No
   review is added to bring in another model. Reason: not every city has
   several accounts, and two models across a piece of code's life are better
   than one.
7. **Which model suits which role is settled by evidence** imported from those
   who measured it, not invented (about 23:32).
8. **A hand's work shares its tier between the providers**, on the condition,
   which the Mayor found to hold on 2026-11-19 at 00:29, that nothing but
   configuration ties a hand to one harness.

On 2026-11-19, in the brainstorm:

9. **Effort is part of the policy**, which covers the model and its settings
   (about 15:50).
10. **The policy never steps work up to a higher model or effort to use up
    quota.** Spare capacity is filled by putting more work through, each piece
    at its proper settings (about 16:05). Reason: when each piece of work maps
    to its proper model and effort, each has a fixed cost, and the aim is to
    burn the whole allowance at proper settings. Agreed with it: tiers name no
    models, and a tier is a model together with its settings.
11. **Each kind of work has a default tier, with its reason stated in the
    table, and the Mayor may move a piece of work one tier up or down by its
    own judgment, recording its reason** (about 16:24). The record stays light,
    and the Mayor learns from its moves. Reason: a clear default with its
    reasoning visible gives firm guidance; the one-tier move lets the Mayor
    calibrate where a piece of work does not fit its kind; and learning from
    the moves keeps the guidance from going out of date. The move is for rare,
    special situations: designing on the premium model is the normal case and
    spends no move.
12. **The policy includes the model and effort for each kind of work, and two
    settings for the whole city**: the speed tier, and second models (about
    16:44). Fan-out and context stay outside it. No reason was given with the
    choice; earlier the operator said that fan-out has caused no problem and
    needs no setting yet, and that the city uses no speed tier. Claude Code's
    `ultracode`, though set as an effort, is fan-out by another name, and the
    effort the policy sets must not bring it in.
13. **Enforced means refused at every door the harness shows, with everything
    that ran reported.** The policy does not try to stop a session set on
    getting around it (about 17:04). Reason: the city is not a hostile system;
    the policy sets guidelines for its own team.
14. **A request outside its tier is refused**, and a city has no switch that
    records instead (about 17:04).
15. **Implementing and reviewing both take the middleweight tier**, the review
    on another provider wherever the city has one (about 17:10). Reason: the
    operator has never seen a heavier reviewer give better results; the
    heavyweight models are for design and planning; after a plan a middleweight
    model is plenty to implement, and the reviewer should be no heavier.
16. **Orchestration stays heavyweight and deploying is middleweight** (about
    17:20). Reason for orchestration: it is coordination and logistics, so it
    needs no premium model, but it needs a long context window, and as the
    operator last checked Codex's models cost more per token past 256,000
    tokens while Claude's give 1,000,000 at the regular price. Reason for
    deploying: it carries out a plan already made.

The liaison answered the rest from these decisions: the scope, the approach,
that the move is the Mayor's alone, that the policy binds agents and not a
person, and each section of the design.

## Goals

- A city's table states, for each kind of work, the tier it takes and why.
- One program alone turns a kind into a provider, a model and an effort.
- A session, an agent and a build's roles each get the model of their kind
  without anyone naming a model.
- A request for more than its kind takes is refused in words that say the kind,
  its tier and where the table is.
- Each subscription fills together: a build's kinds go to the providers with
  room.
- A session starts with no faster tier and no second model unless the city's
  table says otherwise.
- Everything that ran is reported against what the table gives it.
- The Mayor's judgment has a bounded place, one tier either way, and leaves a
  record it can learn from.
- A new model, a changed price or a changed mind is one line of a city's own
  file.

## Non-goals

- Stopping a session that sets out to get around the policy: one that edits its
  own settings, or reaches a harness in a way no hook sees. The audit reports
  what ran; nothing here walls it off.
- Bounding fan-out: how many agents a session starts at once, workflows and
  their size, agent teams. How much work starts is the session's judgment and
  the Mayor's steering, read from the meter.
- Setting context: the long window, compaction and caching stay as each harness
  defaults them.
- Letting a hand start on Codex. That change is filed in weforge-method's own
  scope; until it lands a hand starts on the city's own provider.
- A report over the builds' record of which model implemented and reviewed, or
  a comparison of moved work with unmoved. This change writes the facts on each
  part and counts the moves; reading each model's record is part of
  `declared-wiring`.
- Replacing the route rule's proofs, which is `declared-wiring`'s.
- A switch that records what the policy would refuse instead of refusing it.
  The operator declined it.
- Stepping work up when a meter has room to spare. The operator decided
  against it.
- Remote Control visibility by role, the performance arc after the release, and
  `store-efficiency`'s settings.

## Constraints

What the survey of 2026-11-19 established, from each harness's own
documentation and the programs on the city's host. "Not documented" means the
pages read are silent.

**Claude Code** (2.1.322 on the host).

- A subagent's model is chosen in this order: the model the Agent call names,
  which is an alias and never a full identifier; the agent definition's model;
  the environment's `CLAUDE_CODE_SUBAGENT_MODEL`; the parent's model. The call
  can also name an effort.
- A hook on the Agent tool sees the call's agent type, model, prompt and
  description before it runs. It can refuse the call with a reason the session
  reads, and it can replace the call's input. After the call, a hook is given
  the model that ran.
- A hook is shown a change of the session's own model.
- The settings that restrict which models may run replace a subagent's blocked
  model with another and refuse nothing.
- Not documented: whether a hook sees each agent that a workflow starts, or a
  teammate's start. A harness started from the session's shell is seen only as
  a command line.

**Codex.**

- A session's model and effort come from its configuration, a flag or a
  profile. `spawn_agent` takes a model and an effort; a custom agent file's own
  model outranks the call's.
- Hooks exist and see a sub-agent's start, which they can refuse. Whether a
  hook can change the call's arguments is not established. No setting was found
  that lists the models a session may use. Codex's own documentation calls its
  tool hooks a guardrail and not a complete enforcement boundary.
- Each turn of a session records the model and effort that ran.
- On the host, Codex's own configuration defaults a session with no model to a
  premium model.

**Gas City** (1.5.1).

- A model is set for a role, optionally in one rig, never for one sling and
  never for one session: `gc session new` takes no model.
- Every session starts with the model and effort of its resolved configuration
  and with a settings file Gas City writes, with full permissions. Gas City
  merges a pack's per-provider settings and hooks into what a session is given.
- The pack's launcher already stands in front of the harness at every start of
  a hand and passes every argument on.

**The city.**

- The route tool keeps a model for each group, and already holds entries for
  one rig beneath the city's. A swap is allowed only to a model with a passing
  proof, under the route rule
  ([ADR 0027](../../adr/0027-a-route-s-proof-belongs-to-a-pair-and-is-kept-standing.md)).
- The capacity program reports and the Mayor decides; nothing in it acts on a
  threshold
  ([ADR 0026](../../adr/0026-a-city-s-capacity-is-its-subscriptions-burn-read-by-a-meter-shown-by-a-card-and-steered-by-the-mayor.md)).
- The city's scope is public. A reason written to it names a meter and its
  word, never its figures.
- The city's pin follows the pack by itself
  ([ADR 0031](../../adr/0031-the-city-s-pin-follows-the-pack-by-an-order-and-never-names-a-pack-whose-programs-are-not-installed.md)),
  so the pack's programs reach a city before that city's own files change.

**Tests.** The operator's decision of 2026-11-19 binds them: no new test
freezes approved text by comparing prose to a stored copy or pinning its
wording. Tests of the machinery that carries text are wanted.

## Approaches

**What the change builds.** Three were weighed. *One spec and one table for
every place a model is chosen*, the agents a session starts, the sessions the
city starts and the convoy's roles, built in parts: chosen, since the
operator's decisions already put the session's own model and the convoy inside
the one policy. *The first two places, with the convoy's sharing left to a
later change*: it builds part of what was decided, and changes each city's
table twice. *The agents sessions start, alone*: it contradicts the record.
The release holds every part; whether the release takes some parts and the
rest follow is the operator's call at plan time, and the parts are separable
so that the call can be made.

**How the policy is made to hold.** *One table and one resolver, asked at each
door*: chosen. *The harnesses' own switches, set from the table, with no hook*:
they cannot tell one kind from another inside a session, so a session's
research and its critique would run on one model; Claude Code replaces a
blocked model and refuses nothing; and Codex has no list of allowed models.
The one switch worth keeping is the default for an agent that names no model,
which this design sets as the floor under the hook. *The rule written into the
prompts, with a report after the fact*: the written policy the operator
decided against.

**What happens to a request outside its tier.** *Refused*: chosen. *Allowed
with a stated reason*: a session can always write a reason, so each session
still decides for itself and the policy becomes a log. *Refused, with a switch
by which a city records instead while it brings a table in*: declined by the
operator; agents do not normally ask for a model by name, and the Mayor is the
one that chooses.

**Kinds, or a judgment each time.** The operator decided both, in one shape: a
default tier for each kind, and a one-tier move by the Mayor.

**Which controls the policy includes.** *The model and effort alone.* *The
model and effort for each kind, and for the whole city the speed tier and
second models*: chosen. *Those, and bounds on fan-out*: a bound on agents at
once slows the burn without reducing it, and fan-out has caused no problem.
The principle behind the choice: the policy governs what runs a unit of work,
which model, how hard it thinks, at what speed and what second model it may
call, and each of these is set at a session's start. How much work starts is
another matter.

## Design

### The table

The policy is data in one file, the city's `capacity.toml`, which is already
where every model the city uses is named by class. It holds three things.

**Tiers.** The four classes stay: premium, heavyweight, middleweight and
lightweight. Each provider's entry in a class gains its effort, since a tier is
a model together with its settings:

```toml
[classes.heavyweight]
claude = { id = "claude-opus-5-5", name = "Opus", effort = "high" }
codex = { id = "gpt-6.1-sol", name = "Sol", effort = "medium" }
```

An effort is one the program lists for that provider's sessions. Claude Code's
`ultracode` is not on the list.

**Kinds.** Each kind of work names its tier and, in words, why it sits there,
so that whoever reads the table sees the reasoning beside the rule. A kind may
be tied to one provider, with the reason for the tie in the same words. A kind
lists the roles of the city's configuration that do its work, and a kind the
convoy runs names its formula:

```toml
[kinds.research]
tier = "middleweight"
why = "Surveys and searches fan out; breadth matters more than depth."

[kinds.orchestrate]
tier = "heavyweight"
provider = "claude"
why = "Coordination and logistics, so no premium model; it needs a long context window, and Claude's costs the regular price to 1,000,000 tokens where Codex's costs more past 256,000."

[kinds.implement]
tier = "middleweight"
why = "After a detailed plan, a middleweight model is plenty to implement."
roles = ["gc.run-operator", "gc.implementation-worker", "gc.publisher",
         "superpowers.implementer", "superpowers.finisher",
         "superpowers.review-fixer"]
formula = "superpowers-build-from-convoy"
```

This replaces today's groups. A group's minimum, maximum, default, standing set
and effort all retire: the Mayor's one-tier move stands where the band stood,
and the effort is the tier's.

The kinds are a fixed vocabulary that the pack defines:

| Kind | What it is | How work is known to be of it |
| --- | --- | --- |
| design | A brainstorm: a change's design | A session charged with a brainstorm; an agent the Mayor gives the kind |
| plan | Turning an approved spec into a plan | A session charged with a plan |
| critique | The outside review of a spec or a plan before its approval | An agent of that type |
| orchestrate | The Mayor's and the liaison's own work | The city's two standing sessions |
| implement | Building from a plan | The convoy's implementing roles; a session charged with a build; an agent of that type |
| review | The review of code after a plan | The convoy's reviewing roles; an agent of that type |
| research | Surveys, searches and other fan-out | An agent of that type, and any agent that names no kind |
| upkeep | The janitor's orders | The janitor's role |
| deploy | Carrying a merged change to where it runs | A session charged with a deploy |

A city sets each kind's tier, reason, tie and roles, and adds no kind of its
own. A kind is real only where a door recognises it, and work that does not fit
its kind is what the Mayor's move is for.

Every agent of a city's configuration has a kind. Gas City's packs bring roles
that WeForge's loop does not use, and a city's own pool workers. An agent that
no kind lists runs at the research tier, as an agent that says nothing about
itself does. `policy show` names each one and the pack's check warns of it, so
that its owner can place it, and a role that a pack's update brings is governed
from the day it arrives.

The lists of roles are the city's, as the groups' lists are today. The pack
names no methodology
([ADR 0022](../../adr/0022-the-weforge-pack-names-no-methodology-and-a-methodology-s-integration-is-a-pack-beside-it.md)),
so it cannot list a methodology's roles; the pack's template for a city carries
the lists for the methodology the template imports.

**City-wide settings**, two:

```toml
[policy]
speed = "standard"    # a faster tier only when the city writes it
second = "none"       # the highest tier a second model may take
```

A second model is one a session brings in beside its own: an advisor, a
fallback, a review model.

**The pack's defaults.** The pack carries a default tier and reason for every
kind, used for any kind a city's table does not set. The models are never
defaulted: they are the city's, named in its classes, and a city made from the
pack's template has them from the template.

**A table the program cannot read whole** is refused with the line at fault,
and nothing is substituted: a kind outside the vocabulary, a tier with no model
for any provider the city has, an effort off the list, a tie to a provider the
table does not name or to one with no model at the kind's tier, a role listed
by two kinds, groups and kinds in one table.

### The kinds' tiers

| Kind | This city | The pack's default | The reason the table carries |
| --- | --- | --- | --- |
| design | premium, tied to Claude | heavyweight | The premium model needs a strong reason, and design is it; this city's design sessions run on Fable, which is Claude's (the operator's) |
| plan | heavyweight | heavyweight | The heavyweight models are for design and planning (the operator's) |
| critique | heavyweight | heavyweight | A spec's outside review runs on a heavyweight model; the premium tier is for design sessions alone (the operator's) |
| orchestrate | heavyweight, tied to Claude | heavyweight | As in the example above (the operator's) |
| implement | middleweight | middleweight | After a plan a middleweight model is plenty to implement (the operator's) |
| review | middleweight | middleweight | A heavier reviewer has given no better results, and the reviewer should be no heavier than the implementer (the operator's) |
| research | middleweight | middleweight | The operator's rule of 2026-11-11 |
| upkeep | middleweight | middleweight | As the janitor runs today. The city's record calls lightweight plausible and untried; trying it is the Mayor's move, not the default's |
| deploy | middleweight | middleweight | It carries out a plan already made (the operator's) |

The pack's default differs in one row: design is heavyweight, so that no city
spends its premium tier until its owner writes that it should.

The evidence on roles, gathered at the operator's request on 2026-11-18, is
read as direction and not as settled practice; no study compares a heavier
implementer with a heavier reviewer on merge-gated work. What it supports
agrees with these rows: strength pays most in planning and decomposition; a
cheaper implementer holds up under a strong plan; a review's quality follows
its being a different, capable, reasoning model anchored to the tests and the
spec more than its tier; and a lightweight reviewer is not supported. Where it
finds that a model grades its own earlier work more leniently, its remedy is a
fresh context or a different model. A review runs in a session of its own, so a
city with one provider has the first remedy, and a city with two has both.

What this changes in WeForge's own city, as its routes stood on 2026-11-19.
Implementing already runs on Sonnet for the city, with one rig on Sol; under
the table it is middleweight everywhere, shared between Sonnet and Terra. The
larger change is to reviewing, which runs on Opus and on Sol today and becomes
middleweight. No passing proof has a review on a middleweight model, and none
has Terra implementing, so the first builds under the table are proving runs,
and until Terra's passes implementing fills Claude's meter alone (The convoy;
Left to the Mayor).

### The resolver

One program of the pack, `weforge-policy`, run as `gc weforge-method policy`,
reads the city's table and the pack's defaults and answers one question: for
this kind of work, which provider, model and effort. Nothing else in the pack
or a city turns a kind into a model. Its forms:

- `policy show` prints the table as resolved: each kind with its tier, its
  reason, its tie, the roles it lists, and each provider's model and effort. It
  names every agent of the city's configuration that no kind lists. This is
  what the Mayor reads as guidance.
- `policy resolve <kind>` prints one kind's answer.
- `policy admit` is what a hook asks when an agent starts (An agent's start).
- `policy run <kind> --provider <provider> -- <arguments>` starts a second
  harness for a piece of work (An agent's start).
- `policy move <kind> <up|down> --reason <text>` is the Mayor's move for one of
  its own agents (An agent's start).
- `policy moves` lists the moves made (The record).
- `policy audit` reports what ran (The audit).

The program reads files and never the store on the path a hook waits on, so an
agent's start does not wait for a slow store.

**Which provider.** A tie says where a session of the kind runs. A kind that is
not tied is shared between the providers that have a model at its tier: for the
convoy the sharing is the assignment (The convoy); for a hand it waits on the
change that lets a hand start on Codex, and until then a hand starts on the
city's own provider. A session keeps its provider for its life. An agent runs
in its session's own harness, so on its session's provider, whatever its kind's
tie. A second harness is named by the session that starts it, and runs the
kind's tier on the provider named. A kind cannot run on a provider that has no
model at its tier, and the door that was asked says so.

**The move.** A move takes a kind to the next class up or down from its default
for which the table holds a model on that provider, and no further. Where there
is none, the move is refused. A move is accepted from the Mayor's session, and
from a person at a terminal, who is the city's owner or works for them. Any
other session is refused it, at every door.

### A session's start

**Every agent of the city's configuration.** The tool writes the model and
effort of every agent in the city's resolved configuration into the fragment
the city already includes, from the table, as it writes the convoy's roles
today. The Mayor and the liaison are of the kind orchestrate; a role is of the
kind that lists it; an agent that no kind lists is written at the research
tier. `city.toml`'s own patches keep their arguments and environment and stop
naming a model, so no agent resolves to a model written by hand.

**A hand.** Its kind is read from the phase of the work it is charged with: a
brainstorm is design, a plan is plan, a build is implement, a deploy is deploy.
The command finds the work as the charge leaves it: the open bead assigned to
the hand's alias in the scope's store, and that bead's phase. Where the work
carries no phase, or no bead is assigned yet, whoever starts the hand names the
kind:

```sh
gc weforge-method hand <rig|city> <slug> [--repo <path>] [--no-attach] [--kind <kind>] [--move <up|down> --reason <text>]
```

- `--kind` is accepted only where the work carries no phase. Against a phase it
  is refused, so that naming a kind is never a way round the phase.
- With neither a phase nor `--kind`, the command refuses to start the hand. It
  does not guess.
- It accepts no model by name.
- Run again for a slug whose session is open, it attaches as now. A different
  `--kind` or a `--move` is refused then: a session keeps the tier it started
  with.

The command records the kind for the hand, and the launcher starts the harness
on that kind's model and effort in place of the ones Gas City passed. A restart
reads the same record, so a hand comes back on the same tier. This ends
starting a hand on the default and moving it by hand.

A hand that starts with no record, as one started with `gc session new` alone
does, runs on what Gas City passed, which is the hand agent's entry in the
fragment: the research tier. The launcher writes a line naming the alias to its
log.

The Mayor's move at this door is `--move` with its reason, which the command
writes as a comment on the work's bead before it starts the hand.

A person's own session is started the same way and on its kind's tier. What a
person then changes inside it is theirs (A person's change).

**What is held at every start.** Four things no hook sees are set where the
tool writes a session's configuration, from the table:

- *The floor under the hook.* The harness's own default for an agent that names
  no model is the research tier's model, in each harness. An agent the hook
  does not see, such as one a workflow starts, runs there unless something
  names another model for it.
- *What a short name means.* Claude Code's agent tool takes a model's short
  name and never its identifier. The resolver answers the hook with the short
  name of the tier's model, and the tool sets what each short name resolves to
  for the session, so that a tier's model is the one the table names.
- *The speed tier.* With `speed = "standard"`, a session starts with the
  harness's faster tier switched off.
- *Second models.* With `second = "none"`, a session starts with no advisor and
  no fallback model, and Codex's review model is left as the session's own.
  With a tier named, a second model in the city's configuration is held to it:
  the pack's check fails a configuration that names one above that tier, and
  the audit reports one that ran.

### An agent's start

**The hook.** The pack ships one hook for each harness's own agent tool, the
Agent tool in Claude Code and `spawn_agent` in Codex, and Gas City's overlay
gives it to every session the city starts. When a session starts an agent, the
hook hands the call to `policy admit` and returns its answer.

**Which kinds a session may give its own agents.** The pack ships an agent type
named for each kind, and a call names its kind by naming that type. Any other
type, the harness's built-in ones and a session's own included, is research.

Any session may give its agents research, implement, review or critique. None
of the four reaches the premium tier, which closes the gap the intent names.

The Mayor, being the one that routes the city's work, may give its agents any
kind in the table; the other types are admitted from the Mayor's session alone.
A design-grade composition is therefore what it is, work of the kind design,
and takes design's tier with no move spent. The operator's allowance of
2026-11-08, that the Mayor may send such a composition to a premium model's
subagent, choosing among the providers', holds whole: design's tie says where a
design session runs, and the Mayor's agent runs on the Mayor's provider or, by
`policy run`, on the one it names. Each agent the resolver lets through is in
its file with its kind, so the kinds the Mayor gives are on record.

**The answer.** The resolver sets the kind's model and effort on the call. In
Claude Code the call's model outranks one written in an agent's definition, so
neither a model the session wrote in the call nor one in a definition decides.
The pack's own agent types name no model. The cases:

- The call named no model, or the kind's own: it goes through at the kind's
  tier, on that tier's effort.
- The call named a model below the kind's tier: it goes through as asked, on
  the effort of the tier that model belongs to. A session may spend less than
  its kind allows and never more.
- The call named a model above the kind's tier: it is refused. The refusal
  names the kind, the tier it takes and where the table is, and says that the
  Mayor has the one-tier move.
- The call named a model the table does not hold for that provider: it is
  refused, since the resolver cannot say what tier it is.
- The call named an effort: a lower one than the tier's goes through as asked,
  and a higher one is refused as a model above the tier is.

Where a harness lets a hook refuse a call and not change it, the first case
changes: a call that named no model and would not run on the kind's by the
harness's own default is refused, and the refusal carries the exact model and
effort to ask again with. Whether Codex is such a harness is the plan's to
establish.

In Codex an agent file's own model outranks the call's. Where the call names
the agent and the resolver can find its file, it reads the file's model as the
call's own, so that a file naming a model above its kind's tier is refused like
a call that named one. Where it cannot, that agent gets through the hook, and
the audit reports what ran.

**When the hook itself fails.** If `policy admit` cannot answer, because the
table cannot be read, the program fails or it runs out of time, the call goes
through as the session made it, the session is told that the policy did not
answer, and the failure is written to the resolver's file where the file can be
written. The floor still holds for a call that named no model. A hook that
stopped every agent in the city, the Mayor's among them, would be the worse
failure, and the audit reports what ran while the hook was down.

**The Mayor's move at this door.** The Mayor runs `policy move` with a kind, a
direction and a reason before it starts the agent. The resolver records the
move and admits the Mayor's next agent of that kind one tier from its default.
One move admits one agent: two agents moved are two moves. A move not used
within ten minutes lapses, and the resolver records that it lapsed, so that a
move the Mayor made and then turned away from does not fall on an unrelated
agent hours later.

**A second harness started from the shell.** A session can start the other
harness with a command line, which is how the Mayor sends work to a Codex
model. `policy run` is the way to do it: the session names the kind and the
provider, and the resolver starts that harness on the kind's model and effort
there and passes the rest of the command through. It offers the session the
same kinds as the agent tool does, and the Mayor's move applies as it does
there. It refuses a provider that has no model at the kind's tier.

The hook also reads the shell commands a session runs. It refuses a command
line that would start a harness's session directly, whether or not it names a
model, and names `policy run` as the form to use: a harness started with no
model runs on whatever its own configuration defaults to, which on the city's
host today is a premium model. A command line that starts no session, such as
one that asks a harness for its version, its help or its login's state, is not
refused. Nor is a command line in which a harness's name is only an argument
to another program, as in a search for the word. The hook reads the command
line as written, takes the program each command in it runs, and goes no
further.

### The convoy

**What is shared.** The convoy's kinds are implement, review and upkeep, each
at its tier. For each build, each kind runs on one provider's model at that
tier. A provider can take a kind when the table gives it a model at the kind's
tier and that model is usable under the route rule in force.

**The assignment.** The route tool gains a form that assigns a part's build:

```sh
gc weforge-method route assign <part> [--implement <provider>] [--review <provider>] [--move <kind>=<up|down>] --reason <text>
```

For the part's rig it decides which provider implements and which reviews. It
chooses the pair together, among the providers that can take each kind:

- Two different providers before one. Where any pair of different providers
  can take the two kinds, the tool chooses among those pairs, so that a
  provider that could take either kind is not spent on one and the other kind
  left with nobody else.
- Among those pairs, implementing goes to the provider whose meter has the most
  room: the most points to spare, by the card's reading. Since the provider
  that implements follows the meters, every subscription fills.
- With three or more providers, the two with the most room take the two kinds.
- With one provider, it takes both.
- A provider whose meter has no fresh reading is ranked last, after every
  provider with one, and the tool says so. It is not left out: with two
  providers and one fresh reading, the fresh one implements and the other
  reviews, so that two models still handle the piece. With no fresh reading at
  all the rule chooses nothing, and the Mayor names the providers.
- A provider whose meter has no room is not chosen while another can take the
  kind, and the tool says so. Where that leaves one provider for both kinds,
  the tool says that the piece will have one model, and the Mayor slings it so
  or holds it.

The meter chooses a provider and never a tier. The Mayor runs the form at each
sling, and may name the providers itself, since the program reports and the
Mayor decides. `--reason` is required when the Mayor names a provider or moves
a kind. The tool prints what it chose and the meter's word for each provider,
never its figures.

Upkeep belongs to the city and not to a part. The Mayor assigns it with the
same form, naming the city in place of a part, by the same rule with no second
provider to find. Before a rig's first assignment, its roles run each kind's
tier on the city's own provider, so the fragment always holds an entry for
every role.

**How long it stands.** Gas City sets a model for a role in a rig, so an
assignment is the rig's. It stands while a build runs in that rig, and a build
runs from its sling until its convoy closes or is stopped: a parked build is
still running. Asked to assign a part in a rig where a build is running, the
tool changes nothing, prints the assignment that stands, and says that the new
build runs on it. So a build's later sessions, a parked build's on its resume
among them, run where its first ones did.

**Proofs.** The route rule's proofs stay as they are until `declared-wiring`
replaces them. A pair is now a kind on a model at its tier's effort, and a
proof recorded for a group is read as the proof of the kind that took the
group's roles, the janitor's as upkeep's. The assignment chooses among proven
models. Where the provider the rule would choose has no proven model for a
kind, the tool says so and names the proving run: the Mayor opens the part as
that pair's proving run with `route prove`, as now, and the proof's entries are
the rig's assignment while it is open. In WeForge's own city no passing proof
has a review on a middleweight model, and none has Terra implementing, so the
first builds under the new table are proving runs (Left to the Mayor).

**What it leaves on the part.** The form writes on the part's bead which model
was assigned to implement and which to review, with the time, and a move as a
comment with its reason. It records what was assigned, not what ran: each
assignment of a part adds to the bead and replaces nothing, so a part slung
again shows both, and what ran otherwise than assigned is the audit's to
report.

**What retires.** In a city whose table names kinds, moving a group between
providers for the city retires as the Mayor's lever, and `route set` with it;
assignment at each sling stands in its place. The table's ranges and standing
set retire with the groups: a kind's tier on each provider is what stands
ready. The card's Routes line shows each convoy kind's tier, the providers that
can take it with each one's proof, and each rig's standing assignment.

### The audit, and a person's change

**The file.** The resolver keeps a small file of what it let through, beside
the capacity readings, outside git and the store: each agent it admitted, each
second harness it started and each failure of the hook, with the time, the
session, the kind, the model and the effort. Each line carries the identifiers
the harness gives, the session's and the call's, and when an agent's call
returns the hook adds the model the harness reports ran, under the same
identifiers. Nothing is matched by its time. Appends are locked and old lines
are pruned, as the readings are. The kind recorded for each hand is kept beside
it.

**The audit.** `policy audit` reads the city's sessions as Gas City lists them,
each with its agent and its alias, and for each one the harness's own record of
what ran in it and in the agents it started. It reads no session on the machine
that is not the city's. It compares the model and the effort that ran with what
the table gives:

- a session of an agent in the city's configuration, with its kind's model and
  effort as the fragment has them, and for a convoy role with the rig's
  assignment;
- a hand, with the kind recorded for it;
- an agent inside a session, or a second harness, with the line that let it
  through.

Whatever matches is in order. Whatever ran with nothing that lets it through,
or on a model or an effort above what does, is a finding. A second model that
ran is a finding by the same comparison, and so is a faster tier where the
harness's record shows one. This is the half of the claim that
reports everything that ran, and it does not depend on which door the work came
through.

A city-scoped order of the pack runs the audit on a clock and mails the Mayor
once for each finding, as the pack's other sweeps do. The mail names the
session, the kind it was let through as and the model that ran. `gc doctor`
shows the same findings through a check of the pack. A finding that keeps
coming back is a seam in the pack or a reason to change the table.

**A person's change.** A person who works in a session may change its model
with the harness's own command. Where the harness shows that change to a hook,
as Claude Code does, the hook lets it through and writes one line in the same
file: the session and the model it now runs. The audit reads that session's
later work as a person's choice and reports it as such, not as a finding. Where
a harness does not show the change, the audit still sees the model in what ran,
and reports it as a change made inside the session. The change is the session's
own alone: the agents that session starts afterwards still pass the hook and
take their kinds' tiers.

**What the policy claims.** By the operator's decision of 2026-11-19 at about
17:04: a request outside its tier is refused at every door the harness shows,
and everything that ran is reported. It claims nothing more. The doors are the
command that starts a session, the hook on each harness's agent tool with the
shell commands it reads, `policy run`, and the route tool's assignment.

### The record, and how the table stays current

**The record** is three light pieces, each written by a tool as a side effect
of the act and never kept by hand:

- A move is one comment on the bead it concerns, the work's bead for a
  session's start and the part's for a build, saying the kind, the direction
  and the reason. The bead also carries a mark that it was moved, so that the
  moves can be listed without reading every comment. A move for an agent of the
  Mayor's own has no bead, and is one line in a file of moves that the resolver
  keeps beside its other file and does not prune.
- An assignment leaves on the part's bead which model was assigned to implement
  and which to review.
- The resolver's file of what it let through.

**How the Mayor learns from its moves.** `policy moves` lists them: each with
its kind, its direction and its reason, and, for a move made on a bead, how
that work ended, which the store already holds as the part's merge, its review
rounds and its parks. It ends with a count of the moves by kind and direction,
which is what makes "keep recurring" something the Mayor can read and not
only judge. The Mayor's instructions gain two things. Before it moves
a piece of work, it reads the moves already made for that kind. When moves of
one kind in one direction keep recurring, it proposes to the operator that the
kind's default or its reason change. The operator changes the table; the Mayor
does not.

The assignment's two facts on each part, beside what the gates already record
there and the audit's findings where a session ran otherwise, are also the
city's own evidence on roles: which model was to implement, which to review,
and what the gates found. The rotation gathers it without an experiment.

**How the table stays firm without going out of date.**

- A tier names no model, so a new model is one line in the classes, and the
  `models-current` check already warns when a provider offers a newer one.
- Each kind's reason is written beside its tier, so a reader sees when a reason
  has stopped being true. Orchestration's tie to Claude is the example: its
  reason is a price, and when the price changes the line says what to look at
  again.
- The moves show where a default is wrong before anyone has to argue it.
- A kind's tier is one line that a city's owner changes, in the city's own
  file, with no change to the pack.

### How the policy takes effect

The city's pin follows the pack by itself, so the pack's parts reach a city
before that city's own table changes. A table still in today's shape, with
groups and no kinds, is therefore read as it is today: the route tool works as
now, `route set` included, and the doors let every request through. The
commands a person or the Mayor runs, `policy show`, `route` and `hand`, say
that the city has no policy yet, and so does the pack's check; the hook says
nothing, since what it prints is read by the harness. A table that holds both
groups and kinds is in neither shape and is refused. The policy takes effect in
a city when its table takes the new shape. A city made from the
pack's template has the new shape from its first day.

The Mayor's instructions are the one thing in the pack that cannot hold both
shapes, since they tell the Mayor which lever to use. They change in the last
part, after WeForge's own city has its table, so that they never describe a
table the city does not have. Between the two the Mayor works from this spec
(Left to the Mayor).

A session takes the policy at its next start, when Gas City writes its
settings. The standing sessions take theirs at their next fresh start.

### Tests

The tests are of machinery. None compares prose with a stored copy or pins its
wording.

- The table: each refusal of a table that cannot be read whole names the line
  at fault; the pack's default fills a kind the table does not set; a table in
  today's shape is read as today, with `route set` working; a table with both
  groups and kinds is refused.
- The resolver: each kind's answer, a tie, a kind on a provider with no model
  at its tier, a move in each direction, its refusal where no class lies
  beyond, and its refusal from a session that is not the Mayor's.
- `policy admit`, for each harness's call as that harness writes it: a call
  with no model, with the kind's model, with a lower one, with a higher one; an
  unknown agent type read as research; a type beyond the four from the Mayor's
  session and from another; a model the table does not hold; a lower and a
  higher effort; the Mayor's move let through once, a second agent not moved by
  it, and a move that lapsed. A refusal is checked for carrying the kind, the
  tier and the table's path as facts. The hook's own failure: the call goes
  through and the failure is written. In a city with no policy the hook prints
  nothing.
- `policy run`, and the shell commands the hook reads: one that starts a
  session, refused; one that starts none, let through; one that only names a
  harness as another program's argument, let through.
- The hand command: a kind read from each phase; `--kind` with no phase and
  against one; the refusal where neither tells; the move's comment; a second
  run for an open slug with a different kind. The launcher: its replacement of
  the model and effort, a restart's reading of the same record, and a start
  with no record.
- The fragment: an entry for every agent of the configuration, one that no kind
  lists among them.
- `route assign`: one, two and three providers; a provider that can take only
  one of the two kinds, so that the pair of different providers is still found;
  one meter with no fresh reading and all of them; a meter with no room; a rig
  with a build running and one with a build parked; a provider with no proven
  model; a named provider; a move; and what it writes on the part, a second
  assignment of the same part included.
- The audit: work that matches, work with nothing that lets it through, work
  on a model above what does and on an effort above it, a second model, a
  session that is not the city's, a person's change, and an agent started after
  one.
- What a session is given: the hook and the agent types are present in the
  settings of a session of each harness, and the floor, the short names, the
  speed tier and second models are set as the table says.
- The instructions: the Mayor's fragment renders, with the pack's other
  fragments, without error. No test looks for its words or its headings.

### Records and documents

One architecture record in weforge-method states the decision: which model
does a kind of work is a city's table, resolved by one program, refused at the
doors the harness shows and reported. It amends:

- [ADR 0007](../../adr/0007-capability-tiers-separate-work-from-models.md): the
  capacity classes are the tiers, and a tier includes its effort.
- ADR 0026: kinds stand in place of groups, and assignment in place of the
  swap.
- ADR 0027: a pair is a kind on a model at its tier's effort; a group's range
  and the table's standing set retire, a kind's tier on each provider being
  what stands ready; `route set` no longer reads the proof test; and a proof
  recorded for a group is read as its kind's.

No record is proposed in weforge-commons: the decision binds a city's sessions
through the pack. The plan confirms that no sentence of its `CONTRIBUTING.md`
says otherwise, and proposes a record there if one does.

Each part carries the help of the commands it changes and the README's passage
on them. The Mayor's fragment gains the policy: the table as its guidance, the
move and when it is for, the assignment in place of the swap, the reading of
its moves and the proposal to the operator. Its paragraph on premium models is
replaced by the table, and its section on standing proofs is rewritten to
kinds. The roadmap and the pack's template for a city carry the change. In
WeForge's own city, `AGENTS.md`'s paragraph on a hand's model is rewritten.

## Parts, in order

Each part is separable, so that the plan can cut the release where the operator
says. The release holds every part unless the operator decides otherwise. Parts
1 to 5 are inert in a city whose table has today's shape.

1. *weforge-method, the table and the resolver.* The classes with their effort,
   the kinds with their reasons, ties and roles, the two city-wide settings,
   the pack's defaults, today's shape read as today, and `policy show` and
   `policy resolve`.
2. *weforge-method, a session's start.* The fragment's entry for every agent of
   the configuration, the hand command's kind and move, the launcher, and what
   is held at a start.
3. *weforge-method, an agent's start.* The hook for each harness, the agent
   types, the resolver's file, `policy admit`, `policy run`, `policy move` with
   its file of moves, and the refusal of a harness's session started directly.
4. *weforge-method, the convoy.* `route assign`, what it leaves on the part,
   the card's Routes line, and the retirement of the swap in a city whose table
   names kinds.
5. *weforge-method, the audit.* `policy audit`, its order and its check,
   `policy moves`, and a person's change.
6. *The city.* `capacity.toml` in the new shape with this city's tiers and
   reasons; `city.toml` no longer naming a model for the Mayor, the liaison or
   a subagent; `AGENTS.md`'s paragraph on a hand's model. The policy takes
   effect here.
7. *weforge-method, the words that assume it.* The Mayor's fragment, the
   architecture record, the roadmap, and the template's table in the new shape.

## Completion

The change is complete when, in WeForge's own city:

- `policy show` prints every kind with its tier, its reason and each provider's
  model and effort, and every agent of the city's resolved configuration
  resolves to the model of its kind, none to a provider's own default;
- a hand charged with a plan started on the heavyweight tier and one charged
  with a brainstorm on the premium tier, with nobody moving either;
- a hand's or the liaison's agent that asked for a premium model was refused,
  in words that named its kind, its tier and the table; an agent that named no
  model ran at the research tier; and an agent the Mayor gave the kind design
  ran at design's tier;
- a session of each harness started with its faster tier off and no second
  model;
- a part was built with implementing and reviewing on two providers by
  `route assign`, the part's bead says which model was assigned to each, and
  the audit found each ran so;
- the Mayor moved one piece of work a tier, and `policy moves` lists it with
  its reason;
- one kind's tier was changed by one line of the city's table and changed back,
  and `policy show` and the next start of that kind followed each time, with no
  change to the pack;
- the audit's order ran for 24 hours in a row, and what it found reached the
  Mayor;
- a person changed the model of a session they worked in, and the audit
  reported it as theirs;
- the architecture record is in this repository's series;

and when a scratch city made from the pack's template, with one provider,
starts with a policy in which no kind takes the premium tier.

## Left to the Mayor

- **The proving runs the new table calls for**, each on a part the city was
  going to build, under the route rule: a review on Sonnet, a review on Terra,
  and Terra implementing. Until Terra's pass, implementing fills Claude's meter
  alone.
- **The order of this change's fourth part with `declared-wiring`**, since both
  change the route tool.
- **The change that lets a hand start on Codex**, filed in weforge-method's own
  scope. A hand's sharing of its tier waits on it.
- **The cut of the release**, if its size calls for one: brought to the
  operator at plan time with its cost. The design decides no cut.
- **The efforts in the city's classes.** A tier carries one effort for each
  provider, where today's groups name their own. The middleweight class's
  efforts decide which of the city's passing proofs still stand, since a pair's
  effort is part of its proof; the Mayor proposes each class's efforts with the
  table's patch.
- **The days between the city's table and the Mayor's instructions.** From part
  6 until part 7 merges, the Mayor's fragment still describes the swap. The
  Mayor works from this spec's account of the assignment and the move, and
  carries that across a handoff.

## Left to the plan

Each is a fact about a harness or Gas City that the survey could not settle
from documentation, to be established on a scratch city before the part that
depends on it is planned.

- How Gas City's overlay gives a hook and an agent type to each provider's
  sessions, and whether it merges two patches of one agent, one in `city.toml`
  and one in the fragment.
- Whether a provider's own default model can be left out of `city.toml` once
  the fragment names every agent, or must stay as a line no agent takes.
- Whether Codex's hook can change a sub-agent's arguments or only refuse them;
  the key by which Codex's default for a sub-agent's model is set; and whether
  a sub-agent's call names its agent file, so that the resolver can read it.
- Which short names Claude Code's agent tool accepts, how each is set to
  resolve to the table's model, the premium one among them, and whether a
  class's entry must name its short name. Where a harness's call cannot carry
  an effort, the pack's agent types are written from the table at a session's
  start so that each carries its kind's.
- The identifiers each harness gives a hook for a session and for an agent's
  call, by which the resolver's lines are joined to what ran.
- Where Claude Code's session files record the model that ran, and whether a
  hook sees the agents a workflow starts.
- Whether a rig carries more than one build at a time. If it does, the
  assignment's rule for how long it stands is the thing to check.
- How the launcher learns a hand's kind without the store: the record the hand
  command writes, and where it is kept.
- The names of the pack's agent types beside the kinds, as Gas City names a
  pack's material, and the list of efforts for each provider's harness.

## Inputs

- The liaison's handover of 2026-11-18 and the brainstorm's exchange with the
  liaison of 2026-11-19, whose answers and whose record of the operator's
  decisions this spec states.
- The evidence on which model suits which role, two researchers' reports of
  2026-11-18 in the liaison's combined reading, kept beside the handover on the
  city's host at `/var/mnt/scratch/model-policy/evidence-model-by-role.md`. Its
  own account of how far to trust it: many sources are weak, some vendors sell
  the cheaper executor, and no source measures rework.
- The inventory of what each harness lets a city set, gathered on 2026-11-19 at
  the operator's request, at
  `/var/mnt/scratch/model-policy/inventory-controls.md`.
- This repository: ADRs 0007, 0026 and 0027, the capacity and route commands'
  help, the README, the city-capacity spec, and `src/capacity/`, `src/hand.rs`
  and `src/launch.rs`. weforge-commons: ADR 0027, on capacity and priority.
- The city: `capacity.toml`, `city.toml`, `AGENTS.md` and the settings file Gas
  City gives a session, as they stood on 2026-11-19.
- Each harness's documentation as two researchers read it on 2026-11-19: Claude
  Code's pages on subagents, hooks, settings, model configuration and costs,
  and Codex's on configuration, sub-agents, hooks and managed configuration,
  with the Codex program on the city's host.

**The library.** The operator's reference library was consulted at the level of
a decision, by two readers the brainstorm's hand sent, each of whom checked the
original's checksum against its card. The hand did not read the passages
itself. No book assigns a tier to design, planning, implementing or reviewing;
on that the evidence above stands alone.

- *Kubernetes – An Enterprise Guide*, 3rd edition (978-1-83508-695-7;
  `kubernetes_anenterpriseguidethirdedition.epub`, sha256 `bb91cb1cb704`),
  `OEBPS/Text/Chapter_11.xhtml#_idParaDest-361`, "Introduction to dynamic
  admission controllers", read in full, with the section on mutation. Used for:
  the decision sits where every request must pass and is keyed on the object,
  not on the requester's word; setting a default on a request does not remove
  the need to refuse.
- *Kubernetes Security and Observability* (9781098107109;
  `kubernetessecurityandobservability.epub`, sha256 `397235f57208`),
  `OEBPS/ch08.html#admissions_controllers`, "Admission Controllers", read in
  full; `OEBPS/ch07.html#policy_staging_and_audit_modes`, "Policy Staging and
  Audit Modes", read in full. The second advises running a new policy recording
  before it refuses. The brainstorm put that to the operator as a switch, and
  the operator declined it; this design does not stage.
- *Building Evolutionary Architectures*, 2nd edition (978-1-491-98636-3;
  `buildingevolutionaryarchitectures2ndedition.epub`, sha256 `c5ff5ad972ff`),
  `OEBPS/ch04.html#idm45887158456576`, "Fitness Functions as Architectural
  Governance", read in full with the chapter's opening. Used for: a rule that
  nothing runs is an aspiration.
- *Building Microservices*, 2nd edition (9781492034025;
  `buildingmicroservices2ndedition.epub`, sha256 `b5de62e56196`),
  `OEBPS/ch16.html#idm45699524570736`, "Exception Handling", read in full. Used
  for: log each exception to a rule, and change the rule when they pile up,
  which is the shape of the Mayor's moves and its proposal to the operator.
- *Agentic AI for DevOps Engineers* (978-1-80808-357-0;
  `agenticaifordevopsengineers.epub`, sha256 `eb34fc17313f`),
  `EPUB/Chapter_5.xhtml#h2_126`, "Guardrails for DevOps agents", read in full.
  Used for: an explicit list of what an agent may do, and a record of what it
  did.
- *Building Reliable AI Systems* (urn:isbn:9781633436732;
  `Building_Reliable_AI_Systems.epub`, sha256 `f7a4a2e0dadb`),
  `OEBPS/Text/chapter-2.html#p7`, `#p12` and `#p16`, sections 2.1.1 to 2.1.3,
  read in full. Used for: the smallest model that meets the bar for
  high-volume work, and the model's name kept as configuration.
- *LLM Evaluation and Alignment* (urn:isbn:9781633434240;
  `LLM_Evaluation_and_Alignment_The_Founda_v4_MEAP.epub`, sha256
  `5c25bce47a44`), `OEBPS/Text/chapter-4.html#p256`, section 4.3.3, read in
  full. Used for: a judge favours its own family's output, and a judge of
  another family is the remedy, which agrees with reviewing on another
  provider. The authors caution that part of the measured preference may be
  real difference in quality.
- *AI Model Evaluation* (urn:isbn:9781633435674;
  `AI_Model_Evaluation_v5_MEAP.epub`, sha256 `81be73575044`),
  `OEBPS/Text/chapter-9.html#p288`, section 9.10.2, read in full. Used for:
  record the model and version that judged. Applying it to which model wrote
  and reviewed each change is the brainstorm's inference.
