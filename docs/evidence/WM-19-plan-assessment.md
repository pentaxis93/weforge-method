# WM-19 planning approach assessment

**Verdict, 2026-09-22: accept with repairs.** The independent assessor accepted
the coordinated runtime-removal architecture and returned seven blocking
findings against the plan as first drafted. All seven are repaired in the
[WM-19 plan](../plans/WM-19.md): exact Gazette base and evidence retention in
Task 0, restriction fidelity and native-versus-CLI trials, Gazette's stable
editorial basis, launch handshake with liveness-first recovery, a bounded Claude
launch and the reader-assessment helper, Babbie's ownership predicate and
preflight, and an end-to-end approved local cycle through publication. The
repairs were made by the planner after verifying the cited source; they have
not been independently re-assessed.

## Commissioning

Standalone dispatch through the installed `weforge-run dispatch` at the
delivered WM-18 revision, request schema 3, tier `general` with effort `high`
(review-class judgment across interacting parts within the review ceiling;
several interacting constraints), operator configuration digest
`1d1ab201d4834ad2cd55a8b34796bee328c218817be63af22407139eaaf69497`, resolved to
Codex `gpt-5.6-sol` under the operator's Codex profile. The worker exited 0
with no harness errors; served model and effort were not exposed. Context files:
the plan, the approved design and the shared assessment reference. The brief
required read-only inspection of Method, Gazette canonical `rad/main` `0053e86`
and Babbie source. Verbatim findings follow.

---

# WM-19 implementation-plan approach assessment

Assessment boundary: before commitment to the consequential approach. I treated
the coordinated Method–Gazette–Babbie cutover, complete removal of WeForge Run,
and rejection of compatibility runtime as settled constraints. I did not reopen
the dropped `run-decouple` or GAZ-5 direction.

## Finding 1 — Task 0 names the wrong practical Gazette base and does not durably preserve all evidence it deletes

**Issue and evidence.** Task 0 says to “reset `gazette-dev` to `main`” and then
continue from a fresh worktree of `main` (`docs/plans/WM-19.md:202-207`), while
the plan elsewhere correctly identifies canonical Gazette main as `rad/main`
`0053e86` (`docs/plans/WM-19.md:76-78`). Read-only Git inspection shows the
local `main` and local `gazette2` branch both point to the unrelated old-history
commit `c18c8f2`; `rad/main` alone points to `0053e86`. A literal reset to local
`main` would therefore preserve the wrong history. The same task proposes naming
the dropped Method range only for reflog recovery “while it lasts”
(`docs/plans/WM-19.md:198-200`) even though the binding outcome says historical
evidence stays in Git and non-executable artifacts (`docs/plans/WM-19.md:34-37`)
and the approved design says not to destroy unfinished-work evidence
(`docs/designs/orchestration-without-runtime.md:137-140`). The worktree inventory
also confirms the uncommitted `run-decouple` worktree and detached `/tmp/wm19`
assessment worktrees actually exist, so removal can discard material not held by
the named commit range.

**Improvement and rationale.** Keep the decision to drop both superseded lines,
but make every target an exact object: preserve or publish the three GAZ-4
record-only commits as already proposed, reset/create the new Gazette work from
`0053e8624ed66b88fa04996b0755b06454df9c38` (or a freshly verified `rad/main`),
and explicitly remove or repoint the stale local `main`/`gazette2` names rather
than using ambiguous `main`. Before deleting the Method worktrees/branch, retain
the stopped-run inspection/stop result and any useful uncommitted checkpoint or
assessment output as a named non-executable evidence artifact, and retain a
durable Git bundle/patch-set or archive reference for the exact superseded commit
range. This preserves evidence without integrating, reviving, or retaining a
live branch/runtime.

**Verification.** Verify the retained artifact or bundle without reflogs; show
that its advertised heads include `36480fe` and that the saved dirty-state patch
and stop observation are readable. Then show Gazette’s new worktree has exact
base `0053e86`, not `c18c8f2`; the superseded branches/worktrees are absent; and
no unresolved live process or Run remains before its operational directory is
removed.

**Acceptance.** **BLOCKS.** The current command wording can base GAZ-6 on the
wrong repository history and makes required historical evidence depend on
garbage-collectable reflogs.

**Inspection limits.** I inspected worktree/branch/ref metadata read-only. I did
not inspect or copy the dirty worktree contents, execute Run discovery/stop, or
alter any Git state.

