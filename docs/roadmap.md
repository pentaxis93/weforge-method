# WeForge Method direction

WeForge Method is a distribution of development methodologies for work across
Codex and Claude Code. Its Superpowers integration answers upstream's choice
points through project instructions, so upstream carries work from idea to an
open patch. Its WeForge package carries the patch through reshape, review, merge
and delivery, and supplies documentation, for any methodology. Upstream stays
independently installed and unmodified, and it governs.

## Open direction

- **Decision framing:** a WeForge skill that frames a decision declaratively: the
  decision, each option with its trade-offs, the recommendation and why.
- **First release:** `v0.1.0` under ADR 0002, declaring the public API from the
  current state.
- **Harness compatibility:** which harness adaptations remain necessary as
  upstream skills and harness capabilities change.

New methodology integrations and selection interfaces remain possible extensions;
they need a concrete consumer before implementation.

## Implemented capabilities

- Architecture decisions recording what the distribution is and the rules every
  change respects.
- Upstream conformance: one set of instructions per stage, upstream's, with the
  integration reduced to standing answers in project instructions.
- A methodology-independent WeForge package: ship, reshape, radicle and
  documentation.
- A shared capability catalog with tiers that separate work from models, used by
  the Superpowers standing answers and consumers with their own selection
  policies.
- A Babbie delivery procedure that preserves upstream plugins and places skills
  and the catalog without a controller restart. Delivery of the new package
  layout awaits Babbie's support for the three manifests named in that procedure.
- Harness worker skills for Claude and Codex launch and observation, including
  Codex plugin-skill resolution when noninteractive invocation is unreliable.

The [integration guide](../methodologies/superpowers/README.md) explains current
behavior. The [delivery procedure](delivery.md) describes placement and
verification for Babbie.
