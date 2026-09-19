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
