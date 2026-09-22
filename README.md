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

## Orchestrate a unit

After accepting intent and selecting the integration in project instructions,
ask an agent session to orchestrate a unit:

| Codex | Claude Code |
|---|---|
| `$orchestrate UNIT` | `/orchestrate UNIT` |

The session that receives the instruction is the coordinator, and you choose its
model when you start it. It reads the project's Git-tracked work record, selects
the next useful practice (scope, planning, implementation, review and
integration, shipping), performs or delegates it, assesses the result and
continues. By default it carries the unit through verified shipping to the
project's established delivery target. State an earlier endpoint in the request
when you want less, for example `/orchestrate HELP-1; endpoint: verified
implementation, no publication`.

The coordinator stops when the endpoint is verified, when it needs a decision
from you, when a concrete blocker prevents dependent work, or when you tell it
to stop. Decisions and blockers are saved in the record with the exact next
action. There is no background runner: to continue after an interruption, start
a fresh session and orchestrate the same unit; it recovers from the record,
source, commits and logs.

Delegated work goes to agents chosen from
[`routing.toml`](methodologies/superpowers/skills/orchestrate/routing.toml),
committed beside the orchestrate skill. It lists described tiers, each naming a
harness, model and optional fixed effort, plus the launch command for each
harness. Change a tier or add one by editing that file; the
[delegation reference](methodologies/superpowers/skills/weforge-superpowers/references/routing.md)
explains how coordinators select and launch.

Each practice can also be used directly with its documented scope:
`/scope`, `/plan-work UNIT`, `/converge UNIT`, `/ship TARGET`, `/reshape`,
`/documentation`, and read-only `/progress` (use `$` in Codex). Callers and
decision participants are roles, without identity checks. See the
[integration guide](methodologies/superpowers/README.md).

## Packages and consumers

Harness packages are independent. The
[Codex](harnesses/codex/README.md) and [Claude](harnesses/claude/README.md)
packages document how a delegated agent is launched from the command line, and
the Codex package supplies a temporary, evidence-backed plugin-skill
compatibility path that methodologies can reuse without inheriting Superpowers
policy.

Each integration owns its policy, skills, references, documentation and checks.
Future methodologies can use a different internal structure. Future interfaces
may expose methodology selection and guided progression; this repository does
not implement that interface.

Consumers install a selected, pinned revision. Babbie Ops currently uses a Git
submodule and its `host method` installer, which places the skills (with the
orchestrate skill's routing file) into both harness profiles. That is a
replaceable consumer choice, not part of the methodology architecture. The
[delivery procedure](docs/delivery.md) describes placement and verification.

The [orchestration design](docs/designs/orchestration-without-runtime.md)
describes the current coordination model; the earlier
[unified system design](docs/designs/weforge-method.md) is historical.
Current and earlier implementation and delivery state live in
[docs/roadmap.md](docs/roadmap.md).
