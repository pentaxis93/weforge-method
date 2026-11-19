# Hand release: implementation plan

Date: 2026-11-19. Status: planned by a hand the Mayor charged on 2026-11-19,
from the expedited finding "close hand's release routes the hand's bead to the
hand agent, which starts hands with no alias". Slug: `hand-release`. Home:
weforge-method, one part.

**Spec:** `docs/superpowers/specs/2026-11-19-hand-release-design.md`
(weforge-method). The spec is that finding, with its comments, in
weforge-method's scope, and the role's rule that nothing is ever routed to the
hand agent, which the Mayor's fragment states. The short spec beside this plan
holds their Intent and Non-goals in the form `gc weforge-method derive` reads,
and nothing more.

> **For agentic workers:** part 1 is a weforge-method rig part, built by the
> dispatched path (`superpowers-build-from-convoy` over one convoy, slung by
> the Mayor) from the build inputs `gc weforge-method derive` makes from this
> plan. A task's brief is what its bead carries, with this plan's Global
> Constraints and Decisions. Steps use checkbox (`- [ ]`) syntax; derive
> leaves a checkbox line out of a brief, so each carries only its step's
> title, and the step's instruction follows it.

**Goal:** `gc weforge-method close hand` returns each bead the hand's alias
holds to open and unassigned in one write that also removes its routes, the
claim's work metadata and the charge's, closes a session started again under
the alias while it looks again, and leaves no bead it released routed.

**Architecture:** all of it is in `src/close/hand.rs`. `release_scope` stops
calling upstream's `gc bd release-if-current` and the separate unset, and makes
one guarded `gc bd update` per bead. `look_again` becomes `watch`, which also
looks for a session open under the alias, and a new `check_released` reads each
released bead at the end and clears one that has come to carry a route or a
claim's key. The command's help, the README, the Mayor's fragment and the ledger
of departures say it.

**Tech Stack:** Rust (edition as `Cargo.toml` sets it), `serde_json`, the
pack's test double (`src/bin/test_double.rs`, strict canned answers popped per
call) and harness (`tests/support`), `nix flake check`.

---

## Global Constraints

Every dispatched task carries these in its brief.

- The spec is on weforge-method's `main` at its path once this plan merges. Its
  Intent and Non-goals bind; this plan's Decisions are more exact where they
  speak.
- **Nothing is ever routed to the hand agent.** No code or text written here
  sets a route on a bead. No line under `src/` names the hand agent as a
  route's value: `tests/pack.rs`'s routing scan reads every `src/**/*.rs` up to
  its test module, and the release and the check remove every route whatever it
  names.
- **A bead another session holds is never taken.** Every write on a bead is
  guarded by `--if-assignee` and `--if-status` and changes nothing when the
  guard misses (bd exits 13); a miss is reported as `left: bead <id> held by
  another` and the bead is changed no further.
- **The live city is untouched.** No test, step or verification runs `gc`,
  `bd` or `weforge-close` against the city on Babbie or its stores, and none
  runs a `route set`, `route prove` or `gc reload`. Tests use the test double
  and temporary directories.
- **Nothing private, no store IDs.** Every commit message, text and fixture is
  public: it names the change by its slug, `hand-release`, never by a store
  ID, and names no host path of the operator's. Fixture bead ids such as
  `wm-c1` are the tests' own.
- **Another build may merge first.** personal-pack's part 1 builds in
  weforge-method at the same time and edits the Mayor's fragment, the README,
  the roadmap and `docs/delivery.md`. Every edit here to a shared file is made
  by its content (the paragraph or row quoted in the task), never by a line
  number, and keeps whatever else the file holds.
- Each text is written with the pack's documentation skill
  (`weforge-method.documentation`), in the style of the text it joins, and says
  nothing beyond this plan and the spec.
- Tests follow `tests/close_hand.rs`'s style: the program runs by its binary
  with the test double linked as `gc` and `weforge-forge`, answering from a
  fixture keyed `["<program>", [<args>]]`; an unanswered call exits 99. A new or
  changed test is seen failing before its code changes. Fragment tests squash
  text and assert phrases, as `tests/fragment.rs` does.
- The plan's code shows what to write, not its layout: run `cargo fmt` before
  the checks. A text quoted in a task is found by its words, whatever its line
  breaks in the file.
- Each task ends with `cargo test` for its named tests, `cargo clippy
  --all-targets -- -D warnings` and `cargo fmt --check` passing; the last task
  runs `nix flake check`.

## Decisions this plan makes

1. **What routes a released bead.** Upstream's `release-if-current`, on bd
   1.3.2, is `bd update <id> --if-assignee <a> --if-status in_progress --status
   open --assignee ""` (`internal/beads/bdstore_conditional_release.go`): it
   writes the status and the assignee, nothing else, and the route it is blamed
   for is not its own. Gas City's sweep of detached orphans
   (`cmd/gc/pool_detached_orphan_sweep.go`, `isDetachedHandoffOrphanCandidate`,
   run by the detached-orphan lane on each bead event and by its backstop pass)
   takes a bead that is open, unassigned, has no `gc.routed_to`, no
   `gc.run_target` and no `gc.kind`, has `gc.work_branch`, and has
   `gc.session_id` or `gc.session_name`; it finds that session's bead and
   writes `gc.routed_to` to the session's template. For a hand's bead the
   template is the hand agent. The claim that started the hand wrote those
   keys, and the release left them, which is the finding's 30 seconds. Route
   recovery (`cmd/gc/route_recovery.go`) restores `gc.routed_to` from a
   kindless bead's `gc.run_target` in the same way.

