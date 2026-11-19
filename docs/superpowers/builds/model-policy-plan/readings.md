# model-policy: what the plan established before it planned

Date: 2026-11-19. The facts that model-policy's spec leaves to the plan ("Left
to the plan"), each established by the planning session before the part that
depends on it was planned, and the answer each one gives. Three researchers the
planning hand sent ran the experiments, on the host's own programs and on a
scratch city kept apart from the live one. The hand read their records, checked
them against each other and against the code, and asked for the follow-up runs
named below. A reader can repeat any of it from "How it ran".

## How it ran

On Babbie, on the city's pins: Claude Code 2.1.322, Codex CLI 0.167.0, Gas City
1.5.1+7497, with Gas City's source read at `v1.5.1`; a citation is a path and
line there.

- **Claude Code.** Print-mode sessions, each started as
  `env -i HOME=$HOME PATH=$PATH TERM=dumb [variables under test] claude -p
  --setting-sources project --settings <file> --model haiku --permission-mode
  bypassPermissions --output-format stream-json --verbose "<prompt>"`, so that
  neither the planning session's environment nor the user's own hooks reached
  them. The parent ran on Haiku and each subagent was asked for the word `ok`.
  A hook script logged its standard input and answered as the run required.
- **Codex.** `codex exec` sessions on the lightweight model at low effort,
  always with the model named, since the host's own configuration defaults a
  session with none to a premium model. Each ran in a home of its own whose
  `auth.json` was a link to the host's, removed afterwards; nothing under the
  host's own Codex home was written.
- **Gas City.** A scratch city made with `gc init --template minimal
  --no-start`, with one rig, every `gc` call under `env -i` with `HOME`,
  `GC_HOME`, `XDG_RUNTIME_DIR`, `TMUX_TMPDIR` and `TMPDIR` inside the scratch
  directory, its own supervisor in the foreground on its own port and its own
  tmux socket, as native-continuity's spike ran
  ([its readings](../native-continuity-spike/readings.md), "How it ran"). It
  imported the real `gc`, `superpowers` and core packs and a clone of this
  branch as `weforge-method`, with an `overlay/` added for the experiment. The
  harness was a stand-in that logs its arguments, environment and directory.
  Twice a session reached the real `claude` before the stand-in was in front
  of it: once at the first start, and once through the hand's launcher, which
  finds `claude` by `PATH`. Neither was logged in and neither made a model
  call; both were stopped within minutes. A repeat of the run puts a stand-in
  in front of the hand's provider too. The scratch city, its supervisor and
  its tmux server were stopped and removed. The live city was read, by `gc bd
  list` and `show` alone, for fact 7, and nothing in it was written.

The researchers' own records, with every script, settings file and log, are
kept on Babbie under `/var/mnt/scratch/model-policy/plan/`.

## The facts

### 1. Gas City gives a pack's hook and agent files to each provider's sessions by the pack's overlay

A pack's `overlay/` is copied into a session's work directory before the
harness starts. Files under `overlay/per-provider/<provider>/` reach only the
sessions of that provider family, with the prefix stripped: a provider with
`base = "claude"`, the hand's among them, takes the Claude overlay
(`internal/runtime/staging.go:82-100`). Six settings files are merged as JSON,
hook arrays concatenated, `.claude/settings.json` and `.codex/hooks.json` among
them; every other file is overwritten by the later writer
(`internal/overlay/merge.go:14-20`). Gas City's own core pack already ships
`.codex/hooks.json`, and a pack's merges into it.

An agent file keeps its own name: `overlay/.../.claude/agents/implement.md`
arrives as `.claude/agents/implement.md`, unlike a skill, which Gas City names
`<binding>.<skill>`. The type a call names is the file's own `name`, so the
pack names its agent types itself.

A Claude session is started with `--settings <city>/.gc/settings.json`, which
Gas City builds from its base and the city-local `<city>/.claude/settings.json`
(`internal/hooks/hooks.go:560-610`). The Mayor's work directory is the city's
root, so the overlay's `.claude/settings.json` lands there, becomes that
city-local file, and its hooks reach `.gc/settings.json`: every Claude session
then names the pack's hook in both its `--settings` file and its own project
settings. Claude Code runs a hook named in both once, since it deduplicates by
the command's text (fact 11).

How: an overlay of each kind of file in the scratch pack; sessions of
`<rig>/claude`, `<rig>/codex`, `<rig>/gc.implementation-worker` and
`<rig>/weforge-method.hand`; the staged files read. Evidence: the rig's root
held `.claude/settings.json`, `.claude/agents/implement.md`,
`.codex/hooks.json` (keys `PreCompact`, `PreToolUse`, `SessionStart`,
`UserPromptSubmit`) and `.codex/agents/implement.toml`; `.gc/settings.json`'s
hook keys gained `PreToolUse` once the Mayor's directory was staged.

