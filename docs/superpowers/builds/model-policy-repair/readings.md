# model-policy-repair: the readings in a scratch city

model-policy's proof in a scratch city (Task 6.2,
`docs/superpowers/builds/model-policy-proof/readings.md`) found four behaviors
that differ from the plan. This change repairs each, and repeats the proof's
reading of each in a scratch city before and after its fix. This record holds
those readings, one section a behavior.

## How it ran

On Babbie, on 2026-11-29, on the city's pins: Gas City
`1.5.1+7497.load-once.hook.antigravity-skills`, whose source is read at
`v1.5.1`. A citation is a path there. The scratch city was made by
`gc init --template minimal --default-provider claude
--skip-provider-readiness --no-start` under
`/var/mnt/scratch/model-policy/repair/`. Every `gc` call ran under `env -i`,
with `HOME`, `GC_HOME`, `XDG_RUNTIME_DIR`, `TMUX_TMPDIR` and `TMPDIR` inside
the scratch directory, as the proof's did. Its own supervisor ran in the
foreground on port 18473. The city held the minimal template's `mayor` and
`bd.dog`, and scratch agents in `agents/<name>/`, each with or without
`provider = "codex"`.

The table was `capacity.toml` in the new shape, with the proof's four classes
and their efforts (`high`), `[policy]` with `speed = "standard"` and `second =
"none"`, and three kinds. `orchestrate` was heavyweight and tied to Claude with
the role `mayor`, `research` was middleweight, and `deploy` was middleweight,
tied to Codex with the scratch agent `named-codex` as its role. So the floor,
the research tier, is `claude-sonnet-5-5` at `high` on Claude and
`gpt-6.1-terra` at `high` on Codex.

`claude` and `codex` were the proof's stand-in, which logs its arguments and
environment and holds its pane as the harness would. Gas City starts a
session's pane with the login `PATH`, not the supervisor's. The first sessions
of this city therefore started the real Claude Code and Codex, under the
scratch `HOME` with no login, so that neither could reach a model. They were
killed once seen, and their command lines kept. From then on the stand-in was
linked from the scratch `HOME`'s `.nix-profile/bin`, which comes before the
system's on that `PATH`, and every start below is a stand-in's.

The evidence is kept on Babbie under `/var/mnt/scratch/model-policy/repair/`:
`ev/` holds each phase's `city.toml`, fragment, `gc config show --json`,
`apply` and `check` output and the stand-ins' logs, and the scripts that ran it
are beside it.

## 1. The providers' floor

The proof's reading 1a: the fragment's `[providers.claude] option_defaults` and
`[providers.codex] option_defaults` do not reach the configuration, so an agent
the fragment does not name starts on the harness's defaults.

### The cause, in Gas City's source

`internal/config/compose.go`, `mergeProviders`: a provider an included file
declares is added whole where the city has none of that name. Where
`city.toml` already declares it, `deepMergeProvider` merges the included one
field by field. Its cases are the scalar fields, `args`, `process_names`,
`env` and `upstream_env`. `option_defaults`, `base` and `args_append` have
none, and are dropped without a warning. A provider patch
(`internal/config/patch.go`, `ProviderPatch`) has no `option_defaults` field.
The pack's Gas City series does not touch that merge.

### Before: the installed build