2. **One write.** The release is one guarded update per bead:

   ```text
   gc --city <city> bd [--rig <rig>] update <id> --status open --assignee "" \
     --if-assignee <alias> --if-status <status listed> \
     --unset-metadata <key>   (once for each of RELEASE_KEYS, in order)
   ```

   `RELEASE_KEYS` are the routes `gc.routed_to` and `gc.run_target`, the
   claim's work metadata `gc.work_branch`, `gc.work_dir`, `gc.session_id`,
   `gc.session_name`, `gc.claimed_at`, `gc.continuation_group` and
   `gc.session_affinity` (the eight the Mayor's workaround unset, with
   `gc.run_target`), and the charge's `weforge.charge.hand` and
   `weforge.charge.at`. Reason: the status, the assignee and the keys change in
   one row write, so there is no moment at which the controller can see the
   bead open and unassigned with a work branch and a session's name, and the
   guard is upstream's own, so a bead another session holds is never taken. It
   is the same form for an open bead and one in progress, the status guarded
   being the one the listing saw. Upstream's raw-SQL fallback, which mints a
   revision, is for a bd older than its conditional flags; the pack's bd has
   them, and the verb path mints none either. The planner checked the form on
   bd 1.3.2 in a scratch store, not a city's: a guard that misses exits 13 and
   leaves status, assignee and every key as they were; a guard that holds
   writes all of them; a key the bead does not carry is no error; `bd show
   --json` gives a list of the one bead; a metadata-only update under both
   guards (`--if-assignee "" --if-status open --unset-metadata ...`) is
   accepted and misses with 13 on a held bead. Unsetting first and releasing
   after would also leave no candidate moment, but takes two writes and a
   failure between them; one write is simpler and as safe. Removing
   `gc.run_target` changes a bead's declared route; a hand's bead must be
   routed nowhere when it is released, which is the spec, so it goes too. The
   separate unset of the charge's keys, and its error line `released, but its
   charge metadata is still on it`, go: the one write does both or neither.

3. **The session that comes back.** During two closes a session was started
   again under the alias, and once with no bead assigned to it, so the plan
   does not rest on one guessed cause. The order stays: the session is closed
   before the beads are released, since a live hand may still be working its
   bead. What is added is a watch over the look-again's window, which already
   exists for the directory Gas City writes back: on each poll it also reads
   `gc session list` for a session open under the alias, closes one it finds
   (`returned: session <alias> at <UTC>`, `closed: session <alias>`) and
   releases the alias's beads again, since that session may have claimed one.
   The watch runs when the close closed a session, released a bead or removed
   the worktree, for `WEFORGE_CLOSE_LOOK_AGAIN` seconds (default 150), every 5
   seconds; a directory that comes back holding more than litter is left and
   no longer watched, while the session is watched to the end. A person who
   starts a new hand under the same slug within those seconds would have it
   closed; the slug's work is merged and its worktree gone, so that is
   accepted.

4. **The check at the end.** After the watch, each bead this close released is
   read once (`gc bd [--rig <rig>] show <id> --json`). One that is open and
   unassigned and carries any of `RELEASE_KEYS` with a value that is not empty
   (upstream writes some of them as empty strings rather than removing them)
   is cleared by `update <id>
   --if-assignee "" --if-status open` with the same `--unset-metadata` list and
   printed `unrouted: bead <id>`; one that carries any of them and is held by
   someone is `left: bead <id> held by another`. It runs whatever the
   look-again's seconds, so that the close's last word on a bead is read, not
   assumed. Reason: Gas City has several lanes that write routes, and the spec
   asks that no released bead be left routed when the close ends; this is what
   the test can hold. It would also remove a route set on purpose on a
   released hand's bead within the close's window; nothing routes a hand's
   bead on purpose, which is the rule, so that is accepted.

5. **What stays.** The listing, the scopes and their order, the refusal and
   proof, the detach, the steps after the watch, the `left: beads of <alias>,
   its session did not close` guard, and every existing output line. No new
   ADR: ADR 0033 keeps a departure from upstream with its reason in the ledger,
   and the close's release is already its entry; that row is rewritten.

6. **What the listing reaches.** A hand claims under its alias: the hook's
   claim assigns the bead to `<alias>`, and a session that comes back under
   the alias claims the same way. So the listing by the alias finds every
   bead a hand holds. Upstream's `gc session close` releases work assigned to
   the session's id or name (`unclaimWorkAssignedToRetiredSessionBead`), and
   leaves its work branch and session keys; it meets no hand's bead, since none
   is assigned that way, and the plan does not list by them. A bead whose
   status moved between the listing and the write misses the status guard and
   is reported `left: bead <id> held by another` while still the alias's; it
   is left unreleased, which is safe, and a second run of the close releases
   it.

7. **Not covered.** Sessions of the hand agent with no alias that start with
   nothing routed to it and no bead released (the finding's comment of
   2026-11-18 23:55Z, second form) are not the release's, and the spec leaves
   them out; the change's deploy notes whether they recur.

## Review Focus

1. No path in `src/close/hand.rs` returns a bead to open or unassigned
   without, in the same write, removing every key of `RELEASE_KEYS`, and no
   write lacks `--if-assignee` and `--if-status`.
2. `release-if-current` is gone from the program, the help and the tests.
3. The watch closes a session open under the alias and releases again, and
   runs only when the close changed something.
4. `check_released` reads every released bead and clears one that is open,
   unassigned and carries a key; it never touches a bead someone holds.
5. No line under `src/` before its test module sets a route or names the hand
   agent as a route's value (`cargo test --test pack`).
6. The help, the README, the fragment and the ledger say the same as the
   program.

## Parts, in order

### Part 1: weforge-method, the release routed nowhere

Repository weforge-method, `rad:z2LuffJQq988nTwt4xePkdaD8kpYE`, public, default
branch `main`, rig `weforge-method` (prefix `wm`). Built by the dispatched path:
one convoy over Tasks 1.1 to 1.3 in that order, `superpowers-build-from-convoy`,
`nix flake check` at publish's preflight, publish merging through the forge,
the Mayor slinging and touching nothing until the merge. It changes the
`weforge-close` program, so its delivery is the programs' on Babbie before the
city's pin, by the delivery procedure (`docs/delivery.md`), with
personal-pack part 1's where the timing allows. Expedited: it holds
native-continuity's completion open. The part is done when the release's one
write, the watch, the check, their tests, the help, the README, the Mayor's
fragment and the ledger's row are on `main`.

**Requirements**

1. `close hand` releases each bead the alias holds, open or in progress, in one
   write guarded by the alias and the listed status, which returns it to open
   and unassigned and removes its routes, the claim's work metadata and the
   charge's; a bead whose guard misses is left unchanged.
2. While it looks again, `close hand` closes a session open again under the
   alias and releases the alias's beads again; at its end it reads each bead it
   released and clears one that, open and unassigned, carries a route or a
   claim's key, so that no bead it released is left routed to the hand agent.
3. The close's help, the README, the Mayor's fragment and the ledger of
   departures say what the release removes, why, and what the close does with
   a session that comes back.

#### Task 1.1: the release in one write

**Covers:** 1

**Files:**
- Modify: `src/close/hand.rs` (the `CHARGE_KEYS` constant, `release_beads`,
  `release_scope`)
- Test: `tests/close_hand.rs`

Today `release_scope` releases a bead in progress with `gc bd
release-if-current <id> <alias>` and an open one with `gc bd update <id>
--assignee "" --if-assignee <alias>`, then unsets the charge's keys in a second
update. Both leave the claim's `gc.work_branch`, `gc.session_id` and
`gc.session_name`, by which Gas City routes the open bead to the hand agent
(Decision 1). This task makes it one write (Decision 2).

- [ ] **Step 1: Write the failing tests.**
  In `tests/close_hand.rs`, add beside
  `const ALIAS` the keys and a helper for the write:

```rust
/// What the release removes, in the program's order.
const RELEASE_KEYS: [&str; 11] = [
    "gc.routed_to",
    "gc.run_target",
    "gc.work_branch",
    "gc.work_dir",
    "gc.session_id",
    "gc.session_name",
    "gc.claimed_at",
    "gc.continuation_group",
    "gc.session_affinity",
    "weforge.charge.hand",
    "weforge.charge.at",
];