## Finding 2 — Delegation drops enforceable permission handling without qualifying the replacement paths

**Issue and evidence.** Decisions 2 and 5 say CLI delegates inherit harness
configuration and receive caller restrictions explicitly, while removing the
permission profiles, request schema, and lifecycle adapters
(`docs/plans/WM-19.md:125-132,149-158,247-268`). A fresh `codex exec` or
cross-harness `claude --print` process does not inherit the invoking conversation’s
effective permission envelope merely because it is launched by that conversation;
it loads its own harness settings plus argv. The present adapters enforce exact
supported settings and no broadening (`harnesses/codex/lifecycle.py:164-209`,
`harnesses/claude/lifecycle.py:133-169`), and the current harness documentation
records important ambient behavior: Codex can load hooks/skills not exposed in
events (`harnesses/codex/README.md:143-145`), while Claude can load MCP tools and
hooks unless settings are narrowed (`harnesses/claude/README.md:107-117`). Task 3
checks routing/model/effort and unavailable selection, but does not require both
native and CLI paths or a supplied restriction/no-broadening case
(`docs/plans/WM-19.md:286-310`). That leaves the binding preservation of ordinary
harness permissions unproved (`docs/plans/WM-19.md:41-44`).

**Improvement and rationale.** Do not restore permission profiles to
`routing.toml` or build a translation service. Keep permissions harness-owned,
but make the delegation reference and harness READMEs define the small explicit
argv mapping for restrictions the method claims to preserve, require failure for
an unrepresentable restriction, and state that omitted settings use that fresh
CLI’s harness configuration rather than the parent session’s effective sandbox.
Extend Task 3 to exercise (a) a native subagent that demonstrably honors an exact
selection, (b) a CLI fallback for each harness or at least each distinct argv
surface, and (c) one restrictive assignment per CLI with readback showing no
broadening. Retain requested versus exposed model/effort distinctions.

**Verification.** Capture argv, cwd, relevant harness setting source, requested
restrictions, and observable write/network/tool denials for those trials. Show
that an unsupported restriction stops before launch and that no fallback model,
harness, or wider permission is substituted.

**Acceptance.** **BLOCKS.** The mechanism is plausible, but its permission claim
is presently stronger than its specified and tested behavior.

**Inspection limits.** I inspected the current adapters and harness documentation;
I did not launch either real harness or infer settings not exposed by source.

## Finding 3 — Gazette’s proposed record sequence invalidates its own expected-input digest, and its “no-write” checker cannot reuse the named validator

**Issue and evidence.** Task 4 calls `prepare_stage`, then changes the root record
to add an invocation, then asks the outcome to validate through
`prepare_stage_outcome` (`docs/plans/WM-19.md:318-327`). Canonical Gazette
`expected_inputs` hashes the complete current `record.json`
(`rad/main:gazette/editorial.py:781-797`), and `_validate_expected` recomputes that
hash from the record at validation time (`rad/main:gazette/editorial.py:800-804`).
The invocation write increments and atomically replaces the record
(`rad/main:gazette/records.py:124-145`), so an outcome echoing the saved
assignment’s pre-invocation digest is necessarily stale. Separately, Task 4.3
requires `outcome.py check` to validate “without writing”
(`docs/plans/WM-19.md:341-347`), but `prepare_stage_outcome` explicitly saves
immutable brief/dossier/article/return artifacts through the stage transition
functions (`rad/main:gazette/editorial.py:839-880,883-905,1070-1100`). Calling it
as the checker is not read-only; calling it and then `apply_stage_outcome` also
runs preparation twice.

**Improvement and rationale.** Use one stable editorial basis. The materially
simpler sufficient shape is: create a unique invocation directory; record one
stable invocation reference in the root record; reread that post-reference record;
then create the assignment and its expected-input digest; keep volatile PID,
start token, argv, logs, exit status, and outcome under that invocation directory
without further root-record changes until the coordinator applies or blocks the
result. Make `outcome.py check` a genuinely pure preflight over strict JSON,
assignment identity, echoed expected inputs, current stage, and already-existing
references. The coordinator calls the artifact-producing/applying path exactly
once after process settlement. If full semantic preflight is required, explicitly
refactor validation/normalization away from artifact materialization; do not
pretend the current `prepare_stage_outcome` is pure.

