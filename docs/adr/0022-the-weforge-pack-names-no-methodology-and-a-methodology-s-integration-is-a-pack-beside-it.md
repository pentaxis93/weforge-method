# 22. The WeForge pack names no methodology, and a methodology's integration is a pack beside it

Date: 2026-11-09

## Status

Proposed

Amended 2026-11-11 by [ADR 0025](0025-the-mayor-reads-three-layers-and-a-part-s-beads-and-build-inputs-are-derived-from-the-approved-plan.md): the
fragment and the city's prompt are cut to three layers, which ADR 0022 left
to this change.

Amends ADRs [4](0004-upstream-methodologies-are-dependencies.md), [18](0018-the-weforge-pack-is-founded-at-the-repository-s-root.md) and [19](0019-the-weforge-pack-is-the-method-in-the-city.md).

## Context

On 2026-11-08 the city's dispatched path, the continuation `build-from-convoy`,
was found to drain a part's convoy with Gas City's contract defaults in all
three of its methodology slots: `do-work` as the item formula, `review` as the
review, and `fix-loop-base` as the fix loop, a virtual contract with no
concrete steps. Upstream labels each of these as a placeholder for a
methodology pack to fill. The Superpowers pack fills them only inside
`superpowers-build`, the factory the city does not run. Superpowers' skills
reached the hand sessions that brainstorm and plan, and nothing loaded the
Superpowers material this repository kept under `methodologies/superpowers/`,
as the pack's own README said.

The operator's charge was the most complete and technically sound integration
that can be made, using Gas City and its methodology contract the way they
were designed to be used. WeForge is a packaged distribution and must be clean
of a half implementation. Two principles came out of the brainstorm, and the
operator asked that they govern this change and every change after it.

**A distribution supplies the minimum glue.** WeForge's job as a distribution
is to apply the minimum glue needed for upstream's components to work
together. Every piece of glue is a liability that grows with upstream's drift:
the more machinery at the seams, the more breaks when an upstream component
changes. The founding records (ADRs 3 to 8) called this repository a
distribution from the start; what was not understood was minimum glue, and the
pack grew a planning dialect of its own beside upstream's. Glue that is ours to
keep is infrastructure upstream has no equivalent of. Glue that translates
upstream to WeForge's prior shape is removed. Glue that upstream lacks and
should have is staged as an upstream contribution, so that a pin bump retires
our copy.

**Users adapt to the system.** Users of a well-engineered system adapt to it,
rather than adapting it to themselves. Every upstream default WeForge's path
meets is run as shipped and observed, and a gap between upstream's way and
WeForge's is recorded as a finding rather than pre-empted.

Two choices were weighed for where the methodology lives:

- The city imports the methodology at city scope and in every rig, as
  upstream's quick starts do, and the WeForge pack becomes neutral. This is
  the cleanest and most orthogonal design.
- The WeForge pack keeps its import, re-exports the methodology's roles under
  its own binding and shadows the formulas' routes. It binds the pack to one
  methodology and copies upstream's routes, which is the glue the first
  principle removes.

Three choices were weighed for the integration's home:

- A second pack in this repository. It is the self-contained integration that
  [ADR 5](0005-each-methodology-is-a-self-contained-integration.md) describes,
  in Gas City's form, and one shared method repository is enough for WeForge
  for now.
- A repository of its own. It separates most purely, at the price of a new
  member, a new pin and a new delivery procedure.
- The city's own formulas, which the city does not distribute.

## Decision

The WeForge pack imports nothing and names no methodology in its neutral parts.
A city imports its methodology beside the WeForge pack, at city scope and in
every rig, as upstream's quick starts do, and chooses the methodology by that
import alone.

A methodology's integration is a Gas City pack beside the WeForge pack in this
repository. The Superpowers integration is the pack at
`methodologies/superpowers/`. A city binds it as `weforge-superpowers`, because
in a rig the formula layers are the city's, then the rig's own imports in the
sorted order of their binding names, and a later layer wins. That binding sorts
after `superpowers`, so the integration's formulas and assets win over the
methodology's and gascity's. The two WeForge packs never ship the same relative
asset path.

The integration pack carries the glue upstream lacks, each piece written as
the contribution it is staged to be under `docs/upstream/`: the continuation
from a convoy, which runs the methodology's implement, review and repair from
a convoy the Mayor made, and the check-path shadow, which gives the
methodology's formulas the check paths that gascity's own formulas use.

Each pack's copies of gascity-packs files are pinned by digest in an
`upstream.toml` at the pack's root. A copy differs from upstream's file by one
stated substitution, and its test undoes the substitution and compares the
digest. Both records name one commit, and a repository-level test requires it.

The principle sorts the glue this repository holds:

- Ours to keep: the forge adapter and merge check, which deliver on Radicle
  where upstream's `publish` cannot; the bridge, the hand, the channel, the
  watchdog and the skills.
- Necessary and staged for upstream: the stacked worktree in `do-work`, the
  pointer on the publish stage upstream does not list as an override point, the
  `formulas-win` checks (a rig's layer order is undocumented upstream), and the
  integration's two pieces above.
- Left to the changes that own it: the Mayor's fragment and the city's prompt,
  the bridge's second job of reclaiming claims, the size of the `publish`
  prompts, and `move-parts`.

The material under `methodologies/superpowers/` (the README, the contract, the
capability catalog, the routes and the answer files) is retired. The pack now
carries the integration in Gas City's form, and what survives of the material is
already upstream's or the skills'.

## Consequences

[ADR 4](0004-upstream-methodologies-are-dependencies.md) is amended. An
upstream methodology is a dependency of its integration pack and of the city,
not of the WeForge pack. The contract it is held to is upstream's
build-methodology contract, which the integration's tests check against the
pinned copies.

[ADR 18](0018-the-weforge-pack-is-founded-at-the-repository-s-root.md) is
amended. The pack's import surface is none, and its `do-work` copy is pinned by
its own record rather than by an import. The pointer on the unlisted publish
stage and the proposals to upstream stand, now documented under
`docs/upstream/`.

[ADR 19](0019-the-weforge-pack-is-the-method-in-the-city.md) is amended. The
Method in the city is two packs, and the material it kept is gone.

The records whose subject the material was are overtaken, and each says so in
its status:

- [ADR 5](0005-each-methodology-is-a-self-contained-integration.md): the
  integration's directory is a pack.
- [ADR 7](0007-capability-tiers-separate-work-from-models.md): the capability
  catalog retires with the material, and the city's agent patches bind roles to
  models.
- [ADRs 9](0009-the-superpowers-integration-answers-upstream-through-project-instructions.md),
  [10](0010-the-superpowers-integration-consults-a-library-skill-when-one-is-installed.md),
  [16](0016-the-superpowers-integration-plans-in-a-beads-store-when-the-environment-provides-one.md)
  and
  [17](0017-the-superpowers-integration-runs-a-change-s-loop-from-the-planning-store.md):
  the answers they record retire with their files. Their living substance is
  the hand's skills, weforge-commons' CONTRIBUTING and the Mayor's fragment.

A second methodology is a pack beside the WeForge pack and changes nothing in
it. A pin bump of the gascity packs moves both records together, and the
procedure in [the delivery document](../delivery.md) rewrites them from the
cache.

The repository does not yet follow this decision. The change that makes it
brings the repository into line: the import leaves `pack.toml` when the
integration pack is founded, the documents and the delivery procedure's pin
step describe a neutral pack and two records, and the city takes its
methodology's imports and the continuation's name in its own change.