/// The release's one write of a bead the alias holds in `status`: back to
/// open and unassigned, every route and claim key removed, or nothing.
fn release(id: &str, status: &str) -> Vec<String> {
    let mut args: Vec<String> = [
        "update", id, "--status", "open", "--assignee", "", "--if-assignee", ALIAS,
        "--if-status", status,
    ]
    .map(String::from)
    .to_vec();
    for key in RELEASE_KEYS {
        args.extend(["--unset-metadata".to_string(), key.to_string()]);
    }
    args
}

fn strs(args: &[String]) -> Vec<&str> {
    args.iter().map(String::as_str).collect()
}
```

  Then change these tests, keeping their names unless a new one is given:

  - `the_close_releases_the_alias_s_beads_in_both_scopes`: the rig's open bead
    `wm-r1` keeps `{"weforge.charge.hand": ALIAS}`; the city's bead `wm-c1`, in
    progress, carries what a claim leaves:
    `{"weforge.charge.hand": ALIAS, "weforge.charge.at":
    "2026-11-18T09:00:00Z", "gc.work_branch": SLUG, "gc.work_dir": "/w",
    "gc.session_id": "s-1", "gc.session_name": "s-hand", "gc.claimed_at":
    "2026-11-18T09:00:00Z"}`. Answer `f.bd(true, &strs(&release("wm-r1",
    "open")), "", 0)` and `f.bd(false, &strs(&release("wm-c1",
    "in_progress")), "", 0)` in place of the leased update, the
    `release-if-current` and both unsets. The expected calls from the rig's
    listing to `branches` become exactly `[f.list_call(true), f.bd_call(true,
    &strs(&release("wm-r1", "open"))), f.list_call(false), f.bd_call(false,
    &strs(&release("wm-c1", "in_progress")))]`, with the comment: each bead is
    released by one write that returns it to open and unassigned and removes
    its routes and claim keys in the same write, so no moment exists in which
    it is open, unassigned and still carries a work branch and a session's
    name. Add: `assert!(!f.calls().iter().any(|call|
    call.1.contains(&"release-if-current".to_string())), "{:#?}", f.calls());`.
  - `a_lost_lease_is_left`: answer `f.bd(false, &strs(&release("wm-c1",
    "in_progress")), "", 13)` in place of `release-if-current ... skipped`; keep
    the `left: bead wm-c1 held by another` and no `released:` assertions, and
    replace the last assertion with `assert_eq!(bd_calls(&f, false,
    "update").len(), 1, "{:#?}", f.calls());` (the one write, nothing after
    it).
  - `a_bead_another_holds_is_left`: answer `f.bd(true, &strs(&release("wm-r1",
    "open")), "", 13)`; the rest stays, its comment now "Only the one write was
    tried."
  - `a_failed_unset_names_the_bead_it_leaves`: rename to
    `a_failed_release_write_names_the_bead_and_the_close_goes_on`; answer
    `f.bd(true, &strs(&release("wm-r1", "open")), "the store is down", 1)` and
    nothing after it; assert exit 1, that standard error contains `close hand:
    beads: bead wm-r1: release:`, and that `removed: worktree <path>` is still
    printed.
  - `discard_releases_too`: answer `f.bd(false, &strs(&release("wm-c2",
    "open")), "", 0)`; its last comment becomes "The one write, whatever the
    bead carries."

- [ ] **Step 2: Run them and see them fail.**
  Run: `cargo test --test close_hand`
  Expected: the five tests FAIL with `Unexpected command:` (exit 99 from the
  double) naming the old `release-if-current` or the old update.

- [ ] **Step 3: Write the release.**
  In `src/close/hand.rs`, replace
  `CHARGE_KEYS` and its comment with:

```rust
/// What a release removes from a bead in the same write that returns it to
/// open and unassigned: the routes, the claim's work metadata and the
/// charge's. Gas City routes an open, unassigned bead that keeps a work
/// branch and the claiming session's id or name back to that session's
/// agent, and restores a route from `gc.run_target`; nothing is ever routed
/// to the agent a hand's session belongs to.
const RELEASE_KEYS: [&str; 11] = [
    "gc.routed_to",
    "gc.run_target",
    "gc.work_branch",
    "gc.work_dir",
    "gc.session_id",
    "gc.session_name",
    "gc.claimed_at",
    "gc.continuation_group",
    "gc.session_affinity",
    "weforge.charge.hand",
    "weforge.charge.at",
];
```

  Add a method on `Plan` for a `gc bd` call in a scope, which
  `release_scope`'s closure becomes:

```rust
    /// The arguments of a `gc bd` call in a rig's scope, or the city's when
    /// `rig` is `None`.
    fn bd(&self, rig: Option<&str>, rest: &[&str]) -> Vec<OsString> {
        let mut args = argv!["--city", &self.city, "bd"].to_vec();
        if let Some(rig) = rig {
            args.extend(argv!["--rig", rig]);
        }
        args.extend(rest.iter().map(OsString::from));
        args
    }
