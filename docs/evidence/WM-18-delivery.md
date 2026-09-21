# WM-18 delivery evidence

This record separates the source, consumer, placement, operator-configuration
and installed-routing milestones required by the WM-18 shipping stage. The
overall endpoint is not shipped until every section below has a verified receipt.

## Source and consumer integration

Method source was independently accepted at `34717a0a10f6bc24272ce1e9ff1e97c63c158a0f`
and integrated with its record-only return commit at main
`25d5b3eadc52eba209bab5c9adc1ce015f498870`; source patch/revision `c20acc6`
is merged. Fresh shipping-stage verification passed the Method package check
and all 374 runtime tests. Logs are retained under `/var/tmp/wm18-ship/` with
SHA-256 `e459c2c5…facc` and `eb7d0ab0…c6ec` respectively.

Babbie commit `e66dbce7e3ca5f53dfbdabb62ec6c8b12e2877a3` advances only the
`vendor/weforge-method` gitlink from `016340a` to `25d5b3e` and adds the
failure-motivated changelog entry. `tests/run -q` passed 158 tests and all
health-render fixtures; the accepted log has SHA-256 `039b7cec…f78d`. An
earlier concurrent run is retained as setup-failure evidence: Method tests
created untracked Python caches while Babbie was checking the submodule's
physical/tracked-file equality. Removing only those generated caches and
rerunning Babbie alone produced the accepted result.

Independent configured `focused`/medium review accepted exact range
`c33151b28ddbbbcf9b54b49cc10b20fb2b63864f..e66dbce7e3ca5f53dfbdabb62ec6c8b12e2877a3`
with no findings. Session `01a0c3df-5df7-7be1-a66e-a45d0c6a49e3` inspected
the actual staged diff, clean gitlink, accepted-source ancestry, delivery
boundaries and changelog accuracy; served model and effort were not exposed.
The result SHA-256 is `b59626c5…9844`. Radicle patch/revision
`3ddc4723afe1fd6e9acb397984d7837c393e13e9` records that acceptance and is
merged; local and canonical Babbie main read back at `e66dbce` with a clean tree.

## Placement and preservation

The pre-placement controller baseline was image
`007342d07fa9981328b0d61a71bb5b98e10b9d3c88ad57b683f723ddd3521c99`, start
time `2026-09-21 10:45:31.404284238 +0000 UTC`, installed Method command target
`../share/weforge-method/016340a1d68c4a7088515aa6f40a4c71f31e06c6/bin/weforge-run`,
and schema-4 operator configuration SHA-256
`c177cfef3890b862495ac8f997328b90f724728c8c7e7c7ee91cef2b9f5327a4`,
mode `600`.

From integrated Babbie main, `recipes/orca/p93-orca host method --json` placed
revision `25d5b3eadc52eba209bab5c9adc1ce015f498870` with `changed: true`.
The reported distribution contained all 37 declared files byte-for-byte with
their source modes. Both harness profiles contained all 40 declared skill files
with matching bytes and modes, and the command resolved to the new revision's
`bin/weforge-run`. A repeat placement returned `changed: false`. The two JSON
receipts have SHA-256 `a85e3aba…c3d5` and `e2230e0e…650e`.

Before/after fingerprints remained identical for unrelated installed skills
(`2fbd71e5…8d94`), upstream plugin files (`56a29bf2…f359`), earlier Method
revision directories (`bd71f3ca…9261`) and the installed controller unit
(`0f6102ea…d8bd`). Placement left the operator file byte-identical. Controller
image and start time were unchanged immediately after placement and again after
qualification; no activation, rebuild or restart occurred. Final readback found
Babbie main clean at `e66dbce`, its initialized submodule clean at `25d5b3e`,
and the installed command still resolving to `25d5b3e`.

## Operator schema-5 configuration

Only after placement readback, a same-directory candidate changed schema version
4 to 5 and added exactly:

```json
"long_running_coordinator": {
  "harness": "claude",
  "model": "claude-opus-5[1m]",
  "effort": "high"
}
```

