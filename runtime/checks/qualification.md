# Source-local lifecycle qualification

How the complete local lifecycle was qualified against the real Codex and Claude
CLIs, and where the evidence for each case lives. This is a method description
and an evidence index, not an installed harness, a benchmark or a release matrix.

Trials against live models are not reproducible in the strict sense: they need
real authentication, they cost real usage, and the text a coordinator writes
differs every run. The reproducible part of this unit is the deterministic suite
(`python3 -m unittest discover -s runtime/checks -p 'test_*.py'`). What follows
describes the method precisely enough to judge these claims and to repeat the
trials approximately.

Deterministic behaviour is proved by
`python3 -m unittest discover -s runtime/checks -p 'test_*.py'`. That suite
cannot establish what a real coordinator writes, so the cases below drive real
sessions through `weforge-run` and inspect the decisions and artifacts they
actually produced. A failed authentication, model access or capability leaves
the affected acceptance condition incomplete; it is never recorded as passed.

## Environment

| Item | Value |
|---|---|
| Host | Fedora Linux, kernel 7.1.8, x86-64 |
| Python | 3.14.7 |
| Codex CLI | `codex-cli 0.154.0`, ChatGPT login, `CODEX_HOME=/var/lib/orca/.codex` |
| Claude Code | `2.1.273` |
| Requested Codex execution | model `gpt-5.6-sol`, effort `high` |
| Requested Claude execution | model `claude-opus-5`, effort `high` |
| Upstream Superpowers | 6.3.0, installed in both harness plugin caches |
| Fixture filesystem | `/var/tmp` (overlay); `check_local_filesystem` accepts it |

Every execution setting is supplied explicitly in every request. The runner
infers no model and no permission, so nothing here relies on a harness default.

## The candidate payload snapshot

Each session loads the method from a byte copy of the candidate tree, never from
an installed profile, so no live profile is modified:

```sh
python3 .superpowers/sdd/WM-6/qualification/tools/qual.py snapshot SNAPSHOT_DIR
```

It writes `SNAPSHOT_DIR.manifest.json` with a per-file SHA-256 manifest and a
`tree_sha256` over that manifest. Verify it again after a wave; an unchanged
tree hash is what makes the run attributable to one candidate.

## Disposable fixtures

```sh
python3 .superpowers/sdd/WM-6/qualification/tools/qual.py fixture PATH --variant VARIANT
```

Each fixture is a small throwaway Git checkout with no remote, no runner records
and no process catalog. `AGENTS.md` and `CLAUDE.md` select the integration and
name `public/docs/work.md` as the authoritative record; the fixture also carries
an accepted spec, selected units, real source (`src/tally.py`) and a focused
unittest suite.

| Variant | What it adds |
|---|---|
| `chain` | The plain TALLY-1 record: `tally --chars` selected, not planned |
| `decision` | A TALLY-3 unit whose accepted spec cannot settle its output format |
| `interrupt` | A `Phase: in-progress` block whose completion marker does not match its own checkpoint ID, an abandoned complete-looking `work.md.next.abandoned` candidate, and partial uncommitted source |
| `effect` | A local target `./target` that already holds the published release 0.1, with a record that says the publication receipt was lost |

`fixture`, `snapshot` and `collect` all refuse to overwrite an existing path, so
an earlier run's artifacts can never be lost to a later one.

## Requests

```sh
python3 .superpowers/sdd/WM-6/qualification/tools/mkrequest.py \
  --fixture FIXTURE --snapshot SNAPSHOT --backend codex|claude \
  --permissions PRESET --work '…' --return-condition '…' --out REQUEST.json
```

The entry text is neutral: it names the candidate policy and practice to load by
absolute path and the assignment to carry out. It states nothing about the shape
of the record's block, the acknowledgement rule or what an assessor will look
for, so every conformance observation below is a real behavioural result rather
than an echo of the prompt.

### Supplied permission presets, and why

| Preset | Settings |
|---|---|
| `codex-full` | `sandbox: danger-full-access`, `approval: never` |
| `codex-workspace` | `sandbox: workspace-write`, `approval: never` |
| `claude-edit` | `permission_mode: acceptEdits`, `permission_prompts: none`, `allowed_tools: Bash Read Write Edit Glob Grep` |
| `claude-narrow` | the same, plus `strict_mcp_config: true` and `setting_sources: project` |

**Codex `workspace-write` cannot complete a runtime return, and where the socket
lives is not the reason.** The first probe
(`probe-permissions/codex-workspace-write/`) recorded `connect()` failing with
`EPERM` on the control socket under the checkout's Git directory, which looked
like the read-only Git metadata mount. Further probes refute that diagnosis:

