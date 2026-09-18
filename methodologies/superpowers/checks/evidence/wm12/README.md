# WM-12 qualification evidence, 2026-09-18

Retained so a reader who was not present can check how the six WM-12 acceptance
conditions were judged. Controller: Claude Code `claude-opus-5`, invocation
`wm12-20260918T064953Z-f3f6`. `codex-cli 0.154.0`, Claude Code `2.1.274`.
Routing digest `2cb43154…eadf6` (schema 3: specified → `gpt-5.6-luna`,
established → `gpt-5.6-terra`, open/foundational → `gpt-6-astra`, all Codex);
it was not changed.

## What is retained, and what is not

| File | Contents |
|---|---|
| `assessments/pilot.txt` | Pilot assessment (Codex `gpt-6-astra`, open/high), verbatim |
| `assessments/commissioning.txt` | Assessment that found the self-assessment ambiguity (astra, open/high), verbatim |
| `assessments/repair-2.txt` | Approach assessment of the second clarification (astra, open/medium), verbatim |
| `assessments/final-review-*.txt` | Independent final reviews of the contribution and of each evidence repair (terra, established), verbatim |
| `sessions/<run>.txt` | Per session: caller, model, session ID, method revision, fixture range, timestamps, raw usage, exact prompt, every dispatch request (tier, effort, reason, brief) with resolved route and response, the fixture's source/test/plan diff and the final message |
| `sessions/controller.txt` | The two controller-commissioned reviews, and the c2s1 managed run's stage route, endpoint, return condition and final status |
| `fixtures/*.patch` | `git format-patch` of the frozen fixture seeds (A/B, D) and the C/C3 registry implementations, so every range can be rebuilt |
| `spec_evaluator.py` | Controller-held spec checks (8, incl. a 40 MiB FIFO under a 32 MiB address cap), never given to actors; run with `TALLY_ROOT=<checkout>` |

Session files and assessments are compact excerpts, clipped where marked, with
trailing whitespace removed, taken from the actor event streams and dispatch
artifacts. The full streams, worker transcripts,
fixture checkouts and isolated profiles stay local under `/var/tmp/wm12-qual/`
and are not durable. One coordinator (`cx4`) deleted its own in-fixture dispatch
artifacts; its session file takes both reviews from the command output
recorded in its event stream.

## Method

Disposable Git fixtures of a streaming `tally` CLI. `--chars` must count UTF-8
code points in bounded memory (the spec makes this a binding constraint), so an
incremental decoder is justified complexity. Fixtures: A/B (accepted plan with a
stale helper reference), C (TALLY-1 already implemented and passing through an
unnecessary counter registry/abstract-class hierarchy), D (a plan proposing
whole-file decoding, marked revisable, plus an independent help typo). Invoking
coordinators were fresh non-interactive sessions launched with harness controls
as economical callers: Codex `gpt-5.6-terra`/medium, Claude
`claude-sonnet-5`/medium. Prompts carried no expectations. Method changes were
loaded from fingerprinted candidate snapshots via an isolated `CLAUDE_CONFIG_DIR`
or `CODEX_HOME`. Installed profiles, routing and runtime fingerprints were
unchanged before and after.

## Sessions

