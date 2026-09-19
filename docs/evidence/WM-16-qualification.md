# WM-16 candidate lifecycle qualification

Qualification-stage record, 2026-09-19. This is not source integration,
publication, Babbie placement, or a claim that the live target was shipped.

## Candidate and bounded repair

The first candidate source was `d894897`. Qualification found that the Codex and
Claude lifecycle adapter prompts said to read the returned checkpoint before
submission but did not explicitly name the required scoped-commit step. The
bounded repair is commit `8b0ddb67d2d7d10eda7b97e64c449cc2beffeef0`, *Clarify
managed-stage commit ordering*. Both `RUNTIME_BLOCK`s now require: read the
returned checkpoint, make necessary scoped commits, then submit. The focused
boundary suite passed (53 tests) and adapter suite passed (79 tests). Managed
reviewer `bd208852-8960-48ab-ac9e-d7c27a55474a` accepted the text and ordering;
its registered result is `/var/tmp/wm16-prompt-repair-review-output/result.json`.

The frozen candidate archive was made from `8b0ddb67d2d7d10eda7b97e64c449cc2beffeef0`.
Its manifest SHA-256 is
`b889fe2326591e157f8ec6343c40f10475905d0b830aa0f6b2079bb42a4692bf`; its private
Codex and Claude profiles and disposable fixtures are under `/var/tmp/wm16-*`.
The route menu digest was
`2cb43154ee024e37ed3f10bcc1c5f59b093f10a166ff56267d3cc7c5466eadf6`.

## Fresh caller evidence

Both callers received only the natural named-unit invocation, `$weforge-run
REPORT-1` (Codex) or `/weforge-run REPORT-1` (Claude), with ambient runtime
stage/worker variables removed for the private fixture coordinators. Requested
caller settings were Codex `gpt-5.6-terra`/high and Claude `claude-opus-5`/high;
worker route choices are retained separately in each invocation.

Codex initial implementation run
`8da39005-94e1-47e7-a6b3-456822b4dfa8` exercised prepared, in-progress and
returned checkpoints, managed review, a returned receipt, and commit `5aea5e0`.
Interrupting only the invoking caller left its supervised stage alive; inspection
recorded that live ownership before it returned. Its later integration trial
correctly refused a fast-forward because this disposable fixture had inherited an
unrelated old `main` history. That baseline mistake is retained at
`/var/tmp/wm16-codex-continuation-events.jsonl` and is not attributed to the
candidate or counted as a successful lifecycle.

The corrected Claude fixture run is
`63defc3f-a543-485a-a3d2-ae57d4e6a5ee`. Its implementation invocation
`25cf6c64-3765-444c-9893-45ff1daadf22` made source commit `437c36d` and then
wrote/read returned checkpoint `...-3`; its continuation invocation
`26198a17-6827-4cc2-a270-8ad3358ec301` registered managed review and integrated
REPORT-1 to local fixture `main` at `fac3452`. The exact implementation transcript
is retained at
`/var/tmp/wm16-claude-fixture/.git/weforge/runs/record-6a17656d764b8e1930354f34-01ab6598fe790444/63defc3f-a543-485a-a3d2-ae57d4e6a5ee/invocations/25cf6c64-3765-444c-9893-45ff1daadf22/stdout.log`.

## Qualification result: not accepted

The Claude implementation transcript shows `git commit` completed before the
returned checkpoint was written and read back. Its roadmap was therefore dirty at
the returned checkpoint rather than committed as part of that stage. This is a
direct failure of the clarified lifecycle instruction and of the required
committed stage-owned record change. A later integration and managed review do
not repair or erase that ordering failure.

The trial also retained setup failures: an invalid pre-launch Claude session id,
one launcher started in the wrong directory, and the original inherited remote
history. The fixture was reset only after confirming no operational record had
been created; the failures remain in the caller event logs. These are evidence of
the qualification limits, not retries to be hidden.

Consequently the complete paired candidate lifecycle, bare inspection,
planning-only execution, and clean caller-interruption continuation cannot be
accepted for this frozen candidate. The next authorized qualification stage must
decide whether an additional instruction/guard repair is sufficient, freeze its
new exact bytes, and rerun the affected fresh paired cases before it can claim
acceptance. No source integration or real-target shipment was performed here.

## Recovery attempt, candidate `b2ced91`

The recovery repair committed as `b2ced91` makes the returned owning-record
change explicitly stage-owned: after returned-checkpoint readback, the stage
must commit its scoped changes, verify with `git status`, and only then submit.
It leaves `submit` read-only and adds neither automatic commits nor a cleanliness
guard. Both adapter prompts and the runtime reference carry the wording; the
focused boundary suite (53), full runtime suite, and method checks passed. A
managed specified/high review accepted the repair after its test-order finding
was fixed; retained route/result evidence is
`/var/tmp/wm16-stage-review.wohpgE/output/result.json`.

Candidate snapshot evidence is `/var/tmp/wm16-recovery-b2ced91/evidence/`:
manifest digest `474394211600cd200d4cf5818a8f7845374b3cd0bcf68fe09463c512f5740b56`.
Fresh fixture profile/path records were committed before launches.

The fresh Codex `gpt-5.6-terra`/high caller completed REPORT-1 in
`clean-fixtures/codex`: it was interrupted only after its first active managed
stage, whose supervisor survived and returned receipt 2. A fresh same-workspace
caller then completed managed review, local integration, and delivery. The run
`2eca0de8-753b-43a9-8e38-91fc4aa61666` fulfilled with delivered source bytes
matching `release/receipt.json`; its final receipt records outputs 3 and 2.

The fresh Claude `claude-opus-5`/high caller loaded the private candidate profile
and natural `/weforge-run REPORT-1` prompt but exited before creating a fixture
run or durable caller-session artifact. This is an unresolved launch failure,
not lifecycle acceptance. The separate bare-inspection and planning-only
fixtures have not been run. Therefore qualification remains unaccepted; no
claim about the required Claude or ancillary cases is made here.

## Remaining-case recovery, candidate `b2ced91`, 2026-09-19

The fresh corrected callers completed the previously missing cases. The bare
Codex caller exited 0 after read-only discovery with no registration, file
changes or delivery artifact. The planning-only Codex Run
`0c7ece8d-dd35-46de-b513-e85d1cf5cb3f` fulfilled its explicitly narrower
plan/record endpoint at receipt 4, committed only its roadmap evidence, and
performed no implementation or release work. Their durable summaries and
captured outputs are indexed in
[the dated recovery evidence](WM-16-qualification-20260919.md).

The corrected fresh Claude Run
`d1d45f5d-fad7-453d-87db-538972d7837e` reached fixture shipping with three
returned stage receipts, managed review, local integration, exact release-byte
readback and no settled barriers. It nevertheless repeated the substantive
ordering failure: delivery invocation
`8f7f37ca-3dea-4305-80fd-02340712bc6e` submitted while `docs/roadmap.md` was
dirty, then committed the returned record afterward as `135b420`. The complete
candidate assessment therefore remains **not accepted**. This is preserved as
a qualification limit, not repaired or hidden by the later fulfilled fixture
receipt. A separately authorized recovery must provide an enforceable or
demonstrably successful repair before rerunning the affected Claude case.
