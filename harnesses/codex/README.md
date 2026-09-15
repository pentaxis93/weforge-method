# Codex harness adapter

This package owns Codex worker launching and Codex-specific compatibility
behavior for WeForge Method. Methodology integrations request a worker through
the [`codex-worker`](skills/codex-worker/SKILL.md) capability; they continue to
own role selection, model choice, workflow and review policy.

Install the manifest's skills in both Claude and Codex profiles. A controller in
either harness may need the adapter when its native subagent API cannot select
the requested OpenAI model. Native subagents remain preferred and do not use the
external-worker workaround.

Active compatibility behavior and its retirement test are recorded in
[`workarounds/plugin-skills-in-exec.md`](workarounds/plugin-skills-in-exec.md).
Run the package's [checks](checks/README.md) before delivery.
