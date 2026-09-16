---
name: weforge-run
description: Use when a caller wants to start, inspect, continue, answer, or stop a bounded WeForge runtime run from Codex or Claude.
---

# WeForge Run

Operate `weforge-run` as its caller. Read project instructions, the authoritative
work record and [runtime coordination](../weforge-superpowers/references/runtime.md),
especially its canonical [request patterns and accepted example](../weforge-superpowers/references/runtime.md#request-patterns).
The runtime owns operational facts; managed coordinators own methodology work.
This interface chooses runner mechanics only. It gains no coordinator authority
and cannot enlarge the accepted request, endpoint, constraints or target.

## Discover and report

Before asking, discover the canonical workspace and Git directory, the record
named by project instructions and body registrations in the documented runtime
location. Keep each workspace, body and run separate. Use the body associated
with that record only when unambiguous; otherwise show observed candidates and
ask which applies. Never guess or reuse another objective's run.

Inspect before any retry or state-changing command:

```sh
weforge-run inspect --workspace "$workspace" --body "$body" --json
```

Add `--run "$run"` for a non-current run; derive it from inspection, never
memory. A bare `$weforge-run` or `/weforge-run` performs discovery and reports
the explicit workspace/body/run, record, status, disposition/checkpoint,
questions, allowance, stop, unresolved attempt, barriers, observation limits
and reason. End with one available next action and its exact command. If context
remains ambiguous, that action is the specific caller selection needed.

## Prepare and start

Start only for accepted unfinished intent with a record and explicit endpoint.
Preserve authority, exclusions, decisions, execution settings and finite limits.
Choose a reusable-objective or fixed-assignment request by outcome. Use the linked
version 1 contract as the schema; do not copy or invent protocol fields here.
Create an invocation-owned private directory with `mktemp -d`, write strict JSON
to its request file, then run:

```sh
weforge-run start --request "$request_file"
```

Capture its JSON result before removing only invocation-owned temporary files;
the runner preserves the request. If launch or effect is uncertain, inspect the
same workspace/body before retrying. Never broaden permissions, substitute a
model, repeat an uncertain effect or infer success from exit status or prose.

## Continue, answer, and stop

Treat `next_command` as evidence, not blanket permission. Preserve dispositions,
checkpoint/evidence references, remaining allowance, reconciliation state and
ownership. A `continue` resumes a fresh coordinator with the unchanged request:

```sh
weforge-run resume --workspace "$workspace" --body "$body" --run "$run"
```

For `await-decision`, present the question, context and blocked work. Classify it
by contract role and rationale, never whether its source is human, agent or
program. Scope, endpoint, constraint, target or authority changes return to the
caller and require a new request after ownership settles. An implementation
choice within accepted authority goes to its recorded decision participant. Do
not answer either kind. Relay a supplied answer faithfully by stable ID, answer,
source and optional rationale in a private temporary `ANSWERS.json`, then run:

```sh
weforge-run resume --workspace "$workspace" --body "$body" --run "$run" \
  --answers "$answers_file"
```

Use temporary `EXECUTION.json` only for an explicitly supplied backend/model or
permission change within the same authority; it changes neither contract nor
allowance. Inspect after refusal, exhaustion or uncertainty. Exhaustion requires
the reported new start with fresh finite limits. Uncertain ownership requires
the named observation. A fulfilled run stays fulfilled; more work needs a new
request.

Stop only the explicit run, then inspect it:

```sh
weforge-run stop --workspace "$workspace" --body "$body" --run "$run"
```

A stop blocks new gates until explicit resume. Report each outcome with
workspace/body/run, reason, next action, uncertainty and evidence. Never translate
`blocked` into failure or `fulfilled` beyond the recorded endpoint.
