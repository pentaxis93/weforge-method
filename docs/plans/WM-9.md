# WM-9: WeForge Run caller interface

Status: integrated into `main` at `34acca6` as revision `9494a60` of existing
Radicle patch `d3bf0f0`; delivery remains separate.

## Outcome and boundary

A caller in a fresh Codex or Claude context can use one installed skill to
prepare, start, inspect, explain, answer, resume and stop an existing
`weforge-run` lifecycle without reconstructing its contract from several source
documents. Bare invocation discovers observable checkout context, reports state
and gives one available next action.

This unit adds a concise skill, package declaration, documentation and meaningful
package/link validation. It reuses the existing CLI, strict JSON documents,
runtime contract and accepted request example. It adds no wrapper, protocol
field, service, state store or orchestration engine. The interface is the caller,
not a managed coordinator; operating the runner grants no methodology authority.

## Requirements and decisions

- Preserve workspace, body and run association across every operation. Discover
  Git, the authoritative record and runtime registrations before asking for
  identifiers; never guess or conflate independent bodies.
- Preserve authority, endpoint, constraints, decisions, evidence, dispositions,
  ownership, uncertainty and finite allowance. An outcome or contract change
  returns to the caller and needs a new request after ownership is settled.
- Route implementation choices by their recorded decision role. Treat source as
  actor-neutral and relay only supplied answers, including stable ID and source.
- Use private temporary files for request, answer or execution JSON and the
  current CLI's explicit `--workspace`, `--body` and `--run` arguments.
- Link the canonical runtime request patterns and accepted example rather than
  copying their schema into the interface.
- Keep implemented, integrated and delivered evidence separate. This source
  change does not alter Babbie and therefore does not run Babbie's consumer suite.

## Verification

The controller-provided RED baseline found that a fresh agent without the skill
reconstructed behavior from multiple documents, guessed a body, and omitted the
general bare-invocation contract, temporary-file preparation, answer routing,
caller/coordinator authority boundary and stop/exhaustion/uncertainty handling.

Deterministic verification checks that the sorted package manifest declares the
skill, every declared directory is packaged, its frontmatter is valid and its
request-pattern link resolves to the installed canonical runtime reference. Run:

```sh
python3 methodologies/superpowers/checks/check.py
python3 -m unittest discover -s runtime/checks -p 'test_*.py'
```

Independent behavioral GREEN used four fresh Sol/high contexts. They demonstrated:

- a reusable-objective request accepted by `runtime.protocol.validate_request`,
  preserving the endpoint, exclusions, exact execution settings and a finite
  three-invocation limit through a private temporary file and exact start command;
- bare discovery that rejected a nonexistent claimed record, did not substitute
  the real roadmap or guess PAYMENTS state, and returned record identification as
  its one next action;
- exact workspace/body/run inspection, outcome-versus-implementation decision
  routing, faithful version-1 answer transfer and cold resume without gaining
  authority; and
- separate stopped, exhausted, unresolved and fulfilled bodies/runs, each with
  one state-appropriate action and actor-neutral authority handling.

These instruction-level scenarios were read-only and performed no runner mutation.
They close the RED omissions; existing runtime coverage remains the evidence for
CLI mechanics.

## Completion and next action

Implementation, independent behavioral evaluation and source integration are
complete. Independent Astra/high review found no issues; local and Radicle
`main` contain `34acca6`, and the accepted patch revision is
`9494a60a5918e633e736cb078b0ac9839d1c9025`. The package check and all 316
runtime tests passed on the integrated tree. WM-9 is not delivered. Codex
`$progress` is the current status action; consumer pinning and installed delivery
require an explicit `$ship WM-9` or `/ship WM-9` request and the established
procedure.
