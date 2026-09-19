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

## Coordinate a named unit with WeForge Run

Use Run from an agent session when a named unit needs coordinated stages rather
than a one-off direct practice. The project needs the installed integration and
runtime, an operator-owned routing configuration, a Git-tracked work record
named by its project instructions, and a selected unit with an authorized target.
The caller does not write runtime request JSON.

Start in the same checkout that owns the record:

| Codex | Claude Code |
|---|---|
| `$weforge-run UNIT` | `/weforge-run UNIT` |

For a new named run, the default endpoint is verified shipping. State a narrower
endpoint in the agent request when, for example, the unit must stop after
verified implementation and must not publish. A bare `$weforge-run` or
`/weforge-run` only inspects the recorded context; it never starts work. A later
fresh session in the same workspace can continue after a returned `continue`
receipt by invoking the same named unit. If a run was stopped, only an explicit
resume request can clear that stop.

The invoking session is the coordinator. It reads the record, selects one
concrete practice and supplies a stage prompt with the assignment, exclusions,
return condition, relevant plan/evidence and route rationale. The runtime then
supervises exactly that one stage. A stage reads its prepared invocation, writes
the required `prepared`, consequential `in-progress`, and `returned` checkpoints
through the bridge, and returns one receipt. Workers report only to their caller:
they cannot select further stages, control a run, or submit a checkpoint/result.
The coordinator assesses the receipt before selecting any later stage.

`--progress` is opt-in and writes concise status, route, elapsed-wait and log
observations to stderr; stdout remains the one final JSON result. Progress and a
recorded checkpoint do not prove a process is live. Treat recorded states as
actions: running, unsettled, or ownership-barred means inspect or wait; a saved
`await-decision` means supply the recorded answer; a failed receipt means inspect
effects and prepare a concrete recovery; `continue` means assess the receipt and
select a stage; `fulfilled` has no next stage.

The model of the invoking session is chosen when that session starts. Routing
selects the configured harness/model for later stage and worker assignments from
their decision latitude and independently chosen effort; it does not change the
caller’s model. The [runtime reference](methodologies/superpowers/skills/weforge-superpowers/references/runtime.md)
has protocol and JSON details for implementers, while the [Run skill](methodologies/superpowers/skills/weforge-run/SKILL.md)
is the agent-facing coordination procedure.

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

When the installed runtime participates, enter it from an agent session with
`/weforge-run UNIT` in Claude or `$weforge-run UNIT` in Codex. The invoking
session is the coordinator: it discovers the record, selects each concrete
stage, and assesses each receipt. A new named run defaults to verified shipping
unless the request supplies a narrower endpoint. A bare invocation only
inspects recorded context; a stopped run needs an explicit resume.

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
the runner owns exclusion, supervision and explicit stop handling, while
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
