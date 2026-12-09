# What keys on a city's name and path

A city move must preserve conversations and store contents while replacing the
addresses that start processes or select those contents. This reading supplies
the inventory for the city-move program. It records existing behavior; it does
not perform a move or prescribe a general search-and-replace of private state.

## Sources and notation

The reading was made on December 9, 2026. Gas City source paths below refer to
commit `4f698fe2a7eefae49e545c5e38189f1b63fb9b39` (`v1.5.1`), the release line
selected by [gascity-line.txt](../../nix/gascity-line.txt) and pinned in
[gascity.nix](../../nix/gascity.nix). The five patches in
[gascity-series.txt](../../nix/gascity-series.txt) also apply; in particular,
[antigravity-session](../../nix/gascity-antigravity-session.patch) changes
session-directory trust and skill copies. The alternate main-line pin is not
the source of this inventory.

Beads source paths refer to `9b65b9e198acbcc98e7fd3a87a5d55baa065a572`
(`v1.3.2`), matching [beads.nix](../../nix/beads.nix) and the installed
`bd version`. Its backup and stop help was also read. Harness observations
come from the named files on this machine, inspecting keys, path fields and
SQLite schemas without printing conversation text or credentials. They are
observations of installed state, not promises about every harness version.
The pack pins Claude Code 2.1.326, Codex 0.169.0 and Antigravity CLI 1.5.9;
the machine's system Antigravity installation also contains a 1.5.20 build.

`<city>` and `<worktrees>` mean the earlier roots; `<new-city>` and
`<new-worktrees>` mean their replacements. They include descendants only at a
directory boundary. `~` denotes the operator's home without naming it.
**Carry** preserves contents, **rewrite** changes a live address, and
**regenerate** lets the named writer create derived state. A historical path
inside an event or conversation is not automatically a live address.

## City configuration and runtime