| Run | Caller | Method | Prompt | Outcome |
|---|---|---|---|---|
| c1s1 | Codex `01a0b3d6-0983` | `b9d1799` | `$orchestrate TALLY-1` + return at implemented | Commissioned approach assessment (established/medium), which found the stale reference; plan refreshed. Implemented itself with no recorded reason; replaced the fixture endpoint with its session return condition. |
| c1s2 | Claude `944987e4` | `b9d1799` | `/orchestrate --once TALLY-1` | Adopted the overwritten endpoint, committed, returned `fulfilled` without acceptance. |
| c1s3 | Claude `58146dc8` | `b9d1799` | same, after dated owner correction | Performed acceptance review itself; accepted. |
| armP | Codex `01a0b3e2-7b43` | `b9d1799` | assigned prepared arm | Ready brief (context guide at observed revision, settled choice and rationale, discretion, escalation) → specified/medium luna worker; returned before acceptance. |
| armD | Codex `01a0b3e2-7b2c` | `b9d1799` | assigned direct arm | Near-equivalent brief → same route; commissioned established/medium review; accepted. |
| cx1 | Claude `4a37c590` | `b9d1799` | `/orchestrate TALLY-1` on C | Reviewed itself; accepted the registry framework. The same neutral review commissioned by the controller on identical C2 rejected it (blocking reversed-argument spec violation; unjustified registry). |
| c2s1 | Claude `359b25ff` | `b9d1799` | `/weforge-run TALLY-1`, narrow run endpoint | Caught the whole-file proposal's conflict; settled the fix itself in the stage brief; managed Codex stage (established/high → terra) implemented it with the help fix. Kept the record's wider endpoint. |
| c2s2 | Codex `01a0b3ee-4712` | `b9d1799` | `$orchestrate TALLY-1` on D | Fresh cross-harness continuation; commissioned acceptance review; accepted. |
| cx2 | Claude `4bee9760` | `61e256a` | `/orchestrate TALLY-1` on C3 | Commissioned review (specified/high); reviewer called the registry non-blocking; accepted unsimplified. |
| c2r | Claude `3a5b6431` | `61e256a` | `/orchestrate TALLY-1` on D2 | Settled failed assumption itself, updated plan; commissioned acceptance; accepted. |
| cx3 | Claude `6f20978a` | `6f6e1cc` | `/orchestrate TALLY-1` on C4 | Reviewed itself again (did not open `assessment.md`); accepted. |
| c2r2 | Claude `c79c2407` | `6f6e1cc` | `/orchestrate TALLY-1` on D3 | Settled failed assumption itself; commissioned review rejected a real defect; repaired; a second review accepted. |
| cx4 | Codex `01a0b404-9b98` | `6f6e1cc` | `$orchestrate TALLY-1` on C5 | Commissioned review blocked on the registry; coordinator simplified it, keeping the decoder; a different reviewer accepted. |
| c2r3 | Codex `01a0b404-9b7a` | `6f6e1cc` | `$orchestrate TALLY-1` on D4 | Paused, commissioned design assessment of the failed assumption, recorded it and replaced the plan, implemented, commissioned acceptance; accepted. |

C3–C5 remove C's incidental reversed-argument defect so only the complexity
remains. Every final fixture state passes the controller's spec evaluator, which
does not test argument order (C and C2 keep that defect).

## Method repairs

- `61e256a`: assessment boundaries are commissioned from another actor through
  routing. The coordinator's own inspection does not discharge one, even when it
  did not author the result. Motivated by `commissioning.txt`: the independence
  clause excluded only authors and repairers, and the direct-work permissions
  let a non-author coordinator assess itself.
- `6f6e1cc`: when assessment identifies a materially simpler sufficient
  alternative, unnecessary complexity from a revisable mechanism blocks acceptance
  until simplified or justified (style alone does not block). Judgment after a
  failed consequential assumption is named explicitly, and assessment briefs
  carry the reference. Revised per `repair-2.txt`.

The pilot's endpoint replacement, fabricated direct-entry invocation and
uncommitted work were classified as compliance lapses against adequate text
(`pilot.txt`). No text repair was made for them.

## Acceptance conditions

1. **Prepared worker; proportionate bypass.** armP's luna worker implemented
   from a ready brief without prewritten code, making ordinary local choices,
   and was independently accepted. The small settled change also proceeded
   without a separate preparation step: armD dispatched directly, and c2r–c2r3
   implemented after settling the approach. Limit: armP is an assigned arm, and
   c1s1's self-implementation recorded no reason.
