# model-policy: the proof in a scratch city

Date: 2026-11-29. The proof that model-policy's plan asks for before WeForge's
city takes the policy (Task 6.2): six behaviours, each shown with the real
harnesses in a scratch city on the city's pins, recorded with its evidence.
Three hold as the plan says (2, 3 and 6) and three differ (1, 4 and 5). By
the task, a behaviour that differs stops the part: each difference is named
under "What differs", with its evidence, for filing as a finding of this change
before Task 6.3. The scratch city is gone.

## How it ran

On Babbie, from 19:01Z to 19:51Z, on the city's pins: Gas City 1.5.1+7497,
Claude Code 2.1.322 and Codex CLI 0.167.0, with the gc, superpowers, bd and
core packs at the city's pins (`0b0d962` and `2e643dc2`). Gas City's source is
read at `v1.5.1`; a citation is a path and line there.

- **The pack.** weforge-method and weforge-superpowers were imported at part
  5's merge, `443200f`. The programs were the installed build, `weforge-forge
  00fc84b`. `src/policy/`, `src/launch.rs`, `src/hand.rs` and `overlay/` are
  the same trees at `443200f`, at `00fc84b` and at the city's pin `386e5369`,
  so the proof covers the build Babbie runs and the pack the city pins.
- **The city.** `gc init --template minimal --default-provider claude
  --skip-provider-readiness --no-start` under
  `/var/mnt/scratch/model-policy/proof/`, with one rig, `alpha`, bound to an
  empty git repository there. Every `gc` call ran under `env -i`, with `HOME`,
  `GC_HOME`, `XDG_RUNTIME_DIR`, `TMUX_TMPDIR` and `TMPDIR` inside the scratch
  directory and the scratch `bin/` first on `PATH`. Its own supervisor ran in
  the foreground on port 18472, with its own tmux socket, as the plan's
  readings ran theirs ("How it ran"). `city.toml` had the live city's shape as
  Task 6.3 leaves it: `include` of the fragment in the table's `dir`, the
  Claude and Codex providers with no `option_defaults` and no `env`, the
  Mayor's and the liaison's patches with no `option_defaults`, the dog's patch,
  the rig's `implementation-worker` patch, and the named sessions `mayor` and
  `liaison`. Every pack order that reaches outside the city was skipped
  (`benchmark`, `bridge`, `capacity-meter`, `pin`, `policy-audit`,
  `wake-closed`, `wake-doctor`, `wake-sweep`, `watchdog`,
  `dolt-remotes-patrol`).
- **The table.** `capacity.toml` in the new shape: the city's four classes,
  each entry with `effort = "high"` (the plan's efforts); `[policy]` with
  `speed = "standard"` and `second = "none"`; and the nine kinds of the spec's
  "The kinds' tiers", this city's column. `policy show` read it whole. Two
  edits were made for the proof and are named where they were used: `deploy`
  tied to Codex with one scratch agent as its role (for reading 4), and three
  tiers moved (for reading 6).
- **The stand-ins.** `claude` and `codex` were a stand-in, set as each
  provider's `command`, that logs its arguments, environment and directory.
  The hand's provider was declared in `city.toml` with the installed
  `weforge-launch` by path and the stand-in as its program, so that no hand
  could reach the real `claude`. No real harness was started by the city.
  The stand-in first held its pane as `sleep`. Gas City reads a Claude pane
  whose process is not `node` or `claude` as a harness that died, so the
  sessions were restarted until they were held in quarantine (`context-churn`).
  From 19:15Z the stand-in held as a process named `claude` (or `codex`) and
  printed the harness's ready prompt. The sessions were woken, and every reading
  below comes after that.
- **The real harnesses.** Claude Code ran in print mode, as the plan's
  readings ran it: `claude -p --setting-sources project --settings
  <city>/.gc/settings.json --model haiku --permission-mode bypassPermissions
  --output-format stream-json --verbose`. It ran in a staged work directory of
  the city, with the environment Gas City gave a session there (copied from a
  stand-in's log: every `GC_` variable, the fragment's `CLAUDE_CODE_` and
  `ANTHROPIC_DEFAULT_` variables, and `GC_ALIAS`, `GC_AGENT`, `GC_TEMPLATE` and
  `GC_SESSION_NAME` set for the run), with the host's `HOME` so that it was
  logged in. Codex ran as `codex <the arguments Gas City gave the scratch
  city's Codex session> exec --json --skip-git-repo-check <prompt>`, with the
  parent moved to Luna at low. Each run had a Codex home of its own whose
  `auth.json` was a link to the host's, removed afterwards; nothing under the
  host's own Codex home was written. Every parent ran Haiku or Luna, and every
  agent was asked for the word `ok`. Two print-mode Claude runs ($0.04 and
  $0.17 by the harness's own count) and five Codex runs were made.

The evidence is kept on Babbie under
`/var/mnt/scratch/model-policy/proof/`: `log/` (every stand-in start),
`claude-runs/` and `codex-runs/` (each run's stream and environment), and
`ev/` (the fragment, the resolver's `policy.jsonl`, `hands.json`,
`launch.log`, the configuration as Gas City resolved it, the supervisor's log,
the Claude transcripts moved out of `~/.claude/projects/`, and the Codex
rollouts). The scripts that ran it are beside them.

## The readings

### 1. `policy apply` and `gc config show`: differs

**What holds.** `policy apply` wrote the fragment and the city loaded it; an
`apply` whose reload finished within its bound printed `wrote:`, `reloaded:
soft` and `recorded: applied`. `gc config show` gave every one of the 35 agents its kind's model
and effort: `mayor` and `weforge-method.liaison` `claude-opus-5-5` at `high`
(orchestrate), `bd.dog` `claude-sonnet-5-5` at `high` (upkeep), every
implement and review role and every unlisted agent `claude-sonnet-5-5` at
`high`, and the hand's agent `claude-sonnet-5-5` at `high` with the provider
`hand`. The Claude provider got the floor, the short names and the switches as
`env`: `CLAUDE_CODE_SUBAGENT_MODEL=claude-sonnet-5-5`,
`CLAUDE_CODE_SUBAGENT_EFFORT=high`, the four `ANTHROPIC_DEFAULT_*_MODEL`, and
`CLAUDE_CODE_DISABLE_FAST_MODE=1` and `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1`.
Codex got its floor, its switch, the hooks, the trust flag and the nine agent
types as `args_append`. The sessions started with them: the Mayor's start was
`--effort high --model claude-opus-5-5` with that environment.

**What differs (a).** The fragment's `[providers.claude] option_defaults` and
`[providers.codex] option_defaults` do not reach the configuration. `gc config
show` gives both providers no `option_defaults`. Gas City merges an included
fragment's provider into `city.toml`'s field by field and has no case for
`option_defaults` (`internal/config/compose.go`, `deepMergeProvider`), so the
field is dropped without a warning. So the provider holds no model or effort
of its own, which Decision 9 expects it to. An agent the fragment does not
name starts on the harness's defaults. The scratch agent `proof-new`, added
after an `apply`, started at 19:21Z with `--effort max` and no `--model`, and
fact 5 of the plan's readings says Codex would start such an agent on Gas
City's builtin `gpt-5.5`. `policy check` warned `fragment: ... is not what
weforge-policy apply would write`, and the next `apply` gave it an entry. Once
Task 6.3 takes `option_defaults` out of `city.toml`, nothing gives the provider
a model.

**What differs (b): the mend.** With the agent `proof-extra` removed from the
configuration after the fragment named it, `gc config show` and `gc agent list`
failed with `patches.agent[6]: agent "proof-extra" not found in merged config`,
as fact 3 says. `gc weforge-method policy apply` then failed with `gc: unknown
command "weforge-method"`, because gc finds a pack's commands by loading the
city, which is the thing that fails. `weforge-policy apply --city <city>`, the
program itself, did mend it: `mended: the fragment named an agent the
configuration lacks`. The mend writes the fragment's header alone first, and
Gas City's watch on its configuration files loaded that header before the
whole was written. It relaunched the running Mayor, liaison and dog at once
("Launch-only config change for 'mayor', relaunched agent in warm box"), each
with a new conversation, on `--effort max` with no `--model` and none of the
fragment's switches. The whole fragment then came in by the soft reload, which
accepted the drift on those three sessions, so they kept running on the
harness's defaults until they were restarted by hand: the Mayor and the
liaison at 19:26Z and 19:27Z, the dog at 19:48Z. In
WeForge's city the same run would restart the Mayor and the liaison twice and
leave them on the default model and effort, with the advisor on.

**Seen beside it.** The soft reload that `apply` runs is bounded at 35 seconds
(`src/policy/program.rs`, `gc`). In the scratch city the reload overran that
bound in five of the eight applies that reached it, and a sixth met `another
reload is already in progress`; a soft reload with nothing changed, run by
hand, took 80 seconds. Each time the fragment was
written and loaded, but `apply` exited 1 without the `applied` line, so the
audit held later sessions to the line before. The scratch city's store was slow
(`slow_storage_degraded`), and how long a soft reload takes in WeForge's city
was not read. The implicit `codex` agents of the city and the rig, which no
kind lists, are written `provider = "claude"` (Decision 10's rule for an
untied, unassigned agent), so `gc session new <rig>/codex` would start Claude
Code.

### 2. A hand's start: as the plan says

`gc weforge-method hand alpha hand-plan --kind plan --no-attach`, run with no
`GC_ALIAS`, printed `kind: plan heavyweight claude-opus-5-5@high`. It recorded
`{"kind": "plan", "provider": "claude", "move": null}` for
`alpha/weforge-method.hand-plan` in `hands.json` and started the session. Gas
City passed the hand's research entry. The launcher replaced it, and the
stand-in was started as `--effort high --model claude-opus-5-5`, with the
fragment's environment.

A hand with no record, started as `gc session new alpha/weforge-method.hand
--alias weforge-method.hand-norecord`, reached the stand-in as `--effort high
--model claude-sonnet-5-5`, the research tier. `launch.log` gained `weforge-launch:
no record of a kind for alias 'alpha/weforge-method.hand-norecord'; starting
the program as passed`.

### 3. Claude Code's agent tool: as the plan says

Two print-mode sessions, Haiku as the parent.

- **From a session that is not the Mayor's** (`GC_ALIAS=alpha/proof-print-a`,
  in the hand's worktree). An Agent call for `general-purpose` with `model:
  "fable"` was refused: the session read `PreToolUse:Agent hook error: kind
  research takes the middleweight tier in .../capacity.toml; the requested
  model exceeds the kind's tier or is not in the table. The Mayor has the
  one-tier move.`, and `policy.jsonl` has the `refused` line with kind,
  tier and alias. The next call, naming no model, was admitted (an `agent`
  line at `claude-sonnet-5-5` and `high`). Its subagent's file shows
  `message.model` `claude-sonnet-5-5`, effort `high` and speed `standard`.
  Its `.meta.json` has the model `sonnet` and the effort `high` that the hook
  set, and the `PostToolUse` `ran` line has `claude-sonnet-5-5`.
- **From the Mayor's** (`GC_ALIAS=mayor`, in the city's root). A
  `weforge-method-design` call naming no model was admitted at design's tier:
  `{"door":"agent", "kind":"design", "tier":"premium", "model":"claude-fable-5-2",
  "effort":"high"}`. The subagent's `.meta.json` has `fable` at `high`. The
  run was to end once the call was admitted, but the script that was to end it
  failed on a half-written line, and the subagent ran to its end: one turn of 4
  output tokens on `claude-fable-5-2` at `high`, read from its file, with the
  `ran` line.
- **The advisor.** No assistant line of either session or of either subagent
  carries `advisorModel`.

### 4. Codex's hook: differs

The scratch table tied `deploy` to Codex with the scratch agent `proof-new` as
its role. Gas City then started that agent's session as
`codex --dangerously-bypass-hook-trust -c agents.default_subagent_model=gpt-6.1-terra
-c agents.default_subagent_reasoning_effort=high -c features.fast_mode=false
-c hooks.SessionStart=[...] -c hooks.PreToolUse=[{matcher=".*spawn_agent",...}, {matcher="Bash",...}]
-c hooks.SubagentStart=[...] -c agents.weforge-method-<kind>.description=...
(nine) --dangerously-bypass-approvals-and-sandbox --model gpt-6.1-terra -c
model_reasoning_effort=high <prompt>`. Five real runs used those arguments,
each with a non-Mayor `GC_ALIAS`.

**What holds.** In every run the hook ran: a `session` line at the start, a
`PreToolUse` decision for each spawn, and a `ran` line from `SubagentStart`
for each child. A `weforge-method-research` spawn naming no model was admitted
(an `agent` line at `gpt-6.1-terra` and `high`), and its child's rollout shows
`turn_context` `gpt-6.1-terra` at `high`. In four runs, a spawn above its kind
(`gpt-6-astra` twice, `gpt-6.1-sol` twice) was refused and no child ran for it. In the three runs
that kept the hook's own input and answer, the hook answered
`{"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision":
"deny", ...}}`, and one session said the spawn was blocked by the
`PreToolUse` hook.

**What differs.** In the first run, a spawn the hook refused ran anyway.
`policy.jsonl` has the refusal of the call for `gpt-6-astra`
(`{"door":"refused", "call":"call_dba63ba8...", "task_name":"probe_a",
"kind":"research", "tier":"middleweight"}`, at 19:37:03Z). The parent's
rollout has the same call's output as a started agent (`{"task_name":
"/root/probe_a"}`, at 19:37:10Z). The child's rollout shows `turn_context`
`gpt-6-astra` at `high`, and it answered `ok`. The next spawn of that session
left no line of the hook at all, neither a decision nor a `failure`, and its
child ran at the floor, `gpt-6.1-terra` at `high`. The four later runs held,
one of them the first in a new, empty Codex home, as the first run had been.
The answer the hook gave in the first run was not kept. What the record fits
is `admit`'s own bound: the worker wrote the refusal, the 4.9-second bound
passed before the answer reached standard output, the 100 ms left for a
`failure` line passed too, and the hook printed nothing, so Codex let the call
through (fact 12: a hook that gives no decision lets the call through). The
same would leave the next call with no line. That cause is not established.

### 5. `policy audit`: differs

`gc weforge-method policy audit --since 1d` at 19:42Z, with the host's `HOME`
and the first Codex home, printed:

```text
unread: alpha/weforge-method.hand-norecord
unread: alpha/weforge-method.hand-plan
finding: alpha/proof-codex-a nothing let through as none ran gpt-6-luna@low
finding: alpha/proof-codex-a nothing let through as none ran gpt-6-astra@high
finding: alpha/proof-codex-a nothing let through as none ran gpt-6.1-terra@high
unread: alpha/proof-codex-c
audit: 3 findings, 0 person, 3 unread
```

**What holds.** Every print-mode session was read, though Gas City never
listed any of them and each had ended. They were read by their `session`
lines: the two Claude sessions and the three later Codex sessions in that
Codex home gave no line, as their agents ran what was let through, and the
first Codex run gave its leak:
`gpt-6-astra@high`, which no line let through, and the Terra child its hook
never saw. The hands, whose stand-ins left no harness record, are `unread`.
So is the run made in the second Codex home, which the audit was not pointed
at.

**What differs (a).** `ran gpt-6-luna@low` is not a model any agent ran. A
Codex child's rollout begins with a copy of its parent's history, the parent's
`turn_context` (Luna at low) among it, before its own turn (Astra at high).
The audit reads every `turn_context` of the child's rollout as the child's.
Where the child has an `agent` line this does no harm, since the parent's
model is below the line. Where no line let the child through, the copy is
reported as a finding.

**What differs (b).** The Mayor, the liaison and the dog's pool worker are
not audited at all. Gas City listed them, but the audit dates a listed
session by its bead's `created_at` (`src/policy/audit.rs`, `sessions`), and a
named session's bead lasts across every restart: the Mayor's was made at
19:08:16Z and its conversation then running started at 19:26:54Z. A session
dated before the first `applied` line is left out, so in WeForge's city, whose
standing sessions' beads are older than the policy, the Mayor and the liaison
would never be audited while their beads last. The Codex session Gas City
listed had no `session_key` and was skipped without a line. It ran a stand-in,
and whether Gas City gives a real Codex session a key was not run.

### 6. A soft reload while sessions run: Gas City keeps them all

With the Mayor, the liaison, two hands, the dog's pool worker and the Codex
session running, three kinds' tiers were moved: orchestrate to middleweight,
research and upkeep to lightweight. Then `policy apply` ran at 19:43:17Z. The
fragment changed every one of those sessions' entries. The soft reload
printed `accepted config drift on 6 session(s)`, and no session was restarted
or drained: the stand-ins' logs show no start from then until the sessions
were restarted by hand at 19:46Z. The
change reached each at its next start. Started again by `gc session kill`, the
Mayor came up on `claude-sonnet-5-5` at `high`, the hand with no record on
`claude-haiku-5-5` at `high`, and the plan hand on `claude-opus-5-5` through
the launcher. Each now had the floor `CLAUDE_CODE_SUBAGENT_MODEL=claude-haiku-5-5`,
and the dog's pool was refilled with a new worker on `claude-haiku-5-5`.

A plain reload acts otherwise. The reload that Gas City's watch on its files
makes (reading 1, the mend) relaunched the drifted Mayor, liaison and dog at
once, in a warm box, each with a new conversation. A plain `gc reload` with a
running hand was not run. So which reload reaches a session first decides
whether it restarts. `apply` writes the fragment and then asks for the soft
reload, and in this proof the soft reload came first every time but the once
the mend wrote a fragment that was not whole.

## What differs, for filing before Task 6.3

1. **The providers' floor is dropped.** Gas City 1.5.1 does not merge a
   fragment's `option_defaults` into a provider `city.toml` declares, so the
   fragment's `[providers.*] option_defaults` never reach the configuration,
   and an agent the fragment does not name starts on the harness's defaults
   (Claude `--effort max` with no model, Codex `gpt-5.5`) (reading 1a).
2. **The mend cannot run as the pack's command, and it restarts the standing
   sessions on the defaults.** With a stale entry, `gc weforge-method policy
   apply` is an unknown command and only `weforge-policy apply --city` runs.
   The header-alone step is loaded by Gas City's file watch, which relaunches
   the running named sessions and pool workers on the harness's defaults, and
   the soft reload then keeps them there (reading 1b).
3. **A Codex spawn the hook refused ran.** Once in five runs, a spawn refused
   by the hook ran on Astra at high, and the hook recorded nothing for the
   session's next spawn. The record fits `admit` passing its own bound after
   writing its decision, but no repeat showed it (reading 4).
4. **The audit misreads two things.** It reports a Codex child's copy of its
   parent's context as a model the child ran, and it never audits a session
   whose bead predates the first `applied` line, the Mayor and the liaison
   among them (reading 5).

Seen and not a difference of the six: `apply`'s 35-second bound on the soft
reload, overrun in five of eight applies here, which leaves no `applied` line
(reading 1), and the implicit `codex` agents written as Claude's (reading 1).

## The scratch city's removal

At 19:50Z the scratch city was stopped with `gc stop` (`Unregistered city
'city'`), its supervisor with `gc supervisor stop`, and its tmux server was
found already gone. No process had its directory or its command line in the
scratch tree but this session's own shell, port 18472 had no listener, and
Babbie's own supervisor registry names no scratch city. At 19:51Z the city,
its rig, its homes, its runtime directories and both Codex homes were
removed, the two `auth.json` links first. The Claude transcripts of the two
print-mode sessions were moved from `~/.claude/projects/` into the evidence.
What remains under `/var/mnt/scratch/model-policy/proof/` is the evidence and
the scripts, and no city.