```

  `release_beads`'s doc comment says each bead is released by one write while
  the alias still holds it, the write removing `RELEASE_KEYS`. In `release_scope`, the listing call becomes
  `self.bd(rig, &["list", ...])` with the same arguments, and the loop body
  after reading `id` becomes:

```rust
            let status = bead["status"].as_str().ok_or_else(|| {
                Stop::Failed(format!("{scope}: gc bd list gave bead {id} with no status"))
            })?;
            let mut rest = vec![
                "update", id, "--status", "open", "--assignee", "", "--if-assignee", alias,
                "--if-status", status,
            ];
            for key in RELEASE_KEYS {
                rest.extend(["--unset-metadata", key]);
            }
            // Exits 13, having written nothing, when the alias no longer holds
            // the bead or its status has moved.
            let output = call(self.env, &self.here, "gc", &self.bd(rig, &rest), &[13])
                .map_err(|error| Stop::Failed(format!("bead {id}: release: {error}")))?;
            if output.status != 0 {
                say(&format!("left: bead {id} held by another"));
                continue;
            }
            say(&format!("released: bead {id}"));
```

- [ ] **Step 4: Run the tests and see them pass.**
  Run: `cargo test --test close_hand --test pack`
  Expected: PASS, the routing scan included.

- [ ] **Step 5: Commit.**

```bash
git add src/close/hand.rs tests/close_hand.rs
git commit -m "Release a hand's bead in one write that removes its routes and claim keys"
```

Verify: `cargo test --test close_hand --test pack`, clippy and fmt.

#### Task 1.2: the watch and the check

**Covers:** 2

**Files:**
- Modify: `src/close/hand.rs` (`steps`, `look_again` becomes `watch`, a new
  `check_released`)
- Test: `tests/close_hand.rs`

Decisions 3 and 4. The watch replaces `look_again` and keeps its directory
behaviour and its lines; it adds a look for a session under the alias on each
poll. The check runs after the watch.

- [ ] **Step 1: Teach the fixture the new calls.**
  In `tests/close_hand.rs`,
  add to `impl Fixture`:

```rust
    /// The watch's look for a session under the alias: none is open.
    fn quiet_watch(&mut self) {
        let listing = json!({"ok": true, "schema_version": "1", "sessions": [],
            "summary": {}, "filters": {}});
        self.gc(
            &["session", "list", "--json", "--state", "all"],
            &listing.to_string(),
            0,
        );
    }

    /// The check's read of a released bead, as `bd show --json` gives it.
    fn shown(&mut self, rig: bool, id: &str, bead: Value) {
        self.bd(rig, &["show", id, "--json"], &json!([bead]).to_string(), 0);
    }

    /// A released bead read back as the release left it.
    fn shown_clean(&mut self, rig: bool, id: &str) {
        self.shown(rig, id, json!({"id": id, "status": "open", "assignee": "", "metadata": {}}));
    }
