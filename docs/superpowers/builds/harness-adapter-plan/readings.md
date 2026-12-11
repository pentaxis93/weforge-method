# harness-adapter: what the plan established

Read on Babbie on 2026-12-11 by the plan's hand, from the host's own files and
commands, with no agy turn and nothing written outside this directory: agy
1.5.20, Gas City 1.5.1 with the pack's series (its source read at v1.5.1,
`4f698fe2`), WeForge's city as it stood that day. The plan cites each fact as
"fact <n>". The fixtures beside this file were reduced from the host's records
with every prompt, answer, thought, path and tool argument taken out.

1. **agy's models.** `agy models`, which starts no conversation, lists twenty
   entries on standard output, each a slug and a display name separated by a
   tab; the line `Fetching available models...` goes to standard error: Gemini 4 Neon and Hydrogen at low,
   medium, high and xhigh; Gemini 4 Carbon at low, medium and high; three
   orchestrators (`gemini-pro-orchestrator-neon`, `gemini-pro-orchestrator`,
   `gemini-pro-orchestrator-argon`); Claude Opus 5.5 and Claude Sonnet 5.5 at
   low, medium and high. It lists no GPT model. Fixture:
   `fixtures/agy-models.txt`.
2. **agy's record of a conversation.** Each conversation keeps
   `brain/<id>/.system_generated/logs/transcript_full.jsonl` under
   `~/.gemini/antigravity-cli/`. A line is a step with `step_index`, `source`
   (`USER_EXPLICIT`, `MODEL`, `SYSTEM`), `type`, `status`, `created_at` and,
   on a step a model answered, `model` (the slug, its effort in the name),
   `input_tokens`, `output_tokens` and `cache_read_tokens`. No field counts
   cache written. Fixture: `fixtures/agy-transcript-single.jsonl`.
3. **A recipe's steps do not name their role.** In a run of Orchestrator
   (Neon) at its defaults, the planner's steps (`gemini-4-neon-high`) and the
   executor's (`gemini-4-hydrogen-high`) are both of type `PLANNER_RESPONSE`,
   and no other field tells them apart. The executor's steps came after the
   planner's step that called `exit_plan_mode` and a `SYSTEM_MESSAGE` step.
   The spec's Antigravity adapter, item 16, assumed that each step names the
   role that spoke; the plan's Decision 9 takes the order of the steps
   instead. Fixture: `fixtures/agy-transcript-recipe.jsonl`.
4. **agy's own record of conversations by directory.** `history.jsonl` has a
   line for each prompt with `timestamp` (milliseconds since the epoch),
   `workspace` and, on most lines, `conversationId`; some lines carry a `type`
   (`slash_command`) and some no conversation. `conversation_summaries.db`, a
   SQLite file, holds each conversation's `workspace_uris` and
   `last_modified_time`; the crate has no SQLite reader and adds no crate
   (weforge-commons ADR 0014), so `ran` reads `history.jsonl`. Fixture of the
   four line shapes: `fixtures/agy-history-shapes.jsonl`.
5. **Gas City's key for a session's conversation.** The prime hook writes
   the session bead's `session_key` from `ANTIGRAVITY_CONVERSATION_ID` only
   while the key is empty (`cmd/gc/cmd_prime.go`, the guard on
   `info.SessionKey`); Gas City clears it at a fresh wake, a drain or a reset
   (`internal/session/chat.go` sets it to the empty string as stale resume
   metadata), and the next conversation's first call writes it again. The
   key on the bead at any moment names the conversation then in force. A
   session bead is a wisp, which the store does not version: `bd history`
   reads no metadata, and `dolt_history_wisps` holds no row of it, while a
   work bead, an issue, keeps every version in `dolt_history_issues` (read
   with `gc bd sql`). So nothing keeps a session's past keys, and Decision 10
   has the pack keep them. The plan first read the guard as a single capture;
   the first review of the plan corrected it, and the second showed that the
   store keeps no history of it.
6. **Gas City's record of model calls.** `.gc/usage.jsonl` in the city has a
   line per model call of the sessions it runs on Claude Code and Codex, with
   `at`, `model`, `provider`, `session_id`, `run_id`, `worker`, `kind`,
   `input_tokens`, `output_tokens`, `cache_read_tokens`,
   `cache_creation_tokens`, `cost_usd_estimate`, `upstream_req_id` and
   `idempotency_key`. It has no line for Antigravity.
7. **What a build's review leaves in the store.** Each attempt of the
   superpowers code-review loop is a bead titled "Run Superpowers code review
   until approved" with `gc.attempt` (the round, from 1), `gc.outcome`
   (`pass`), `code_review.verdict` (`done` or `iterate`), one verdict per lane
   (`code_review.review_verdict` for `superpowers.code-reviewer`,
   `code_review.gap_verdict` for `superpowers.code-quality-reviewer`, each
   `approve` or `iterate`), `gc.run_target`, `gc.root_bead_id` and
   `gc.step_id`. The review report's front matter (`gc.build.review.v1`) names
   its workflow and attempt and no revision.
8. **Gas City's events for a session.** The city's event log
   (`.gc/events.jsonl`, archived weekly beside it as `.gz`) carries
   `session.woke` and `session.stopped` among its session events.
9. **agy's state directory** holds, beside `brain/`, `history.jsonl`,
   `settings.json` and the sign-in, the directories `implicit/` (one `.pb`
   file per conversation, about a hundred), `annotations/` (one `.pbtxt` per
   conversation), `mcp/`, `daemon/`, `conversations/` (one SQLite file per
   conversation) and `cache/`. Whether `implicit/` is a memory carried across
   conversations is Task 1.5's to establish.
10. **The city's names for Antigravity.** `city.toml` declares
    `[providers.antigravity]` on `builtin:antigravity` with `option_defaults
    = { model = "gemini-4-neon-high" }` and no effort; `capacity.toml` names
    the same subscription's entry `gemini`, with `reader = "agy-usage"` and a
    meter `gemini:Five-hour` within it, and holds no Gemini model in any class.
