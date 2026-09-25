# WeForge Method

A distribution of development methodologies for the WeForge ecosystem.

WeForge provides an environment where humans and agents work effectively
together. Projects choose a supported methodology and receive it integrated with
their agent harnesses, forge and delivery targets. Each integration adds entry
points and adapters around an upstream methodology, which remains canonical,
independently installed and unmodified.

[Superpowers](methodologies/superpowers/README.md) is the first supported
integration. The [architecture decisions](docs/adr/) record how the distribution
is built and the rules every change respects.

## Orchestrate work

After accepting intent and selecting the integration in project instructions,
ask an agent session to orchestrate selected work:

| Codex | Claude Code |
|---|---|
| `$orchestrate <work>` | `/orchestrate <work>` |

The session that receives the instruction is the coordinator, and you choose its
model when you start it. It inspects source, Git and relevant discussion, selects
the next useful practice (scope, planning, implementation, review and
integration, shipping), performs or delegates it, assesses the result and
continues. By default it carries the unit through verified shipping to the
project's established delivery target. State an earlier endpoint in the request
when you want less, for example `/orchestrate HELP-1; endpoint: verified
implementation, no publication`.

The coordinator stops when the endpoint is verified, when it needs a decision
from you, when a concrete blocker prevents dependent work, or when you tell it
to stop. It reports unresolved decisions and blockers. To continue after an
interruption, start a fresh session and orchestrate the same work; it resumes
from source, commits, relevant discussion and available results, checking uncertain
external effects before repeating them.

Agent types live in the shared [catalog](config/agent-types.toml), with capability
descriptions, harnesses, models and optional fixed effort. Other consumers can
use these types with their own selection policy and launch adapters. Development
coordinators first read [`routing.toml`](methodologies/superpowers/skills/orchestrate/routing.toml)
beside orchestrate for selection guidance and launch templates, then the installed
catalog it names. Change a type in the catalog; keep development review
restrictions in routing and policy. The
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
submodule and its `host method` installer. Delivery requires placing the shared
catalog at `~/.config/weforge/agent-types.toml` in the controller home before the
skills (including orchestrate's routing policy) in both harness profiles. Both
profiles resolve the same catalog. This requires Babbie's catalog placement
support; skills-only placement is insufficient for this revision. The
[delivery procedure](docs/delivery.md) describes placement and verification.

The [orchestration design](docs/superpowers/specs/2026-09-21-orchestration-without-runtime-design.md)
explains coordination and delegation. The [roadmap](docs/roadmap.md) describes
open direction and shipped outcomes.
