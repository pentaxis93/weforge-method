# WM-18 source implementation evidence

This managed `orchestrate WM-18` stage implements plan Tasks 1 and 2 only, from
entry revision `163db4f`. Source integration, Babbie consumer changes, operator
configuration, placement and installed qualification remain for separately
selected stages. The current run endpoint is verified shipping; implementation
returns `continue`.

## Implemented behavior

Schema-5 configuration retains four ordinary tiers and requires the exact
`claude` / `claude-opus-5[1m]` / `high` singleton plus its permission profile.
Fresh stages declare practice and route schema 4. Only `orchestrate` and
`converge` select the singleton; other stages and all delegated workers retain
independent ordinary tier/effort selection. Requests cannot override coordinator
effort or assignment. One shared assignment resolver preserves digest checks,
exact profiles, restrictions and execution shape.

Historical category/config-2, route-2/config-3 and route-3/config-4 stage evidence
retains its semantics. New route-4/config-5 evidence binds explicit practice and
assignment to the raw snapshot without consulting current configuration or
adapter capabilities. Ordinary worker route 3 accepts configs 4/5, while stored
route-3/config-5 stages are rejected. Run authority and managed ownership are
unchanged; immutable restrictions survive resume and require an explicit
representation for a newly selected harness.

The Claude adapter adds only the bounded-probe-qualified `[1m]`/high pair. Tests
check literal argv, fixed effort, fresh identity, unchanged permissions, missing
telemetry and exact session-model mismatch. Auxiliary canonical usage-model
names do not replace session identity. Updated Run/policy/runtime/routing guides,
validated JSON examples and delivery instructions describe this same boundary.

## Checks and assessment

- Method package check passed: 10 definitions, 114 local links, 7 policy
  payloads, Codex resolver behavior and 16 distribution files.
- Focused dispatch/stage/ownership checks passed: 83 tests with
  `PYTHONPATH=runtime/checks python3 -m unittest runtime.checks.test_dispatch
  runtime.checks.test_stages runtime.checks.test_stage_ownership`. The additional
  exact context-model mismatch case passed separately and is included below.
- Final `python3 -m unittest discover -s runtime/checks -p 'test_*.py'` passed
  all 374 tests. This includes the new documented-example, inherited-restriction,
  unavailable-pair/executable, config-4 history and exact model-mismatch cases.
- `git diff --check` and changed/new Markdown file-target checks passed. A wider
  scan also found an already missing historical `/var/tmp/wm16-coordinator-HSTyth/`
  link in the roadmap; this stage leaves that historical record unchanged.

The commissioned representative-path assessment accepted the implementation with
no blocking runtime or structural findings. It retained the schema transition,
two route shapes, raw snapshots and stage-specific history matrix as necessary
for explicit selection and immutable historical meaning. It found no materially
simpler sufficient alternative. One nonblocking documentation finding identified
stale schema-4 wording in the generic delivery procedure; that paragraph now
requires schema 5 for fresh stages, allows config 4/5 for workers and separates
placement from WM-18 routed acceptance.

Assessment used configured managed dispatch under this stage's invocation,
requesting `general`/high, resolved to Codex `gpt-5.6-sol`. General respects the
review ceiling; high addresses the coupled config/stage/history/ownership
contracts. Session `01a0c3b7-8c3b-7331-a527-c1426469f276` completed with
exit 0, group exited, no remaining members and no harness errors. Served model
and effort were absent. The assessor independently passed 219 focused tests,
then 92 stage/method-boundary tests after concurrent test additions, the Method
check and whitespace check. No files were edited by the assessor. Core runtime
source stayed unchanged after that assessment; subsequent work completed tests,
repaired the identified delivery paragraph and recorded evidence.

Raw command logs and managed assessment artifacts remain in
`/var/tmp/wm18-implementation/`; assessment result SHA-256 is
`f4846692a341c895a714bb3ac1a6118ec230c16ba6ecd12b28403b9bc8de26d4`.
The owning roadmap retains managed checkpoint
IDs and the assessment's source basis: the uncommitted Tasks 1–2 contribution
against `163db4f`. This assessment does not replace later whole-contribution
convergence review.

## Limits and later acceptance

Source fixtures exercise routing and lifecycle contracts, not semantic judgment,
provider quality, sustained context capacity or installed caller behavior. The
[planning probe](WM-18-planning-probe.json) exposed a 1,000,000-token context
window for one turn; served effort was absent. No new live coordinator-provider
qualification is claimed here.

The [qualification procedure](../../runtime/checks/qualification.md#wm-18-coordinator-routing-qualification)
requires fresh Codex and Claude caller selections of both coordinators, unrelated
stages and ordinary workers/reviewers, retaining actual rationales and receipts.
Whole-contribution acceptance belongs to later converge. Babbie's `tests/run`
and installed byte/mode, idempotence, unrelated/upstream preservation and
controller identity checks belong to consumer integration and delivery.
The operator file remains the original schema 4 at digest
`c177cfef3890b862495ac8f997328b90f724728c8c7e7c7ee91cef2b9f5327a4`.
