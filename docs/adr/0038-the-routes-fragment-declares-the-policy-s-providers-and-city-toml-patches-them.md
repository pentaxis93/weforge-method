# 38. The routes fragment declares the policy's providers, and city.toml patches them

Date: 2026-11-29

## Status

Proposed

It supersedes and amends no record. It settles where a provider's floor is
declared under the model policy (the spec
`docs/superpowers/specs/2026-11-19-model-policy-design.md`, and Decision 9 of
its plan).

[ADR 0047](0047-a-session-starts-on-its-launch-route-apart-from-the-research-floor.md)
amends it: the `option_defaults` a provider's section gives are the provider's
launch default, which is the research tier only where the table gives the
provider no launch route. What this record says of the floor's declaration
holds for the launch default.

## Context

In a city whose capacity table has the new shape, `weforge-policy apply` writes
the routes fragment that `city.toml` includes. The fragment gives every agent
the city lists an entry at its kind's model and effort. It also gives each
provider, as its `option_defaults`, the research tier's model and effort: the
floor for an agent the fragment does not name, such as one added after the
last `apply`.

Gas City 1.5.1 does not carry that floor. When `city.toml` and an included
file both declare a provider, Gas City merges the included one into it field by
field. The merge (`internal/config/compose.go`, `deepMergeProvider`) has cases
for the scalar fields, `args`, `process_names`, `env` and `upstream_env`. It has
none for `option_defaults`, `base` or `args_append`, which it drops without a
warning. A `[[patches.providers]]` entry cannot give `option_defaults` either,
since a provider patch has no such field. The model policy's proof in a
scratch city found the result: `gc config show` gave both providers no
`option_defaults`, an unnamed Claude agent started at effort `max` with no
model, and the repair's reading added an unnamed Codex agent on `gpt-5.5` at
`xhigh`.

A provider that only an included file declares is not merged: Gas City adds
it whole, `option_defaults` with it. Provider patches apply after the files
are merged, so they reach a provider the fragment declares.

Three places could hold the floor:

- `city.toml`'s own provider declarations, kept by the city's owner. Gas City
  would carry them, but the floor would then have two sources, and a table
  that moved its research tier would leave the floor behind until someone
  edited `city.toml` too.
- A Gas City patch in the pack's series that merges `option_defaults`. It is
  the right end, and it is upstream's change to take. Until it lands, every
  city needs a floor that works on the Gas City it runs.
- The fragment itself, declaring the providers it gives a floor to.

## Decision

The routes fragment declares the Claude and Codex providers, each that the
table names, with its builtin base, its floor and the policy's settings. A
city whose table has the new shape declares neither provider in `city.toml`,
nor in any file it includes ahead of the fragment. Its own settings for them,
such as `ready_delay_ms`, are given as `[[patches.providers]]` entries.

`apply` writes the provider sections whatever the configuration had before,
since the fragment is now what declares them. A fragment that has to be mended
for a stale agent entry is written once, whole, from the configuration Gas
City resolves for a shadow of the city whose `city.toml` includes the provider
sections alone in place of the fragment: they name no agent, so they load,
and `city.toml`'s provider patches need them. Gas City loads a city that
failed to load again at every tick, so the city itself never holds a fragment
that is not whole. Once the fragment is written, `apply` reads the
configuration Gas City resolves. Where a provider lacks the floor there,
`apply` loads the fragment and exits `1`, naming the file that declares the provider ahead of the
fragment, `city.toml` or an included file, where one does. The resolved
configuration is read because more than a declaration can replace the
fragment's provider: a provider patch with `_replace`, or a remote include.
Where `gc` cannot show the configuration with the fragment written, the
fragment the city last loaded is put back and nothing is reloaded, so that no
cause the program cannot read leaves the city unable to load. A table that stops naming a provider that `city.toml`, or a
file it includes, still patches is refused, and the fragment left as it was, since a patch of a
provider no file declares stops Gas City loading the city. The pack's
`policy` check fails a provider whose configured floor is not the fragment's,
as `floor`, and such a patch, as `provider-patch`.

## Consequences

The table is the floor's one source: one line of it changes what an unnamed
agent starts on at its next start.

`city.toml` loses the provider declarations a city made from Gas City's
template has. A provider patch carries fewer fields than a declaration;
`resume_command` among those it lacks. A city that needs one of those fields
for Claude or Codex cannot set it while this decision stands, and the policy's
own cities need none.

A city that moves to the new shape takes the table first and `city.toml`
second, so that the fragment declares the providers before `city.toml`'s
patches name them. The first `apply` exits `1`, since `city.toml` still
declares them; the second, after `city.toml`'s change, is the one that must
pass.

When a Gas City release merges an included provider's `option_defaults`, this
decision can be revisited, and `city.toml` could declare the providers again.