Canonical JSON comparison proved the four `models` assignments and both complete
`harness_permissions` objects unchanged. The newly installed runtime accepted
the candidate with `weforge-run menu --json`; it was then atomically renamed over
the operator file and the installed menu accepted it again. Mode remains `600`.
The exact before and after files are retained under `/var/tmp/wm18-ship/` at
SHA-256 `c177cfef…27a4` and `1d1ab201…497`, respectively. Final qualification
readback matched the authorized after-file byte-for-byte.

## Fresh installed routing qualification

Two clean, independent Git fixtures used only the installed revision and command;
neither loaded a Method source checkout. Fresh caller sessions were Codex
`01a0c3e7-b0a7-7a40-b451-58d870d253e2` and Claude
`6159115f-be99-41ba-9861-e66b560ed7b2`. Each selected `orchestrate`, then
`converge`, then an unrelated `ship` stage only after reconciling the preceding
terminal receipt. Their runs ended `fulfilled`, with no barriers or unsettled
attempts:

| Caller | Run and final receipt | Coordinator invocations | Ordinary work |
|---|---|---|---|
| Codex | `a508ebdd-9d6e-4a36-b0c4-69b811953a1c`, receipt 8 | `87cf982c-…` orchestrate; `ff5b3407-…` converge | general/medium Codex Sol implementation and reviews; mechanical/medium Codex Luna ship `5b1f5aa1-…` |
| Claude | `5fd42b59-541d-4fc0-b14d-790ad6a0a3a2`, receipt 6 | `9d30e1a1-…` orchestrate; `dbce9bd1-…` converge | general/medium Codex Sol implementation/review; focused/medium Codex Terra ship `39bf8194-…` |

Every successful named coordinator retained route schema 4, config schema 5 and
digest `1d1ab201…497`, selected `assignment: long_running_coordinator`, and
executed Claude `claude-opus-5[1m]` at fixed `high` effort. Actual adapter argv
for each was the following exact shape, with the observed session identity in
place of `SESSION`:

```text
claude --print --model claude-opus-5[1m] --effort high --session-id SESSION \
  --output-format stream-json --verbose --permission-mode bypassPermissions
```

The four successful coordinator session IDs were
`55625da8-258f-459a-aca2-a166c022940e`,
`c7571ff0-4978-4932-abf8-e7cc6bd20f34`,
`b87e7fe5-fe08-4a6e-96ea-00c2719e4275`, and
`84c7a13f-c421-401d-848d-be14ca6e34bf`. Each observation reported the literal
session model `claude-opus-5[1m]`, clean exit and a `modelUsage` entry with
`contextWindow: 1000000`, `maxOutputTokens: 128000`, and canonical model
`claude-opus-5`. Served effort was absent and remains unknown rather than inferred
from the supplied `high` argument.

Ordinary implementation workers and independent reviewers independently selected
`general`/medium, resolved to Codex `gpt-5.6-sol`, and retained the review ceiling.
Their observations exposed terminal process state but no served model or effort,
so those fields remain unknown. The unrelated `ship` stages used ordinary
route-4 tier shapes, not the coordinator assignment. Both fixtures ended clean;
their delivered artifacts byte-match source at SHA-256
`7960e587f96e1a70b775dba833d794282767ab949c7cdbc5b70bc42d38c7d82c`,
mode `755`, with tests passing.

The Codex caller's first orchestrate attempt (`cef45063-…`) supplied only the
Claude restriction representation. The coordinator launched through the selected
singleton, but two ordinary Codex dispatch attempts refused the cross-harness
restriction mismatch before worker launch; it returned blocked with source
untouched. The caller then supplied both exact operator profiles and recovered
through a newly selected stage. This is retained positive evidence that the
coordinator route does not fall back or broaden a delegate profile.

Raw caller streams are `/var/tmp/wm18-ship/codex-caller.jsonl` and
`/var/tmp/wm18-ship/claude-caller.jsonl`, SHA-256 `dbc60434…a2a` and
`a3ec17d9…f6c`. Complete request, snapshot, invocation, route, dispatch, launch,
observation, checkpoint and terminal receipts remain below each fixture's
`.git/weforge/runs/`. Claude sessions also loaded ambient user hooks, MCP state
and upstream Superpowers 6.3.0; that ambient state is observed, not claimed to be
bounded by the supplied profile. The placement preservation fingerprint precedes
those caller-startup cache touches and establishes that placement itself preserved
the upstream plugin files.