`city.toml` declared `[providers.claude]` and `[providers.codex]`, each with
its builtin `base` and `ready_delay_ms = 0` and no `option_defaults`, as Task
6.3 leaves the city. The installed `weforge-policy apply` (`weforge-method
0.1.0`, the proof's build) wrote the fragment. Its reload overran its bound,
which another of this change's beads concerns, and the fragment was loaded
all the same.

- `gc config show --json` gave `claude` and `codex` an empty
  `OptionDefaults`, while the fragment's eight `env` keys on Claude and the 31
  `args_append` arguments on Codex were there.
- Agents the fragment did not name, added after the `apply`, started thus:
  `new-claude` (the workspace's provider) with `--effort max` and no
  `--model`, and `new-codex` (`provider = "codex"`) with `--model gpt-5.5 -c
  model_reasoning_effort=xhigh`. The real harnesses' command lines and the
  stand-ins' logs agree.
- The agents it named started at their entries: `mayor` on
  `claude-opus-5-5` at `high` and `named-a` on `claude-sonnet-5-5` at `high`.

### The fix

The fragment declares Claude and Codex itself, each that the table names, with
its builtin `base`. `city.toml` declares neither, and gives its own settings
for them as `[[patches.providers]]` entries, which apply after the files are
merged. `apply` writes the provider sections whatever the configuration had
before. Once the fragment is written, `apply` reads the configuration Gas City
resolves. Where a provider lacks the floor there, it says so on standard
error, naming `city.toml` or a file included ahead of the fragment where one
declares the provider, and exits `1`. The `policy` check fails the same as
`floor`. A table
that would leave a provider patch of `city.toml`, or of a file it includes,
with no provider is refused, and the check fails it as `provider-patch`. ADR
0038 records the decision and the alternatives. Where `gc` cannot show the
configuration with the fragment written, `apply` puts back the fragment the
city last loaded and reloads nothing. The reading of the resolved
configuration, the includes, the refusal and the restore came from the
reviews on Codex, and the tests hold them; the scratch city read the first,
under "After: the reviewed build", and not the others.

### After, by hand

Before the code changed, `city.toml` was moved to the new form, with `ready_delay_ms = 0` for
each provider as a patch, and `base` was added by hand to the installed
build's fragment. `gc config show` then gave `claude` `claude-sonnet-5-5` at
`high` and `codex` `gpt-6.1-terra` at `high`, with the patches' `ReadyDelayMs`
of 0 and Codex's `args_append` whole. Restarted, `new-claude` came up on
`claude-sonnet-5-5` at `high`, with `CLAUDE_CODE_SUBAGENT_MODEL`, the short
names and both switches in its environment, and `new-codex` on
`gpt-6.1-terra` at `high` with the pack's hooks.

### After: this change's build

Built with `nix build` from this change's tree
(`/nix/store/3mb4qn4jmsr7va3rh5rraqwrrd5z50ba-weforge-method-0.1.0`):

- `apply` wrote `[providers.claude]` and `[providers.codex]` with `base =
  "builtin:claude"` and `"builtin:codex"` and the floor. `gc config show` gave
  both providers the floor, and `check` had no failure.
- Agents added after that `apply`, which the fragment did not name, started at
  the floor: `later-claude` on `claude-sonnet-5-5` at `high` with the floor's
  environment, and `later-codex` on `gpt-6.1-terra` at `high` with Codex's
  hooks and agent types.

The counter-case was `city.toml` declaring `[providers.claude]` again, beside
the patch for Codex:

- `gc config show` gave `claude` an empty `OptionDefaults` again, and `codex`
  its floor.
- `check` exited `2` with one failure, `floor:`, naming the fragment's
  `claude-sonnet-5-5` at `high`, the configuration's `none` and `none`, and
  `city.toml`'s `[providers.claude]` as the cause.
- `last-claude`, added then, started with `--effort max` and no `--model`.
- `apply`, in the build run first, exited `1` on its reload's bound before it
  said the floor's loss. The program now says it as soon as the fragment is
  written, which a test holds. Rebuilt so
  (`/nix/store/0nyxydc2fzmpzbnib01v6c9djl0vsrwq-weforge-method-0.1.0`), it
  printed `wrote:`, then the line naming `city.toml`'s `[providers.claude]`
  and the patch to give instead, then `reloaded: soft` and `recorded:
  applied`, and exited `1` with `the fragment is loaded and the providers'
  floor is not in force`.

With `city.toml` put back in the new form, the same build's `apply` exited
`0`.

### After: the reviewed build

The reviews on Codex led `apply` to read the configuration Gas City resolves
once the fragment is written, which is what an unnamed agent starts on. The
build of the reviewed tree
(`/nix/store/fd9xisd985pcjwg7rhz8fycsm1a6p0xk-weforge-method-0.1.0`) was read
in the same scratch city, restarted, in three shapes of `city.toml`:

- **The new form.** `apply` wrote the fragment and said nothing of the floor.
  `check` had no failure.
- **`[providers.claude]` declared again.** `apply` said that the
  configuration gives Claude model `none` and effort `none`, not the floor of
  `claude-sonnet-5-5` and `high`, and named `city.toml`'s declaration and the
  patch to give instead.
- **Claude's patch given `_replace = true`.** `apply` said the same of
  Claude, naming as the cause a file or patch that replaces the fragment's
  Claude, since no file the program reads declares it. `check` failed it as
  `floor`.

In each shape the soft reload then overran `apply`'s bound of 35 seconds, or
met another reload in progress, so `apply` exited `1` on the reload, as in the
proof's reading 1. This change's other beads concern it. The scratch city was
then stopped with `gc stop` and its supervisor with `gc supervisor stop`, and
no process of it was left. Its directory stays, for the readings of this
change's other behaviors.

### Seen beside it

The `apply` that names an agent no kind lists writes it on the city's own
provider, Claude, whatever the agent's own `provider`: `new-codex`, named by
the second `apply`, started on `claude-sonnet-5-5`. This is the proof's note
on the implicit `codex` agents, which another bead of this change concerns.

## 2. The mend

The proof's reading 1b: with the fragment naming an agent the configuration
has lost, `gc weforge-method policy apply` is an unknown command and only
`weforge-policy apply --city` runs, and the mend's first write, the fragment
not yet whole, is loaded and relaunches the standing sessions.

### The cause, in Gas City's source

`cmd/gc/cmd_pack_commands.go`, `registerPackCommands`: gc adds a pack's
commands only once the city's configuration loads, and gives up silently where
it does not. `internal/config/patch.go`, `ApplyPatches`: an agent patch whose
target is absent is an error, which stops the load. So while the fragment
names a lost agent no pack command exists, and no change of this pack can give
one. That half is a finding for upstream, brought to the Mayor.

`cmd/gc/city_runtime.go`: a reload that fails leaves the controller's dirty
mark set, so it tries again at every tick, keeping the old configuration
until one loads. `cmd/gc/controller.go`, `shouldIgnoreConfigWatchEvent`: the
watch ignores paths under `.gc/`, where the fragment lives, so it is the tick
that loads a write of the fragment, not the watch. Whichever write first loads
is loaded at once, and a mend that writes a fragment not yet whole races the
tick.

### Before: main at the merge of the providers' floor

Built from `247ea9db`
(`/nix/store/0wzl9l4dqm7qs1cg33zsknanpy05l1w2-weforge-method-0.1.0`), whose mend writes the provider sections alone
first. The scratch city ran with the Mayor up on `claude-opus-5-5` at `high`.
The agent `last-claude`, which the fragment names, was moved out of `agents/`
at 00:07:14Z on 2026-11-30.

- The controller answered `config reload: ... agent "last-claude" not found in
  merged config (keeping old config)`, and `gc config show` failed the same.
- `gc weforge-method policy apply` printed `gc: unknown command
  "weforge-method"` and exited `1`.
- `weforge-policy apply --city` printed `wrote:`, `mended:`, `reloaded: soft`
  and `recorded: applied`, and exited `0`. A copy of the fragment taken every
  0.2 seconds held three texts in turn: the stale one with 12 agent entries,
  the provider sections with none, and the whole with 11.
- The supervisor logged one `Config reloaded: 11 agents (-1)` (rev
  `ff0e98385d71`), after the whole was written, and no relaunch. This time the
  tick came after the second write; in the proof's run it came between them,
  and relaunched the Mayor, the liaison and the dog. A text that loads stood
  on disk while the city was trying to load at every tick.

### The fix

The mend makes a shadow of the city, `.<city>.policy-mend`, beside the city's
directory with its links resolved, as gc resolves the path it is given. It
links every entry of the city but `city.toml`, and whose `city.toml` is the
city's with the include that names the fragment pointed at the provider
sections alone. It reads `gc config show` and `gc agent list` there, removes
the shadow, and writes the fragment once, whole. The stale fragment stands
until then, so the city keeps failing to load and keeps its old configuration
until the whole is written. A shadow that does not load either, or a
`city.toml` that does not include the fragment, writes nothing; a whole that
does not load puts the stale fragment back. Anything at the shadow's name,
a shadow a killed mend left among them, stops the mend, and is left for a
person. The mend's documented command is
the program itself, `weforge-policy apply --city <path>`: the help says so,
the check's `fragment-agent` finding and the doctor's help name it, and ADR
0038 and the plan's Decision 11 carry the change. The tests hold the order of
the calls, the texts of the fragment before each, the shadow's `city.toml`,
its links and its removal, a `city.toml` that includes the fragment twice,
the shadow of a city reached through a link, and each refusal, anything at the
shadow's name among them. The reviews on Codex found the last three.

Tried by hand before the code: with `last-claude` removed, a shadow made by
the shell gave `gc agent list` every agent but `last-claude` and `gc config
show` both providers' floor, in about a second each, and wrote nothing in the
city.

### After: this change's build

Built with `nix build` from this change's first revision
(`/nix/store/m0442dlxb3cwggaknbgiyqppmlbyllrw-weforge-method-0.1.0`). The
reviews' fixes change no step this city takes, since its path passes
through no link and no directory stood at the shadow's name. The agent was
put back and the city applied, which wrote the same fragment the reading began
with, and the reading was run again the same way.

- The controller kept its old configuration, and `gc weforge-method policy
  apply` was an unknown command, as before.
- `weforge-policy apply --city` printed `wrote:`, `mended:`, `reloaded: soft`
  and `recorded: applied`, and exited `0`.
- The fragment held two texts: the stale one with 12 agent entries, then the
  whole with 11, the same text as the whole before.
- The supervisor logged one `Config reloaded: 11 agents (-1)`, at the same rev
  `ff0e98385d71`, and accepted drift on no session; no session started or was
  relaunched. No shadow was left beside the city.

The agent was then put back, the fragment applied whole again, and the city
and its supervisor stopped.

The evidence of both readings, and the script that ran them, are kept under
`/var/mnt/scratch/model-policy/repair/mend/`.

## 3. A refusal the hook did not answer

The proof's reading 4: once in five Codex runs, a spawn the hook refused ran
anyway, on `gpt-6-astra` at `high`, and the same session's next spawn left no
line of the hook at all. On 2026-11-30, on the same pins.

### The cause, in the proof's evidence and the program

The hook is slow, and slowest where it writes. In the proof, the runs that kept
the hook's input and answer show each call of `weforge-policy admit` taking 1.5
to 5.0 seconds. One of them, the admission of diag2's second spawn, took 5.0
seconds, and its line is in `policy.jsonl` while its answer is empty: the bound
passed after the record there too, unseen because that call was an admission,
and the harness's floor gave its child the same model.

`admit` writes its decision's line before it answers, and its worker has 4.9
seconds. The line is appended and the whole log is then read, pruned and
written again (`record::append`). `write_lines`
(`src/capacity/readings.rs`) wrote through `serde_json::to_writer` straight to
the file, which is one write call for each JSON token. Traced in the scratch
city, one refusal against an 11-line, 8 KB log made 2,310 write calls. The
city's state is on virtiofs, the live city's as the scratch's, where each write
is a round trip to the host. So the time grows with the log. The live city's
`readings.jsonl`, written the same way, is 198 KB.

So in the proof's first run, the refusal was decided and its line appended, the
rewrite passed the bound, and the hook printed nothing. Codex lets through a
call its hook does not answer. The next spawn's hook started while the first
child's `SubagentStart` hook held the log's lock. It waited out its own bound,
and its `failure` line could not take the lock in the 100 ms it has. That is
the line that was missing.

### Before: main at the merge of the mend

Built with `nix build` from main at the mend's merge
(`/nix/store/69i1zg85s9lvw1nrpjzsynhfc1y71alc-weforge-method-0.1.0`).

- **The hook alone** (`refusal/timing.sh`). `admit` was given diag2's refused
  spawn (`gpt-6.1-sol` for research), five times, against a copy of the repair
  city's table with two logs. On the proof's own log (27 lines, 17 KB), it took
  1.1, 2.9, 5.1, 2.7 and 3.0 seconds. The third run wrote its `refused` line
  and printed no answer, which is the proof's one in five. One run made 5,273
  write calls. On that log grown to 208 KB (476 lines, the proof's lines
  repeated), every run took 5.0 to 5.2 seconds, wrote its `refused` line and
  printed no answer: five in five.
- **Codex, with the log's lock held** (`refusal/codex-run`). This was the
  proof's run as `codex-run2` made it: Gas City's arguments for the scratch
  Codex session, the parent on Luna at low, the proof's prompt and a Codex home
  of its own. The hook was this build's `admit`, and the lock was held for the
  whole run, as a record slower than the bound holds it. The spawn for
  `gpt-6-astra` was not answered. Its output was a started agent, and the
  child started on `gpt-6-astra` at `high`. The second spawn ran at the floor,
  `gpt-6.1-terra` at `high`. No line was written, neither a decision nor a
  `failure`.

### The fix

A refusal is answered as soon as it is decided, before its line is written.
The worker sends the denial to the hook's main thread, which prints and flushes
it at once. Then the line is written within what is left of the bound. Where
the line cannot be written, the call stays refused, standard error says that
its refusal was not recorded, and a `failure` line says the same where the log
can be written. This holds at every door that refuses: the agent tool for any
session and for the Mayor, the shell, and a workflow. An admission is still
answered only once its line is written, so the audit holds every call the hook
let through. One that cannot be written goes through as the session made it, on
the floor, as Decision 17 has it. Plan Decision 17 and the policy help say so.

`write_lines` writes through a buffer, so a log reaches the file in a few
writes, not one for each token.

Nine further revisions, each from a review on Codex, refined this, as the
section's last part records. The policy help and plan Decision 17 state the
behaviour as it stands.

The tests: every refusal, by each door and by the Mayor, is answered within the
bound while a test holds the log's lock. An admission under the same lock goes
through unanswered, before the fix as after. The unit test counts the writes
that 100 lines take. The first and the last were seen failing first: the
refusal unanswered, and 2,400 writes for 5 KB.

### After: this change's build

Built with `nix build` from this change
(`/nix/store/vk1ldqwv4cjfzamds14krw7ks6zj8wax-weforge-method-0.1.0`).

- **The hook alone.** On the proof's log, the five runs took 20 to 37 ms, with
  5 write calls. On the 208 KB log, they took 42 to 57 ms, with 27 write calls.
  Every run answered `deny` and wrote its `refused` line.
- **Codex, with the log's lock held.** The spawn for `gpt-6-astra` was answered
  `Tool call blocked by PreToolUse hook: kind research takes the middleweight
  tier in …`, and no child ran for it. The second spawn ran at the floor,
  `gpt-6.1-terra` at `high`, unanswered, as an admission whose line cannot be
  written does.
- **Codex, as it runs.** The refusal was blocked 64 ms after the call. The
  second spawn was admitted at `gpt-6.1-terra` at `high`, and its child
  started 0.3 seconds after the call. The log holds `session`, `refused`,
  `agent` and `ran`, in that order.

Three Codex runs were made, with the parent on Luna at low and each child
asked for the word `ok`. Their Codex homes linked the host's `auth.json`, and
each link was removed after its run. The evidence, the scripts that ran it and
the rollouts are kept under `/var/mnt/scratch/model-policy/repair/refusal/`.

### The review's findings, and a second revision

The first revision's review on Codex (`gpt-6-luna` at `high`) found two
things.

- **An answer that could not be written was lost.** `answer_now` dropped the
  error of its write and its flush, so a hook whose standard output was gone
  recorded a refusal the harness never received, and said nothing. Now the
  error is told on standard error and recorded as a `failure` line after the
  decision's own. Read with each build, the reader of the hook's output having
  exited before it answered (`refusal/broken-pipe-*`): the first revision
  wrote its `refused` line and nothing else. This one wrote the `refused`
  line, said `the decision could not be answered: Broken pipe` and recorded
  it.
- **A refusal not decided within the bound is not answered.** That is Decision
  17's: a call the hook has not decided when its bound passes goes through as
  the session made it, as on any other failure, and this change keeps it. But
  one path let another hook's record keep a refusal from being decided. The
  Mayor's calls are decided under the moves lock, and each Mayor hook held that
  lock while its own line waited for the log. Behind a record slower than the
  bound, the next Mayor's call was decided only after its own bound had passed.
  Now only an admission that uses a move writes its line under the moves lock,
  so that a move is never used by a call without a line. Every other Mayor
  decision is written after the lock is let go.

The Mayor's case was read with each build (`refusal/mayor.sh`). The log's lock
was held as a slow record holds it, the Mayor's hook was given the proof's
refused spawn, and once it had answered a second Mayor call of the same spawn
was started, in three rounds a run. On the first revision, three runs left 7 of
9 second refusals unanswered, and the other 2 were answered at 4.9 and 5.0
seconds, at the bound's edge. On this revision, all 9 were answered, in 17 to
126 ms. A test holds the same case, seen failing first with no answer at all.

The second revision's review found the case it left: an admission that uses a
move still wrote its line under the moves lock, and waited there for the log as
long as the log was held. So a Mayor's refusal made while such a move was being
used waited behind that record. Now a write made under the moves lock waits for
the log at most 100 ms. While the log is busy, the moves lock is let go, and
the hook decides again from the moves as they then stand, until the log frees
or its bound passes. Where the bound passes, the admission goes through
unanswered and the move stays pending, as the sixth revision makes hold
(below). `policy run` writes the same way. Read
with each build (`refusal/mayor-move.sh`): a move of research up was made, the
log's lock was held, and the Mayor's hook was given the proof's spawn, which
the move admits. Half a second later a second Mayor call asked for
`gpt-6-astra`, above the moved tier. On the second revision, the refusal came
at 4.5 seconds in each of three rounds, freed only when the first hook's own
bound passed. On this revision it came in 36 to 277 ms. Tests hold both sides:
a refusal behind such a move, seen failing first at 4.5 seconds, and a move
whose log frees within the bound is used once and answered.

The third revision's review found two faults in that retry, both now fixed. It
tried again on any error of kind `WouldBlock`, so such an error from writing
the move's `used` event would have written the admission's line twice. Only
the log's lock still held when its wait runs out is tried again now. And it
judged the moves at the call's start each time, so a move that lapsed during
the wait could still be used. Each try now judges them at the time that has
passed since then. Tests hold both. The second was seen failing first, with
the lapsed move used.

The fourth revision's review found that where the bound passes after a
refusal is answered, standard error and the `failure` line said the refusal
was not recorded. But the worker may finish its line just after the bound.
They now say only that its record did not finish within the bound, and
where the record failed, that it failed. The record appends the line before it
rewrites the log, so a failed record may still hold the line (the seventh
revision's review). The test was seen failing first.

The fifth revision's review found that the time a try judged the moves at was
taken before the moves lock was held. So a move that lapsed while the call
waited for that lock could still be used, as it could before this change. Each
try now takes the time once it holds the lock, and a test that holds the moves
lock past a move's ten minutes was seen failing first. The same review found
that a move-using admission's line and the move's `used` event are two writes,
and that the second can fail after the first. That leaves the move pending
behind a line that says it was used. The order is model-policy's own,
unchanged here, and is left as a finding for the Mayor.

The sixth revision's review found that a timed-out Mayor hook's worker went on
trying for up to 30 seconds. So a log that freed just after the hook's bound,
while it recorded its failure, could still have the move used for a call that
went through unanswered. The worker is now given the hook's bound less 200 ms.
After that it starts no try and waits for the log no longer, so a move-using
write it starts is over, and answered, before the hook stops listening. Only a
write that itself takes longer than that margin can still cross the bound.
`policy run`, which has no bound of its own, keeps 30 seconds. The test frees
the log 4.93 seconds after the call, and was seen failing first, three times in
three, with the move used. The test that holds the moves lock now takes it with
a blocking wait. Taken without one, it failed once in the Nix build: a child
that another test forked just as the lock was let go held it until it execed.

The seventh revision's review found that a try still waited up to 30 seconds
for the moves lock itself. A worker could take it after the hook had stopped
and use the move. Now no try waits for either lock past the worker's bound, and
none starts after it. The test holds the moves lock until 4.93 seconds after
the call and finds the move unused. It was not seen failing first: on the
seventh revision the hook's own failure line happened to hold the log just
then. The fault was read in the code, not in a run.

The eighth revision's review found that the 100 ms covered only the wait for
the log's lock. The write under the moves lock then read and rewrote the whole
log to prune it, for as long as that took. Now a line written under the moves
lock is appended alone, and the next record prunes the log. A test, seen
failing first, finds the old line kept by such a write and pruned by the next.
What remains is the least that any write under a lock holds: a stall of that
one append, a seek and a write of one line, still holds back the next Mayor's
decision.

The ninth revision's review found that the worker went on after the bound. A
table or an event that was slow to read could still let it decide a refusal in
the hook's last 100 ms. It would send that refusal to a hook that no longer
read it, and then write its `refused` line: the proof's own signature, a call
on record as refused that ran. Now the worker answers a refusal only while the
hook still listens, under a lock. At the bound the hook closes that, under the
same lock, and prints any refusal already sent. A refusal decided after it is
not answered and its line is not written. The test sends the event at 4.92
seconds while it holds the log across the hook's last 100 ms, and was seen
failing first, four times in four, with the unanswered refusal on record.

The tenth revision's review, and the last, on the final revision, found only
texts that said more than the code does. A failure line is written where the
log can be written within the hook's last 100 ms. A refusal sent in the moment
between the bound and the hook's closing is still printed, and so is recorded.
The rule is that a refusal the hook no longer listens for is neither answered
nor recorded. The help, Decision 17 and the code's comments now say so.

Seen beside it, and left as Decision 17 has it: two Mayor calls that the one
pending move would both admit are both admissions, so while the log stays held
past the bound neither is answered. Both go through as the session made them.
That is an admission failing open, the same before this change as after it.

## 4. What the audit reads, the reload's time and Gas City's agent for a provider

The proof's reading 5 and the two things it saw beside reading 1. The audit
read a Codex agent's copy of its parent's history as turns the agent ran, and
dated a session by the bead Gas City keeps for it, so that the Mayor and the
liaison, whose beads are older than the policy, were never audited. `apply`
wrote no `applied` line when its soft reload overran its bound. The `codex`
agents of the city and the rig were written onto Claude. On 2026-11-30, on the
same pins.

### The causes, in the evidence and the source

- **A Codex agent's copied history.** In the proof's rollouts (`ev/codex-sessions/home1`),
  a child's rollout begins with its own `session_meta`, then the parent's
  `session_meta`, the parent's turn with the parent's `turn_id` and its
  `turn_context` (`gpt-6-luna` at `low`), a `turn_aborted` of that turn, and
  only then the child's own turn under a new `turn_id`. `records::codex` read
  every `turn_context` of the rollout as the child's.
- **A session's start.** `audit::sessions` dated a listed session by its row's
  `created_at`. A named session's bead lasts across its restarts. In the
  scratch city the Mayor's bead was made at 2026-11-29T20:28:21Z, and its
  conversation then running began at 06:58Z the next day.
- **Two more ways a session went unread, found here.** Gas City lists a hand
  on the pack's `hand` provider (WeForge's city lists every hand so), while
  its harness is Claude Code: the hand's own `session` line, and its
  environment, say `claude`. So the audit found no record and no `run` line
  for a listed hand, and every listed hand was `unread`. And Gas City lists a
  Codex session with no `session_key`, which the audit skipped without a line.
- **The reload.** Gas City's watch on its files ignores every event under a
  `.gc` directory (`cmd/gc/controller.go`, `shouldIgnoreConfigWatchEvent`), and
  the table's directory, which holds the fragment, is `.gc/weforge-capacity`
  in the scratch city as in WeForge's. Only a reload loads the fragment, so a
  soft reload that does not finish leaves it written and not loaded, and
  `apply` exited `1` before its `applied` line.
- **The `codex` agents.** Gas City adds an agent named for each provider of
  the configuration, at the city and in every rig, with that provider
  (`internal/config/config.go`, `InjectImplicitAgents`). No kind lists them,
  so Decision 10's rule wrote them on the city's provider, Claude.

### Before: main at the merge of the refusal

Built with `nix build` from main at `4f665c6a`
(`/nix/store/j0pzp4xragg41wxvvdmmh7lj7gjqgbcy-weforge-method-0.1.0`).

- **The copied history**, on the proof's own evidence (`audit-proof/`). The
  proof's audit was run again as it ran at 19:42Z: the proof's
  `policy.jsonl`, Claude transcripts and first Codex home, its table as it
  stood then (the tie of `deploy` to Codex, and the tiers before reading 6
  moved three), and a stand-in `gc` with an empty listing, since the proof's
  city is gone. It printed the proof's three findings, `ran gpt-6-luna@low`
  among them, and `unread: alpha/proof-codex-c`. The two hands the proof
  listed are not there, as nothing lists them.
- **The scratch city**, restarted with its own supervisor. Its sessions were
  stand-ins, which run no hook and keep no record, so for the Mayor real
  Claude Code ran once in print mode under the key Gas City gave its new
  conversation (`--session-id`), in the city's root, with every `GC_` variable
  of that start and the pack's `SessionStart` hook, on `claude-sonnet-5-5` at
  `high`, after the table's `orchestrate` was set to `lightweight` for this
  reading. It cost $0.03 by the harness's count. The hook wrote the
  Mayor's `session` line at 06:58:39Z, after the `applied` line of 06:58:03Z.
  `audit --since 1d` printed `unread: bd.dog-2`, `unread:
  alpha/proof-after-free` and no line for the Mayor.
- **The reload.** `apply` with a soft reload started by hand a second before
  printed `wrote:` and `gc cannot reload: ... another reload is already in
  progress`, and exited `1`; the `applied` lines stayed at seven.
- **The `codex` agent.** `apply` wrote its entry `provider = "claude"` at
  `claude-sonnet-5-5`, and `gc session new codex` started Claude Code
  (`--model claude-sonnet-5-5`).

### The fix

- A Codex agent's turns leave out each turn whose `turn_id` the rollout of the
  thread that started it holds, its own turns and those it copied in turn, so
  a grandchild's copy of its grandparent's turns is left out as well. A turn
  whose context names no id is still read as the agent's.
- A session's start is when its conversation began: the first `session` line
  of its key, else the first time its record holds, and never the bead's
  `created_at`. A listed session is read on the harness its `session` line
  names, and a hand listed on `hand` on Claude where it has none. A session
  that ran in the window under the policy and whose start, key or record
  cannot be found is `unread`. A row with no key is `unread` unless a
  `session` line of its alias and provider, written since Gas City made it,
  names a session the audit read or reported unread with work in the
  window, or left out as older than the policy.
- `apply` waits for the soft reload as long as gc does, passing gc its own
  wait of five minutes, since a soft reload is answered only at the end of the
  controller's tick (`cmd/gc/city_runtime.go`), and asks again every three
  seconds while another reload holds it back or after gc's wait ends while
  the reload goes on, for up to ten minutes. `gc session new` reads the
  fragment from the files once it is written, so the `applied` line is then
  written whatever the reload did, with the time the fragment was written,
  the time of the answer or of giving up, and whether a reload was answered.
  The audit holds no session that started in the line's window, from the
  write to the answer and two minutes more, or to the next line's write where
  none was answered, to either policy. Where no reload is answered, the
  command exits `1` and says to run it again.
  The route tool reloads the same way. The first revision wrote the line
  whatever the reload did, on the belief, from the proof's reading 1, that
  Gas City's watch loads the fragment anyway; the reading below found that it
  does not. The second asked again after an overrun of gc's 35-second bound,
  which the review found cannot succeed where every tick is longer.
- Gas City's agent for a provider, where no kind lists it, keeps that provider
  at the research tier, and no assignment or proof moves it. Where the table
  names no model on the provider, as on WeForge's `antigravity`, the agent has
  no entry and keeps the provider's defaults, and `apply`, `show` and the
  check say so.

Tests, each seen failing first: the copied history for a child and a
grandchild; the Mayor's case and its converse; a listed session dated by its
record; a hand listed on `hand`, with and without its `session` line; a row
with no key, and a fixture's row that never ran; the reload held back twice
and then answered after longer than gc's other calls are given; a failure of
it; and the agents for `claude`, `codex` and `antigravity`, beside a proof of
research in their rig. Gc's own wait ending, which records nothing, was added
with the third revision.

### After: this change's build

Built with `nix build` from this change's tree, the copied history read with
the first revision
(`/nix/store/zp7s15kqdxcmrzkba8xawjk1lc5z7ifm-weforge-method-0.1.0`), whose
audit the second does not change, and the rest with the second
(`/nix/store/wijgld742kpn91m696r1lz1y9kgp8652-weforge-method-0.1.0`).

- **The copied history.** The same replay printed the findings of
  `gpt-6-astra@high` and `gpt-6.1-terra@high`, which no line let through, and
  `unread: alpha/proof-codex-c`, and no `gpt-6-luna@low`: `audit: 2 findings,
  0 person, 1 unread`.
- **The Mayor.** `audit` printed `finding: mayor above its model let through
  as orchestrate ran claude-sonnet-5-5@high`, which is the run's, and
  `finding: mayor a second model let through as orchestrate ran
  claude-opus-5-5@high`: the run had the city's `GC_` variables and none of
  the fragment's environment, so Claude Code's advisor was on, and its record
  says so. The stand-in sessions were `unread`, as each ran in the window
  under the policy and holds no record: `a-later-claude`, `a-later-codex`,
  `a-named-a` and `a-new-codex`, whose beads are older than the first
  `applied` line and whose conversations began at the city's restart, and
  `a-codex`, `b-codex` and `a2-codex`, which Gas City lists with no key once
  the fragment gives them Codex.
- **The reload, the first revision.** With a soft reload started by hand a
  second before, `apply` wrote the fragment, said the reload had not finished,
  wrote the `applied` line (seven to eight) and exited `1`. Gas City then did
  not load the fragment. The supervisor's log shows no reload from the write
  at 06:50:31Z to 06:55:21Z, and a `codex` session started at 06:51Z on
  Claude. So that revision recorded a policy the city was not running.
- **The reload, the second revision.** The same case: `apply` said five times
  that another reload was in progress and asked again, its sixth ask finished,
  and it printed `reloaded: soft` and `recorded: applied` (eight to nine) and
  exited `0`, 28 seconds after it began. The reload started by hand had loaded
  the fragment (`Config reloaded: 12 agents`).
- **The reload, the third revision**
  (`/nix/store/cfhsc1zx9ca7fp7lgn5g6q7va0a01gkd-weforge-method-0.1.0`), in
  the scratch city started again: with a soft reload started by hand a second
  before, `apply` was held back seven times, its own reload was then taken and
  answered, and it printed `reloaded: soft` and `recorded: applied` (ten to
  eleven) and exited `0` after 48 seconds.
- **The `codex` agent.** `apply` wrote its entry `provider = "codex"` at
  `gpt-6.1-terra` and `high`, and so the `applied` line holds it. `gc session
  new codex` started Codex on `--model gpt-6.1-terra -c
  model_reasoning_effort=high` with the floor, the switch, the pack's hooks
  and the agent types.

The scratch city's table was put back, the city stopped with `gc stop` and its
supervisor with `gc supervisor stop`, and no process of it was left. The
Mayor's transcript was moved out of `~/.claude/projects/` into the evidence,
under `ev/e/`, beside each step's output.

### The review's findings, and a third revision

The patch's first revision was reviewed on Claude, by a session that wrote
none of it, and each finding was checked against the code and Gas City's
source:

- The second revision's bound on one ask was gc's 35 seconds for any call.
  A soft reload is answered at the end of the controller's tick, after its
  orders and its sessions' phases, and `gc reload` itself waits five minutes
  and two more for the controller to take the request
  (`cmd/gc/cmd_reload.go`, `reloadControlReadTimeout`). Where every tick is
  longer than 35 seconds, each ask the controller took was killed before its
  answer, and `apply` gave up after five minutes on a city that had loaded the
  fragment, saying it had not. Now the ask is given gc's own wait, and only a
  reload another holds back is asked for again.
- The `applied` line was dated when the asking ended, which after being held
  back could be minutes after the fragment loaded. It is now dated when the
  ask that finished was made; the tick that answers it loads the
  configuration before it starts a session.
- A keyless row was taken as read by any `session` line of its alias written
  since its bead was made, an earlier conversation's among them. It now needs
  the line's session to have been read with work in the window; a test of an
  earlier conversation's line, seen failing without the change, holds it.
- `apply` holds the routes lock while it waits, which can now be minutes, and
  a route command waits 30 seconds for that lock. The lock stays held, so that
  no other fragment is written and recorded between this one's write and its
  `applied` line, and the help says that a route command run meanwhile fails
  and is to be run again.
- The help said an assignment or a proof moves a provider's own agent, which
  the code and the plan do not do. It now says that none does.

The third revision was reviewed on Claude again, by a session that wrote none
of it, and each finding was checked:

- Dated at the ask that finished, the line could fall after the load, where
  another reload held the ask back and loaded the fragment itself, or before
  it, where a tick already running started a session on the old
  configuration. No one outside the controller sees when it loads the
  fragment. So the line now holds the time the fragment was written and the
  time the reload was answered, and a session that started between them is
  `unread`, held to neither policy. The texts that said a session started
  after the date runs the new fragment said more than holds, and say this now.
- A row with no key whose session the audit reported `unread` was counted
  `unread` a second time, and one whose conversation began before the policy
  was `unread` though the session was left out. A row now stands for the
  session its newest `session` line names, and is accounted for where that
  session was read, reported or left out with work in the window. What
  remains is a row whose present conversation wrote no line: it is taken for
  its last that did.
- gc's own wait ending while the reload goes on now asks again within the
  ten minutes, as a reload held back does, where it recorded nothing.

The reviewer's two reproductions became tests, and with the window's test and
gc's timeout's, each was seen failing against the third revision.
The fourth revision asks gc for the reload as the third did, so its reading in
the scratch city stands; the `written` time and the asking after gc's wait
were not read there again, and the tests hold them.

The fourth revision was reviewed on Claude a third time, by a session that
wrote none of it, and each finding was checked:

- `gc session new` reads the configuration from the files
  (`cmd/gc/cmd_session.go`), and the hand command starts sessions so. A
  fragment is therefore in force for those from its write, whatever any
  reload does, and the fourth revision, which wrote no line where no reload
  was answered, left them held to the line before. The line is now written
  whatever the reload does, with `loaded`, and where it is false the window
  stays open to the next line's write.
- A session's `session` line is written once its harness runs, after Gas
  City fixed its command, so a start the controller made before the load
  could be dated after the answer. The window now runs two minutes past the
  answer, beyond the half minute the longest start in the scratch city's
  readings took. The two minutes are not measured against a slow city.
- A session in the window that only its record showed in the audit's window
  was left out silently; the window and an unknown standing now read the
  record's last turn as well.
- A session in the first line's window was left out as older than the
  policy, as no line stood before it; the window is now tested first.
- A keyless row whose session began before the policy, with no line of it
  since, was `unread`; a session left out as older than the policy now
  accounts for its row whatever its lines' times.
- The route tool took `written` when it began to reload, after its comments
  on the part; it now takes it as the fragment is saved.

Each of these but the route tool's `written` has a test, seen failing against
the fourth revision.

The fifth revision was reviewed on Claude a fourth time, by a session that
wrote none of it. It found no defect of weight, and five small ones, each
checked and mended with a test where the code changed, seen failing against
the fifth revision:

- A session with no key and no line, or with no start, that ran only in the
  first line's window was taken for one before the policy and left out; a
  session that ran after any line's write is now under the policy.
- Where no reload was answered and the line then could not be written, the
  command said the fragment was loaded; it now says written. The doc of the
  record, the doc of the keyless match and the failure's words now say what
  the code does.
- A fragment whose text did not change opened a window all the same, which a
  failed reload then left open; such a line now holds no `written` and opens
  none, for `apply` and the route tool alike.
- A window no reload loaded ended at the next line's write by time, at the
  second; it now ends at the next line in the file's order that wrote a
  fragment, or else at the next a reload loaded, so that a line of the same
  fragment whose reload also failed ends nothing.

The final review on Claude, of the change after the help was reshaped, by a
session that wrote none of it, accepted it and found three small things. The
resolver file's pruning kept only the newest older `applied` line, which can
now be one with no `written`, so a window still open could lose its line; it
now keeps as well the newest older line with a `written` whose reload was not
answered, unless an older line, which pruning drops, closed its window. The
same reviewer found two earlier forms of that fix wrong: kept whatever
followed it, the line could reopen a window a pruned line had closed; dropped
whenever any later line closed it, the line was lost where only a recent line
did, though its window ran on into the last 56 days. Each form has a test,
seen failing against the code before it. The help said the route commands write their line only when
the fragment changes, and left out the two minutes after the answer of the
next line a reload loaded; it now says what the code does. Left as it is: a
fragment is judged unchanged against the file on disk, so where a command
wrote it and then failed to write its line, a run again records no
`written`, and the sessions started during that run's reload are held to the
line before; this needs a write that already failed.
