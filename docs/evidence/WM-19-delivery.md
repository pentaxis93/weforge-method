# WM-19 delivery, 2026-09-22

The joint cutover under [plan Task 6](../plans/WM-19.md#task-6--joint-release-gate-ordered-cutover-and-verification),
run from the WM-19 coordinator session (Claude Code `claude-opus-5[1m]`) under the
caller's authority through verified shipping. Working evidence stays under
`/var/tmp/wm19-cutover/`, `/var/tmp/wm19-qual/installed/` and the Gazette trial
directory named below; none of it is durable.

## Integration

| Repository | Canonical `main` | Patch | Review | Check before push |
|---|---|---|---|---|
| Method | `9795daee175c38cc101383a74b0c117231b579bb` | `7d88bb9` | [Method convergence](WM-19-method-convergence.md) | package check (see the check-ordering slip recorded in the roadmap) |
| Gazette | `a927bdff009fae2e9763f723a59c39e6086b7df9` | `4e25285` (also merged GAZ-4 records `0acba4f`) | `0053e86..0db3989` repair required (4 findings); `0db3989..a927bdf` accept | 148 tests; seed HTTPS advertises `a927bdf` |
| Babbie | `d93829f926cbae8d06305684041435bad587b620` | `4e92da4` via `d894fd1`, then `b031072` | `e66dbce..4e92da4` accept; `4e92da4..d93829f` accept | `tests/run` 150 passed on each merged checkout |

Babbie pins Method `9795dae`. Reviewers were Codex agents launched from
`routing.toml`, and their acceptance is recorded on each patch revision.

## Cutover

1. **Gate.** The operator's `routing.json` digest, the superpowers plugin files
   of both harnesses, the Codex system skills and the controller identity
   (image `007342d0…`, started 2026-09-21 10:45:31Z) were fingerprinted.
2. **Gazette first.** The new trial `20260922-1` config uses `[agent]`
   `codex`/`gpt-6-astra`/`high`, the same model and effort the earlier live trials
   used through Run's routing. `load_config` and `verify_operational_config`
   passed, and a dry `codex exec` with that model returned. The previous settled
   trial `20260920-3` still inspects through an agentless copy of its config;
   trial directories were not edited.
3. **Method skills.** `ssh babbie-host … p93-orca host method --json` at Babbie
   `4e92da4` placed the ten skills and deleted `.local/bin/weforge-run` and
   `.local/share/weforge-method` (all 14 revisions). Readback then found the Run
   *skill* still installed in both profiles, because placement reconciles only
   declared names. Babbie `d93829f` also deletes it; rerunning removed both
   copies, and a repeat reported `changed: false`. Both profiles' skills match
   Method `9795dae` byte for byte. Plugins, system skills, `routing.json` and
   controller identity are unchanged.
4. **Development.** Fresh sessions using the installed skills, a normal `PATH`,
   and neither `weforge-run` nor `.local/share/weforge-method` present:
   - Claude shipping: delivered with target readback after a review found and
     repaired a real Python 3.10 incompatibility.
   - Codex shipping: delivered `91e1a17` with readback. Native subagents ran at
     `gpt-5.6-sol`/medium, as the child sessions' turn context confirms.
   - Claude earlier endpoint: stopped at a reviewed implementation with nothing
     merged or pushed.
   - Codex unavailable model (isolated copy of the installed skills with
     `general` set to an unavailable model): HTTP 400, nothing substituted,
     blocker recorded.

   No session listed a `weforge-run` skill. This also meets the Task 3 condition
   that was moved here.
5. **Gazette.** Cycle `20260922-1` ran from `a927bdf`, continuing from
   `20260920-3`, and exited 0.
   - Stages: select, report, challenge and edit each ran as a separately
     launched agent.
   - The editor approved the exact challenged article "When a saved agent answer
     can become accepted work" (`c838dfc1…`).
   - Delivery: release `release-85b316fb…` chains from Story #3's release.
     Independent HTTPS readback of
     `https://gazette.weforge.build/stories/20260922-1-gazette-agent-recovery/index.html`
     and `release.json` matched the receipt's article (`f3773966…`) and manifest
     (`c2f05230…`) digests.
6. **Absence.**
   - `weforge-run` is not on `PATH`, and the installation tree and both Run skill
     copies are gone.
   - No profile configuration names the runtime. The three settled 2026-09-20
     trial configs still name the deleted path, but Gazette rejects their `[run]`
     tables, so they are inert history.
   - A scan of the source repositories found no other consumer. Babbie's Gazette
     unit test only asserts that the runtime is absent.

## Limits

- The adverse editorial case ran only in Gazette's fake-harness trial at source
  and its suite (unresolved-material-finding tests at `a927bdf`). It was not
  repeated live, since it does not depend on host state.
- Gazette's Claude launch path is covered by argv tests only; the live cycle
  used Codex.
- The operator's obsolete `~/.config/weforge/routing.json` remains; nothing reads
  it.