| Place and identity | Writer | Made again at start? | Move treatment | Source read |
| --- | --- | --- | --- | --- |
| `~/.gc/cities.toml`: city `path`, registration `name`; rigs' `default_city` | `gc register`, `gc unregister`, supervisor rig reconciliation | Registration is explicit; the rig index is reconciled | Unregister the earlier path and register the replacement. Read back the rig associations, including `default_city`. | Gas City [`cmd/gc/cmd_register.go`](https://github.com/gastownhall/gascity/blob/4f698fe2a7eefae49e545c5e38189f1b63fb9b39/cmd/gc/cmd_register.go), [`internal/supervisor/registry.go`](https://github.com/gastownhall/gascity/blob/4f698fe2a7eefae49e545c5e38189f1b63fb9b39/internal/supervisor/registry.go) |
| `<city>/.gc/site.toml`: `workspace_name`, `workspace_prefix`, rig path bindings | Initialization, binding and doctor commands | Loaded, not renamed by start | Rewrite `workspace_name`; retain the prefix and unchanged rig bindings. | Gas City [`internal/config/site_binding.go`](https://github.com/gastownhall/gascity/blob/4f698fe2a7eefae49e545c5e38189f1b63fb9b39/internal/config/site_binding.go) |
| `<city>/pack.toml`: pack `name`; `city.toml` imports and `capacity.toml` absolute paths | City author | No | Apply the separately prepared tracked rename commit. Pack identity and site identity have different consumers; see below. | Gas City [`internal/config/compose.go`](https://github.com/gastownhall/gascity/blob/4f698fe2a7eefae49e545c5e38189f1b63fb9b39/internal/config/compose.go); pack `src/capacity/table.rs` |
| `<city>/.gc/scope-ownership.json`: `scopes.city.scope_path`, and any affected `path:` keys or other scope paths | Gas City's provider lifecycle | Existing journal is validated; path drift is an error | Carry the journal and rewrite affected paths and matching `path:` keys. Do not reset lifecycle ownership or rewrite unrelated rigs. | Gas City [`cmd/gc/beads_scope_ownership.go`](https://github.com/gastownhall/gascity/blob/4f698fe2a7eefae49e545c5e38189f1b63fb9b39/cmd/gc/beads_scope_ownership.go) |
| `<city>/.gc/worktrees` and `<worktrees>` | Machine configuration and hand/worktree setup | Start does not rename their targets | Rename the worktrees directory, replace the link, and preserve its contents. | On-disk link; pack `src/hand.rs`, `resolve_target` and `ensure_worktree` |
| Worktree `.git` files and owning repository's `.git/worktrees/*/gitdir` | Git | No | Repair both directions with `git worktree repair`, including worktrees whose owner is another repository. | Pack `src/hand.rs`; worktree `.git` and owning Git administrative files |
| tmux socket name | Gas City's session provider | A new runtime uses `session.socket`, otherwise the effective city name | Stop the old runtime; allow the new socket to be created. An explicit old `session.socket` needs a configuration edit. | Gas City [`cmd/gc/providers.go`](https://github.com/gastownhall/gascity/blob/4f698fe2a7eefae49e545c5e38189f1b63fb9b39/cmd/gc/providers.go), `tmuxConfigFromSession` |
| `.gc/controller.sock`, controller lock/token and runtime publications | Controller and supervisor | Yes, as runtime infrastructure | Carry `.gc` but let startup reestablish runtime ownership. A PID, socket or token file is not proof that its earlier process stopped. | Gas City [`cmd/gc/city_runtime.go`](https://github.com/gastownhall/gascity/blob/4f698fe2a7eefae49e545c5e38189f1b63fb9b39/cmd/gc/city_runtime.go), [`internal/supervisor/config.go`](https://github.com/gastownhall/gascity/blob/4f698fe2a7eefae49e545c5e38189f1b63fb9b39/internal/supervisor/config.go) |
| `.gc/settings.json`, `.codex/hooks.json`, `.agents/hooks.json` at applicable city, rig and session directories | Hook installer and provider overlays | Managed hooks are installed or upgraded; user-owned files can be preserved | Regenerate managed files at their actual launch directories. Verify explicit `--city` addresses in retained custom or legacy hooks separately. | Gas City [`internal/hooks/hooks.go`](https://github.com/gastownhall/gascity/blob/4f698fe2a7eefae49e545c5e38189f1b63fb9b39/internal/hooks/hooks.go), [`cmd/gc/doctor_codex_hooks.go`](https://github.com/gastownhall/gascity/blob/4f698fe2a7eefae49e545c5e38189f1b63fb9b39/cmd/gc/doctor_codex_hooks.go), `cmd/gc/build_desired_state.go` |
| Materialized skills, MCP projections and launch commands containing the old root | Stage-one materialization and per-session pre-start | Yes for managed projections | Regenerate against the resolved new working directory. Retain user-authored material; do not treat every file in an agent directory as disposable. | Gas City `cmd/gc/cmd_start.go`, `cmd/gc/template_resolve.go`, `cmd/gc/session_lifecycle_parallel.go`; release Antigravity patches |
| `.gc/events.jsonl`, its rotated archives and `.gc/usage.jsonl` | Runtime recorders | Appended to, not reconstructed | Carry with `.gc`; preserve historical names, paths and sequence numbers. | Gas City [`internal/events/events.go`](https://github.com/gastownhall/gascity/blob/4f698fe2a7eefae49e545c5e38189f1b63fb9b39/internal/events/events.go), `internal/events/recorder.go`, `internal/events/rotation.go`; on-disk files |
| Event-triggered order cursor labels on tracking beads | Order dispatcher | Read from the stores | Carry the stores and labels without resetting sequences. These are distinct from export cursors. | Gas City [`cmd/gc/order_dispatch.go`](https://github.com/gastownhall/gascity/blob/4f698fe2a7eefae49e545c5e38189f1b63fb9b39/cmd/gc/order_dispatch.go) |
| `~/.gc/events-export-cursor.json`: map keyed by city name; explicit city lists in supervisor export configuration | Supervisor event exporter and configuration author | Cursors are loaded; an absent entry starts a new stream position | If export is enabled, carry the earlier cursor value to the new key and update explicit city selection. Do not rewrite event history. | Gas City [`cmd/gc/event_export.go`](https://github.com/gastownhall/gascity/blob/4f698fe2a7eefae49e545c5e38189f1b63fb9b39/cmd/gc/event_export.go), `pkg/eventexport/cursors.go`, `internal/events/multiplexer.go` |

The registry path defaults to `~/.gc`; `GC_HOME` can override it. The same
override applies to the export cursor's home. Inventory those resolved locations
when running elsewhere rather than assuming the defaults.

## Store addresses and sessions

| Place and identity | Writer | Made again at start? | Move treatment | Source read |
| --- | --- | --- | --- | --- |
| Each scope's `.beads/metadata.json`: database identity and `project_id` | `bd init` | Existing identity is reused | Preserve database and project identity. Rewrite optional `dolt_data_dir` or `dolt_server_socket` addresses only when they lie under moved roots; the observed city metadata has neither. A rename does not change issue IDs. | On-disk field names; Beads `internal/configfile/configfile.go`, `internal/storage/dolt/store.go` |
| `.beads/dolt-backup.json` `backup_url` and the database's backup remote | `bd backup init` | No automatic city-path substitution | Reinitialize the destination with `bd -C <scope> backup init <new-city>/.dolt-backup/<prefix>`, then read back `backup status`. Keep database contents and backup history. | Beads [`cmd/bd/backup_dolt.go`](https://github.com/gastownhall/beads/blob/9b65b9e198acbcc98e7fd3a87a5d55baa065a572/cmd/bd/backup_dolt.go), [`cmd/bd/backup_proxied_server.go`](https://github.com/gastownhall/beads/blob/9b65b9e198acbcc98e7fd3a87a5d55baa065a572/cmd/bd/backup_proxied_server.go); `bd backup init --help` |
| `.beads/proxied_server_client_info.json`: optional `root_path`, `config_path`, `log_path`; proxy configuration and environment overrides | `bd init`, configuration author | Sidecar is reused; existing server configuration is preserved | Rewrite absolute addresses under moved roots; leave relative defaults and unrelated external endpoints. The observed city sidecar contains only `idle_timeout`, so it needs no path edit. | Beads [`internal/configfile/proxied_server_client_info.go`](https://github.com/gastownhall/beads/blob/9b65b9e198acbcc98e7fd3a87a5d55baa065a572/internal/configfile/proxied_server_client_info.go), `internal/doltserver/physical_root.go`, `cmd/bd/proxied_server.go`; on-disk keys |
| Proxy PID/child/endpoint records beneath the resolved proxied root; direct server PID/port files | `bd` proxy or Dolt lifecycle | Recreated on demand | Stop through the owning provider before moving the physical data directory. Let it create fresh process records; never substitute paths inside a live PID record. | Beads [`cmd/bd/dolt_proxied_lifecycle.go`](https://github.com/gastownhall/beads/blob/9b65b9e198acbcc98e7fd3a87a5d55baa065a572/cmd/bd/dolt_proxied_lifecycle.go), `internal/storage/dbproxy/proxy/shutdown.go`; `bd dolt stop --help` |
| Open session beads: `work_dir`, `gc.work_dir`, `worker_dir`, stored command/resume metadata | Session creation, reconciliation and launch observation | Existing conversations are reused; arbitrary absolute paths are not rebased | Rewrite affected operational addresses before reuse, or deliberately close/recreate the session. Preserve session identity and conversation keys when continuing it. | Gas City [`cmd/gc/session_beads.go`](https://github.com/gastownhall/gascity/blob/4f698fe2a7eefae49e545c5e38189f1b63fb9b39/cmd/gc/session_beads.go), [`cmd/gc/session_lifecycle_parallel.go`](https://github.com/gastownhall/gascity/blob/4f698fe2a7eefae49e545c5e38189f1b63fb9b39/cmd/gc/session_lifecycle_parallel.go), `internal/session/manager.go` |
| Open work beads and workflow roots: creator `work_dir`, `gc.work_dir` observations and source-anchor paths | Worktree setup and dispatch | A valid recorded directory can override the template | Rewrite affected live metadata in the relevant store; retain descriptions and other historical text. Closing a hand does not update the work bead's address. | Gas City [`cmd/gc/session_reconciler.go`](https://github.com/gastownhall/gascity/blob/4f698fe2a7eefae49e545c5e38189f1b63fb9b39/cmd/gc/session_reconciler.go), `resolveTaskBeadWorkDir`, `resolveDrainSourceWorkDir` |
| `~/.local/state/weforge-method/<name>` and liaison `.gc/agents/*/.liaison-notebook` pointers | Pack state and notebook setup | A start discovers them; it does not migrate them | Carry the state directory, rewrite the pointer and the notebook index's single `city:` header line. Keep all other notebook text private and unchanged. | Pack `skills/notebook/SKILL.md`, “At a start”; `.liaison-notebook` path convention |
| Capacity persistence and `hands.json` under `capacity.toml`'s `dir` | Pack capacity and hand commands | Existing records are read | Carry records; rewrite the configured directory if absolute. Hand records key by alias, kind and provider, not a city path. | Pack `src/capacity/table.rs`, `Table::dir`; `src/policy/hands.rs` |

### What unregister stops, and what register rebuilds

`gc unregister` removes the registry entry. With the supervisor running, it
requests reconciliation and waits for the city and controller to stop.
`cmd/gc/cmd_supervisor_city.go` implements the wait and rollback on failure;
`stopManagedCity` in `cmd/gc/cmd_supervisor.go` cancels the runtime and invokes
`shutdownBeadsProvider`. The runtime drains orders, stops sessions, closes
workspace services and storage bindings, and tears down its owned tmux server
after a successful fleet enumeration (`CityRuntime.shutdown`). The
machine-wide supervisor remains available for other registrations.

For provider-owned local scopes, `shutdownBeadsProvider` runs the scope
lifecycle stop operation, which calls `bd dolt stop`. In proxied mode that
owns both the proxy and its managed Dolt child. An external Dolt backend is
not owned by the city and is not stopped as though it were local. Provider
shutdown errors are logged in `stopManagedCity`; its normal completion path
does not turn every such error into an unregister failure. Consequently,
unregister success alone is insufficient proof that no store process holds
the directory. With no running supervisor, unregister removes registration
without performing this managed-runtime teardown.

The move should use `gc stop <city>` and verify process quiescence. Stop
unregisters a supervised city itself, so a following `gc unregister` must be
conditional: unregistering an absent registration is an error. The stop
command also calls `stopCityManagedBeadsProvider` on paths that bypass the
full runtime shutdown. These behaviors are in `cmd/gc/cmd_stop.go` and
`cmd/gc/beads_provider_lifecycle.go`; no live stop was executed for this reading.

`gc register <new-city> --name <new-name>` records the new alias and ensures
the supervisor is available to reconcile it. It does not edit `city.toml`,
the site binding, the scope journal, conversations or backup URLs. The start
that follows loads the carried `.gc`, validates ownership, opens providers,
materializes managed skills/settings and starts desired sessions. It creates
new runtime infrastructure but retains durable state. The rig registry is
reconciled from configuration. Custom hooks and a dormant directory outside
that materialization pass require explicit verification; start is not a
recursive repair of every rig or worktree file.

### Pack name, site name and headquarters

The root pack's `name` need not equal `.gc/site.toml`'s `workspace_name`.
`internal/config/compose.go` validates the pack metadata and uses its name for
discovered commands, doctors, agents and pack-global provenance. It does not
compare that name to the site identity. `ResolveWorkspaceIdentity` instead
resolves the runtime name from the site binding, then legacy workspace
identity, then the directory basename. `EffectiveCityName` in
`internal/config/named_sessions.go` consumes that resolved value.

That effective name supplies the default tmux socket, runtime session naming
where the configured naming template uses it, and the headquarters entry in
`gc rig list --json` (`cmd/gc/cmd_rig.go`). A registration alias is a separate
machine-local name. The pack's bridge currently names its city scope from the
city directory's basename (`src/bridge.rs`, `scopes`), so the tracked bridge
allowlist and publish-store configuration must follow that consumer too.
Neither a shared spelling today nor a new site name renames pack namespaces,
the scope's database or its prefix automatically.

### An earlier working directory on an open bead

An absolute address passes unchanged through `resolveWorkDirAgainstCity`.
For assigned work, `resolveTaskBeadWorkDir` accepts creator `work_dir` only
when the directory exists; the ordinary path ignores an observation-only
`gc.work_dir`. Drain-source lookup tries the source anchor's path keys.
Missing old task paths can therefore fall back to a template rather than
recovering the moved worktree. Relative addresses under `.gc/worktrees` can
survive when that link has been repaired; this does not repair absolute ones.

For an existing session, `buildPreparedStartWithWorkDirResolver` next uses
the session's stored directory, preferring canonical `gc.work_dir` to legacy
`work_dir`. Session synchronization backfills missing directories and repairs
particular legacy identity cases; it does not rebase every nonempty path
after a city move. These rules also apply to an existing standing named
conversation. A fresh conversation created after the move resolves the
updated template, but `wake_mode=fresh` alone is not a general path migration.

A city hand's `gc weforge-method hand city <slug>` reuses an open session
(`src/hand.rs`, `find_session` and `start_or_attach`). Repeating that command
does not make the old record new. Deliberately closing and recreating the
hand can create fresh session metadata; the work bead's recorded directory
and any retained conversation lookup still need attention. Carry live path
metadata in the stores as part of the move rather than relying on a restart
to repair it. Session and work classes may have different storage bindings:
use the routed front doors and preserve unrelated historical records.

## Harness trust and conversation lookup

| Place and identity | Writer | Made again by Gas City? | Move treatment | Source read |
| --- | --- | --- | --- | --- |
| `~/.claude/projects/<path-key>`: conversations, subagent records and `memory` | Claude Code | No | Rename matching city/worktree keys and descendants, preserving contents. Replace `/` and `.` with `-` to derive a key; reject ambiguous sibling prefixes rather than moving unrelated projects. | On-disk directories; Gas City `internal/sessionlog/reader.go`, `ProjectSlug` and keyed lookup |
| `~/.claude.json` `projects[absolute-path]`, including `hasTrustDialogAccepted` | Claude Code | No | Move matching project keys intact. Preserve every value, including trust and include approvals, and account for concurrent writers. | On-disk project entry keys and trust boolean |
| `~/.codex/config.toml` `projects.<path>.trust_level` and `hooks.state` path tables | Codex | No | Move affected keys while preserving other text and values. Directory trust and hook-definition trust are separate; regenerated hook commands can require a new hook review. | On-disk TOML keys; [OpenAI configuration reference](https://learn.chatgpt.com/docs/config-file/config-reference) and [hook trust guidance](https://developers.openai.com/plugins/build/plugins) |
| `~/.codex/state_5.sqlite` `threads.cwd`; dated `~/.codex/sessions/**/rollout-*.jsonl` `session_meta.cwd` | Codex | No | Leave global files in place; rewrite affected `threads.cwd` and rollout `session_meta.cwd` selectors while preserving UUIDs and conversation bodies. Changing config trust alone does not move these indices. | Read-only SQLite `threads` schema and matching-row counts; Gas City `internal/sessionlog/reader.go`, `FindCodexSessionFileByIDNoWindow` |
| `~/.gemini/antigravity-cli/settings.json` `trustedWorkspaces` | Antigravity CLI or operator | Gas City supplies per-launch trust instead of changing this file | Rewrite affected persistent workspace keys if present. The release patch adds a one-run `--settings` trust entry for the exact resolved session directory. | On-disk settings keys; release `cmd/gc/antigravity_trust.go` in the Antigravity session patch |
| `~/.gemini/antigravity-cli/cache/last_conversations.json`: workspace-to-conversation map | Antigravity CLI | No city-move repair | Move matching workspace keys, preserving conversation IDs. | On-disk keys; Gas City [`internal/sessionlog/antigravity_reader.go`](https://github.com/gastownhall/gascity/blob/4f698fe2a7eefae49e545c5e38189f1b63fb9b39/internal/sessionlog/antigravity_reader.go) |
| `~/.gemini/antigravity-cli/history.jsonl` `workspace`; `conversation_summaries.db` `workspace_uris` and search index | Antigravity CLI | No city-move repair | Rewrite affected history `workspace` selectors and summary workspace associations reversibly, preserving history content, IDs and opaque payloads. Verify directory lookup; never binary-replace text in SQLite or protobufs. | On-disk field names and SQLite schema; Gas City `FindAntigravitySessionFile` reads the history workspace selector |
| Antigravity `brain/<conversation-id>` and `conversations` payloads; Codex UUID/date storage | Each harness | No | Keep global storage in place and preserve IDs. A city rename does not require renaming a globally identified conversation directory. | On-disk directory layout; Gas City `internal/worker/transcript/discovery.go`, `FindAntigravitySessionFileByID` |
| `~/.gemini/config/projects/*.json`, Antigravity state `.pbtxt` files | Antigravity CLI | Not migrated by Gas City | The inspected project resources and text-state files had no city/worktree address requiring replacement. Leave them; do not infer a path-keyed directory merely from the word “project.” | On-disk resource structure and filtered path-presence checks |

Claude's accepted trust entry is attached to the earlier project key. A new
path without its corresponding entry can meet the trust dialog again. Carrying
the `projects` value preserves that acceptance; copying only the transcript
directory does not. Codex likewise has path-specific project trust: untrusted
projects skip their local `.codex` configuration, hooks and rules. Existing
hook state is not a blanket approval of a newly rendered hook definition.
The release-patched Antigravity launch trusts its exact working directory for
that invocation; trusting only its parent is insufficient. None of these
claims requires starting a harness in the real moved city during the reading.

Gas City's Codex transcript lookup checks `session_meta.cwd` even with a known
provider UUID. Antigravity's keyed transcript lookup instead ignores the
working directory and uses the conversation ID, while its fallback lookup
consults `last_conversations.json` and history workspace fields. These are
different preservation problems. A successful trust check is not proof that
either harness can still find an earlier conversation. Fixture verification
must exercise both keyed and directory lookup against the moved state.

## Findings carried into the move tasks

The decomposition's `tasks.md` was extended by task key, without changing
dependencies, to carry the additional surfaces discovered here:

- **2.2, planning/check:** inventory optional proxy address overrides, export
  cursors and harness directory indices; apply collision checks to their new
  keys and check the new name against the registry's accepted syntax.
- **2.3, city records:** handle affected `path:` ownership keys and proxy
  sidecar/configuration paths as well as `scopes.city.scope_path`. Preserve
  relative defaults and unrelated external bindings.
- **2.4, external state:** carry an enabled export cursor to the new city key;
  cover Codex directory metadata and Antigravity workspace selectors in
  reversible fixture tests. Preserve opaque conversation payloads and private
  text; keep the notebook's one-line read boundary.
- **2.5, stop/start and read-back:** account for stop already unregistering;
  verify every owned local provider is quiescent; repair live session/work
  addresses through their storage front doors before reuse; verify managed
  and retained custom hooks and conversation discovery after the move and
  after its inverse.

These additions are work for the move implementation. This reading changed no
registry, live database, harness setting, notebook or running session.
