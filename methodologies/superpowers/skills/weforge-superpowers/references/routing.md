# Delegation

A coordinator delegates an assignment by choosing a tier from the configuration
file, choosing effort where the tier fixes none, and launching an agent with the
brief. This reference applies to every practice that delegates: orchestrate,
plan-work, converge, reshape and their composed upstream practices. Skills do
not embed model assignments, and delegation never widens the caller's authority.

## Configuration

The single configuration is [`routing.toml`](../../orchestrate/routing.toml),
beside the loaded orchestrate skill. Read it with ordinary tools; there is no
project override or separate configuration service. It holds:

- `default_tier` and `selection_guidance`, the shared selection policy;
- `[tiers.<name>]` entries, each with a `description`, `harness` and `model`,
  and an optional fixed `effort`;
- `[harnesses.<name>]` entries whose `launch` array is the exact argv prefix for
  a command-line launch of that harness.

Any number of tiers can exist. Names and table order imply no ranking; the
descriptions and shared guidance determine selection. Adding, removing, renaming
or changing a tier is an edit to that file; update any guidance that names it.
Edits are Method commits delivered with the skill, so every placed copy is identical.

## Select by required judgment

Tier describes the judgment needed to complete the prepared assignment, not the
worker's role, the size of a diff, a detailed brief, an accepted plan, or the
configured model. Read the current tier descriptions and selection guidance from
the configuration. Start substantive work at `general`.

Moving below `general` requires a concrete reason why the remaining work is
mechanical, routine, or a sufficiently focused review. A precise brief, small
diff, fixed requirements, or settled plan does not by itself justify a lower
tier. If the downgrade remains unclear, keep `general` and explain the judgment
that remains. A supplied typo correction or transcription can be mechanical;
meaningful documentation, skill, or product prose revision can be advanced.

All review stays at `general` or below, including review of design, plans and
prose authored at `advanced`. Use `focused` only for the localized-contract
case; use `general` when interactions or coherence must be judged. Reviewing
substantive skill or practice prose against reader needs and governing policy
normally needs that `general` coherence judgment. Keep independently
commissioned review separate from authoring and repair. `long_running` is a
choice for delegated work; it never reconfigures the invoking session, whose
model the caller chose.

Use a tier's fixed `effort` unchanged. Where none is fixed, choose `low`, `medium`,
`high` or `xhigh` independently of the tier, using a setting supported by the
selected harness and model:

| Effort | Needed depth |
|---|---|
| `low` | One direct line of reasoning with few interactions. |
| `medium` | A bounded synthesis across ordinary dependencies. |
| `high` | Reconciliation of several interacting constraints or explanations. |
| `xhigh` | Repeated synthesis across a large or tightly coupled uncertainty set that cannot usefully be split. |

Advanced prose can use low or medium effort. A demanding general review can use
high or xhigh effort. Effort never justifies lowering capability. Assessment,
implementer, reviewer, planner, coordinator and repair roles have no default
tier; classify the actual prepared assignment. Record the tier and effort in the
brief or plan, explaining the required judgment and depth or noting fixed effort.

## Launch

Use a native subagent only when the current harness can honor the tier's exact
harness, model and effort; otherwise launch the tier's harness as a command.
For a command launch:

1. Create a fresh output directory outside the worktree's tracked files.
2. Build the argument vector from that harness's `launch` array, replacing
   `{model}`, `{effort}`, `{workspace}` and `{output_dir}` within each element.
   Preserve argument boundaries; do not add, drop or translate flags. A harness
   without a working-directory flag runs with cwd set to the workspace.
3. Write the prompt to `{output_dir}/prompt.md` and pass it on stdin. Capture
   stdout to `{output_dir}/events.jsonl` and stderr to `{output_dir}/stderr.txt`;
   record the argv and cwd in `{output_dir}/launch.txt`.
4. Wait for the process to exit. Read the last message (Codex writes
   `last-message.md`; Claude's final `result` event carries it), then inspect the
   returned source, commits and checks yourself.

Every configured launch carries its harness's permission-bypass flag: delegated
agents are not restricted on this host. Native subagents inherit the invoking
session's permission mode.

The brief carries the assignment, the workspace, the necessary context, and the
absolute paths of skills or references the worker must read. For a Codex CLI
worker that needs an installed plugin skill, resolve the absolute `SKILL.md`
with the installed `codex-worker` skill's resolver and begin the prompt with an
instruction to read that file completely before acting.

## Failure

An unknown tier, a missing harness entry, a missing executable, an
authentication failure or a model or effort the harness rejects is reported to
the caller with the selected settings and any attempted argv and output. Do not
substitute another model, effort, tier or harness. Where the harness exposes the
served model or effort, compare it with the request; a mismatch is a failure.
Absent telemetry is unknown, never confirmation. A process exit, even with
status 0, means only that the agent stopped; the coordinator's inspection
decides whether its work is accepted.