```

  `whole_close` calls `self.quiet_watch()` after `self.no_beads()`, and
  `whole_calls` has the watch's `session list` call between
  `self.list_call(false)` and the `branches` call. With
  `WEFORGE_CLOSE_LOOK_AGAIN` at 1 (the fixture's) or 2 (the late-write tests'),
  the watch polls once. Every other test whose close closes a session or
  removes the worktree also calls `f.quiet_watch()` after its bead answers:
  `the_close_releases_the_alias_s_beads_in_both_scopes`,
  `the_release_waits_for_the_session` (its worktree is still removed),
  `a_lost_lease_is_left`, `a_bead_another_holds_is_left`,
  `a_failed_release_is_printed_and_the_close_goes_on`,
  `a_failed_release_write_names_the_bead_and_the_close_goes_on`,
  `discard_releases_too`, `a_forge_branch_at_another_tip_is_left`, the first
  run of `a_second_run_finishes_what_the_first_left`,
  `a_proposal_that_reads_merged_at_the_tip_proves_it` and
  `discard_withdraws_an_open_proposal_before_removing_anything_and_removes_any_tip`,
  and any other the run names by an `Unexpected command:` on the watch's
  `session list`; and every test whose close
  releases a bead answers the check with `f.shown_clean(...)` for that bead, in
  the order released (`the_close_releases_the_alias_s_beads_in_both_scopes`:
  `wm-r1` in the rig, then `wm-c1` in the city; `discard_releases_too`:
  `wm-c2` in the city); that test's expected calls from the rig's listing to
  `branches` gain, after the two writes, the watch's `session list` call and
  the two `show` calls. A test with no session closed, no bead released and no
  worktree removed answers no watch.

- [ ] **Step 2: Write the failing tests.**

```rust
#[test]
fn a_session_that_returns_under_the_alias_is_closed_and_its_beads_released_again() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.no_beads();
    // The watch's look finds a session open under the alias again, which has
    // claimed a bead in the city's scope.
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.assigned(true, json!([]));
    f.assigned(
        false,
        json!([{
            "id": "wm-c3",
            "status": "in_progress",
            "assignee": ALIAS,
            "metadata": {"gc.work_branch": SLUG, "gc.session_name": "s-hand"},
        }]),
    );
    f.bd(false, &strs(&release("wm-c3", "in_progress")), "", 0);
    f.shown_clean(false, "wm-c3");
    f.forge_tail();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let worktree = line_at(&lines, &format!("removed: worktree {}", f.worktree.display()));
    let returned = lines
        .iter()
        .position(|line| line.starts_with(&format!("returned: session {ALIAS} at ")))
        .unwrap_or_else(|| panic!("no returned session in {lines:#?}"));
    let closed: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| **line == format!("closed: session {ALIAS}"))
        .map(|(at, _)| at)
        .collect();
    let released = line_at(&lines, "released: bead wm-c3");
    assert_eq!(closed.len(), 2, "{lines:#?}");
    assert!(
        worktree < returned && returned < closed[1] && closed[1] < released,
        "{lines:#?}"
    );
}

