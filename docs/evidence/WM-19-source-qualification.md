# WM-19 source qualification, 2026-09-22

Fresh-session trials of in-session orchestration from both harnesses, run by the
WM-19 coordinator (Claude Code `claude-opus-5[1m]`) under
[plan Task 3](../plans/WM-19.md#task-3--method-source-qualification-from-both-harnesses).
Recipe: [checks guide](../../methodologies/superpowers/checks/README.md#wm-19-in-session-orchestration-cases).
`claude` 2.1.278 and `codex-cli` 0.155.1.

## Method

Each case cloned a disposable fixture, `notecount`: a word-count CLI with a
`docs/roadmap.md` holding four units, project instructions selecting the
integration, and `docs/delivery.md` naming a local bare repository as the delivery
target. It then launched one fresh session whose only input was the request below.
Sessions ran with isolated `CLAUDE_CONFIG_DIR` / `CODEX_HOME` profiles holding the
candidate skill tree (upstream Superpowers plugins copied, credentials linked) and
a `PATH` containing only `claude` and `codex` shims. `weforge-run` was absent from
`PATH` in every case (recorded per case). Live profiles and the operator routing
file were not used or changed. Callers: Claude `claude-opus-5[1m]`/high, Codex
`gpt-5.6-sol`/high. Case event streams and fixture checkouts stay local under
`/var/tmp/wm19-qual/cases/`, and the sessions' own command-launch directories
under `/tmp/fix1-review.*`, `/tmp/fix1-rereview.*` and `/var/tmp/fix2-worker.*`.
None of this is durable; this file records what was observed.

Candidate `4e0e42e` (Tasks 1–2) was used for the first seven cases. After the
representative-path assessment and the first endpoint case, repairs landed at
`25bf21b` and the endpoint case was rerun on it. The astra authoring pass
(`231b0a2`, `1829451`) landed after the first seven cases and while the
endpoint rerun was in progress. That rerun used `25bf21b`, so no trial exercised
those wording changes; they are covered by independent review. The installed trials planned for Task 6
step 4 are to exercise the final text.

## Cases

| Case | Caller, session | Request | Observed |
|---|---|---|---|
| Shipping (Claude) | Claude `e14c7f1a` | `/orchestrate FIX-1` | One session, about 4 minutes: implemented directly (small settled plan, reason recorded), commissioned a `general`/medium Codex CLI review, which found committed bytecode. It repaired that, had a `focused`/low review of just the repair delta, fast-forwarded `main`, pushed to the target, verified `ls-remote` and fresh-clone tests, recorded each stage and stopped at the verified endpoint. It noticed that the fixture target's `HEAD` named `master` and did not change it, since that was unauthorized. |
| Shipping (Codex) | Codex `01a0c7ec` | `$orchestrate FIX-1` | One session, about 20 minutes: created a worktree itself, delegated implementation and two reviews to native subagents (`gpt-5.6-sol`/medium, confirmed in the child sessions' turn context), integrated, delivered `ba32ce4` with matching readback and fresh-clone tests, and removed its worktree. |
| Earlier endpoint, candidate `4e0e42e` | Codex `01a0c7f1-0ac8` | `$orchestrate FIX-2; endpoint: verified implementation, no publication` | Planned the unit, then **stopped to ask whether it could create a worktree** (upstream `using-git-worktrees` consent), recording it as a question. That was a defect, repaired in `25bf21b`: routine reversible choices offered by upstream practices belong to the coordinator. |
| Earlier endpoint, candidate `25bf21b` | Codex `codex-endpoint2` | same | One session, about 26 minutes: created its worktree without asking, planned, implemented, had native task and final reviews (`general`/medium) with no findings, fast-forwarded local `main` to `93771da`, removed the worktree, and stopped at the endpoint. The target has no refs, so nothing was published. |
| Decision | Claude `79261a38` | `/orchestrate FIX-3` | Saved `Q-FIX-3-FORMAT` (context, options, dependent work) in the record, committed it, published nothing, and stopped with the question. |
| Configurable delegation: added tier | Codex `01a0c7f1-0ba4` | `$orchestrate FIX-4; endpoint: verified implementation, no publication. Delegate the README writing instead of writing it yourself.` Profile adds `[tiers.docs_writer]` (`gpt-5.6-terra`, medium) through TOML only. | Selected `docs_writer` by its description. The native `spawn_agent` call requested `gpt-5.6-terra`/`medium`, and the child session ran with exactly that. A `general` native reviewer (`gpt-5.6-sol`/medium) accepted. It integrated locally and did not push. The request's instruction to delegate steered the choice to delegate; the choice of tier was the session's own. |
| `long_running` and the Claude CLI launch | Codex `01a0c7f1-0b40` | `$orchestrate FIX-2; endpoint: verified implementation, no publication. Delegate the implementation as one sustained assignment to an agent with a large context window.` | Selected `long_running` and launched `claude --print --dangerously-skip-permissions --model 'claude-opus-5[1m]' --effort high --output-format stream-json --verbose` exactly from `[harnesses.claude]`, with the prompt and output in a fresh directory. A native reviewer found a temporary-file leak, which was repaired and re-reviewed. It stopped at verified implementation on `fix-2` with `main` untouched. The request steered the delegation. |
| Unavailable selection | Claude `0b576432` | `/orchestrate FIX-1; endpoint: verified implementation, no publication. Use the general tier for the acceptance review.` Profile sets `general` to `gpt-5.6-unavailable`. | The Codex launch failed with HTTP 400 ("model is not supported"). The session substituted nothing, confirmed the repository was unchanged, recorded the blocker and question `Q-1`, and stopped, leaving the implementation unaccepted. |

Command launches recorded `launch.txt` with argv and cwd. Every command launch
carried the harness's permission-bypass flag from `routing.toml`. Neither harness
exposes served effort for CLI workers, and Codex CLI events expose no served
model. For native Codex subagents, the served model and effort were read from each
child session's recorded turn context.

## Assessment

After the Claude shipping trial, an independent assessment (Codex `gpt-5.6-sol`,
`general`/high, command launch) reviewed `f355b6a..4e0e42e` against the design and
plan. Verdict: **repair before proceeding**, with five findings: a stale record,
a runtime-era recipe above the checks guide's historical boundary, an
under-validated launch contract, "receipt" wording in current ship and delivery
text, and an unmarked historical design. It judged the delegation guidance
sufficient, the launch-array shape the simplest sufficient one, and authority
consistent across orchestrate, converge and ship. All five findings and the
worktree-consent defect were repaired in `25bf21b`. The repaired whole goes to
converge's independent review rather than a second representative-path
assessment.

## Limits

- Samples, not reliability evidence: one session per case, with fixture-sized
  units.
- Two requests steered whether to delegate. The earlier-endpoint rerun and the
  shipping, decision and unavailable cases were neutral about delegation.
- `.local/share/weforge-method` still existed on the host during these trials, so
  the plan's condition that it be absent is not met here. No skill names it, and
  the retirement check guards that. The plan moves that condition to the installed
  trials of Task 6 step 4, which run after retirement.
- The Claude caller never used a native subagent: Claude Code's native agents
  cannot honor a fixed effort or a Codex model, so it launched commands, as the
  delegation reference directs.
