# 52. Which model does a kind of work is a city's table, resolved by one program and refused at the harness's doors

Date: 2026-12-22

## Status

Proposed

It amends [ADR 0007](0007-capability-tiers-separate-work-from-models.md), [ADR 0026](0026-a-city-s-capacity-is-its-subscriptions-burn-read-by-a-meter-shown-by-a-card-and-steered-by-the-mayor.md) and [ADR 0027](0027-a-route-s-proof-belongs-to-a-pair-and-is-kept-standing.md).

Note (2026-12-25): the older `[groups]` table shape, its retired `gated` key, and `route set` are removed; `[policy]` and `[kinds.*]` are the table's sole shape.

Amended 2026-12-25 by [ADR 0070](0070-a-model-line-takes-its-newest-release-and-keeps-its-proof.md): a proof belongs to a kind on a model line at its tier's effort, so a line's newer release keeps it. The Mayor takes that release by changing the line's ID in `capacity.toml` and running `policy apply`; a kind's tier, the kinds, and `[policy]` stay the operator's to change.

## Context

Which model does a piece of work is a question of money: how fast a
subscription's allowance burns. The operator's aim is to keep the heavier,
costlier models for complex work where they add value, and to run routine work
on suitably cheaper ones, so that a given budget produces as much as possible.
The decision was adopted with the design of 2026-11-19
(`docs/superpowers/specs/2026-11-19-model-policy-design.md`).

Nothing in a city held that. Its capacity table named classes of model and
bands of classes for the convoy's roles, and nothing enforced them. A session
or an agent that named a model got it, a hand started on the city's default
whatever its work, and a mark that reserved a meter for design bound no one.
Sessions ran on the premium model through those gaps and were put right by
hand, afterwards. A group of roles resolved to one model, which the Mayor moved
between providers whole, so one subscription filled while another stood idle.

The options weighed:

- What to build. One table for every place a model is chosen (the sessions a
  city starts, the agents a session starts and the convoy's roles) was chosen.
  Leaving the convoy's sharing to a later change would have changed each city's
  table twice. Governing only the agents sessions start would have left the
  sessions' own models outside the policy.
- What happens after the door. The record of what ran is read for one session,
  when someone asks. An hourly reading of every session's record, with a mail
  for each finding, was built and taken out: it ran past the time its order
  allowed, and most of what it mailed was about sessions that ran the right
  model. The refusal is what keeps the costlier models where they add value.
- How to make it hold. One table and one resolver, asked at each door, was
  chosen. The harnesses' own switches cannot tell one kind of work from another
  inside a session, one replaces a blocked model rather than refusing it and
  another has no list of allowed models. A rule written into prompts, with a
  report after the fact, leaves each session to decide for itself.
- What a request above its tier gets. It is refused. A request allowed with a
  stated reason makes the policy a log, since a session can always write a
  reason. A switch by which a city records instead of refusing was declined by
  the operator.
- Kinds or a judgment each time. Both, in one shape: a default tier for each
  kind, with its reason in the table, and a one-tier move by the Mayor. The
  policy never steps work up to use spare quota, which is filled by putting
  more work through.
- What the policy controls. The model and effort of each kind, and for the
  whole city the speed tier and second models. Bounds on fan-out were left out:
  a bound on agents at once slows the burn without reducing it.

## Decision

Which model does a kind of work is a city's table, resolved by one program and
refused at the doors the harness shows.

The table is the city's `capacity.toml`. Its classes of model are the tiers,
and a tier is a model together with its effort. Each kind of work names its
tier and why, and may be tied to one provider. The kinds are a vocabulary the
pack defines; the city sets each one's tier, reason, tie and roles. The pack's
defaults spend no premium tier until a city's owner writes that they should.

`weforge-policy`, run as `gc weforge-method policy`, is the one place a kind
becomes a provider, a model and its effort. It writes every agent of the
city's configuration into the routes fragment, so that none runs on a model
written by hand. Gas City's control dispatcher is the exception: it runs a
program and no model, and Gas City keeps it alive while a build has open
control beads only while it names no provider. A kind's roles take their kind's
route. An agent no kind lists takes its launch route, and without one the
research tier
([ADR 0047](0047-a-session-starts-on-its-launch-route-apart-from-the-research-floor.md)).
A hand takes the kind its work's phase gives, or the kind named where the work
carries no phase. For each build the route tool assigns a provider to implement
and one to review, two different ones where the city can, by which subscription
has room. The assignment chooses a provider and never a tier.

The Mayor may move a piece of work one tier up or down from its kind's default,
with a reason that is recorded; so may a person at a terminal. The operator
changes the table and the Mayor does not.

The policy takes effect in a city when its table takes the new shape. Until
then the doors let every request through.

## Consequences

Work names its kind and no session names a model to get one. What is refused at
each door, in a city with a policy:

- The command that starts a hand refuses to start one whose kind neither its
  work's phase nor the caller gives, a kind named against a phase, a move
  without a reason or from another session, and it accepts no model by name.
- The hook on each harness's agent tool refuses a model or an effort above the
  kind's tier, a model the table does not hold, and a kind the session may not
  give: any session may give research, implement, review and critique, and the
  other kinds are the Mayor's and a person's. A lower model or effort goes
  through. An agent that names no kind is research. A forked agent above the
  research tier is refused, and so is a workflow script that names a model or
  an effort above it from a session other than the Mayor's or a person's.
- The same hook refuses a shell command that starts a harness's session
  directly, and names `policy run`.
- `policy run` refuses a kind the session may not give, a provider with no
  model at the kind's tier, and arguments that set a model or an effort.
- The route tool's assignment refuses a provider or a move named without a
  reason, and writes nothing where the chosen model is not proven.

What one session ran can be looked at. The resolver keeps a file of what it
let through and of what each routes fragment it wrote gave. `policy look`
compares the harness's own record of one named session and its agents with that
file, not with the live fragment: a session is read against what stood when it
started. Where the record or the allowance is missing it says so. Nothing reads
the sessions by itself, so a session that slips past the refusal shows only on
the meters unless someone looks at it.

A person may change a session's model. Where the harness shows the change to a
hook, as Claude Code does, the session's later turns are reported as that
person's choice and not as findings. Either way, the agents the session starts
afterwards are still held to their kinds.

The policy claims no more than that. It does not stop a session set on getting
around it, by editing its own settings or reaching a harness in a way no hook
sees. The hook reads a command line as written and goes no further. Where the
hook cannot answer, the call goes through and the failure is recorded, since a
hook that stopped every agent in a city would be the worse failure. A Codex
agent file the hook cannot find may name a model above its tier, which a look
at the session shows. The doors are in Claude Code and Codex: a third harness has no
hook. Fan-out and context are not bounded.

Codex runs the pack's hook only where its configuration trusts the hook or the
session is started with `--dangerously-bypass-hook-trust`, so a city with a
policy gives its Codex sessions that flag. It also lets every other project
hook of the session's directory run without trust. The city's sessions already
bypass approvals and the sandbox, and without the flag the hook would not run
in a Codex session at all.

In a table of kinds, kinds stand in place of the groups of roles, and
assignment at each sling stands in place of the swap between providers. A
proof belongs to a kind on a model at its tier's effort, and a proof recorded
for a group is read as its kind's.

No record is proposed in weforge-commons: the decision binds a city's sessions
through the pack.