#[test]
fn no_bead_is_left_routed_to_the_hand_agent_after_a_close() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.assigned(true, json!([]));
    f.assigned(
        false,
        json!([{"id": "wm-c1", "status": "in_progress", "assignee": ALIAS, "metadata": {}}]),
    );
    f.bd(false, &strs(&release("wm-c1", "in_progress")), "", 0);
    f.quiet_watch();
    // Read back, the bead has come to carry a route to the hand agent and a
    // session's name while it stood open and unassigned.
    f.shown(
        false,
        "wm-c1",
        json!({"id": "wm-c1", "status": "open", "assignee": "", "metadata": {
            "gc.routed_to": "rig/weforge-method.hand",
            "gc.session_name": "s-hand-3",
        }}),
    );
    let mut clear: Vec<String> = ["update", "wm-c1", "--if-assignee", "", "--if-status", "open"]
        .map(String::from)
        .to_vec();
    for key in RELEASE_KEYS {
        clear.extend(["--unset-metadata".to_string(), key.to_string()]);
    }
    f.bd(false, &strs(&clear), "", 0);
    f.forge_tail();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let lines = stdout(&output);
    let released = line_at(&lines, "released: bead wm-c1");
    let unrouted = line_at(&lines, "unrouted: bead wm-c1");
    assert!(released < unrouted, "{lines:#?}");
    // The close's last write on the bead is the clearing one, after its read.
    let writes: Vec<_> = f
        .calls()
        .into_iter()
        .filter(|call| call.1.contains(&"wm-c1".to_string()))
        .collect();
    assert_eq!(
        writes,
        [
            f.bd_call(false, &strs(&release("wm-c1", "in_progress"))),
            f.bd_call(false, &["show", "wm-c1", "--json"]),
            f.bd_call(false, &strs(&clear)),
        ]
    );
}

#[test]
fn a_released_bead_someone_claimed_since_is_left_to_them() {
    let mut f = Fixture::merged();
    f.rigs();
    f.default_branch();
    f.open_session();
    f.gc(&["session", "close", ALIAS], "", 0);
    f.assigned(true, json!([]));
    f.assigned(
        false,
        json!([{"id": "wm-c1", "status": "in_progress", "assignee": ALIAS, "metadata": {}}]),
    );
    f.bd(false, &strs(&release("wm-c1", "in_progress")), "", 0);
    f.quiet_watch();
    f.shown(
        false,
        "wm-c1",
        json!({"id": "wm-c1", "status": "in_progress", "assignee": "s-other",
            "metadata": {"gc.session_name": "s-other"}}),
    );
    f.forge_tail();

    let output = f.run(&["hand", "rig", SLUG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    line_at(&stdout(&output), "left: bead wm-c1 held by another");
    assert_eq!(bd_calls(&f, false, "update").len(), 1, "{:#?}", f.calls());
}
```

- [ ] **Step 3: Run them and see them fail.**
  Run: `cargo test --test close_hand`
  Expected: FAIL. The new tests and those Step 1 changed fail on an answer the
  program never asks for, or on lines it does not print.

- [ ] **Step 4: Write the watch and the check.**
  In `src/close/hand.rs`, add
  beside `RELEASE_KEYS`:

```rust
/// A bead this close released, and the rig whose scope holds it (`None` for
/// the city's).
struct Released {
    rig: Option<String>,
    id: String,
}
```

  `release_beads` and `release_scope` take `released: &mut Vec<Released>`,
  `release_beads` passing it to each `release_scope(scope, released)`, and
  `release_scope` records each bead it releases after its `released:` line:

```rust
            released.push(Released {
                rig: rig.map(String::from),
                id: id.to_string(),
            });
```

  In `steps`: declare `let mut released = Vec::new();` and `let mut
  closed_here = false;` before the session step, set `closed_here = true`
  where `closed: session` is printed, and call `self.release_beads(&mut
  released)`. After the worktree step, replace the `look_again` call with the
  watch and the check. The `fail` closure holds `failed` mutably until its last
  use, so the watch's own result is kept apart and joined at the end:

```rust
        let watch_failed = (removed || closed_here || !released.is_empty())
            && self.watch(removed, &mut released);
        if let Err(error) = self.check_released(&released) {
            fail("beads", error);
        }
```

  and the function ends `Ok(Outcome::Done { failed: failed || watch_failed })`.
  Replace `look_again` with:

```rust
    /// Look again every five seconds for the seconds the variable gives, for
    /// what Gas City does after a session closes: it writes into the
    /// session's directory, and it may start a session under the alias
    /// again. A directory that comes back holding nothing but litter is
    /// removed again, and one holding anything else is left and no longer
    /// watched. A session open under the alias is closed, and the alias's
    /// beads are released again, since it may have claimed one. Returns
    /// whether a step failed, each failure printed.
    fn watch(&self, removed: bool, released: &mut Vec<Released>) -> bool {
        let seconds = self
            .env
            .get(OsStr::new(LOOK_AGAIN))
            .and_then(|value| value.to_str())
            .and_then(|value| value.trim().parse::<u64>().ok())
            .unwrap_or(LOOK_AGAIN_DEFAULT);
        if seconds == 0 {
            return false;
        }
        let path = &self.worktree;
        let alias = &self.target.alias;
        let mut directory = removed;
        let mut failed = false;
        if directory {
            say(&format!("waiting: {} for Gas City's last write", path.display()));
        }
        let deadline = Instant::now() + Duration::from_secs(seconds);
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return failed;
            }
            std::thread::sleep(POLL.min(remaining));
            if directory && fs::symlink_metadata(path).is_ok() {
                say(&format!(
                    "returned: {} at {}, its newest file written at {}: {}",
                    path.display(),
                    utc(SystemTime::now()),
                    utc(newest(path)),
                    entries(path).join(", ")
                ));
                match self.settle_directory() {
                    Ok(true) => {}
                    Ok(false) => directory = false,
                    Err(error) => {
                        eprintln!("close hand: directory: {error}");
                        failed = true;
                        directory = false;
                    }
                }
            }
            match hand::find_session(&self.city, alias, &self.here, self.env) {
                Ok(None) => {}
                Err(error) => {
                    eprintln!("close hand: session: {error}");
                    failed = true;
                }
                Ok(Some(_)) => {
                    say(&format!("returned: session {alias} at {}", utc(SystemTime::now())));
                    let closed = call(
                        self.env,
                        &self.here,
                        "gc",
                        &argv!["--city", &self.city, "session", "close", alias],
                        &[],
                    );
                    match closed {
                        Ok(_) => {
                            say(&format!("closed: session {alias}"));
                            if let Err(error) = self.release_beads(released) {
                                eprintln!("close hand: beads: {error}");
                                failed = true;
                            }
                        }
                        Err(error) => {
                            eprintln!("close hand: session: {error}");
                            failed = true;
                        }
                    }
                }
            }
        }
    }
