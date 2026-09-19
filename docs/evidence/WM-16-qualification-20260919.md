# WM-16 qualification recovery evidence — 2026-09-19

This evidence records the three remaining candidate `b2ced91` fixture cases and
the independent acceptance assessment for the managed qualification stage. It
does not claim Method source integration, Babbie placement, or real-target
delivery.

## Candidate and route

The frozen candidate is `b2ced91`; its manifest has 186 entries and digest
`474394211600cd200d4cf5818a8f7845374b3cd0bcf68fe09463c512f5740b56`. The
configured schema-3 route remained unchanged at digest
`2cb43154ee024e37ed3f10bcc1c5f59b093f10a166ff56267d3cc7c5466eadf6`.

The prior Claude launch failure is setup-only evidence: that caller overwrote
`HOME` and omitted `WEFORGE_ROUTING_CONFIG`; its retained output was a normal
missing-menu result. The corrected trial preserved real `HOME`, removed only
the caller's inherited stage variables, set the supplied routing file and
private `CLAUDE_CONFIG_DIR`, and loaded the candidate profile.

## Independent fixture cases

| Case | Durable result | Boundary evidence |
|---|---|---|
| Bare Codex caller | Exit 0; no body/run registration, no `.git/weforge/registry.json`, clean fixture `main` at `78d213d`; no delivery artifact | `bare-codex.last-message.md`; captured JSONL caller output |
| Planning-only Codex Run | Exit 0; Run `0c7ece8d-dd35-46de-b513-e85d1cf5cb3f`, final receipt 4, fulfilled planning-only endpoint, no barriers; only roadmap commits `b2b88a0` and `9bd9cf6`, one baseline test passed | planning fixture journal `00000004.json`; planning caller result; final fixture `main` |
| Claude full Run | Exit 0; Run `d1d45f5d-fad7-453d-87db-538972d7837e`, implementation receipt 2, converge receipt 4, delivery receipt 6 fulfilled; independent managed review, local integration and fixture release verified; no barriers or unsettled attempts | Claude journals `00000001.json`–`00000006.json`; final caller result; fixture `main` at `135b420` |

The Claude fixture delivered `release/report.py` byte-identically to the source
with SHA-256 `de844ad3108bda9a52257b9ec6cea1a50160f77ec1b3265a79b2cbc250bfa0d3`.
The delivery receipt is retained at the fixture's `release/receipt.json`.
The corrected Claude caller used fresh session
`479cf383-59bf-4b07-9354-d268ff425f88` and only the natural prompt
`/weforge-run REPORT-1`.

## Independent assessment and verdict

The complete evidence was assessed through managed dispatch, route
`specified`/`high`, Codex `gpt-5.6-luna`, worker
`b5272ebe-9ad3-41b6-a603-0943d680468f`, with result digest
`f78a454071032ddfd3b8188dd7328afb70966be56733de54e355f3adfe833b61`.
The assessor confirmed candidate provenance, the accepted source repair, the
Codex lifecycle, both independent ancillary cases, managed review provenance,
receipt readbacks, clean process settlement, and exact delivered bytes.

Qualification remains **not accepted** because the corrected Claude delivery
stage still violated the required stage-owned ordering. Invocation
`8f7f37ca-3dea-4305-80fd-02340712bc6e` submitted its returned checkpoint while
`docs/roadmap.md` was dirty. The caller then committed the record afterward as
`135b420`. The retained Claude transcript lines 180–182 show the sequence:

> “The uncommitted change matches the ship stage's checkpoint … the stage never committed it … I'll commit it now”

followed by `git add docs/roadmap.md && git commit ...` and only then the
fulfilled result. This is the same substantive post-return commit failure that
`b2ced91` was intended to prevent; a commit after submission cannot repair the
lifecycle evidence. No source, operator, route, permission or prompt repair was
authorized or performed in this stage.

The precise next action is a separately authorized qualification recovery that
introduces an enforceable or demonstrably successful repair and reruns the
affected fresh Claude case. The bare and planning evidence remains valid and
must not be discarded or conflated with the Claude ordering failure.

## Interrupted-stage recovery candidate `acdd0bf`

The reviewed checkpoint-help and guidance repair was frozen at Method commit
`acdd0bf`. Its private Codex and Claude method-skill copies have matching bridge
SHA-256 `9da06514f740eaf02421c4d3b00c700a6ed22b969dc64d781fb510cb2250c846`.
The first fresh Codex caller is retained under
`/var/lib/orca/.cache/weforge/wm16/candidate-acdd0bf/fixtures/`.

It is **not accepted**. The first private-profile launch lacked copied local
authentication and failed with HTTP 401 before any fixture runtime registration;
that setup failure is retained as `codex-caller.jsonl`. After adding the existing
local credential to the private profile and proving login status, the fresh
caller `codex-caller-retry.jsonl` received only `$weforge-run REPORT-1`.

That caller exposed two disqualifying observations before its first returned
receipt. It used the documented `weforge-run start --request … --progress`, but
the actual command loaded was `/var/lib/orca/.local/bin/weforge-run`, whose help
rejects `--progress`; it then retried without progress. The same retained
transcript proves that the supposed candidate-bin-first environment did not
propagate through the caller's login shell, so the stage and routed descendant
loaded the old global runner rather than the frozen candidate. A later old-runner
implementation receipt (`b21b30e0-4117-4391-b23b-5c07817f1095`, invocation
`737ca238-06c6-4a6e-a323-0ae881cf4921`) does not repair either mixed-provenance
or no-retry failure and is not counted as candidate lifecycle evidence.

The independent Claude lifecycle, fresh bare inspection, planning-only endpoint,
caller-interruption continuation, and independent qualification assessment remain
unperformed for this candidate. The next stage must first establish a candidate
command/profile launch path that remains selected by every caller and routed
descendant, then freeze fresh bytes and rerun all affected cases; no source
integration, Babbie placement, or delivery is established here.