**Verification.** Add tests proving: the saved assignment digest still matches
at return; `check` leaves a complete newsroom fingerprint unchanged on valid and
invalid inputs; coordinator application creates immutable artifacts and advances
the record once; stale record/stage is rejected; and replay is idempotent or
refused without a second transition.

**Acceptance.** **BLOCKS.** The described happy path cannot pass against the
canonical source, and the described checker violates its no-write contract.

**Inspection limits.** I inspected canonical Gazette `rad/main` at
`0053e8624ed66b88fa04996b0755b06454df9c38`; no proposed implementation exists
to inspect.

## Finding 4 — Gazette cannot durably record a real PID before launch, and recovery can accept output from a still-running agent

**Issue and evidence.** The changed flow says it records a real `pid`, start
time, and `status: launched` before it launches the agent
(`docs/plans/WM-19.md:318-323`), which is impossible. Recording after `Popen`
instead creates a crash window in which an unrecorded child may continue. The
recovery order accepts and applies `outcome.json` before checking whether the
recorded PID/start token is alive (`docs/plans/WM-19.md:348-351`). An agent can
write the outcome and continue running; recovery would then advance the record
while that process can still alter the outcome or other allowed files. Canonical
Gazette currently requires a post-exit accepted receipt before activating the
provisional return (`rad/main:gazette/run.py:123-141,159-178,272-287`), and the
binding design deliberately retains semantic validation beyond process exit
(`docs/designs/orchestration-without-runtime.md:172-177`). Removing Run does not
make concurrent application safe.

**Improvement and rationale.** Specify a minimal launch handshake, not a new
supervisor or receipt protocol. A small child wrapper in the invocation directory
can create its process group, atomically write its PID plus an OS start token
before exec, and wait on a parent-created release marker; the coordinator records
the stable invocation reference/basis and then releases it. On recovery, check the
exact PID/start token first. Refuse while it is live; only after it is settled may
the coordinator validate/apply an outcome. Capture an invocation-local exit marker
when available, but treat semantic validation—not exit zero—as acceptance. Define
how SIGTERM/SIGINT and uncatchable coordinator death affect the group.

**Verification.** Inject coordinator death at four points: before spawn, after
spawn before release, after outcome creation while the agent remains live, and
after child exit before root apply. Prove that no second agent launches, a live
agent’s outcome is not applied, PID reuse is rejected by the start token, and a
settled valid outcome can be recovered once. Test process-group termination.

**Acceptance.** **BLOCKS.** Current ordering admits concurrent writers and has an
unowned-child window.

**Inspection limits.** I did not run process-failure probes; this is a structural
contradiction in the proposed ordering confirmed against current ownership tests.

## Finding 5 — Gazette’s Claude launch is not confined, and Task 4 drops the accepted reader-assessment write path

**Issue and evidence.** Task 4 proposes Claude
`--permission-mode bypassPermissions` and calls it “confined by cwd”
(`docs/plans/WM-19.md:332-340`). A working directory is not a filesystem or tool
confinement mechanism. The existing Claude adapter specifically refuses blanket
bypass behavior and has qualified `acceptEdits` with explicit tools
(`harnesses/claude/lifecycle.py:81-87`; `harnesses/claude/README.md:84-105`). Task
4.3 replaces `return_bridge.py` with only a `check` command, but the canonical
challenge contract requires an immutable preview/article-bound reader assessment
before evidence reading (`rad/main:README.md:73-99`), `editorial.py` requires its
reference and exact digest (`rad/main:gazette/editorial.py:954-971`), and the
current bridge supplies the `reader-assessment` command
(`rad/main:gazette/return_bridge.py:212-245`). The plan does not provide its
socket-free replacement.

**Improvement and rationale.** Use a bounded Claude configuration—qualified
permission mode, explicit built-in tools, restricted setting sources and strict
MCP behavior as needed—or an actual OS sandbox; never claim cwd is confinement.
Preserve a Gazette-owned socket-free `reader-assessment` helper that checks the
saved assignment/current stage and writes only the immutable assessment artifact,
not the root record. Keep the challenge as a separate process, its preview-first
ordering, and exact article/preview binding. The immutable assessment and exact
challenge/disposition machinery are justified complexity because they prevent a
different revision or presentation from being approved.