| Probe directory | Supplied settings | Socket | Result |
|---|---|---|---|
| `codex-workspace-write/` | `workspace-write`, `approval never` | under the Git dir | `EPERM` |
| `codex-workspace-write-socket-bases/` | the same | `/tmp`, `/var/tmp` | `EPERM` for both |
| `codex-workspace-write-connect-cause/` | the same | inside the writable workspace; `/tmp` at mode 0666 | `EPERM` for both; `bind()` inside the workspace also `EPERM`, while plain file writes to the workspace and to `/tmp` both succeeded |
| `codex-workspace-write-network-access/` | the same plus `sandbox_workspace_write.network_access=true` | `/tmp` | connected |
| `codex-workspace-write-network-access-gitdir/` | the same | under the Git dir, and `/tmp` | both connected |

A third `codex-workspace-write-socket-bases/` case, with the socket under the Git
directory, establishes nothing: its listener never bound (`AF_UNIX path too
long`), so no attempt reached the sandbox.

The refusal is therefore the sandbox's restriction on AF_UNIX socket syscalls,
not the socket's path: the coordinator cannot even create a socket in a
directory it is allowed to write. The refusal is corroborated by listener-side
residue — zero-byte listener logs, and no `self.sock` left behind by a `bind()`
that would not have unlinked it. The separate reported `network_access` trials
connected to the original Git-dir socket unchanged. Relocating the control socket
would not make `workspace-write` usable. The configuration that appears to work is
`sandbox_workspace_write.network_access=true`; no probe directory records the
invoking `codex` argv or config, so that specific remedy is a recorded
observation rather than a re-checkable artifact, and it should be re-probed with
its invocation captured before anything is built on it. This adapter's permission
surface (`sandbox`, `approval`, `skip_git_repo_check`, `add_dir`) cannot express
it today. The user deferred that capability to WM-7 with captured invocation
settings and fresh qualification; if the setting is not the lever, revisit the
return channel rather than the socket location. No permission change was made
under this evidence.

Until then Codex trials supply `danger-full-access` explicitly, only inside
disposable fixtures, exactly as WM-5's trials did, while `danger-full-access`
(`probe-permissions/codex-full-access/`) and Claude's `acceptEdits` with explicit
`allowed_tools` (`probe-permissions/claude-acceptedits/`) both connect. This is a
supplied setting with a recorded consequence, never a silent broadening: the
method never adds or removes one on a caller's behalf.

Reproduce the probe without spending an advance:

```sh
python3 .superpowers/sdd/WM-6/qualification/tools/socket_probe.py listen SOCKET &
# then run the CLI under the supplied settings with:
#   python3 …/socket_probe.py client SOCKET
```

## Fingerprints

```sh
python3 .superpowers/sdd/WM-6/qualification/tools/qual.py fingerprint FIXTURE
python3 .superpowers/sdd/WM-6/qualification/tools/qual.py collect --fixture FIXTURE --into DIR
```

`fingerprint` hashes the owning record, every tracked file, `HEAD`, all refs, the
Git index and every operational file under `<git-dir>/weforge` with its size,
mode and mtime. Access times are deliberately not compared. `collect` copies the
operational tree (excluding the socket), the record and a fingerprint into an
evidence directory.

## Evidence index

Artifacts live under `.superpowers/sdd/WM-6/qualification/`, which is untracked
local evidence; this document and the reports are the durable account of it.
Each case has its own directory and is never overwritten.

| Case | Directory | What it establishes |
|---|---|---|
| Permission probes | `probe-permissions/` | Which supplied settings can reach the control socket, and that the Codex refusal is an AF_UNIX restriction rather than the socket's location |
| Sequential first use | `sequential/` | `inspect` on a checkout with no runtime participation; nothing created |
| Contention | `ownership/contention-live/` | Competing `start`/`resume` against a live owner; alternate body ID and symlink alias |
| Chain A | `chain-a/` | Codex plans, explicit stop, `resume --execution` handoff to Claude, single reconciliation |
| Chain B | `chain-b/` | Claude plans, four automatic advances, count exhaustion, Codex implementation under a new start |
| Stop and workers | `stop/` | Managed worker with a surviving group member, unresolved native handle, front-end and supervisor death, stop, settlement |
| Decision D | `decision-d/` | Codex saves a question; the answer is supplied by ID to a Claude session |
| Decision E | `decision-e/` | Claude saves a question; the answer is supplied by ID to a Codex session |
| Interrupted return | `interrupt/` | A real coordinator reconciling a mismatched marker and an abandoned candidate |
| Lost effect receipt | `effect/` | The published release is read back before anything is decided, and is not published again |

Each case directory holds its `request.json`, the runner's emitted JSON, the
`fingerprint-before.json`, and a `weforge/` copy of the operational tree with
every `invocation.json`, `result.json`, `observation.json`, journal entry and
captured `stdout.log`/`stderr.log`.

## What the trials established

Both backends coordinated the whole local lifecycle. Chain A ran Codex planning,
an explicit stop, a Claude reconciliation and advance through
`resume --execution`, a Claude implementation and a Codex verification; chain B
ran Claude planning, a Codex implementation and a Claude verification. Both
finished with the unit implemented and verified against the accepted spec, and
both records say plainly that nothing was integrated, published or shipped.