```

  and add:

```rust
    /// Read each bead this close released, and clear one that, open and
    /// unassigned, has come to carry a route or a claim's key since, so that
    /// no bead the close released is left routed. One that someone holds now
    /// is theirs, and is left.
    fn check_released(&self, released: &[Released]) -> Result<(), Stop> {
        for bead in released {
            let (rig, id) = (bead.rig.as_deref(), bead.id.as_str());
            let shown = call_json(self.env, &self.here, "gc", &self.bd(rig, &["show", id, "--json"]))
                .map_err(|error| Stop::Failed(format!("bead {id}: show: {error}")))?;
            // `bd show --json` gives a list of the one bead.
            let row = shown.as_array().and_then(|rows| rows.first()).unwrap_or(&shown);
            // A key counts only with a value: upstream writes some as "".
            let carries = RELEASE_KEYS.iter().any(|key| {
                row["metadata"][*key]
                    .as_str()
                    .is_some_and(|value| !value.is_empty())
            });
            if !carries {
                continue;
            }
            let open = row["status"].as_str() == Some("open");
            let unassigned = row["assignee"].as_str().unwrap_or("").is_empty();
            if !(open && unassigned) {
                say(&format!("left: bead {id} held by another"));
                continue;
            }
            let mut rest = vec!["update", id, "--if-assignee", "", "--if-status", "open"];
            for key in RELEASE_KEYS {
                rest.extend(["--unset-metadata", key]);
            }
            // Exits 13, having written nothing, when someone claimed it since.
            let output = call(self.env, &self.here, "gc", &self.bd(rig, &rest), &[13])
                .map_err(|error| Stop::Failed(format!("bead {id}: clear: {error}")))?;
            if output.status == 0 {
                say(&format!("unrouted: bead {id}"));
            } else {
                say(&format!("left: bead {id} held by another"));
            }
        }
        Ok(())
    }
