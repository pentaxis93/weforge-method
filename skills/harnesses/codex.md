# codex, the Codex CLI

The facts here were checked on codex-cli 0.177.1 on 2026-12-21, from
its installed help, its saved settings and runs that failed before any turn,
unless a fact gives an older version or is marked as reported, with the
session that reported it.

## A print-mode run

A direct launch, where the city's policy does not route the run, as
[every run](SKILL.md#every-run) says:

```sh
codex exec -s read-only -m "$MODEL" \
  -c model_reasoning_effort="$EFFORT" \
  "$PROMPT" </dev/null
```

- `codex exec` reads its stdin to the end, as the prompt when none is given and
  otherwise appended to the prompt as a `<stdin>` block. It prints
  `Reading additional input from stdin...` whatever stdin is; given a pipe left
  open, it then waits without end. `</dev/null` ends at once.
- `-s read-only` runs the agent's shell commands in the read-only sandbox.
- While the saved approval policy is `on-request`, as on 2026-12-21, each run
  warns that the thread "is configured to ask a human for approval" and that
  `codex exec` rejects approval requests. A read-only review needs no approval
  and runs all the same.
- `-C <dir>` sets the agent's working root. `--add-dir <dir>` adds a directory
  the help calls writable beside it; a read-only run given one read a second
  checkout with it (first-share, 2026-12-19, reported).
- `-o <file>` writes the agent's last message to a file; `--json` prints the
  run's events as JSON lines.
- `--ephemeral` keeps no session files of the run, and so none of the record
  that shows what ran; leave it off a run whose model must be shown, such as a
  review.

Codex has no tool of its own for reading a file. Told only to "read" a file,
an agent reached for `git show`, which misses a file not yet committed
(circle-in-codex, 2026-12-21, reported). Name the commands in the prompt:
`cat`, `sed -n` and `ls`.

## A writing run

A run that writes code takes `-s workspace-write`, since the read-only sandbox
cannot edit. In escapewheel.org's hands of 2026-12-06 and 07, on codex-cli
0.167.0, that sandbox could not run the repository's build or tests, three
times over (reported). On 2026-12-23, on 0.177.1, it refused the Nix daemon and,
in a linked worktree, a commit. The caller therefore commits and runs the checks
itself before it accepts the work, and names the run's effort as for a review.

## Models

The saved settings are the operator's, in `~/.codex/config.toml`: `model` and
`model_reasoning_effort` are the defaults a run that names neither takes, and
they move with the operator's own work. On 2026-12-06 a run that named no
effort ran at medium; on 2026-12-21 the defaults were `gpt-6.3-astra` at
`xhigh`, the city's premium tier at its highest effort. Name both on every run
you launch directly, from the city's `capacity.toml`: a review is heavyweight,
`gpt-6.2-sol`. A run through the policy takes both from its kind.

`-m` names a run's model, and `-c key=value` overrides any key of the saved
settings for the run alone, its value read as TOML, as in
`-c model_reasoning_effort="high"`. The help of 0.177.1 calls `-c` deprecated
and prefers a dedicated flag, but `codex exec` has none for the effort, and
`-c model_reasoning_effort="low"` still took effect.

On the operator's ChatGPT account, a model Codex does not know fails before any
turn, after the configuration is loaded: `-m no-such-model` exits 1 with "The
'no-such-model' model is not supported when using Codex with a ChatGPT
account", having printed the header. That checks a configuration without
spending a turn. It is not free of effects: circle-in-codex reported on
2026-12-21 that the configuration's MCP servers start first, and that with
`RUST_LOG=warn` it shows errors in loading the configuration or a role.

## What a run used

`codex exec` prints a header to stderr before the run, naming among others the
`model`, the `approval` policy, the `sandbox`, the `reasoning effort`, as
`reasoning effort: low`, and the `session id`; the agent's answer goes to
stdout. The header says what the run is set to use, and prints even for a run
that fails before any turn. What ran is in the run's record,
`~/.codex/sessions/<year>/<month>/<day>/rollout-<time>-<session id>.jsonl`:
each `turn_context` line's `payload` names the `model` and `effort` of a turn,
which is where the pack's policy audit reads it.

## Profiles, roles and permission profiles

`codex -p NAME`, or `codex exec -p NAME`, layers `$CODEX_HOME/NAME.config.toml`
on the saved settings, so a profile can carry MCP servers and settings that no
other Codex run sees. circle-in-codex reported on 2026-12-21, with a working
example in sigil-workings' `.agents/codex/` (private):

- An agent role goes in `[agents.X]` with a `config_file`, and the role's file
  must stand alone as a valid configuration. A role cannot drop an MCP server
  its parent holds.
- The interactive client's own `codex_tui` server, whose tools read and message
  the host's other Codex threads, is switched off by configuring a disabled
  entry under that name.
- In a permission profile, a more specific `read` entry holds a subtree
  read-only under a `write` entry. A path whose parent is a file crashes
  `bwrap`.
- MCP servers run outside the sandbox (`NoNewPrivs` 0, shown by trial); the
  help of `--trust` says as much of a trusted project's MCP commands.

`codex sandbox -p NAME -P PROFILE -- <command>` runs a command under a
permission profile with no model, which tests the profile.

## Trust

Codex trusts a project by its path, in the saved settings as
`[projects."<path>"]` with `trust_level = "trusted"`, and trusts each hook by
its hash, under `[hooks.state."<hooks file>:<event>:..."]` with
`trusted_hash`. On 0.167.0 (2026-12-03), a pool worker in a path the settings
did not list as trusted loaded no project hooks, so gc's prime never ran and
its `gc hook --claim` input stayed queued, at 0% context with "2 warnings".
Once the path was trusted, Codex asked "Hooks need review" once for the
repository's `.codex/hooks.json`, which a pool worker cannot answer. A rig
whose checkout moves loses its trust that way, as escapewheel.org's did when it
moved to a new root, so a new or moved rig's checkout and worktrees root are
trusted, and its hooks reviewed, before a Codex worker starts there.

`codex exec --trust` saves trust for the project and its future runs, even
with `--ephemeral`, and does not override a project the settings mark as
untrusted. `--dangerously-bypass-hook-trust` runs enabled hooks without a saved
hash for that run, the project's own hooks in the session's directory as well
as any given on the command line. The pack's launches of Codex pass it in a
city whose `capacity.toml` holds `[policy]`, so that the pack's own hooks run,
as the pack's reference (`docs/reference.md`) says.
