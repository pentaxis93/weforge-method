# Claude harness adapter

This package owns the Claude Code lifecycle adapter for the
[`weforge-run`](../../runtime/README.md) runner: how one fresh Claude
coordinator is launched for a bounded advance, and what its output exposes. The
runner owns supervision, limits, ownership and the four dispositions; the
methodology owns role, workflow and review, while operator routing configuration
owns the worker assignment. The adapter decides none of those, and imports
nothing from the method.

Delegated workers use `weforge-run menu --json` and `weforge-run dispatch
--request REQUEST.json`; the
[configured-routing reference](../../methodologies/superpowers/skills/weforge-superpowers/references/routing.md)
defines the shared request/result boundary and managed `--invocation` form.
Alongside the coordinator methods, this adapter exposes `preflight_worker`,
`prepare_worker` and `worker_response` for that path. Callers classify by the
menu's guidance and never construct a Claude-specific launch command.

[`lifecycle.py`](lifecycle.py) implements those worker entry points and the
coordinator entry points `preflight(execution)`, `prepare(invocation)` and
`observe(events, returncode)`.

## Launch

Every coordinator is a fresh print-mode session with its own session ID. The
prompt is supplied on stdin — never interpolated into a command — and the argv
is an exec list, so paths with spaces need no quoting. This describes adapter
behavior, not a caller launch path; callers use `weforge-run dispatch`:

```text
claude --print --model MODEL --effort LEVEL --session-id UUID
       --output-format stream-json --verbose
       [--permission-mode MODE] [--permission-prompts host|none]
       [--setting-sources user,project,local] [--restricted] [--strict-mcp-config]
       [--add-dir DIR...] [--allowed-tools ...] [--disallowed-tools ...] [--tools ...]
```

New missions may request exactly `low`, `medium`, `high` or `xhigh`. Before an
executable lookup or any process spawn, the adapter requires a qualified
model/effort pair in its small static table. The retained bounded probe below
qualifies `claude-opus-5` with `high` (2026-09-16, Claude Code 2.1.273).
On 2026-09-17, `claude --version` reported Claude Code 2.1.274 and `claude
--help` listed `low`, `medium`, `high`, `xhigh`, `max` for `--effort`; that is
CLI-wide spelling evidence, not model-specific evidence, so it does not qualify
additional pairs. An unknown model or unsupported pair names the requested model
and effort and tells the operator to qualify that exact pair and update the
adapter-local table. There is no fallback, substitution, downgrade or
approximation.

A second [bounded probe](../../docs/evidence/WM-18-planning-probe.json) on
2026-09-21 (Claude Code 2.1.278) qualifies exactly `claude-opus-5[1m]` with
`high`. The init event exposed that literal model, while terminal `modelUsage`
reported `contextWindow: 1000000` and canonical model `claude-opus-5`. Served
effort was absent. The adapter keeps the `[1m]` suffix in argv and session-model
comparison; auxiliary usage model names do not replace the session model.
This is bounded launch evidence, not sustained capacity or future availability.

The supplied model, effort and permission settings are passed through exactly.
There is no effort spelling translation: the qualified pair uses the mission
spelling literally. The adapter never adds `--resume`, `--continue`,
`--fork-session`, a fallback model or a permission bypass. A conflict with a
flag the runner controls (`--model`, `--effort`, `--session-id`, `--print`,
`--output-format`, `--verbose`, any resume form), a blanket bypass request
(`dangerously_skip_permissions`) and any unsupported setting are refused in
preflight, with a reason, before anything is launched. A missing CLI, an
authentication failure, a permission denial and an unavailable model are
reported as they happened; none of them is ever worked around by widening access
or substituting a backend.

Supplied `permissions` keys: `permission_mode`, `permission_prompts`,
`setting_sources`, `restricted`, `strict_mcp_config`, `add_dir`,
`allowed_tools`, `disallowed_tools`, `tools`.

## Observation

`observe` parses the captured stream-JSON output. The `system`/`init` event
supplies the session identity and any exposed model or effort; the `result`
event supplies a terminal status, and its `permission_denials` are recorded as
errors. Nothing is inferred when the harness exposes nothing: absent session,
model or effort telemetry is unknown, never fabricated. An exposed model or
effort that differs from the requested setting stops continuation for the caller
to resolve, with the observation retained.

## Probe (claude 2.1.273, 2026-09-16)

One bounded disposable probe in a throwaway checkout, with execution settings
supplied explicitly (model `claude-opus-5`, effort `high`, permission mode
`acceptEdits`, permission prompts `none`, tools `Read`). The coordinator was
asked to read its prepared invocation and report the identity it records:

```text
claude --print --model claude-opus-5 --effort high
       --session-id 22584961-80a8-4ff1-92c0-9d93a0176368
       --output-format stream-json --verbose
       --permission-mode acceptEdits --permission-prompts none --tools Read
```

Exit 0 in 6.4 s, 24573 bytes of stream JSON, no stderr. Events seen:
`system/init`, `system/hook_started` and `system/hook_response` (twice each),
`user`, `assistant` (three), `rate_limit_event` and `result/success`. Requested
against exposed: the `init` event reported `model: claude-opus-5` — the exact
requested name — `permissionMode: acceptEdits`, and `session_id` equal to the
`--session-id` the adapter issued, so the fresh session identity is the runner's
own. The coordinator read the prepared invocation and returned its exact
`invocation_id`.

## Limitations

- The probe establishes launch, settings exposure, session identity and event
  parsing for one bounded turn. It is not lifecycle qualification: supervision,
  exclusion, limits, stop and recovery are the runner's, proven separately.
- `--tools` restricts the built-in tool set only. The probe's session still
  loaded MCP tools from ambient configuration; use `strict_mcp_config` to
  exclude them. Ambient user settings also ran hooks (`system/hook_started`)
  unless `restricted` or `setting_sources` narrows them. The adapter states
  every setting it was given explicitly, but it cannot cancel what the harness
  loads on its own.
- `result.modelUsage` may name auxiliary models besides the session model (the
  probe's run also used `claude-haiku-4-5-20251001`). The exposed session model
  is the `init` event's, and only that one is compared with the request.
- A worker this CLI starts is observable only when it is a local process the
  runner launched and recorded (`weforge-run worker launch`): the runner then
  observes and terminates its whole process group. Background sessions
  (`--bg`), cloud sessions and any native handle that outlives the recorded
  group are not observable or terminable by this adapter; they stay ownership
  barriers until handle-specific terminal evidence settles them. No lifecycle
  capability is claimed from a process exit alone.
- Local `--help` is the starting reference only. The probe exercised exactly one
  setting set — model `claude-opus-5`, effort `high`, permission mode
  `acceptEdits`, permission prompts `none`, tools `Read` — so only the launch,
  argv, settings exposure, session identity and event parsing under those
  settings were observed against the real CLI. The rest of the documented
  surface (`--add-dir`, `--restricted`, `--strict-mcp-config`,
  `--setting-sources`, `--allowed-tools`, `--disallowed-tools`) is covered by
  the deterministic adapter checks, not by this probe.

## Checks

Deterministic adapter checks (no CLI is invoked) live with the runner:

```sh
python3 -m unittest discover -s runtime/checks -p 'test_*.py'
```