```

  The module's doc comment at the top of the file gains one sentence: the
  close releases a hand's beads routed nowhere, closes a session that comes
  back under the alias while it looks again, and reads the beads it released
  once more at the end.

- [ ] **Step 5: Run the tests and see them pass.**
  Run: `cargo test --test close_hand --test close_sweep --test pack`
  Expected: PASS. `close_sweep` is run because it shares `src/close`; if a
  sweep test answers a close hand step it gains the same answers.

- [ ] **Step 6: Commit.**

```bash
git add src/close/hand.rs tests/close_hand.rs
git commit -m "Close a session that returns under a hand's alias, and leave no released bead routed"
```

Verify: `cargo test --test close_hand --test close_sweep --test pack`, clippy and
fmt.

#### Task 1.3: the help, the README, the fragment and the ledger

**Covers:** 3

**Files:**
- Modify: `commands/close/help.md`, `README.md`,
  `template-fragments/weforge-method-mayor.template.md`,
  `docs/upstream/departures.md`
- Test: `tests/fragment.rs`

Each edit is found by its content, as Global Constraints say.

- [ ] **Step 1: Write the failing test.**
  In `tests/fragment.rs`, add
  `"in the same write"` and `"started again under the alias"` to the phrases
  `nothing_is_routed_to_the_hand_agent` asserts.

- [ ] **Step 2: Run it and see it fail.**
  Run: `cargo test --test fragment nothing_is_routed_to_the_hand_agent`
  Expected: FAIL with `missing "in the same write"`.

- [ ] **Step 3: The Mayor's fragment.**
  In the paragraph that begins "Nothing
  is ever routed to the hand agent." and ends "work reaches a hand by
  assignment to its alias alone.", add after that sentence:

  > A hand's bead goes back to open only without what Gas City routes by:
  > `gc weforge-method close hand` returns it open and unassigned and, in the
  > same write, removes its routes, the claim's work metadata and the charge's,
  > and it closes a session started again under the alias while it looks
  > again. A hand's bead you must return to open yourself gets that same single
  > update, with the keys the command's help lists, never a bare `--assignee
  > ""`.

- [ ] **Step 4: The command's help.**
  In `commands/close/help.md`, under
  `## close hand`, replace the whole of item 3 (it begins "3. Release the
  hand's beads, once the session is closed or gone.") with:

  > 3. Release the hand's beads, once the session is closed or gone. When the
  >    session did not close, it prints `left: beads of <alias>, its session
  >    did not close` and releases nothing, since a live hand may still be
  >    working its bead. Otherwise, in the rig's scope and then the city's (a
  >    hand at `city` has the city's alone), it lists the beads assigned to the
  >    alias, open or in progress, and releases each in one write while the
  >    alias still holds it: `gc bd update <id> --status open --assignee ''
  >    --if-assignee <alias> --if-status <its status>`, which also removes the
  >    bead's routes (`gc.routed_to`, `gc.run_target`), the claim's work
  >    metadata (`gc.work_branch`, `gc.work_dir`, `gc.session_id`,
  >    `gc.session_name`, `gc.claimed_at`, `gc.continuation_group`,
  >    `gc.session_affinity`) and the charge's (`weforge.charge.hand`,
  >    `weforge.charge.at`), and exits 13, writing nothing, when the alias no
  >    longer holds it. It prints `released: bead <id>` for each bead released,
  >    and `left: bead <id> held by another` for one whose lease no longer
  >    held, which it changes no further. It runs under `--discard` too, since
  >    a discarded hand holds nothing either. Upstream's close leaves a bead
  >    assigned to a closed session's alias, and its orphan sweep keeps a bead
  >    in progress that a hand claimed, so after a deliberate close a bead
  >    would name a hand that no longer exists. Gas City routes an open,
  >    unassigned bead that keeps a work branch and the claiming session's id
  >    or name back to that session's agent, which for a hand's bead is the
  >    hand agent, to which nothing is ever routed; removing them in the
  >    release's own write leaves no moment at which the bead could be routed.
  >    The charge's metadata would have the wake's sweep report a hand closed
  >    on purpose as gone.

  Replace item 4 (it begins "4. Remove the worktree, then look again") with:

  > 4. Remove the worktree. Then, when the close closed a session, released a
  >    bead or removed the worktree, look again every 5 seconds for
  >    `WEFORGE_CLOSE_LOOK_AGAIN` seconds (default 150), because Gas City
  >    writes into a session's directory after the session closes and may
  >    start a session under the alias again. A directory that comes back
  >    holding nothing but litter is removed again; one holding anything else
  >    is left. A session open again under the alias is closed, printing
  >    `returned: session <alias> at <UTC>` and `closed: session <alias>`, and
  >    the alias's beads are released again as in step 3. Last, whatever the
  >    seconds, each bead the close released is read again: one that is open
  >    and unassigned and carries any key step 3 removes is cleared by `gc bd
  >    update <id> --if-assignee '' --if-status open` with the same removals
  >    and printed `unrouted: bead <id>`, and one that someone holds now is
  >    `left: bead <id> held by another`.

  In `## Output`, add `released: bead <id>`, `unrouted: bead <id>` and
  `returned: session <alias> at <UTC>` to the block, after the `closed:` line,
  the `closed:` line and the `returned:` line respectively, and say in the
  prose after it that `returned:` is for a directory or a session that came
  back.

- [ ] **Step 5: The README.**
  In the paragraph on the hand that contains
  "`close hand` ends the hand's work and releases every unclosed bead assigned
  to its alias.", make that sentence "`close hand` ends the hand's work and
  releases every unclosed bead assigned to its alias, open, unassigned and
  routed nowhere."

- [ ] **Step 6: The ledger.**
  In `docs/upstream/departures.md`, replace the row
  that begins "| The hand command's close releases every unclosed bead" with
  this one row, keeping the table's five entries:

  > | The hand command's close releases every unclosed bead assigned to the hand's alias, in one write that also removes the bead's routes, the claim's work metadata and the charge's metadata, and closes a session started again under the alias while it looks again. | the pack | Upstream's close releases work by a session's id and names, and not by its alias, and its orphan sweep keeps a bead in progress that a manual session claimed. Upstream's release keeps the claim's work metadata, and its sweep of detached orphans routes an open, unassigned bead that keeps a work branch and the claiming session's id or name to that session's agent, the hand agent for a hand's bead. | Upstream's close releasing work assigned to a manual session's alias, and its release removing the claim's work metadata with the assignment. |

- [ ] **Step 7: Run the tests and the checks.**
  Run: `cargo test --test fragment --test pack --test links`, then `nix flake
  check`.
  Expected: PASS.

- [ ] **Step 8: Commit.**

```bash
git add commands/close/help.md README.md template-fragments/weforge-method-mayor.template.md docs/upstream/departures.md tests/fragment.rs
git commit -m "Say that closing a hand returns its bead open, unassigned and routed nowhere"
```

Verify: `cargo test --test fragment --test pack --test links` and then `nix
flake check`.
