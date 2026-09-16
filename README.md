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

When the installed runtime participates, `/weforge-run` in Claude or
`$weforge-run` in Codex is the caller interface for preparing, starting,
inspecting, answering, resuming and stopping bounded runs. A bare invocation
discovers recorded context, reports state and gives one available next action.
It operates the existing runner without gaining coordinator authority; managed
sessions still enter through the objective or direct-practice interfaces above.

One discoverable Git-tracked record holds intent, constraints, rationale,
evidence, questions and the current checkpoint. A fresh context in either
harness can read it and explicitly invoke `orchestrate --once` again after a
`continue` result. `/progress` / `$progress` reports the checkpoint, uncertainty
and exact manual next action without writing or starting work. Callers and
decision participants are roles, without identity checks.

These skill instructions coordinate sequential callers. By themselves they supply
no runner, automatic continuation, lock, process termination or enforced resource
accounting. Record replacement and bounded conflict observations do not guarantee
runtime exclusion or atomic remote effects. Where a checkout supplies the
`weforge-run` runtime, enter through its documented
[runtime coordination](methodologies/superpowers/skills/weforge-superpowers/references/runtime.md):
the runner owns exclusion, finite limits, stop and one bounded recovery, while
the method keeps the record and the meaning of a return. See the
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
submodule and its `host method` installer, which places the declared runtime
distribution with the skills (`host skills` places skills only). That is
a replaceable consumer choice, not part of the methodology architecture. Delivery
is [staged](docs/delivery.md#staged-upgrade), which records current WM-7 state.

The [unified system design](docs/designs/weforge-method.md) describes how these
capabilities and durable orchestration fit together in the intended system.
Current and earlier implementation and delivery state live in
[docs/roadmap.md](docs/roadmap.md).
