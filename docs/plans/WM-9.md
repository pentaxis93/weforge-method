# WM-9: WeForge Run caller interface

> Historical plan and evidence, annotated for WM-11 (2026-09-17).
> The [accepted WM-11 amendment](WM-11.md) supersedes incompatible behavior
> below: the invoking session now coordinates a named unit through its endpoint,
> and protocol v2 executes one supplied concrete stage per call. New named runs
> default to shipping; active endpoints persist; stopped runs need explicit
> resume; bare invocation only discovers. Repeated generic coordinator entries,
> automatic recovery and finite work allowances are superseded, not instructions
> for current execution. Earlier checks, completion claims and limitations remain
> evidence for their recorded revisions, not WM-11 implementation or qualification.


Status: integrated; source `f53d8a6` is pinned by Babbie `62f924e` and installed
in both live Orca profiles without restart. Exact readback and fresh Codex
discovery pass; fresh Claude discovery is pending after an HTTP 429 session limit.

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

Implementation, independent behavioral evaluation, source integration, consumer
integration and live placement are complete. Source `f53d8a6` and Babbie
`62f924e` are integrated; `host method` installed the revision exactly in both
profiles and repeated unchanged, with the controller and unrelated state
preserved. Fresh Codex discovery passed. Delivery qualification remains incomplete
only because the fresh Claude probe was refused by the service's HTTP 429 session
limit. After its reported 21:50 UTC reset, rerun that read-only discovery probe;
no placement retry is needed.
