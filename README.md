# WeForge Method

WeForge’s adaptation layer between development methodologies and agentic
development environments.

WeForge provides an environment where humans and agents work effectively
together. Projects can choose supported methodologies and receive guided
workflows around them. These integrations make a methodology practical,
proportionate and coherent across agent environments.

[Superpowers](methodologies/superpowers/README.md) is the first supported
integration. Upstream Superpowers remains canonical and independently installed;
this repository composes its skills and documents local adaptations without
changing upstream files.

## Advance an objective or use a practice directly

After accepting intent and selecting the integration in project instructions,
request one bounded objective advance with `/orchestrate --once [unit-id]` in
Claude or `$orchestrate --once [unit-id]` in Codex. It selects useful work from
observed state and returns at a recorded condition. Apply the
[objective context rule](methodologies/superpowers/skills/weforge-superpowers/references/advance-state.md#objective-context)
for endpoint carry-forward and the shipping default. An unknown target or
unresolved intent becomes a saved question before dependent work.

For example, `$orchestrate --once HELP-1; endpoint: verified implementation;
no publication` requests one advance with an earlier objective endpoint.
The Claude equivalent is `/orchestrate --once HELP-1; endpoint: verified
implementation; no publication`. Direct `$plan-work HELP-1` / `/plan-work HELP-1`
plans the selected unit; `$orchestrate HELP-1` / `/orchestrate HELP-1` implements
it. Direct practices retain their documented scope and authority.

One discoverable Git-tracked record holds intent, constraints, rationale,
evidence, questions and the current checkpoint. A fresh context in either
harness can read it and explicitly invoke `orchestrate --once` again after a
`continue` result. `/progress` / `$progress` reports the checkpoint, uncertainty
and exact manual next action without writing or starting work. Callers and
decision participants are roles, without identity checks.

These are skill instructions for sequential caller coordination. They supply no
runner, automatic continuation, lock, process termination or enforced resource
accounting. Record replacement and bounded conflict observations do not guarantee
runtime exclusion or atomic remote effects. See the
[integration guide](methodologies/superpowers/README.md) and installed
[checkpoint contract](methodologies/superpowers/skills/weforge-superpowers/references/advance-state.md)
for continuation and recovery. Fresh harness qualification and later integration
and delivery remain separately recorded in the roadmap.

## Packages and consumers

Harness adapters are independent packages. The current
[Codex adapter](harnesses/codex/README.md) supplies worker launching and a
temporary, evidence-backed noninteractive plugin-skill compatibility path that
methodologies can reuse without inheriting Superpowers policy.

Each integration owns its policy, skills, references, documentation and checks.
Future methodologies can use a different internal structure. Future interfaces
may expose methodology selection and guided progression; this repository does
not implement that interface.

Consumers install a selected, pinned revision. Babbie Ops currently uses a Git
submodule and its `host skills` installer. That is a replaceable consumer choice,
not part of the methodology architecture.

The [unified system design](docs/designs/weforge-method.md), revised for review,
describes how these capabilities and durable orchestration fit together in the
intended system. Current and earlier implementation and delivery state
live in [docs/roadmap.md](docs/roadmap.md).
