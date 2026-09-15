# Superpowers integration

WeForge composes independently installed upstream Superpowers skills through
local adapters. Install upstream through the actual harness's supported plugin
mechanism. Consult its installed instructions; this repository neither vendors
upstream nor changes its files.

The declared installation set is [skills.json](skills.json). Consumers place
each declared directory under `skills/` in both harnesses from a pinned revision.
Babbie Ops uses its `vendor/weforge-method` Git submodule and `host skills`.
Installation paths, host access and toolchains belong to Babbie's recipe docs.

The migrated entry points are [orchestrate](skills/orchestrate/SKILL.md),
[reshape](skills/reshape/SKILL.md), and [converge](skills/converge/SKILL.md).
The invoking model coordinates; native workers are preferred where available.
Astra/high is the default for demanding creative work and broad review,
Sol/high for ordinary implementation and scoped judgment, Terra/medium for
fully specified mechanical transformations. These preferences are overridable.
Check the actual runner's allowlist; never silently substitute unavailable models.

## Why adapt

Upstream supplies framing, planning, task execution, review and verification.
The integration supplies coherent stage handoffs, scope and durable state while
keeping procedure in the skills that own each stage. Prompt composition is not
a typed policy API: reassess changed upstream entry points, platform tools and
review/finishing semantics on upgrades. Actual tool schemas are authoritative.

Architectural feedback matters: in a seed deployment, an agent-proposed account
split prompted permission repairs, a status bridge and an ownership catalogue.
Passing task reviews did not establish that the split served the user outcome.
Trace constraints to their source; revise unsupported agent-derived choices,
while preserving separation or retry mechanisms justified by real requirements.
Orchestrate owns this feedback; reshape applies it to the complete contribution.

[Import provenance](PROVENANCE.md) and [dated assessments](references/assessment.md)
preserve useful evidence and its limits. Earlier samples sometimes lost
operational rationale despite passing behavioral tests; substantive review
remains necessary. They establish neither arbitrary-repository correctness nor
performance savings.