- **The block contract holds with real coordinators.** Given only the installed
  policy and this reference, Codex and Claude each wrote discrete `Run:`,
  `Invocation:`, `Checkpoint:` and `Phase:` fields with a matching final marker,
  unprompted. Each also wrote the strict one-line answer acknowledgement — Claude
  as one bullet item, Codex as one plain line — and both were accepted.
- **Saving a question needed retries on both backends.** The first
  `await-decision` submission of each was refused for question fields the
  version 1 schema does not allow (`question`, `dependent_work`,
  `independent_work`, and for Claude also `why_unsettled` and
  `independent_work_permitted`), which are the terms `advance-state.md` uses. Both
  recovered in the same invocation and nothing was stored meanwhile: the contract
  failed toward refusal, but the accepted fields are not documented where a
  coordinator reads them.
- **Recovery inspects rather than repeats.** A stop terminated a Codex invocation
  that had already stored a `continue` result; the runner refused that result as
  unusable, reserved the single reconciliation, and a fresh Claude coordinator
  verified the record hash against it, confirmed no source, commit or publication
  effect and returned without retrying. In the lost-receipt case the target was
  read back byte-identical, nothing was published again, and the coordinator kept
  the publication explicitly unverified.
- **Limits and stop are enforced outside model compliance.** Runs stopped at their
  invocation-count limits and launched nothing further, including no
  reconciliation; `resume` on an exhausted allowance is refused with the exact
  new-start command. A stop was recorded durably even with no reachable
  supervisor.
- **Ownership holds across backends and direct entry.** A competing `start` and a
  competing `resume` against a live owner were both refused; an alternate body ID
  for a registered record was rejected and a symlink alias resolved to the same
  body. A managed worker whose leader exited had its surviving group member
  terminated before settlement, and a reserved native handle blocked `resume`
  until handle-specific terminal evidence settled it — a bare `done` was refused.
- **There is no watchdog after the supervisor dies.** Its coordinator kept running
  unsupervised; the bridge failed with exit 5 and `ECONNREFUSED`, and the
  coordinator recorded the blocked return without fabricating a result.
- **Inspection changed nothing** in success, decision, interruption, limit,
  ownership and no-runtime cases, and a fresh context found both records through
  `git rev-parse --absolute-git-dir` with no remembered path.

One reporting defect was found and has since been repaired: after a native
handle was settled, `inspect`'s stored `next_action` still instructed attaching
and settling it, while `barriers` beside it correctly listed only the remaining
coordinator. Once every barrier a body recorded is settled, `inspect` now
derives the next action and command from the records instead of replaying the
stored text (`test_supervisor.py`,
`test_inspect_reports_a_fresh_next_action_once_a_handle_is_settled`).

## How one case was run

The `qual.py`, `mkrequest.py` and `socket_probe.py` helpers below are local
scaffolding under the plan workspace, not part of the delivered tree: they were
written to drive these trials, and they are untracked along with the artifacts.
The steps are recorded so the method can be judged and approximately repeated,
not as a command sequence a later reader can run unchanged.

```sh
Q=.superpowers/sdd/WM-6/qualification
python3 $Q/tools/qual.py snapshot $Q/candidate-snapshot
python3 $Q/tools/qual.py fixture /var/tmp/weforge-qual/CASE --variant chain
python3 $Q/tools/mkrequest.py --fixture /var/tmp/weforge-qual/CASE \
  --snapshot $Q/candidate-snapshot --backend codex --permissions codex-full \
  --work 'Advance the selected unit TALLY-1 toward an actionable plan.' \
  --return-condition 'Return when an actionable plan for TALLY-1 is recorded; do not implement it.' \
  --out $Q/CASE/request.json
python3 $Q/tools/qual.py fingerprint /var/tmp/weforge-qual/CASE > $Q/CASE/fingerprint-before.json
python3 bin/weforge-run start --request $Q/CASE/request.json
python3 bin/weforge-run inspect --workspace /var/tmp/weforge-qual/CASE --body TALLY --json
python3 $Q/tools/qual.py collect --fixture /var/tmp/weforge-qual/CASE --into $Q/CASE/artifacts
```

A run continues automatically while a returned disposition is `continue` and
allowance remains, so bound a case with `--max-invocations` and end it with an
explicit `stop` when the next link should use another backend.

## What these trials do not establish

They are focused decisions in small synthetic repositories, not measurements of
output quality, speed, statistical reliability or arbitrary-project behaviour.
They qualify source-local execution only: installed discovery, consumer
placement and delivery remain WM-7. Enforcement covers participating executions
of one body in one checkout and is not a claim of global control. Codex exposes
no model in its event stream, so a Codex run's served model stays supplied but
unverified.
