# What the harnesses let a city set, besides the model and its effort

Asked by the operator on 2026-11-19 through the liaison, for model-policy's
brainstorm. Gathered the same day by two Sonnet researchers from each
harness's own documentation and, for Codex, the program installed on Babbie;
combined by the brainstorm's hand. Claude Code is 2.1.322 here.

"Not documented" means the pages read are silent, not that the answer is no.
What could not be verified is listed at the end.

**Where a control can be held.** Three places exist in both harnesses:

- *At a session's start*: a flag, an environment variable or a settings key
  that Gas City or the pack's launcher passes. The city already sets the
  model and the effort this way.
- *At an agent's start*: the call a session makes to start a subagent, which
  a hook sees and can refuse. In Claude Code the call carries the model; in
  Codex it carries the model and the effort.
- *In a managed layer*: a file outside what a session may write, which a
  session cannot override from inside (`/etc/claude-code/managed-settings.json`;
  Codex's `requirements.toml`).

## Claude Code

| Control | Where it is set | For a session | For a subagent | Spends capacity |
| --- | --- | --- | --- | --- |
| **Effort** | `--effort`, `/effort`, `effortLevel`, `CLAUDE_CODE_EFFORT_LEVEL` (wins over the rest); a subagent definition's `effort`; the Agent call's `effort` (2.1.292 on) | yes | yes | yes: higher spends more |
| Thinking on or off | `alwaysThinkingEnabled`; `MAX_THINKING_TOKENS=0` | yes | no setting of its own | yes: off spends less |
| `ultrathink` in a prompt | the prompt's own words, for one turn | yes | yes, in the prompt it is given | yes: more, that turn |
| **Fast mode** | `/fast`, `fastMode`, `fastModePerSessionOptIn`, `CLAUDE_CODE_DISABLE_FAST_MODE` | yes | not documented | yes, and outside the meter: a higher price per token, and on a subscription it is charged to usage credits, not to the allowance |
| **The long context window** | the model's `[1m]` suffix; `CLAUDE_CODE_DISABLE_1M_CONTEXT=1` | yes | by its model | yes: every request reads the whole history again, so a longer one costs more per request. No higher rate past 200,000 tokens, except Haiku past 100,000 |
| Compaction | `CLAUDE_AUTOCOMPACT_PCT_OVERRIDE`, `CLAUDE_CODE_AUTO_COMPACT_WINDOW`, `modelSettings.autoCompactWindow`, `idleCompaction` | yes | `autoCompactWindow`, lower only | both ways: earlier compaction costs a summary and makes later requests smaller |
| Output cap | `CLAUDE_CODE_MAX_OUTPUT_TOKENS` | yes | not documented | lower spends less |
| Prompt caching | `DISABLE_PROMPT_CACHING` and its per-model forms; `promptCacheTtl`, `CLAUDE_CODE_PROMPT_CACHE_TTL` | yes | `subagentPromptCacheTtl` | off spends sharply more; a one-hour life costs more to write and keeps an idle session's cache warm |
| **How many subagents at once** | `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` (20) | yes | n/a | bounds spending in parallel |
| How deep subagents nest | `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH` (3) | yes | n/a | bounds fan-out |
| **Workflows** | `workflowSizeGuideline` (under 5, 10 or 50 agents; advisory), `disableWorkflows`, `CLAUDE_CODE_DISABLE_WORKFLOWS=1` | yes | n/a | yes: spending follows the number of agents |
| **Ultracode** | `/effort ultracode`, `--effort ultracode`, the `ultracode` setting | yes | n/a | yes: a workflow for every substantial task |
| Agent teams | `CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=1`; off unless set | yes | no | yes: each teammate is a whole session |
| A subagent's turn limit | a definition's `maxTurns`; `--max-turns` in print mode | print mode | yes | lower spends less |
| A spending cap | `--max-budget-usd`, print mode only, from an estimate | print mode | counted in the parent's | a cap |
| A subagent's load | a definition's `tools`, `disallowedTools`, `omitClaudeMd`, `skills` | n/a | yes | fewer tools and less preloaded text make each request smaller |
| **A second model: the advisor** | `/advisor`, `advisorModel`, `--advisor`, `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` | yes | inherits it | yes, at the advisor's own rate |
| A second model: the fallback | `--fallback-model`, `fallbackModel` | yes | not documented | by the fallback's rate |
| `opusplan` | a model alias: Opus in plan mode, Sonnet otherwise | yes | no | each switch starts a cold cache |
| **What an alias means** | `ANTHROPIC_DEFAULT_OPUS_MODEL`, `_SONNET_MODEL`, `_HAIKU_MODEL`; the Haiku one also serves background work | yes | yes | by the model it names |
| Retries | `CLAUDE_CODE_MAX_RETRIES` (10) | yes | yes | more requests |
| Tool definitions and results | `ENABLE_TOOL_SEARCH`, `MAX_MCP_OUTPUT_TOKENS` | yes | yes | deferring tools and capping results spend less |
| Web search | the WebSearch tool; a deny rule turns it off | yes | yes | up to eight searches a call |
| Auto memory | `autoMemoryEnabled`, `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1` | yes | n/a | a little, in every session's opening |
| Which models may run at all | `availableModels`, `deniedModels`, managed | yes | substituted, not refused | a restriction, not a spend |

A hook sees a subagent's start with its model, a Workflow's start (not
documented: each agent inside it), a change of the session's model
(`PreModelSwitch`) and an edit to a settings file (`ConfigChange`).
Environment variables and most settings keys are not shown to hooks; they
are held by setting them where the session starts.

The documentation itself names what moves spending most after the model and
effort: a long context, subagents and workflows, and teammates.

## Codex

| Control | Where it is set | For a session | For a sub-agent | Spends capacity |
| --- | --- | --- | --- | --- |
| **Effort** | `model_reasoning_effort`, `-c`, a profile; `plan_mode_reasoning_effort` in plan mode; `spawn_agent`'s `reasoning_effort`; `agents.default_subagent_reasoning_effort`; a custom agent file's own | yes | yes | yes: higher spends more |
| **Service tier and fast mode** | `service_tier`; `features.fast_mode`, `features.ultrafast_mode` (both on here) | yes | probably inherited; unverified | not stated in what was read: `fast` asks for the priority tier, and what that does to the allowance is to be confirmed |
| Verbosity | `model_verbosity` | yes | not stated | not stated; lower likely writes less |
| Reasoning summaries | `model_reasoning_summary` | yes | not stated | not stated |
| **Context and compaction** | `model_context_window`, `model_auto_compact_token_limit` and its scope, `model_post_turn_compact_threshold_percent` | yes | not stated | a larger window and later compaction carry more in every request. The city's record has Codex's models costing more past 256,000 tokens; the pages read do not say so |
| Tool results | `tool_output_token_limit`; a server's `output_token_limit` | yes | not stated | lower spends less |
| Fixed opening text | `project_doc_max_bytes`, `skills.max_context_tokens` | yes | not stated | caps what every request carries |
| **How many sub-agents at once** | `agents.max_concurrent_threads_per_session` | yes | n/a | bounds spending in parallel |
| The default model for a sub-agent | `agents.default_subagent_model`, used when the call names none and before the parent's; a custom agent file's own model outranks both | n/a | yes | by the model it names |
| Sub-agents at all | `agents.enabled`, `features.multi_agent` | yes | n/a | off removes the tool |
| How much history a sub-agent copies | `spawn_agent`'s `fork_turns` | n/a | yes | unverified; likely more with more turns |
| **A second model: review** | `review_model`, for `/review` | yes | n/a | by its rate |
| Second models: memory work | `memories.extract_model`, `memories.consolidation_model`, its service tier, and the switches and limits beside them; off here | yes | n/a | background work, by those models' rates |
| Web search | `web_search`: disabled, cached, indexed or live | yes | not stated | not stated |
| A goal's token budget | `goals.max_goal_token_budget` | yes | n/a | a cap |
| Retries | a provider's `request_max_retries`, `stream_max_retries` | yes | yes | more requests |

A hook sees a sub-agent's start with its model and effort and can refuse it;
no hook sees a configuration key. Of all the rows, the managed layer can
restrict only the feature switches (fast mode among them), the web search
modes and the servers; no key was found there that restricts a model or an
effort. Codex's own documentation calls its tool hooks a guardrail, not a
complete enforcement boundary.

Each turn of a Codex session records the model and effort that ran, and each
token count records the allowance's window with its used share and reset.

## What moves spending most, after the model and effort

1. **Fan-out**: how many agents one request becomes (subagents at once,
   workflows, ultracode, teammates). Both harnesses.
2. **Speed tiers**: Claude's fast mode costs more per token and, on a
   subscription, is charged outside the allowance. Codex's is unconfirmed.
3. **Context**: the long window and when a session compacts. Every request
   reads the whole history.
4. **Second models**: an advisor, a fallback, a review or memory model that a
   session brings in beside its own.

## Not verified

Claude Code: whether a hook sees each agent of a workflow, a teammate's
start, or fast mode in a subagent; the compaction default. Codex: what the
service tier does to the allowance; any price change past a context size; a
key in the managed layer for a model or effort; `agents.max_depth`; limits on
`codex exec`; the last sixth of the configuration reference, which was not
read.