### 2. Two patches of one agent both apply, and a fragment's settings for a provider merge with `city.toml`'s

Gas City applies the pack's patches, then `city.toml`'s, then each included
fragment's, in order, and merges them field by field: a scalar or list set
later replaces the earlier, and `env` and `option_defaults` merge key by key,
the later entry winning a shared key (`internal/config/patch.go:351`, `:670`,
`:692`; `internal/config/compose.go:324`, `:1122`). So `city.toml` can give an
agent its `args`, `env` and `wake_mode` while the fragment gives its provider,
model and effort.

A fragment's `[providers.<name>]` deep-merges into `city.toml`'s, `env` key by
key with the fragment winning and a warning on every load where a key is set
twice (`compose.go:1307`, `:1328`). `[[patches.providers]]` (the key is
plural) adds `args_append` and `env` to a provider; it has no
`option_defaults` (`patch.go:24`, `:916`).

How: the same agent patched in `city.toml` and in the included fragment, and
`gc config show`. Evidence: the resolved liaison held `city.toml`'s `args` and
`env`, the pack's own `env` key, and the fragment's model and effort.

### 3. A patch naming an agent the configuration lacks stops the city

It is an error, not ignored: every command that loads the city fails with
`applying patches: patches.agent[<n>]: agent "<name>" not found in merged
config`, and the supervisor fails the city's start and retries with backoff
until the file is mended (`patch.go:490`, `:513`). `rig = "*"` fails only when
no rig has the agent. So whatever writes the fragment writes an entry only for
an agent the live listing shows, and must be able to write itself again when
an agent has gone.

### 4. Every agent of the resolved configuration is listed by `gc agent list --json`

Each row's `qualified_name` (`mayor`, `weforge-method.liaison`, `bd.dog`,
`<rig>/gc.implementation-worker`, `<rig>/superpowers.implementer`,
`<rig>/claude`) is a name a patch accepts; `provider` is empty where the
agent names none and the workspace's provider applies. Pool workers, the
implicit agent of each provider at the city and in each rig, and every
imported role are listed. A role that exists only in rigs takes `rig = "<rig>"`
or `rig = "*"` in its patch.

### 5. A provider's own default model can leave `city.toml`, with one difference between the harnesses

With no `model` in `[providers.claude].option_defaults`, an agent with no
patch starts Claude with no `--model`, so the harness's own default applies.
Codex never starts without one: Gas City supplies its builtin default,
`--model gpt-5.5`, to an unpatched Codex agent
(`internal/worker/builtin/profiles.go:233-236`, `:312-316`). Removing the
efforts leaves Claude at the builtin `max` and Codex at `xhigh`. So the
fragment names each provider's model and effort, not only each agent's, and
`city.toml` names neither.

### 6. Gas City passes the model and the effort as arguments, which the hand's launcher sees

Claude: `claude [agent args] --dangerously-skip-permissions --effort <e>
--model <m> --settings <file> --session-id <id> <prompt>`. Codex: `codex
--dangerously-bypass-approvals-and-sandbox --model <m> -c
model_reasoning_effort=<e> <prompt>`. The hand's launcher is passed the whole
of Claude's list after `claude`, with `--model` and `--effort` each a word
apart from its value, so it can replace both. The provider's and the agent's
`env` reach the process environment, with `GC_AGENT`, `GC_SESSION_ID`,
`GC_SESSION_NAME` and `GC_TEMPLATE`.

### 7. A rig carries more than one build at a time

Nothing in `superpowers-build-from-convoy` or the pools prevents it: the
formula drains its convoy with exclusive access to each member bead, not to
the rig, and the `superpowers.*` roles have no session cap. In the live
city's history weforge-method carried two builds at once at least three times,
the last on 2026-11-19 (personal-pack's part 1 and hand-release's), each
overlap read from the drain units' creation and closing, a lower bound. So
the rule that an assignment stands while a build runs in its rig is the rule
that holds, and with overlapping builds a rig's assignment changes less often
than its slings.

A slung build's convoy is open, carries `gc.plan.kind = convoy`, and carries
`gc.execution_routed_to` from its sling; a convoy derived and not yet slung
carries no route.

### 8. Claude Code's agent tool takes four short names, one for each class

The Agent call's `model` accepts exactly `sonnet`, `opus`, `haiku` and
`fable`; a full identifier fails the tool's schema, even when a hook writes
it. On the host they resolve to `claude-sonnet-5-5`, `claude-opus-5-5`,
`claude-haiku-5-5` and `claude-fable-5-2`, so `fable` reaches the premium
model. `ANTHROPIC_DEFAULT_SONNET_MODEL`, `_OPUS_MODEL`, `_HAIKU_MODEL` and
`_FABLE_MODEL` each set what its short name resolves to for a subagent; each
was run. So a class's entry need not name a short name: the four names are
the four classes, and a session is started with each set to its class's model.

