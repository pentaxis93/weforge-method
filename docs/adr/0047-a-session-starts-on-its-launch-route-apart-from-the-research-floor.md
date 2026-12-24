# 47. A session starts on its launch route, apart from the research floor

Date: 2026-12-18

## Status

Proposed

It amends [ADR 0038](0038-the-routes-fragment-declares-the-policy-s-providers-and-city-toml-patches-them.md):
the `option_defaults` the fragment gives a provider are that provider's launch
default, which this record defines, and no longer the research tier.

## Context

In a city whose capacity table has the new shape, `weforge-policy apply`
writes the routes fragment. Until this record it gave three different things
one value, the research tier: each provider's `option_defaults`, which is what
a session of that provider starts on when nothing else names a model; the
floor for the agents a session starts itself (`CLAUDE_CODE_SUBAGENT_MODEL` for
Claude and `agents.default_subagent_model` for Codex); and the entry of every
agent that no kind lists, Gas City's agent for each provider and both of a
hand's templates among them.

The first time a city applied its policy, this moved sessions that no kind of
work had been decided for. Every Claude session no kind listed moved from the
model it ran on to the research tier's lighter one, and so did the hands'
templates. A hand's template entry gave a model and named no provider, so a
patch in `city.toml` that put the city's hand on Codex kept Codex under a
Claude model, which Codex cannot run. Once `city.toml` changed its own
provider to the one the policy uses for kinds with no tie, every agent that
names no provider moved to that provider too. The research tier also gave an
Antigravity agent an `effort` beside a model whose id names its effort, and
Gas City passes that option to `agy` as `--effort`, which `agy` refuses beside
such an id. The city rolled the policy back. No change to the table could
avoid it, since the renderer gave the table no way to say what a session
starts on apart from what research runs on.

Three ways were open:

- A table entry for each agent the policy should leave alone. Every pack
  update that adds an agent would then move it until someone wrote its entry,
  and the table would restate each provider's defaults once per agent.
- A renderer that leaves alone any agent the city's own files already set.
  The fragment would then not know what an agent runs on, nothing could hold
  it to anything afterwards, and the city's patches, which the operator retired in
  favour of the table, would govern again.
- A launch route in the table: each provider's launch default, the provider
  an agent no kind lists starts on, and the agents whose own route differs,
  apart from the research tier.

## Decision

A table of the new shape may hold `[launch]`:

```toml
[launch]
provider = "claude"

[launch.providers]
claude = { tier = "heavyweight" }
codex = { tier = "heavyweight", effort = "medium" }

[launch.agents]
"weforge-internal.field-notes" = { tier = "middleweight" }
```

A provider's launch default is its `[launch.providers]` route, a tier and an
optional effort in place of the class's own, else the research tier. It is the
provider's `option_defaults` in the fragment, the entry of Gas City's agent for
the provider, and the entry of each hand's template on it, unless
`[launch.agents]` gives that template a tier and effort of its own. An agent no kind
lists starts on its `[launch.agents]` route, found by role as a kind's roles
are, else on the launch default of `[launch] provider`, else of the research
kind's tie, else of the city's own provider. The research tier stays the floor
for the agents a session starts. A kind's roles keep their kind's route, and
the standing assignment and open proofs stand over all of these as before.

Every entry of the fragment names its provider beside its model. A hand's
template names the pack's provider for it, `hand` or `hand-codex`, where the
configuration has it. An entry whose model's id ends in an effort, as a Gemini
slug's does, is written without an effort.

Once the fragment is written, `apply` reads the configuration Gas City
resolves. An agent whose provider, followed through its bases to the builtin
it rests on, is not the provider the table names its model under is a
mismatch. `apply` names each one, puts back the fragment the city last loaded,
reloads nothing and exits `1`. `check` fails each as `mismatch`. The `applied`
line holds each provider's floor and launch default, as `floors` and `launch`,
so that `policy look` holds an agent the line does not name to its launch default
and the agents a session starts to the floor.

The table is refused, at the line at fault, where `[launch]` names a provider
it does not name, takes a tier with no model on its provider, gives an effort
off the list or to a model whose id names its own, gives a provider's route a
provider, gives a hand's template a provider, names as `[launch] provider` one
with neither a launch route nor a research model, or names in
`[launch.agents]` an agent that a kind's role, another key, or Gas City's agent
for a provider could also name. A route on the city's own provider, which the
table does not know, and one for the agent of a provider only the
configuration has, are refused when the fragment is rendered. A key of
`[launch.agents]` that matches two agents of one scope is refused as a kind's
role is.
A class whose effort is not the one its model's id names is refused too.

## Consequences

A city can take its policy without moving a session the table says nothing
about: it writes the launch defaults its providers run on now and names the
agents whose own route differs, and every later move is one line of the table.
A table without `[launch]` renders as before, but for the provider each entry
now names and the effort no longer written beside a model that names its own.

A city that moves to the new shape while `city.toml` still declares its
providers passes `apply` where the table's launch defaults are the ones
`city.toml` declares, since those are what Gas City then keeps (ADR 0038). The
fragment's provider entry for a hand's template stands over a patch of
`city.toml` that gave the template another provider, so such a patch has no
effect once the policy is applied.

An agent no kind lists keeps the route the table gives it, not one read from
the configuration, so an agent a pack update adds starts on its provider's
launch default until the table lists it.
