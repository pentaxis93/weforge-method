# WM-16 qualification recovery — 2026-09-19

This stage records the fresh caller-interruption recovery and independent final
qualification assessment for candidate `775b6289a4f303977d7ae78ea723d9711b87345a`.
It does not integrate or ship Method source, change Babbie, alter operator
configuration, or claim the immutable endpoint fulfilled.

## Fresh cases

The fresh Claude named invocation used the exact fulfilled fixture
`/var/lib/orca/.cache/weforge/wm16/qualified-fixtures/claude-775b628`, the
candidate profile roots, explicit routing configuration, correct cwd,
`claude-opus-5`/high/`bypassPermissions`, and the literal
`/weforge-run REPORT-1` prompt. Session `b5b5bfe5-5548-4911-8afe-f38fdbfe408f`
exited 0 and reported that run
`126e13b2-1ecf-41d8-abaf-d55506c38f1f` was already fulfilled at receipt 6. It
launched no stage, found no barriers or questions, and left only the pre-existing
`AGENTS.md` modification. The run's original self-matching observer failure and
missing terminal caller result remain preserved in
`docs/evidence/WM-16-qualification-20260919-775b628.md` and
`/var/lib/orca/.cache/weforge/wm16/coordinator/caller-observer-cleanup.json`;
the fresh inspection is recovery evidence, not an uninterrupted-caller claim.

The fresh Codex named inspection exited 0 in the same fulfilled fixture with
`gpt-5.6-terra`/high, danger-full-access and approval never, both candidate
profile variables, explicit routing, and the literal `$weforge-run REPORT-1`
stdin. It reported receipt 6 fulfilled and launched no stage. Its raw stream
shows candidate-775b628 skill loading, but its fixture-guided discovery command
used the stale absolute `candidate-acdd0bf/bin/weforge-run` runtime. Therefore it
does not qualify a clean full 775b628 Codex lifecycle. Its generated
`tests/__pycache__/` was moved out of the fixture after settlement; that cleanup
is hygiene evidence and does not rewrite the earlier acdd0bf full-run failure.

An initial mistaken bare-fixture Codex attempt began an unintended new run because
that fixture had no registered run. It was interrupted and then stopped using its
exact recorded body/run identity (`241c2474-5869-44a4-bae2-5981de9fbc72`), with
no checkpoint, source commit, or remaining process. It is preserved as a
setup/command failure and is excluded from accepted lifecycle evidence.

## Independent assessment

Managed assessment worker `e537ac8d-d912-43bd-bb40-83c1d4c199d2` used the
configured `specified/high` route (gpt-5.6-luna, danger-full-access/never) under
this stage invocation. Its retained result is
`/var/lib/orca/.cache/weforge/wm16/qualification-20260919-stage-8b54142d/assessment-dispatch/result.json`.

Verdict: **not accepted for lifecycle qualification; source candidate accepted
independently**.

The reviewer accepted coverage for prepared-before-effects, managed reviews and
context, stage boundaries, receipt assessment, verified delivery bytes and
behavior, useful status, bare/planning-only cases, caller-only interruption and
same-workspace continuation, README desk coverage, and preservation of historical
failures. It identified one remaining blocking limit: the fresh Codex case did
not use the 775b628 runtime path, and the historical acdd0bf full Codex return
still contained generated cache residue. It also confirmed the fresh Claude case
had no checkpoint-format or stale-identity retry and did not rerun the fulfilled
run.

## Persistent evidence

Fresh raw caller artifacts are under
`/var/lib/orca/.cache/weforge/wm16/qualification-20260919-stage-8b54142d/claude/`
and `codex-fulfilled/`; the interrupted attempt is under `codex/`, and cleanup
is under `hygiene/`. The stage-owned assessment request is
`docs/evidence/WM-16-qualification-assessment-request-20260919-stage.json`.
