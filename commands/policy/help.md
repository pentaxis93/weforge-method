# The city's model policy

Use the city's capacity table to see which provider, model and effort each
kind of work runs on, and why, and to write them into the routes fragment. A
city's policy takes effect when its `capacity.toml` holds `[policy]`; until then
the program says so and changes nothing.
The Mayor or a person at a terminal can also move the next agent of a kind one
tier for a particular piece of work, with a recorded reason.

```sh
gc weforge-method policy show [--city <path>]
gc weforge-method policy resolve <kind> [--provider <provider>] [--city <path>]
gc weforge-method policy move <kind> <up|down> --reason <text> [--city <path>]
gc weforge-method policy admit [--city <path>]
gc weforge-method policy run <kind> --provider <provider> [--city <path>] -- <arguments>
gc weforge-method policy apply [--city <path>]
gc weforge-method policy check [--city <path>]
gc weforge-method policy audit [--since <duration>] [--mail] [--city <path>]
gc weforge-method policy moves [--city <path>]
```

`--city <path>` names the city when `GC_CITY`, which gc sets for a pack
command, does not. Without either the command is refused.

## Show

`show` prints each kind with its tier, whether the tier is the table's or the
pack's default, its provider tie, roles and formula, the reason it is given,
and the model and effort each provider offers at that tier. It then prints the
policy's `speed` and `second`, and names each agent of the city that no kind
lists, except the hand's, which takes its kind from its charge. An unlisted
agent starts on its launch route (see Launch routes), on its own provider where
it is Gas City's agent for one (see Apply), and one of a provider the table
gives no launch route and no model at the research tier keeps that provider's
defaults. A table without `[launch]`
starts it at the research tier. Where the table holds `[launch]`, `show` prints
`launch provider <provider>`, then `launch <provider> <tier> <model> <effort>`
for each provider's launch default and `launch <role> <provider> <tier> <model>
<effort>` for each agent's route, before the unlisted agents. Where gc cannot list the agents it says so
and prints the rest.

A role that matches two or more agents of one scope, a rig or the city, is
refused: `show` names the kind, the role and the agents, and prints no table.
The one exception is an agent named exactly as the role, which takes it over
the others, as a city's own `mayor` does beside the pack's
`weforge-method.mayor`; both then start at the role's kind. The same name in
two scopes is two agents.

## Resolve

`resolve` prints one line, `<kind> <tier> <provider> <model> <effort>`, for a
kind of work. `--provider` names the provider of the session the work runs in,
which an agent keeps whatever its kind's tie. A kind with no model at its tier
on the provider it needs is refused.

## Move

`move` records a one-tier move for the next agent of the named kind. It is
allowed from the Mayor's session (`GC_ALIAS=mayor`) or a terminal with no
`GC_ALIAS`; another session is refused. A reason containing more than
whitespace is required. The kind must exist and a class beyond its tier must
hold a model on the caller's provider: the session's `GC_PROVIDER`, or the
workspace provider when that variable is absent. A kind's provider tie does
not change the provider of an agent inside a session.

The command reports the kind, direction and ten-minute validity. Each move is
used once, by the oldest pending move of that kind first. One made more than
ten minutes ago lapses; reading the move history records that lapse once.
Making a move starts no agent.

The resolver keeps `moves.jsonl` beside the capacity readings, in the table's
`dir`, with `made`, `used` and `lapsed` events. It never prunes that history.
Its `policy.jsonl` file of policy events is appended under a lock and keeps
the same 56 days as the readings.

## Admit

The pack stages Claude Code's hooks and nine agent types through its overlay
at each session's start. Each `weforge-method-<kind>` type describes the work
and leaves model and effort to the city's policy. Its settings file registers
the same command, `weforge-policy admit`, for `SessionStart`, `PreToolUse`
on `Agent`, `Bash` and `Workflow`, `PostToolUse` on `Agent`, and
`PreModelSwitch`, with a ten-second hook timeout.

For a city whose table holds `[policy]`, `apply` adds Codex's types and hooks
to the routes fragment's provider arguments. The hooks cover `SessionStart`,
`PreToolUse` on `.*spawn_agent` and `Bash`, and `SubagentStart`, with the same
command and timeout. The arguments also include
`--dangerously-bypass-hook-trust`: the pack's hooks cannot otherwise run
without a project's trust hash. The flag lets other project hooks in the
session's directory run without that hash too. The city's sessions already
bypass approvals and the sandbox. No Codex overlay file is staged; a city
with a table of today's shape receives none of these Codex additions.

`admit` reads one harness hook event as JSON from standard input. For Claude
Code's `Agent` and Codex's `spawn_agent`, it sets the model and effort of the
kind named by `weforge-method-<kind>`. Other agent types take research. Every
session may start research, implement, review and critique agents; the Mayor
or a terminal with no `GC_ALIAS` may give any kind. An agent stays on its
session's provider, even where its kind is tied to another.

A call naming no model or its kind's model gets that tier's effort. A lower
model is kept with its own class's effort, and a lower effort is kept. A
higher or unknown model or effort is refused with a reason naming the kind,
its tier, the table and the Mayor's one-tier move. A pending move is taken
once for the Mayor's next agent of that kind. Codex agent files found in its
home, the hook's working directory or its home configuration are read too,
since their model and effort outrank a call's. Claude's `fork` runs on the
session's own model: the hook reads the newest assistant model in its
transcript and refuses a fork above research's tier.

An admission or refusal is returned in `hookSpecificOutput` with an allow or
deny decision. An allowed call's complete input is preserved with its model
and effort set. Each decision is recorded in `policy.jsonl`; `SessionStart`
records a session, Claude's `PostToolUse` and Codex's `SubagentStart` record
the model that ran. These audit events return no decision.

The hook reads files only, never the store, and bounds its work to five seconds.
A refusal decided within the bound is answered at once, before its line is
written, so a record slower than the bound never lets a refused call through;
where the line cannot be written the call stays refused and standard error says
so. A refusal decided once the hook has stopped listening, at the bound, is not
answered, and is not recorded as refused. No hook waits for the log while it
holds back another's decision: the Mayor's calls are decided under the moves
lock, and only an admission that uses a move writes its line there. It appends
that line alone, waits for the log at most 100 ms, and otherwise lets the lock
go and decides again. An admission is answered only once its line is written. A
call not decided within the bound, as where the table or the event is slow to
read, goes through as the session made it. An answer that cannot be written is
told on standard error and recorded as a failure, as below. If it cannot answer
it prints no decision, exits `0`, explains the failure on standard error and
records it where the log can be written within its last 100 ms. This lets the
session continue when the hook itself fails. A missing `capacity.toml` or a
table of today's shape is completely silent and writes nothing. `admit` always
exits `0`; its deny decision is what refuses a call.

The Bash hook refuses commands that directly start `claude` or `codex`, and
points to `policy run`. It reads each command's program, including after shell
separators and leading environment assignments. Version, help and login-status
queries pass silently. Names inside quoted arguments or another program's
arguments are not inspected further.

For Workflow, the hook reads quoted `model:` and `effort:` literals in the
script. A session other than the Mayor or a terminal cannot exceed research's
model or effort; the refusal directs it to the Agent tool with the kind's pack
type. The Mayor and a terminal may name higher models, and the workflow record
keeps the models named. A script naming neither is passed through.
`PreModelSwitch` records the session's `from_model` and `to_model` and returns
no decision.

## Run

`run` starts a second harness on the named kind's model and effort at the
chosen provider. The provider is `claude` or `codex` and must offer a model at
that tier. The same kind permissions as the Agent tool apply, and a pending
Mayor's move applies once. Arguments after `--` are passed to the harness.
For example, a session can run implementation work on Codex with:

```sh
gc weforge-method policy run implement --provider codex -- exec 'Implement the approved task'
```

The command refuses model and effort overrides: `--model`, `-m`, `--effort`,
and `-c` or `--config` settings for `model`, `model_reasoning_effort` or
`review_model`. It also refuses Claude's `--fallback-model`, `--settings` and
`--agents`, and Codex's `--profile` and `-p`, including attached flag values.
Name the work's kind instead of supplying those settings.

Before replacing itself with the harness, `run` records the model, effort,
kind, provider and move in `policy.jsonl`, with an id for this run. The harness
inherits the id as `WEFORGE_POLICY_RUN`, and the city as `GC_CITY`, whether
`--city` or the caller's `GC_CITY` named it; the resolver's `session` hook
writes the id on the lines of the session the harness runs. A Claude run that
begins a session in print mode (`-p` or `--print`) is also given `--session-id`,
and its `run` line names that session as `harness_session`, so that the line
is that session's and no other's whether or not a hook runs. That does not make
`audit` read a session it cannot discover. A `--session-id` of the caller's own
is recorded as given. A run that takes a session up again, with `--continue`,
`--resume`, `--from-pr` or `--teleport`, is given none. `audit` joins a run to
its session by these. `run` gives Claude the research floor,
short names and policy switches. Codex receives the research floor, speed
setting, pack hooks and agent types, and `--dangerously-bypass-hook-trust` so
those hooks can run. That flag also lets project hooks in the session's
directory run without a trust hash. Policy options precede user arguments,
including a Codex subcommand such as `exec`.

A legacy table starts no harness and exits `2`, reporting that the city has
no policy. A refused launch exits `1`; after a successful replacement, the
harness supplies the exit status.

## Apply

`apply` writes the routes fragment that `city.toml` includes, so that no agent
of the city runs on a model written by hand. The fragment is `routes.toml` at
the city's root where `city.toml` includes that file, as a city made from the
factory's template does, and `routes.toml` in `capacity.toml`'s `dir`
otherwise. Gas City watches the city's root, so a controller may load a
fragment there before `apply`'s soft reload reaches it, and a session whose
model changed may then restart. Where a city keeps an agent of its own beside
a pack's agent of the same name, as it may its Mayor, the entry for its own
says `rig = "*"`: Gas City applies a city patch of a bare name to the pack's
agent alone. A patch of that agent in `city.toml` needs the same line. The
owner of the city runs `apply`
after editing the table, after a pack update adds or removes an agent, and when
`check` says the fragment is out of date. In a city of the new shape,
`weforge-upgrade`, and in a city still pinned through `packs.lock` the program
of its own pin order, runs it after each move of the pack, having led the new
pack's routes into the fragment before the move.
It lists the city's agents, writes one entry for each, naming its provider,
model and effort, and reloads softly: a kind's role at its kind's model and
effort, and any other agent at its launch route (see Launch routes). The
fragment also holds what every session of a provider is given at its start:
the provider's launch default as the model and effort of a session that names
none, the research tier as the floor for the agents a session starts, the four
Claude short names, and the speed and second model settings the table's
`[policy]` makes. An entry whose model's id ends in an effort, as a Gemini
slug's does, is written without an effort, since Gas City passes the effort to
Antigravity as `--effort`, which it refuses beside such an id.

`apply` waits up to five minutes for each of gc's reads of the city, `gc config
show` and `gc agent list`, since on a loaded host they have taken close to two
minutes and an `apply` that gave up would write nothing or put its fragment
back.

Only a reload loads the fragment into the controller: Gas City's watch on its
files ignores everything under a `.gc` directory, where the table's directory
and the fragment are. A soft reload is answered at the end of the
controller's tick, which can take minutes on a slow store, so `apply` asks gc
to wait its own five minutes for the answer and waits as long as gc does.
Where another reload holds it back, or gc's wait ends while the reload goes
on, `apply` says so on standard error and asks again every three seconds, for
up to ten minutes. Where no reload is answered in that time, or the reload
fails otherwise, `apply` records the fragment all the same, as below, says
that no reload loaded it, and exits `1`; run it again. It holds the routes
lock throughout, so a route command run meanwhile waits its 30 seconds for the
lock and fails, and is to be run again.

Once the reload is answered or given up, `apply` writes an `applied` line to
the resolver's file, `policy.jsonl`, whatever the reload did. It must:
`gc session new`, and so every hand, reads the fragment from the files as soon
as it is written, while a session the controller starts reads it once a reload
loads it, at a time nothing outside the controller records, before the
reload's answer. The line holds the time the reload was answered or given up;
the time the fragment was written, as `written`, where its text changed;
whether a reload was answered, as `loaded`; and, for each agent the city
lists, the provider, model and effort it runs at, after the table's kinds, the
standing assignment and any open proof; and each provider's research floor and
launch default, as `floors` and `launch`. The audit holds each session to the
newest such line before its start, and reads none that started while the
fragment may or may not have been in force (see Audit). `route assign` and
`route prove`, `proved` and `failed` reload the same way and write the same
line, its `written` where they change the fragment's text. An `applied` line that cannot be written
makes the command fail, though the fragment is written. The resolver's file is
pruned to 56 days, keeping the newest `applied` line older than that, which
the sessions after it are still held to, and the newest older one with a
`written` whose window no older line closed, which may reach past that time.

Each entry names the provider the table gives, a kind's tie or else the
city's own for a kind's role, the launch provider for an agent no kind lists,
and never the provider the listing shows, which is what an earlier fragment
left. Each of a hand's templates, `weforge-method.hand` and
`weforge-method.hand-codex`, is written at its provider's launch default, Claude's
and Codex's, and names the pack's provider for it, `hand` or `hand-codex`, since
a hand's kind comes from its charge and the launcher applies it. Gas City adds
an agent named for each provider of the configuration, at the city and in every
rig, so that `gc session new <rig>/codex` starts Codex; where no kind lists it,
its entry keeps that provider at its launch default, and no assignment or proof
moves it. Where the table names no model that provider's sessions could start
on, as for a provider the city keeps for work started by hand, the agent has no
entry and keeps the provider's own defaults.

### Launch routes

A table may say what a session starts on before a kind gives it a model, apart
from the research tier (ADR 0047):

```toml
[launch]
provider = "claude"     # where an agent no kind lists starts

