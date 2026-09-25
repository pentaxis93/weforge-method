# Delegation for sustained work

Sustained assignments can benefit from a large context window independently of
the judgment required by an individual task. The shared agent catalog
therefore includes a `long_running` entry with a configured large-context Claude
model and fixed high effort.

The [orchestration design](2026-09-21-orchestration-without-runtime-design.md) places coordination
in the invoking session. The caller chooses that session's model; the
`long_running` entry applies only to delegated work and never replaces or
reconfigures the invoking session.

## Selection and boundaries

Select this entry when the delegated assignment needs sustained work with a
large context window. It is not a review tier: review remains at `general` or
below under the [judgment-routing guidance](2026-09-21-routing-adjustment-design.md). Workers do
not inherit a parent's route; each assignment receives its own selection.

Model, harness and fixed effort live in
the [agent catalog](../../../config/agent-types.toml),
not in practice skills. An unavailable model or unsupported setting is reported
without substitution. Caller restrictions continue to govern the launch.

## Validation

Inspect the actual delegated launch for the configured model and fixed effort,
and confirm that other assignments retain their own routes. Distinguish the
requested context configuration from what the harness exposes: a model string
alone does not demonstrate a served context window. Exercise unavailable settings
and the review ceiling with focused scenarios; configuration checks alone do not
establish successful use or comparative model capacity.
