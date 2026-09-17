# Codex harness adapter

This package owns Codex worker launching and Codex-specific compatibility
behavior for WeForge Method. Methodology integrations read `weforge-run menu
--json` and use `weforge-run dispatch --request REQUEST.json`; the
[configured-routing reference](../../methodologies/superpowers/skills/weforge-superpowers/references/routing.md)
defines that shared boundary. The [`codex-worker`](skills/codex-worker/SKILL.md)
capability retains the installed-plugin path resolver used to build a routed
worker's effective brief. Methodology still owns role, workflow and review.

Install the manifest's skills in both Claude and Codex profiles. Ordinary
delegation goes through the shared menu/dispatch interface; callers do not choose
between a native subagent and a vendor command or supply an independent model
override.

Active compatibility behavior and its retirement test are recorded in
[`workarounds/plugin-skills-in-exec.md`](workarounds/plugin-skills-in-exec.md).
Run the package's [checks](checks/README.md) before delivery.

## Lifecycle adapter

[`lifecycle.py`](lifecycle.py) is this package's adapter for the
[`weforge-run`](../../runtime/README.md) runner: how one fresh Codex coordinator
is launched for a bounded advance, and what its event stream exposes. It
implements `preflight(execution)`, `prepare(invocation)`,
`preflight_worker(execution)`, `prepare_worker(...)`,
`worker_response(events, output_dir)` and `observe(events, returncode)`. The
runner/dispatcher owns supervision, limits and ownership; the adapter decides
nothing about method or development, and imports nothing from the method.

Every coordinator is a fresh `codex exec`. The prompt is supplied on stdin —
never interpolated into a command — and the argv is an exec list, so paths with
spaces need no quoting. This describes adapter behavior, not a caller launch
path; callers use `weforge-run dispatch`:

```text
codex exec --model MODEL --config model_reasoning_effort="LEVEL" --cd WORKSPACE
           --json --output-last-message INVOCATION_DIR/last-message.md
           [--sandbox MODE] [--config approval_policy="POLICY"]
           [--config sandbox_workspace_write.network_access=true]
           [--skip-git-repo-check] [--add-dir DIR] -
```

`codex exec` is a narrower surface than the interactive `codex`: it has neither
`--ask-for-approval` nor `--search`, so a supplied approval policy travels as a
config override (`untrusted`, `on-failure`, `on-request`, `granular` or `never`,
the variants this CLI itself names). Supplied `permissions` keys: `sandbox`,
`approval`, `network_access`, `skip_git_repo_check`, `add_dir`.

`network_access` is an optional strict boolean. It is passed unchanged as
`sandbox_workspace_write.network_access`, and only when supplied. It is accepted
only with an explicitly supplied `sandbox: workspace-write`, because Codex
ignores the key under other modes. A non-boolean value, or the key under any
other sandbox, fails preflight. An explicit `false` also fails preflight as an
unsupported configuration: under it the bridge cannot connect back (see the
return path below). An omitted key is accepted, because ambient Codex
configuration may enable network access; without it, the coordinator's bridge
`preflight` exits 2 (unsupported configuration) and no result reaches the runner.

New missions may request exactly `low`, `medium`, `high` or `xhigh`. Before an
executable lookup or any process spawn, the adapter requires a qualified
model/effort pair in its small static table. The table was derived on 2026-09-17
from `/var/lib/orca/.codex/models_cache.json`, observed with `codex-cli 0.154.0`:
`gpt-6-astra`, `gpt-reserve`, `gpt-5.6-sol`, `gpt-5.6-terra`, `gpt-5.6-luna` and
`gpt-5.5` each listed all four mission efforts. The cache is evidence only; it
is undocumented and user-local, so launch eligibility never reads it. An unknown
model or unsupported pair names the requested model and effort and tells the
operator to qualify that exact pair and update the adapter-local table. There is
no fallback, substitution, downgrade or approximation.

The supplied model, effort and permission settings are passed through exactly.
There is no effort spelling translation: qualified Codex pairs use the four
mission spellings literally, including `xhigh`. The adapter never resumes, forks
or continues a conversation, never adds a fallback model and never broadens a
sandbox or approval setting. A conflict with a flag the runner controls, a
blanket bypass request and any unsupported setting are refused in preflight,
with a reason, before anything is launched. A missing CLI, an authentication
failure, a permission denial and an unavailable model are reported as they
happened.