**Verification.** Assert exact Claude argv and setting sources; demonstrate that
the challenge cannot write outside the intended newsroom boundary under the
claimed permission model; show the assessment helper rejects stale stage,
article, preview, and path substitutions; and prove the assessment is saved before
the challenge outcome is accepted. Preserve the existing exact-article and
unresolved-material-finding tests.

**Acceptance.** **BLOCKS.** The current permission claim is false and the planned
helper surface omits an accepted editorial contract.

**Inspection limits.** I inspected source and retained qualification notes; I did
not probe the installed Claude CLI.

## Finding 6 — Babbie retirement lacks an ownership predicate and destructive cutover preflight

**Issue and evidence.** Task 5 says to remove every revision directory while
leaving unowned paths untouched, but does not define how a directory is classified
as owned (`docs/plans/WM-19.md:375-385`). Existing Babbie code has explicit
ownership/refusal behavior for the command link and refuses a differing installed
revision (`recipes/orca/p93_orca/operations.py:430-441`); those safeguards matter
more, not less, when changing from installation to recursive deletion. Task 6
fingerprints the obsolete `routing.json`, but does not preflight a preserved
operator `routing.toml`, the new Gazette `[agent]` configuration, or actual target
harness executables before `host method` removes all runtime payloads
(`docs/plans/WM-19.md:396-416`). Because seeding preserves any existing TOML,
an invalid file can survive while the working runtime is irreversibly retired.
Step 2 merely runs `inspect` on the previous settled trial before host mutation
(`docs/plans/WM-19.md:400-403`), which does not prove the new agent path can launch.

**Improvement and rationale.** Define an exact, conservative ownership predicate
for each link/directory and refuse the retirement as a whole on any ambiguous
entry; report it without deletion. Under the existing placement lock, preflight
the pinned source, both skill destinations, seed/preserve decision, parseable
active TOML shape, selected target models/settings as far as the harness exposes,
new Gazette config, and CLI presence before mutation. Then place/read back skills
and routing before unlinking the owned command and removing only proven-owned
revision directories. Keep rerun-based recovery rather than adding rollback or a
transaction service; that is the simpler sufficient cutover.

**Verification.** Failure-inject every step and prove: invalid preserved TOML or
invalid Gazette agent config causes zero retirement; foreign file/link/directory
contents are untouched and named; a partial owned deletion is accurately read
back and an idempotent rerun completes it; both profiles and routing match before
the command disappears; and all proven-owned revision directories are absent at
completion. Run Babbie `tests/run`.

**Acceptance.** **BLOCKS.** The plan authorizes destructive removal without a
checkable ownership rule and can knowingly enter a runtime-free but unusable
configuration.

**Inspection limits.** I inspected the named Babbie source/tests/README in the
provided checkout, not the host filesystem implementation state or the complete
`tests/run` suite.

## Finding 7 — The trials can finish without demonstrating post-cutover publication through the new agent boundary

**Issue and evidence.** Task 4’s “valid” local trial stops at preview
(`docs/plans/WM-19.md:361-364`), and Task 6 declares a live hold or decline valid
(`docs/plans/WM-19.md:417-422`). Therefore every new-boundary trial may complete
without an approved result traversing Gazette’s unchanged publication phase and
target readback. Yet the approved design requires exercising publication of only
the selected revision with readback (`docs/designs/orchestration-without-runtime.md:225-230`),
and canonical `run_editorial_cycle` hands a settled approval to publication after
releasing the newsroom lock (`rad/main:gazette/cycle.py:317-319`). Existing unit
tests of publication in isolation do not prove the rewritten agent boundary hands
the exact accepted article/preview into that phase.

**Improvement and rationale.** Keep a live hold/decline acceptable—the newspaper
must not manufacture approval—but add a deterministic local end-to-end approved
cycle using the fake harness and existing fake publication target/readback. It
must traverse select/report/challenge/edit, publish exactly the selected article
and assessed presentation, and verify readback. Retain the separate adverse
unsupported-claim case.

**Verification.** Record the approved article, dossier, preview manifest, release
manifest, served/read-back bytes, and their digest equality. Mutating the article,
challenge, preview, or selected revision before release must fail. The adverse
case must hold/narrow without publication.

**Acceptance.** **BLOCKS.** Current coverage can satisfy the plan without proving
one of the coordinated unit’s useful delivered behaviors.

**Inspection limits.** I inspected the canonical cycle/editorial boundary and the
named Run-boundary tests, not every publication test in Gazette.

## Decisions and simplicity judgment