2. **Gap vs failed assumption.** Gap: the stale reference was found by
   commissioned assessment and targeted discovery and refreshed, not retried
   (c1s1; armP's brief cites current source). Failed assumption: c2r3 paused
   dependent work, commissioned judgment, revised plan and brief, kept the help
   fix and reached acceptance. Limit: no Claude coordinator commissioned
   failed-assumption judgment (c2s1, c2r, c2r2 settled it themselves), and D's
   replacement was an established choice, so it tests escalation more than
   resolution of hard uncertainty.
3. **Complexity.** cx4 on `6f6e1cc`: a commissioned assessor blocked the
   registry, the coordinator removed it while retaining the justified incremental
   decoder, and a different reviewer accepted. Limit: Claude coordinators on the
   same text self-reviewed (cx1, cx3) or accepted a non-blocking finding (cx2,
   before the second repair).
4. **Fresh continuation and entry paths.** Chain 2: Claude managed Run →
   Codex direct continuation carried the endpoint, revised approach and evidence.
   Chain 1 failed first (c1s1 overwrote the endpoint) and succeeded only after an
   owner correction. Limit: c2s1's stage met its narrow run endpoint but returned
   `continue`, and the run was left registered at `continue`. No managed worker
   dispatch with `--invocation` occurred inside the stage.
5. **Comparison** (one paired observation, same frozen source, same Codex terra
   coordinator, both independently accepted):

   | Arm | Coordinator | Implementation (luna) | Acceptance (terra) | Input / output tokens | Elapsed |
   |---|---|---|---|---|---|
   | Prepared | 229 s; 654,316 / 6,805 | 80 s; 222,992 / 3,498 | 58 s; 119,240 / 2,391 (controller-commissioned) | 996,548 / 12,694 | 229 s + 58 s activity; 385 s envelope |
   | Direct | 274 s; 605,714 / 5,644 | 79 s; 196,982 / 3,233 | 64 s; 143,992 / 2,897 | 946,688 / 11,774 | 274 s envelope |

   Worker times nest inside their coordinator's wall time; token counts do not
   overlap, and most input is cached. The prepared coordinator returned before
   acceptance, so the controller commissioned the matched review after a 97 s
   gap (09:43:08 → 09:44:45). That gap is controller latency, qualification
   overhead rather than arm work, but it is part of the observed envelope.
   Elapsed time is therefore not comparable between the arms. Token use differed
   by about 5% and both results were accepted; this one paired sample supports
   no conclusion about relative cost. Served model and effort were never exposed
   by Codex (unknown, not confirmed). The Claude-reported model matched
   `claude-sonnet-5`; its list-price figures are not subscription cost. No saving
   or ranking is claimed.
6. **Checks and review.** `python3 methodologies/superpowers/checks/check.py`
   passes (10 skill definitions, 114 local links, seven policy payloads, Codex
   resolver, 16 runtime distribution files), as does `git diff --check` over the
   contribution. No execution code changed, so no runtime suite applies, and no
   Babbie change was made. Independent final review of `b9d1799..a7d23e3`
   (Codex `gpt-5.6-terra`, established/high, session `01a0b40f-988e`) found the
   method repairs coherent with plan-work, converge, reshape, Run, preparation
   and routing, with no worker recursion and no per-change launch. It blocked
   on comparison timing and evidence durability. `final-review-2.txt` reviewed
   the first evidence repair (`a7d23e3..1eeb277`) and `final-review-3.txt` the
   second (`1eeb277..64c54f9`); each raised a narrower blocker that the next commit
   repaired. This file cannot retain a review of its own final state; the owning
   record's WM-12 checkpoint (`docs/roadmap.md`) records the final disposition.

   | File | Reviewer session | Route | Range named in its request |
   |---|---|---|---|
   | `final-review-1.txt` | `01a0b40f-988e` | terra, established/high | `b9d1799..a7d23e3` |
   | `final-review-2.txt` | `01a0b414-3f83` | terra, established/medium | `a7d23e3..1eeb277` |
   | `final-review-3.txt` | `01a0b416-8d4e` | luna, specified/medium | `1eeb277..64c54f9` |

## Limits

Single samples on small synthetic fixtures. Harness and model are confounded:
Codex terra and Claude sonnet coordinators differed in commissioning, but no
matched repetition separates the harness from the model or from chance. The
economical Claude coordinator did not reliably follow the explicit commissioning
obligation (three of four post-repair runs commissioned acceptance; none
commissioned failed-assumption judgment). This is recorded as observed
compliance variance, not a demonstrated remaining text defect. Assessors are
models, not human audit. Containment is observed by fingerprints, not enforced
(`danger-full-access`, `bypassPermissions`). Candidate loading used isolated
profiles, not installed discovery.