While the workaround above is active, required plugin skills are resolved with
this package's [`resolve_plugin_skill.py`](skills/codex-worker/resolve_plugin_skill.py)
and the prompt is prefixed with an explicit instruction to read each resolved
absolute `SKILL.md` completely. The installed skill is read where it is
installed: never copied, edited or presented as native plugin injection. A
resolver failure fails preflight. Resolved paths are memoized for a supervisor's
lifetime, so a plugin upgraded mid-run is picked up by the next run.

`observe` parses the captured JSONL events for the session identity
(`thread.started.thread_id`), exposed model/effort fields and harness errors.
Nothing is inferred when the harness exposes nothing. An exposed served model or
effort that differs from the requested setting is a retained execution failure;
missing telemetry is unknown, not confirmation.

### Probe (codex-cli 0.154.0, 2026-09-16)

One bounded disposable probe in a throwaway checkout, with execution settings
supplied explicitly (model `gpt-5.6-sol`, effort `high`, sandbox `read-only`,
approval `never`). The coordinator was asked to read its prepared invocation and
report the identity it records:

```text
codex exec --model gpt-5.6-sol --config model_reasoning_effort="high"
           --cd "/tmp/weforge probe codex .../work space" --json
           --output-last-message ".../invocations/<id>/last-message.md"
           --sandbox read-only --config approval_policy="never" -
```

Exit 0 in 10.5 s, 3615 bytes of JSONL, no stderr. Events seen:
`thread.started`, `turn.started`, `item.started`, `item.completed` (three) and
`turn.completed`. The session identity came from `thread.started.thread_id`
(`01a0a798-…`), which Codex issues itself — unlike Claude, the runner cannot
impose a session ID here. Under `read-only` with `approval_policy="never"` the
coordinator read the prepared invocation and returned its exact `invocation_id`,
also written to `last-message.md`.

The first attempt of this probe is retained as evidence: it used
`--ask-for-approval`, which the interactive `codex` accepts and `codex exec`
does not, and failed in 0.0 s with exit 2, no events and
`error: unexpected argument '--ask-for-approval' found`. The adapter was
corrected to the documented `exec` surface, and a check now holds its argv to
the options `codex exec` accepts.

### Workspace-write return path (codex-cli 0.154.0, 2026-09-16)

The runner binds its control socket under the Git directory, outside the
sandbox. The coordinator must connect to it through `/proc/self/fd/N`. Executed
probes and one trial through `weforge-run` established the following (evidence
index in
[qualification notes](../../runtime/checks/qualification.md#codex-workspace-write-2026-09-16)):

- `workspace-write` with `network_access` false: AF_UNIX `bind()` and
  `connect()` are refused with `EPERM`, both under the Git directory and at a
  short relocated workspace path. The bridge cannot return, and relocation does
  not help. The adapter therefore refuses an explicit `false` in preflight,
  before anything is reserved or launched.
- `workspace-write` with `network_access` true: `connect()` succeeds, while
  `bind()` under the read-only `.git` fails with `EROFS`. A real runner trial
  (`gpt-5.6-luna`, low, approval `never`) completed bridge `preflight` and
  `submit`, and the runner accepted the `fulfilled` result.
- `danger-full-access` with approval `never` remains supported and was reprobed.

Codex also loads ambient `~/.codex/hooks.json` hooks and installed Codex skills
without reporting them in `--json` events. A supplied permission does not bound
those.

### Limitations

- The probe establishes launch, settings, session identity and event parsing for
  one bounded turn. It is not lifecycle qualification: supervision, exclusion,
  limits, stop and recovery are the runner's, proven separately.
- This CLI exposes no model in its event stream (`turn.completed` carries token
  usage only), so `observe` reports no model and a Codex reported-model mismatch
  cannot be detected. The requested model is still passed exactly; it is simply
  never echoed back. No telemetry is invented to fill the gap.
- A worker this CLI starts is observable only when it is a local process the
  runner launched and recorded (`weforge-run worker launch`): the runner then
  observes and terminates its whole process group. Sessions on the shared local
  app-server daemon, `codex cloud` tasks and any native handle that outlives the
  recorded group are not observable or terminable by this adapter; they stay
  ownership barriers until handle-specific terminal evidence settles them. No
  lifecycle capability is claimed from a process exit alone.
- Local `--help` is the starting reference only. The probe exercised exactly one
  setting set — model `gpt-5.6-sol`, effort `high`, sandbox `read-only`,
  approval `never` — so only the launch, argv, session identity and event
  parsing under those settings were observed against the real CLI. The
  workspace-write return path above adds one runner trial with
  `network_access: true`. The rest of the documented surface (`--add-dir`,
  `--skip-git-repo-check`, the other `sandbox` and `approval` values) is covered
  by the deterministic adapter checks, not by a probe.
