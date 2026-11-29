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