[launch.providers]      # each provider's launch default
claude = { tier = "heavyweight" }
codex = { tier = "heavyweight", effort = "medium" }

[launch.agents]         # an agent no kind lists whose route differs
"my-pack.field-notes" = { tier = "middleweight" }
```

A provider's launch default is its `[launch.providers]` route, the class's
model at the class's effort or at the effort the route gives, else the research
tier. An agent no kind lists starts on its `[launch.agents]` route, found by role
as a kind's roles are and on its `provider` or else the launch provider, else
on the launch provider's launch default. The launch provider is `[launch]
provider`, else the research kind's tie, else the city's own. A hand's template
may have a route under `[launch.agents]`, which sets its tier and effort on its
own provider. A table
without `[launch]` starts all of these at the research tier. The table is
refused, at the line at fault, where `[launch]` names a provider it does not
name, takes a tier with no model on its provider, gives an effort off the list
or to a model whose id ends in its own, gives a provider's route a `provider`,
gives a hand's template a `provider`, names a provider without a launch route
or a research model as `[launch] provider`, or names in `[launch.agents]` an
agent a kind's role or another key could also name, or Gas City's agent for a
provider. A route on the city's own provider, which the table cannot see, and
a route for the agent of a provider only the configuration has, are refused
when `apply` renders them. A key of `[launch.agents]` that matches two agents of
one scope is refused as a kind's role is.

The fragment declares the Claude and Codex providers itself, each the table
names, on Gas City's builtin of the same name. It has to: Gas City 1.5.1 merges
an included file's provider into one that `city.toml` declares field by field
and drops its `option_defaults`, so a launch default written over a declaration in
`city.toml` never reaches the provider, and an agent the fragment does not name
starts on the harness's own defaults (Claude at effort `max` with no model,
Codex on `gpt-5.5`). A city in the new shape therefore declares neither
provider in `city.toml`, and gives its own settings for them as
`[[patches.providers]]` entries, which Gas City applies after the files are
merged:

```toml
[[patches.providers]]
name = "claude"
ready_delay_ms = 0
```

A file that Gas City merges before the fragment, `city.toml` or a file its
`include` lists ahead of the fragment, must not declare either provider, and no
provider patch may replace one with `_replace`. Once the fragment is written,
`apply` reads the configuration Gas City resolves from it. Where a provider
lacks the fragment's launch default there, `apply` still loads the fragment, so that
every agent it names runs at its entry, names the provider and the file that
declares it ahead of the fragment, where one does, on standard error, and
exits `1`. Where `gc` cannot show the configuration with the fragment written,
the city may no longer load, so `apply` puts back the fragment the city last
loaded, reloads nothing and exits `1`. Where that configuration starts an agent
on a model its provider cannot run, its provider followed through its bases to
the builtin it rests on being another than the one the table names the model
under, as when a patch of `city.toml` gives an agent Codex and the fragment a
Claude model, `apply` names each such agent on standard error as `policy:
<agent> would start provider <provider> (<builtin>) on model <model>, which the
table names under <provider>`, puts back the fragment the city last loaded,
reloads nothing and exits `1`. A model the table does not name is not judged.
The fragment declares a provider only while the table names its models, so a
table that drops one while `city.toml`, or a file it includes, still patches it
would leave the patch with no provider, and Gas City would stop loading the
city. `apply` refuses such a table where the patch is in a file it can read,
and writes nothing.

`apply` prints `wrote: <path>` and `reloaded: soft`, and `unlisted: <agent>`
for each agent no kind lists, which starts on its launch route, or `unlisted:
<agent> keeps Gas City's defaults, as capacity.toml gives <provider> no launch
route and no model at the research tier` for an agent of such a provider.

A fragment that names an agent the configuration has since lost stops every
command that loads the city, `gc config show` and `gc agent list` among them.
gc finds a pack's commands by loading the city, so `gc weforge-method policy
apply` then fails as an unknown command, and the mend runs as the program
itself:

```sh
weforge-policy apply --city <path>
```

The mend reads the configuration and the agents from a shadow of the city, a
directory named `.<city>.policy-mend` beside the city's directory, its links
resolved as gc resolves them, which links every entry of
the city but `city.toml`, and whose `city.toml` includes the fragment's
provider sections alone in place of the fragment. It then writes the fragment
once, whole, and prints `mended: the fragment named an agent the configuration
lacks`. Gas City loads a city that failed to load again at every tick, so a
fragment that was not whole would be loaded the moment it was written; the
fragment is never written so. The shadow is removed once it has been read.
Anything that stands at that name stops the mend, which names it and writes
nothing; a mend killed before it removed its shadow leaves one there, which a
person looks at and removes. Where the shadow does not load
either, or `city.toml` does not include the fragment, `apply` writes nothing
and exits `1`. Where the whole fragment does not load, the stale one goes back,
as above. A role that matches two agents of one scope is refused and the
fragment is not written.

## Check

`check` reports where the table, the city's configuration and the fragment
disagree, and changes nothing. It is also the pack's `policy` check of
`gc doctor`. The first line counts warnings and failures,
`warnings: <n>, failures: <n>`; each finding follows on a line that begins with
its kind, failures first, and `level` follows the first line where there are
none.

Warnings: `no-policy` (the table is in today's shape, which is then the only
finding), `unlisted` (an agent no kind lists), `role` (a kind lists a role that
matches no listed agent), `ambiguous` (a role matches two agents of one scope),
`fragment` (the fragment is absent, or is not what `apply` would write now),
`fragment-old` (the fragment is older than `capacity.toml`) and `unchecked`
(gc could not be read). Failures: `fragment-agent` (the fragment has an entry
for an agent the listing lacks, which stops every command that loads the city;
`apply` mends it), `second-model` (the configuration names a second model, an
`advisorModel`, `fallbackModel` or `review_model`, given as a key, as
`key=value` or as a flag followed by its model, above the tier `[policy]
second` allows, or one the table does not name) and `force`
(`CLAUDE_CODE_SUBAGENT_MODEL_FORCE` is set anywhere in the configuration) and
`floor` (the configuration gives a provider the fragment declares another model
or effort than the fragment's launch default, or none, so an agent the fragment does not
name starts there; a declaration of that provider in `city.toml`, or in a file
included ahead of the fragment, is the usual cause, and the finding names it)
and `provider-patch` (`city.toml`, or a file it includes, patches a provider
the fragment would not declare, so `apply` refuses to write it) and `mismatch`
(an agent of the configuration would start on a model its provider cannot run,
as `apply` refuses it).
Exit `0` is level, `1` a warning, `2` a failure.

## Audit

`audit` reports what ran in the city's sessions that the policy did not let
through. It reads the sessions Gas City lists and those the resolver wrote a
`session` line for, so that one Gas City no longer lists is still read, each
with the harness's own record of its model and effort and of the agents it
started: Claude Code's file under `~/.claude/projects/` and its `subagents/`,
Codex's rollout under `$CODEX_HOME/sessions/` (default `~/.codex`) and the
rollouts of the agents below it: those that rollout names as the agents it
started or the resolver's `ran` lines recorded for it, and in turn those each
of them names, each checked to name the thread that started it as its parent. An
agent is held to the `agent` line written under the thread that started it. A
rollout no such record names is never opened, and a session of the
machine that is not the city's is never opened. `--since` bounds the turns read
and takes a number and `s`, `m`, `h` or `d`; the default is `1d`.

A session is held to the policy it started under, the newest `applied` line
before its start. Its start is when its conversation began: the first
`session` line the hook wrote for its key, or else the first time its record
holds. It is never the `created_at` of Gas City's bead, which a named session,
such as the Mayor's, keeps across every restart. One that started before the
first `applied` line is left out. One that started in a line's window may have
started on either policy and is `unread`: from the line's `written` to its
`at` and two minutes more, for a harness started on the configuration before
it to write its `session` line, or, where `loaded` is false, to the first
later line that wrote a fragment (its `written`) or that a reload loaded (its
`at` and two minutes more).

A session Gas City lists is read on the harness its `session` line names, and
a hand, which Gas City lists on the pack's `hand` provider, on Claude Code
where it has none. A Codex agent's rollout begins with a copy of the history
of the thread that started it, and a turn whose id that thread's rollout holds
is that thread's, never the agent's.

What a session may run is, first, what the launcher let it start as: the kind, model
and effort of the `run` line it wrote, a move the Mayor made included. That
covers a hand and a second harness that `policy run` started, from a session,
a plain shell or a systemd unit.

A `run` line with an id belongs to one session: the one it names as
`harness_session`, or else the session of its provider whose `session` line is
the first to carry its id, whether the hook wrote that line at a start or at a
compaction. Where neither shows one, as for a Claude run that resumed a
session in a directory with no hook, the line covers nothing, and no other
session is held to it. A run that resumes a session covers the turns from its
own time on, until another run of that session or a `session` line of it with
no id, which the hook of a launch that no run made writes; the turns after
that line are held to what the session may run without the resume. A change of
model where a run takes the session up, or where its allowance ends, is not a
change inside the session.

A `run` line with no id is the launcher's for a hand, or one that `policy run`
wrote in an earlier release. For the latter, `audit` takes the sessions in the
order of their first `session` lines and gives each the newest such line not
yet taken that could have begun it: one of its alias and provider, written in
the two minutes before that first line, one in its own working directory before
one elsewhere. A line naming another directory is taken only for a Codex run of
a caller with an alias, which may start elsewhere with `-C`. A later `session`
line of a session, as at a compaction, takes no line. The launcher's line for a
hand is read as the line of the first session of its alias and provider with a
`session` line at or after it, among those no run with an id began. For a hand
Gas City lists, `audit` first looks for a `run` line with no id carrying the
hand's Gas City id, the launcher's newest first: not one read as another
session's, nor one without the launcher's mark written after the hand's
conversation began.

Failing that, a hand is held to what
the `applied` line gave the agents of its recorded kind on its provider, and is
`unread` where that line shows no agent of that kind, or its agents disagree, or
the Mayor moved the hand, since the move cannot then be told from today's
table. Any other session is held to its entry in the `applied` line, or, where
the line does not name it, to its provider's launch default as the line's
`launch` holds it, or the research tier where the line holds none. A subagent is held to the `agent` line
its call joins, by `tool_use_id` for Claude and by `task_name` and `agent_path`
for Codex, and a workflow's agent to the research tier.

The research tier is read as the `applied` line held it, never from today's
table: it is the line's `floors` for the session's provider, or, in a line
written before it held them, the model and effort that line gave the agents of
the research kind on the session's provider. A later change of the table, up or down,
changes no finding of a session that started before it. Where the line shows no
such agent, or those agents disagree, the research tier of that time is not
known: a session that falls back to it is `unread`, and so is a session with
workflow agents to compare with it.

`audit` discovers a session only through Gas City's listing or a `session`
line. A harness that Gas City does not list and whose hook wrote no line, as in
a directory without the pack's hooks, is not read and is counted on no line,
even where a `run` line names it. Its other limits:

- Where a run's own harness wrote no `session` line and the run names no
  `harness_session`, a harness started below it inherits the id, and the first
  such line it writes takes the run's kind.
- Where the first `session` line of a conversation is a resume's, as when the
  launch that began it ran no hook, the resume reads as its beginning, and the
  turns before it are held to the resume's kind.
- Of two `run` lines with no id that could have begun one session and are
  alike in directory, the newest is taken, though its harness may have failed
  to start and the other be the one that reported.
- A conversation a run began keeps that run's kind in later launches that no
  run made.
- A later launch that no run made and that runs no hook leaves a resume's
  allowance in force. A launch still running beside a resume, on the same
  session, ends it by any `session` line it writes, as at a compaction.
- A session that started before the first `applied` line is left out, whatever
  run resumed it later, and after a `switch` line a session's turns are
  reported only as `person:`, a later resume's among them.

A model id with `[1m]`, which asks for the long context window, and the same
id without it are one model: a harness's record names what ran without it.

Each line is one of:

```text
finding: <alias> <what> let through as <kind> ran <model>@<effort> (read from <source>)
person: <alias> changed to <model>
unread: <alias>
```

`<source>` is `session <key>` for the session's own turns, or `agent <id> of
session <key>` for an agent it started, the key and the id being those the
harness's records are named by; where several agents ran the same thing, the
line names the first and says how many more there are. `<what>` is `above its model`, `above its effort`, `a second model` (an
advisor where `second = "none"`), `a faster tier` (a speed or service tier
other than standard where `speed = "standard"`), `a change inside the session`
(a new model with no `switch` line) or `nothing`, for an agent no line let
through, whose kind is `none`. A `person` line is a session whose later turns
follow a `switch` line, a person's choice; the agents it starts afterwards
are still held to their kinds. `unread` is a session that ran in the
window under the policy and whose record is not found, whose start neither its
`session` line nor its record shows, or whose agents' records could not be
read: a directory that exists and cannot be listed, or a Codex agent the
session names whose rollout is absent or does not show the session as its
parent, is never taken for no agents. A session Gas City lists with no key, as
it lists a Codex session, is `unread` unless a `session` line of its alias and
provider, the newest written since Gas City made it, names a session this
audit read or reported unread, with work in the window, or left out as older
than the policy. The last line counts each: `audit: <n> findings, <n> person,
<n> unread`.
`audit` exits `0` whatever it finds; in a table of today's shape it says the
city has no policy yet.

`--mail` tells the Mayor, once for each `finding:` line, with `gc mail send
mayor`; the mail names the session, the kind it was let through as and the model
that ran. It then records the session's key with the line, without its `read
from` source, in `audit-mailed.jsonl`, beside `moves.jsonl`, and a finding of
that session recorded there is never mailed again. An alias is used again after its session closes, so two sessions of
one alias that ran the same thing are each mailed once. A line an earlier audit
recorded without a session stands for the sessions that had started when it was
mailed and for no later one. A `person:` or `unread:` line
is not mailed. A mail that fails records nothing: `audit --mail` says so on
standard error and exits `1`, and the next run sends that finding again. The
report is printed first and is the same with or without `--mail`. The pack's
`policy-audit` order runs `audit --mail` hourly, and its `policy-audit` check
runs `audit --since 1d` and warns with the findings.

## Moves

`moves` lists the moves made, so that the Mayor can read what keeps recurring
before it moves a piece of work and can propose a change to a kind's default.
It reads the file of moves, `moves.jsonl`, for a move made for an agent of the
Mayor's own, and the beads that carry `weforge.policy.moved`, which a hand's
`--move` and the route tool's assignment set on the bead they moved, in the
city's scope and in each rig's (`gc bd list --all --json -n 0`, filtered by the
mark). A mark may name more than one kind, as `implement:down,review:up`; each
is one move. For a bead, the move's reason and time are those of the comment
that made it, `Policy move: <kind> one tier <up|down>: <reason>` or `Moved:
<kind> <up|down>: <reason>`; where no comment names it, the time is the bead's
last update and the reason is `none recorded`.

```text
move: <kind> <up|down> <time> <source> <state>: <reason>
ended: <bead> <status> merged <commit|none> rounds <n|none> parks <n>
moves: <n>: <kind> <direction> <n>, ...
```

`<source>` is `file` or the bead's id. `<state>` is, for a move of the file,
`used`, `lapsed` (not used within ten minutes) or `pending`, and for a bead the
bead's status. After a bead's moves comes one `ended` line with how its work
ended as the store holds it: its merge (`weforge.close.merged_commit`), its
review rounds (`gc.build.review_fix_attempts`, `none` where the bead has no
such count) and its parks (`weforge.park.count`). The last line counts the
moves of the file and of the beads together by kind, then direction, `down`
before `up`; it is `moves: 0` where none was made. `moves` changes nothing but
the move history, where it records the lapse of moves made more than ten
minutes ago; it exits `0`, and exits `1` where a listing it needs cannot be
read.

## Exit status

`0` done, and also for a city whose table is in today's shape, where the
program says the city has no policy yet; `1` a resolution or move refused, a role
that matches two agents of one scope, or an `apply` that could not list,
write or reload; `2` a table that cannot be read whole,
whose message names `capacity.toml` and the line, or invalid arguments.

`admit` has its own exit status, given above. `check` has its own exit status,
except that a table that cannot
be read whole is `2` as for the others, and a table of today's shape is the
warning `no-policy`, `1`.

`show`, `resolve`, `check` and `moves` only read the city's configuration; `apply`
writes the fragment and asks gc to reload. `move` writes the move history, and
`moves` records there the lapse of expired moves.
`admit` and `run` write policy events and consume the Mayor's pending moves.
