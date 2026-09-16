# WM-9: WeForge Run caller interface

Status: selected and implemented on the `workflow` branch; independent behavioral
evaluation, integration and delivery remain separate.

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

Independent fresh-agent evaluation remains the behavioral gate. Use separate
contexts to cover: request preparation and launch; bare cold discovery and one
next action; saved-answer routing by contract role; continuation across fresh
calls; two independent workspace/body/run contexts; explicit stop; exhausted
allowance; uncertain effects and ownership; fulfilled/blocked dispositions; and
actor-neutral decisions. Assess actions and preserved evidence, not keywords.

## Completion and next action

Implementation is complete when the skill, manifest, usage docs, package
invariants, this plan and the owning roadmap agree and both source check suites
pass. The controller then performs independent fresh-agent evaluation and review.
Accepted source can proceed through `$converge WM-9` or `/converge WM-9`;
consumer pinning and installed delivery require their established authority and
procedure.