The call carries `effort`, one of `low`, `medium`, `high`, `xhigh` and `max`;
`ultracode` fails the schema, and `--effort` takes the same five. With no
effort on the call a subagent runs at its parent's effort, whatever its model.
`CLAUDE_CODE_SUBAGENT_EFFORT`, found in the program and run, sets the effort
of a subagent whose call names none (`max` ran at `max`) and does not override
an effort the call names (`low` ran at `low`).

Not established: the `fork` agent type, which this session's own tool
describes as always running on the parent's model and ignoring a model on the
call, was not run.

### 9. A hook on Claude Code's agent tool can set the call's model and effort, or refuse it

A `PreToolUse` hook with the matcher `Agent` is given `session_id`,
`transcript_path`, `cwd`, `prompt_id`, the session's effort, `tool_name`
`Agent`, `tool_input` (`subagent_type`, `description`, `prompt`, and `model`
and `effort` only where the call named them) and `tool_use_id`. Answering
`permissionDecision: "allow"` with `updatedInput` replaces the call's input,
checked again against the schema, and the subagent ran the model the hook set
(Sonnet, Opus and Fable each ran over a call for Haiku, read from the
subagent's own file). `permissionDecision: "deny"` with a reason reaches the
session as an error tool result, and no subagent runs. An agent definition's
own model is not shown to the hook.

The call's model outranks a definition's `model:`, which outranks
`CLAUDE_CODE_SUBAGENT_MODEL`, which outranks the parent's.
`CLAUDE_CODE_SUBAGENT_MODEL_FORCE=1` makes the variable outrank the call's
model; nothing of the policy may set it.

`PostToolUse` on the same call carries the same `tool_use_id`, and
`tool_response.resolvedModel` is the model that ran, also for an agent
launched in the background; its `agentId` names the subagent's file.

### 10. What Claude Code records of what ran, and what no hook sees

Each assistant line of a session's file, under
`~/.claude/projects/<directory>/<session>.jsonl`, and of each subagent's file,
`<session>/subagents/agent-<id>.jsonl`, carries `message.model` (what ran),
`requestedModel`, `effort`, `perTurnEffort`, `advisorModel` where an advisor
ran, and `message.usage.speed`. A subagent's `.meta.json` carries `toolUseId`,
the short name the call named and the effort, if one was set. A workflow's
agents are under `<session>/subagents/workflows/<run>/`.

The hook on the Agent tool does not fire for a workflow's agents. A hook on
the `Workflow` tool sees the call, with the whole script as `tool_input.script`,
and `SubagentStart` fires for each agent with no model; models the script
names are honoured. So a workflow's agents are seen in their files and in the
script, never one by one at their start.

`PreModelSwitch` and `PostModelSwitch` fire on a change of the session's own
model, with `from_model`, `to_model`, `requested_model` and `source`; a deny
blocks the switch.

**The advisor runs on Opus by default.** Every line of every session carried
`advisorModel: claude-opus-5-5`, a second model the city's table does not
know of. `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` removed it; the settings key
`advisorModel` given by `--settings` did not change it. Fast mode starts off in
print mode, and `CLAUDE_CODE_DISABLE_FAST_MODE=1` holds it off
(`disabled_by_env`). No fallback model runs unless `--fallback-model` or the
`fallbackModel` setting names one.

Not established: whether a hook's `updatedInput` can rewrite a workflow's
script; whether `disableWorkflows` or `CLAUDE_CODE_DISABLE_WORKFLOWS` removes
the tool. Neither is needed by the plan.

### 11. Claude Code runs a hook named in two settings files once

The same command registered in the `--settings` file and in the project's
`.claude/settings.json` ran once per Agent call, also with the matchers
differing (`Agent` and `Agent|Task`); a command differing by one argument ran
twice. So the pack's hook is one command with one text wherever it is written.

### 12. Codex's hook on `spawn_agent` can set the call's model and effort, or refuse it

Hooks are read from `$CODEX_HOME/hooks.json`, a project's `.codex/hooks.json`,
or `[[hooks.<Event>]]` in the configuration. The spawn tool is named
`collaborationspawn_agent` to a hook, and a matcher matches the whole name, so
the pack's is `.*spawn_agent`. A `PreToolUse` hook is given `session_id`,
`turn_id`, `tool_use_id` and `tool_input` with `model`, `reasoning_effort`,
`agent_type`, `task_name` and `fork_turns` where the call named them, the
message itself encrypted. `permissionDecision: "allow"` with `updatedInput`
rewrote a call for Sol at high to Luna at low, and the sub-agent ran Luna at
low; `updatedInput` without `allow` is ignored and the call runs as made. A
deny reaches the model as `Tool call blocked by PreToolUse hook: <reason>`. A
hook that fails lets the call through. A hook's process has the session's
environment, `GC_ALIAS` among it, but not the session's `PATH`: it runs with
the user's login `PATH`, so the program a hook names is one installed on it.

A call names a custom agent by `agent_type`; the agent's file, in
`$CODEX_HOME/agents/`, in a trusted project's `.codex/agents/`, or named by
`[agents.<name>] config_file`, outranks the call's model and effort. A file in
an untrusted project's `.codex/agents/` is not loaded (`unknown agent_type`).
An agent type declared by `-c 'agents.<name>.description="<text>"'` alone,
with no file, needs no trust and writes nothing under `$CODEX_HOME`: the spawn
tool accepted it by a hyphenated name, the hook saw it as `agent_type`, and
the call's model, or the hook's `updatedInput`, applied. `PostToolUse`
on the spawn does not carry the model that ran; `SubagentStart` does, with the
child's thread id. No hook shows the effort that ran.

The shell reaches a `PreToolUse` hook as `tool_name` `Bash`, with the whole
command line as written in `tool_input.command`, a string, compound lines
included (`cd /tmp && codex --version`, `bash -c 'codex exec hi'`); a hook can
refuse it with the same forms and the model reads `Command blocked by
PreToolUse hook: <reason>`. It fires too for a command run from the code-mode
`exec` tool, from which the spawn tool cannot be called.

`agents.default_subagent_model` and `agents.default_subagent_reasoning_effort`
set the model and effort of a sub-agent that names none, and took effect;
without them a sub-agent inherits its parent's model, effort and service tier.

### 13. Codex runs a project's hook only when the hook is trusted, and `--dangerously-bypass-hook-trust` is the one way for a session the city starts

A hook runs when its file, event and position carry a `trusted_hash` under
`hooks.state` in the user's configuration, as the hooks of the city's own
repositories do, or when the session is started with
`--dangerously-bypass-hook-trust`. Under `--dangerously-bypass-approvals-and-
sandbox` alone an untrusted hook did not run and the spawn went through; `-c
bypass_hook_trust=true` is ignored; trusting the project does not trust its
hooks; a hook given inline by `-c` is untrusted too. With the flag, a project's
hook ran and refused, and so did a hook given inline by `-c
'hooks.PreToolUse=[{matcher=".*spawn_agent",hooks=[{type="command",command="<path>"}]}]'`.
A hand's worktree is a new path at every change, so no recorded hash can
cover it: every Codex session the city starts takes the flag, and the pack's
hooks with it, which the fragment adds to the provider's arguments.

### 14. What Codex records of what ran

One file per thread, `$CODEX_HOME/sessions/<y>/<m>/<d>/rollout-<time>-<thread>.jsonl`.
Each turn's `turn_context` carries `model` and `effort`; a sub-agent's
`session_meta` carries `parent_thread_id` and `agent_path`, `/root/<task_name>`,
which joins it to the spawn call's `task_name`; `thread_settings_applied`
carries `service_tier` where one was set. The spawn call's own line keeps the
arguments as the model wrote them, so what ran is read from the child.

### 15. The efforts, and the switches at a session's start

Codex accepts `none`, `minimal`, `low`, `medium`, `high`, `xhigh` and `max`;
its catalog lists `low` to `max` for every model the city names, and `ultra`
for some, which the CLI accepted. An unknown effort is accepted at load and
fails at the first request, so the table's check is the only early one.
`-c features.fast_mode=false` removes a faster service tier
(`service_tier=fast` is recorded as `priority`, and a sub-agent inherits it);
`features.ultrafast_mode=false` showed no effect. `review_model` is accepted;
left unset, Codex's review runs on the session's own model. Every key named
here is accepted under `--strict-config`, which refuses an unknown one.

Claude Code's efforts are fact 8's five.

### 16. The record by which the launcher learns a hand's kind

Not a harness's fact: the launcher runs in the hand's pane, where Gas City
gives it `GC_ALIAS` and the city's path, and the plan has it read the kind
from a file the hand command writes beside the resolver's other files, so that
a start never waits on the store. The plan's Decisions say where.

## What the facts change in the plan

- The pack's agent types are files the pack names itself for Claude Code, and
  declarations by `-c` on the provider's arguments for Codex, whose project
  files would need a trust no worktree has.
- The hook's command is the program by its name on the login `PATH`, and it
  learns whose session it is from `GC_ALIAS`.
- Every Codex session the city starts takes `--dangerously-bypass-hook-trust`,
  or the pack's hook does not run in it.
- The fragment names each provider's model and effort and holds the floor, the
  short names and the switches; `city.toml` names no model.
- The advisor is a second model that runs in every Claude session today, so
  `second = "none"` changes what runs now, not only what might.
- A workflow's agents are not seen at their start; the hook reads a workflow's
  script as written, and the audit reads their files.