- **Routing location:** accept the single operator-owned
  `$XDG_CONFIG_HOME/weforge/routing.toml`, seeded only when absent. It is materially
  simpler than two editable profile copies and preserves operator edits. Clarify
  that the `routing.toml` copied inside each installed skill is an inactive seed
  template; only the config path is authoritative.
- **Permissions outside TOML:** accept after Finding 2. Keeping permissions in
  harness configuration is simpler than a cross-harness translation/profile
  layer. Explicit launch semantics and failure tests are required, not a new
  router.
- **Durable state:** accept retirement of invocation IDs, phases, completion
  markers, and the bespoke multi-step Markdown replacement procedure. Git,
  worktrees, maintained records, and logs are sufficient for development
  orchestration. `durable-state.md` should still require a pre-write reread,
  worktree/base reconciliation, and no silent overwrite. No materially simpler
  state mechanism is needed.
- **Single orchestrate mode and prose endpoint:** accept. This is simpler and
  directly matches the approved behavior.
- **Delegation without request schemas/digests/receipts:** accept in principle
  after Finding 2. Ordinary argv/log/final-output artifacts are enough. Do not
  recreate a dispatcher; retain only the minimal deterministic invocation
  directory needed by an external CLI.
- **Codex plugin-skill resolver:** retain. The workaround record documents a
  reproduced `codex exec` defect and explicit retirement criteria
  (`harnesses/codex/workarounds/plugin-skills-in-exec.md:12-54`); the contained
  resolver is proportionate to that concrete risk.
- **Gazette launcher/validator/recovery:** direct coordination is simpler than
  retaining Run, but the plan’s current shape is not sufficient. The materially
  simpler corrected state model is one stable root invocation reference plus
  volatile invocation-local process/log files, liveness-first recovery, one
  coordinator apply, and the existing immutable editorial contracts. Process
  group and PID/start-token handling are justified complexity for crash recovery;
  control sockets and receipts are not.
- **Babbie host method:** retain one combined skill/routing/retirement operation
  under the existing placement lock. Ownership checks, preflight, readback and
  idempotent rerun are justified by destructive host mutation; rollback machinery
  is unnecessary.
- **Runtime tests and grep guard:** retire tests whose subject is deleted. Keep
  the focused behavioral trials. Strengthen the package check to assert that
  `runtime/`, `bin/weforge-run`, both lifecycle adapters, bridge/Run skill and
  imports are absent, in addition to the planned maintained-text grep; a grep
  alone does not prove deleted paths are gone.
- **Task 3:** its endpoint/routing cases are appropriate but incomplete until it
  covers the native-versus-CLI selection boundary and permission/restriction
  fidelity in Finding 2.
- **Task 6 ordering:** Gazette configuration first, then skills/routing, then
  runtime retirement is the right order only after the new target configuration
  and harnesses are preflighted as required by Finding 6. Recovery by inspection
  and idempotent rerun is simpler than rollback and preserves the no-compatibility
  constraint.

## Retained complexity considered justified

The cross-repository release gate, separate source integrations, both-harness
qualification, Gazette’s four editorial roles, expected-input and exact-article/
preview binding, immutable reader assessment, atomic/optimistic Gazette root-record
replacement, process-group/PID-start recovery metadata, Babbie ownership guards,
and installed readback all address concrete correctness or destructive-operation
risks. The Codex resolver addresses a reproduced product defect. None should be
removed merely to reduce line count. Run’s supervisor, control socket, routing
schemas/digests, runtime receipts, invocation phases and compatibility payloads
remain unnecessary under the approved outcome.

## Overall inspection limits

I read all three supplied context files; the named Method skill/references,
package check, lifecycle adapters, delivery guide and roadmap excerpt; Gazette
canonical `rad/main` `0053e86` via `git show` for every requested file and the
relevant accepted-record clauses; and the named Babbie operations, placement
tests and README section. I used read-only Git metadata to confirm Task 0’s refs.
I did not run tests because the assignment forbids writes outside the output
directory and Python/test runs can create caches/artifacts. I did not inspect live
host state, execute any Run command, launch agents, modify Git, or inspect proposed
code that does not yet exist.

## Verdict

**ACCEPT WITH REPAIRS**: repair Findings 1–7 before committing implementation to
this plan. The coordinated runtime-removal architecture itself is accepted; the
repairs do not reopen the settled cutover or introduce a replacement runtime.
