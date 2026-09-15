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

The [unified system design](docs/designs/weforge-method.md), currently under
review, describes how these capabilities and durable orchestration fit together
in the intended system. Current and earlier implementation and delivery state
live in [docs/roadmap.md](docs/roadmap.md).
