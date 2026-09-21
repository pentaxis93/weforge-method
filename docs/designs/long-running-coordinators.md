# Routing long-running coordinators

Brainstorming design accepted on 2026-09-21. The [work record](../roadmap.md)
owns its status and scope handoff. This is an approved design, not installed
behavior.

## Purpose and agreed behavior

The caller wants sustained coordination to use a large context window and has
selected Opus with high effort for the two current long-running operations:
`orchestrate` and `converge`, when launched by WeForge Run. This is an operator
requirement, not a comparative model-capacity finding.

| Work launched | Required routing |
|---|---|
| Run's `orchestrate` coordinator | Large-context Opus configuration, high effort |
| Run's `converge` coordinator | Large-context Opus configuration, high effort |
| Workers and reviewers delegated by either coordinator | WM-17 judgment tier and independent effort selection |
| Other Run stages | WM-17 judgment tier and independent effort selection |

The caller explicitly confirmed the delegate boundary and then approved this
design. In particular, coordinating converge does not make its independently
commissioned reviewers Opus workers or alter WM-17's review ceiling.

## Routing design

Add one long-running coordinator assignment alongside the four judgment tiers
in the existing operator-owned routing configuration. It records the Claude
harness, the intended large-context Opus model configuration and fixed high
effort. WeForge Run explicitly selects this assignment when preparing either
of the two stages. It is a separate route because sustained context capacity
and the judgment required by an individual task are different concerns.

Keep model assignments in operator configuration and route selection in the
Run preparation flow. Practice skills retain their purpose without embedding
model names. Delegated requests select their own ordinary routes; the parent
coordinator's assignment does not propagate to them. Other stages keep the
existing routing behavior.

An unavailable or invalid coordinator route fails clearly without substituting
another model or falling back to a judgment tier. Existing permission profiles,
supplied restrictions and managed ownership still govern the launch. Historical
requests and route evidence retain their recorded meaning.

## Planning boundary and acceptance

The current runtime represents a stage entry as invocation text and files;
it has no structured practice identifier. Planning must settle the smallest
explicit route representation and validation that supports this design, including
any necessary schema transition. Do not infer practice identity by searching
arbitrary brief text. Exact configuration keys and the supported large-context
Opus launch identifier remain implementation details to verify before delivery.

Demonstrate both coordinator launches resolving to the configured Opus route
with high effort, with evidence that the intended context configuration reaches
the harness. Demonstrate that their workers and reviewers, and unrelated stages,
still use normal WM-17 routes. Cover invalid or unavailable assignments, preserved
permissions and ownership, and historical route inspection. Use existing runtime
coverage and the Method package check; eventual Babbie delivery also requires
its consumer checks and the established delivery procedure.

## Handoff

Next: use `scope` to select the coherent implementation unit from this approved
design. The standalone brainstorming endpoint is complete. No runtime changes,
operator configuration changes or delivery are authorized by this design-record
step alone.
