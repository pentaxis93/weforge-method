<!-- Review of the two design-desk specs derived 2026-12-19 from one brief (Gemini 4 Carbon as A, Gemini 4 Neon as B), run 2026-12-19 by Claude Opus 5.5; the run's transcript shows claude-opus-5-5 for every turn. The liaison took B, filed beside this review, as the base. Kept as the run returned it. -->

# Review: the two design-desk specs (Carbon as A, Neon as B), by Claude Opus 5.5

Reviewed 2026-12-19 against the live system. I read all of each of these files:

- the brief, `brief-2.md`;
- spec A, `spec-2-from-app.md` (Gemini 4 Carbon);
- spec B, `spec-3-neon-from-app.md` (Gemini 4 Neon, a plain-text export);
- the earlier review, `review-opus.md`, for contrast only.

I used the packet only where a spec cites it.

Live sources, read at these commits:

- **weforge-method `main` at `8c38f373bc0c37a7ccdef7815b3b4a16f0c298be`.**
  - Files: `src/wake.rs` (the hands' case, `waits_on_store`, `session_phase`, the boot report, the dated check, the owed turn, the room case), `src/wait.rs`, `src/pin.rs`, `agents/hand/agent.toml` and `prompt.template.md`, the charge-record and Mayor fragments, `skills/harnesses/`, `skills/handover/SKILL.md`, `skills/derivation/SKILL.md` (part 1), `orders/wake-sweep.toml`, `tests/liaison.rs`, and `docs/adr/` (0001, 0033, 0046, 0048, 0049).
  - Command help: `commands/{hand,policy,route,packet,close,wait}/help.md`.
  - The city's pin of the pack is `c7eb8788`. Of the files above, only `commands/policy/help.md` differs between the pin and `main`, and the parts I rely on read the same in both.
  - The branch `design-desk` holds `docs/superpowers/specs/2026-12-19-design-desk-design.md`.
- **weforge-commons `main` at `f494d4c72d8aeb4dc43ecd0c91c06f9f97bbb0ac`** (`CONTRIBUTING.md`, moment 2).
- **The city at `214347961f6a1e9685fa43094eff55a2e6da1c61`.**
  - Files: `city.toml`, `capacity.toml`, `AGENTS.md`, and the model policy's table as committed in `afa80fa` and withdrawn in `375480b`.
  - Capacity state: `.gc/weforge-capacity/routes.toml` and `routes.json`, and `gc weforge-method route show`.
  - Beads (`bd show`): the operator's standing decisions, this change's epic and its brainstorm bead with the comments up to 23:15Z, the model-policy epic, and the sweep's boot and hand-gone mails.
- **Tools:** gc `1.5.1+7497` help (`session wait|pin|wake|suspend`, `mail send`, `hook`) and bd `1.3.2` help (`update`, `gate`, `sync`).

Severity follows the derivation skill's scale.

## Verdict: base and graft list

**Take B as the base.** Only B meets requirement 4 against the sweep's real code. The watch reads a *live* idle hand as waiting under either spec. A hand with no session, though, is read as gone whatever its bead says. The controller started five times between 2026-12-13 and 2026-12-18, and the boot report of 2026-12-17 named four hands that held a bead and had no session. This change's own brainstorm hand was reported gone today. A wait of days crosses a restart, so A's "zero change to the watch" fails the requirement in the common case. A says so itself. B is also tighter, more honest about what it did not read, and puts nets under its failure paths (`--due`, the timeout, the trap). Both specs honor every decision the operator closed.

Graft from A into B:

1. **The restart recovery in the hand's prompt** (A §4.3, Step 3 amended). The prompt's step 3 says that when `gc hook --claim --json` returns nothing, the hand looks for a bead assigned to its alias that is in progress or blocked. It then states the wait it holds and idles without repeating work. B's restarted hand would otherwise say it waits for its charge (finding 5).
2. **The pinch route as the record words it:** Neon through the Antigravity CLI (A §3.3). B's pinch uses "the design-tier model" (finding 6). Run it in the background, which A does not (finding 7).
3. **Asking the app's model in one line, and only when neither the spec's `Status:` nor the operator's message names it** (A §5, intake). Requirement 6 needs that record, and B has no step to get it (finding 17).
4. **The two-commit approval stamp** (`<approved-sha>`, then `<final-sha>` carrying the approval line; A §7.3). B leaves who writes the approval line open ("updating Status: or asking the hand").
5. **Keeping the untouched export as `returned-spec-raw.txt`** for the reviewer to check the session's decision records against (A §5).
6. **The pinch trigger in the Mayor fragment's reader list** (A §9). B gives the Mayor the duty but does not list the text that tells it (finding 16).
7. **Dropping the Mayor's routine "brainstorm hand is ready" mail to the liaison** (A Proposed 2.3). It wakes the liaison for progress news (finding 19).

Leave A's wait *bead*, its `routes.toml` read, its hardcoded Gemini fallback model, its invented public-text constraint, and its brainstorm-close ceremony behind (findings 3, 11, 12, 13 and 14).

## The one change

**Bind the hand's model and the reviewer's to the city's model policy, and keep `[groups.review]` only as today's-shape fallback.** Both specs read today's table: `[groups.review]`, a route in `routes.toml`, and a harness started with `--model`. Both also choose the hand's tier themselves ("heavyweight, not Fable"). The model policy is P0, and its step 6.4, "the policy takes effect", is the next thing on its epic. The pack the city runs already carries it:

- `gc weforge-method hand` takes a brainstorm hand's kind from its bead's phase (`brainstorm` is `design`), and the committed table puts `design` at premium.
- Under `[policy]`, `route set` is refused and groups give way to kinds.
- The pack's Bash hook refuses a command that starts `claude` or `codex` directly and points to `policy run`, which refuses `--model` and `--effort`.

A plan written from either spec today would build a skill that becomes wrong the day 6.4 lands. Under the policy, the review step's table section disappears, the hand's launch evades the hook or is refused, and the "exempt from the Fable gate" premise goes, because the hand would itself be on Fable. The planning session cannot see any of this from the spec. Findings 1 and 2 give the wording. Neither spec reads the meters to route the reviewer, and that part is right.

## Findings

### 1. both · blocking: the reviewer is routed from today's table, which the city's model policy replaces

- **Where:**
  - A §6: "the hand reads the city's active review route (.gc/weforge-capacity/routes.toml or gc weforge-method route show [unverified]) alongside <city>/capacity.toml ([groups.review] …)", then "explicit --model and effort on the command line".
  - B §5.2: "Read [groups.review]'s current active route …", and B §5: "pass explicit model and effort flags on the CLI".
- **What is wrong:**
  - **The table changes shape.** In a table that holds `[policy]`, kinds replace groups, and `route set` is refused (`commands/route/help.md`, "In a table of kinds").
  - **Starting the reviewer is policed.** The pack's Bash hook "refuses commands that directly start `claude` or `codex`, and points to `policy run`". `policy run <kind> --provider <claude|codex> -- <args>` refuses `--model`, `--effort` and `-c model=…` (`commands/policy/help.md`, Run). A's `nohup sh -c '…'` slips past the hook only because the hook does not read inside another program's arguments. That evades the operator's 2026-12-13 decision ("capacity.toml is the one place … No override outside it").
  - **The policy's review provider is Gemini's.** In the committed table (`afa80fa`), `review` and `critique` are tied to `antigravity`. `critique`'s reason reads "Choose a reviewer of another family, including when Neon authored the work". So for every app-derived spec the policy's own route is the excluded family, and the fallback rule is the main path, not an edge case.
  - **The policy is close.** The model-policy epic is P0, its 6.4 ("the policy takes effect") is open, and the table was withdrawn on 2026-12-18 only "until the policy's table is right for hands".
- **Why it matters:** the review step is the spec's quality gate and requirement 2's core. A plan built on either text breaks at the review, or quietly sets models outside the table.
- **Change:** in §6 (A) or §5 (B), say:
  - The hand chooses only the reviewer's provider, by family. That provider is the route's (or the kind's tie), unless it is of the author's family, or of the hand's family after a revision beyond the findings.
  - Where the route's provider is excluded and more than one provider remains, the hand asks the Mayor by mail which one to use. B's step 5 is the right shape, since the Mayor holds the meters.
  - Model and effort come from the policy: `gc weforge-method policy run <kind> --provider <p> -- <read-only args>`. The plan settles the kind (`review` or `critique`) with model-policy's owner.
  - While `capacity.toml` is in today's shape, read the group's current model from `gc weforge-method route show` (finding 10), and pass model and effort as `skills/harnesses` says.
- **How sure:** high on every mechanism. Medium on when 6.4 lands.

### 2. both · should-fix: the hand's own model is chosen outside the table, and the Fable-gate exemption rests on that choice

- **Where:**
  - A Proposed 2: "Run the desk hand on the rig hand's standard heavyweight model rather than Fable, and exempt app-routed brainstorm openings from brainstorm_cost …", and Answered from silence #4.
  - B Proposed 3 and Answered from silence #3: "app-routed design hands do not check claude:Fable or reserve brainstorm_cost".
- **What is wrong:**
  - **The hand's kind comes from its phase.** In a table with `[policy]`, `gc weforge-method hand` takes the hand's kind from its bead's phase: "`brainstorm` is `design`" (`commands/hand/help.md`, "The hand's kind"). The committed table gives `design` the premium tier, and "A charge that says `Works: alone` takes the kind's provider from the table". `design` has no tie, so the city's own provider runs it: Claude at premium, which is Fable.
  - **The standing decisions point the same way.** The 2026-12-13 decision puts design on premium with no override outside the table. The liaison's correction of 20:50Z on this change's brainstorm bead already settled the hand's model as "whatever the Mayor routes for that hand's kind of work".
  - **This repeats a fault the first spec had.** The earlier review's finding 7 was a model choice whose reason rested on words the record does not hold.
- **Why it matters:** heavyweight may well be right for a hand that coordinates while Gemini does the design. But the spec cannot set it, and the gate exemption is wrong for as long as the hand runs on Fable.
- **Change:**
  - Say the hand runs at what the policy gives its kind.
  - Where the design wants heavyweight for the coordinating hand, it is the Mayor's one-tier move at the start (`gc weforge-method hand … --move down --reason …`) or a change to the table. Name it as the design's proposal for the operator's table, with the reason: the heavy work runs in the app, and the Anthropic allowance is kept for the Mayor and the liaison (2026-12-16).
  - The brainstorm gate then follows the model the hand actually runs on.
  - Until 6.4, rig hands run on the city's Opus default, as both say.
- **How sure:** high.

### 3. A · blocking: the wait bead keeps the watch quiet only while the session lives, and it adds a ready task to the queue

- **Where:**
  - §4.1: "Because the session remains live, it is not gone … with zero changes to weforge-wake".
  - §4.3: "weforge-wake sweep sees a blocked claimed bead with no live session, reports gone to the Mayor, and the Mayor restarts the live session".
- **What is wrong:**
  - **A live hand is fine; a hand with no session is not.** In `src/wake.rs`, `hands()` reads a live hand as quiet only if it works alone, is idle past the limit, and `!waits_on_store(bead, &open)`. `waits_on_store` is true for a blocked status or an open blocking edge, so A's dependency works while the session lives. But `(None, _) if claimed => Some(HandCase::Gone)` and `(Some(_), Some(Phase::Stopped)) if claimed` take no account of any wait.
  - **The boot report fails it too.** It lists "Hand … holds a bead and has no session." as a failed check.
  - **Restarts are frequent.** The controller started on 12-13, 12-14, 12-15, 12-17 and 12-18. On 12-17 four hands had no session after the start. 23 "a hand is gone" mails are on record, one of them this change's own brainstorm hand today.
  - **The wait bead is ready work.** It is an open, unassigned task in the city's scope. `bd ready` lists it, the Mayor's queue and briefing read it as work, and the wake's room case reads ready work too.
- **Why it matters:**
  - Requirement 4 says "never as a hand gone wrong". A's design makes "gone" plus a Mayor's restart the normal path of every long wait.
  - The wait bead is also new state of the kind the operator's principle asks to avoid. The sweep's own quiet mail already gives the cheaper form: "record that as a blocking dependency of its bead, or mark the bead blocked".
- **Change:** if A is the base, take B's §4 rule (adjusted by finding 4), and mark the phase bead itself blocked instead of creating a task bead.
- **How sure:** high (code read, and the mails on record).

### 4. B · should-fix: `weforge.wait` is a new key beside an existing `weforge.wait.*` record that already does most of this

- **Where:**
  - §4: "status = blocked plus weforge.wait = owner | review | liaison".
  - Unverified #1: "whether any weforge.wait metadata already exists".
- **What is wrong:**
  - **The record exists.** `src/wait.rs` owns the keys `weforge.wait.proposal`, `.repository`, `.since`, `.heads`, `.unanswered` and others: "This module names the keys and alone reads and writes them." `gc weforge-method wait` writes them so "the city knows the work waits for its owner and not that it has failed".
  - **The sweep already passes such a bead over.** In `hands()`: "A bead whose proposal waits for its owner is no hand's bead, and a hand that holds only such beads is passed over by every case", via `wait::Record::parse(bead).0.proposal.is_some()`. Because those beads never enter the hands list, the boot report's no-session list leaves them out as well.
  - **The proposed key is mostly unneeded.** A bare `weforge.wait` key beside that namespace is a second, conflicting meaning of "wait". For a live session, status `blocked` alone already reads as waiting, so the key matters only for a hand with no session.
- **Why it matters:** this is the less-machinery principle at small scale, and two wait vocabularies in one metadata namespace will be misread.
- **Change:**
  - Extend the wait record with one key for a hand's wait on its owner or on the liaison, read by `wait::Record` and honored at the same pass-over point.
  - Keep `--due` for the review.
  - Keep the boot report's separate informational line for an owner wait whose hand has no session, so the Mayor can restart it for Remote Control. Before building that, the plan tries `gc session pin` on the waiting hand (finding 20).
- **How sure:** high.

### 5. B · should-fix: a hand restarted while its bead is blocked finds no charge

- **Where:** §4, "the Mayor can start them again with --no-attach to restore their Remote Control presence". Nothing says what the restarted hand does.
- **What is wrong:**
  - **The restarted hand cannot claim.** The hand runs `gc hook --claim --json` first (prompt, step 1). The Mayor's fragment says "a hand's hook takes ready work only". A bead whose status is `blocked` is not ready.
  - **So it waits for a charge it already holds.** Its prompt's step 3 then has it "answer in one line that it is waiting for its charge". When the operator opens it with a returned spec, it has no record of which design it holds or where it stands.
- **Change:** graft A §4.3's amendment to the hand's prompt, step 3. With an empty claim, the hand checks the city's and rig's scopes for a bead assigned to its alias that is in progress or blocked. It reads that bead whole, states in one line which wait it holds, and idles without cutting the packet again.
- **How sure:** medium-high. That the claim skips a blocked bead is the fragment's word, and I could not read the claim's code.

### 6. B · should-fix: the pinch route leaves the record, and the restatement of that record drops the part it leaves

- **Where:**
  - Decided before #5: "made as a derivation-based design session on Gemini in the Gemini app …". Neon and the pinch clause are both missing.
  - §2.3: "On the pinch route, the hand follows skills/derivation/SKILL.md … using the design-tier model routed by capacity.toml / the Mayor".
- **What is wrong:**
  - The 2026-12-16 decision reads "on Gemini 4 Neon in the Gemini app … In a pinch … the same session runs on Babbie as a city hand on Neon through the Antigravity CLI".
  - The 23:15Z decision makes the pinch the release for a held design, and the 23:20Z decision concludes that "designs in the Gemini app run on Gemini 4 Neon".
  - B's pinch derives in the hand on the design tier, which is Fable on Claude under the policy (finding 2). The decision's own reason is to keep the Anthropic allowance for the Mayor and the liaison.
  - This is the first spec's fault again: the record restated in words that suit the design.
- **Change:** quote the 2026-12-16 decision whole in Decided #5. Say that the pinch derivation runs on Neon through the Antigravity CLI, started by the hand in the background (finding 7), and that its spec enters the same review and triage.
- **How sure:** high.

### 7. A · should-fix: the pinch derivation is a long run with no background and no bound

- **Where:** §3.3, "the hand invokes agy on gemini-4-neon-high with skills/derivation/SKILL.md whole … and proceeds directly to the background cross-family review".
- **What is wrong:**
  - The operator's decision 2 moved the review to the background because "reviews take longer than a foreground command allows". A whole derivation over live repositories is longer still.
  - agy's `--print-timeout` defaults to `0`, "waits until the turn completes" (`skills/harnesses/agy.md`).
- **Change:** run the pinch derivation under the same detached wrapper as the review: a bound, an exit mail, and the bead blocked with `--due`.
- **How sure:** high on the text. Medium that a derivation outlasts the harness's foreground limit, though it is far likelier than for a review.

### 8. both · should-fix (A), minor (B): the detached job carries the hand's session identity, so the hand's end kills it

- **Where:**
  - A §6.3: `nohup sh -c '…'` unsets `GC_SESSION_ID` and `GC_ALIAS` for the mail call alone, and Answered from silence #10 says it is "surviving mid-review hand restarts via durable mail beads".
  - B §5: "a detached background process (nohup / setsid or systemd-run --user …)".
- **What is wrong:**
  - **The job dies with the session.** `commands/close/help.md` says "Gas City's sweep of the process table ends a process started with a closed session's `GC_SESSION_ID` as that session's orphan". `close hand` therefore detaches its own child "without `GC_SESSION_ID`, `GC_SESSION_NAME`, `GC_ALIAS`, `GC_AGENT` and `GC_DIR`". If the hand's session ends mid-review, the review and its exit mail die together.
  - **A's survival claim is false.** `gc mail send --help` says "Unread mail alone does not request a wake". In A, the review's wait bead then stays open, and the restarted hand idles with its bead blocked and is never quiet. That is a silent wait, against requirement 5.
  - **B has a net.** Its `--due` mails the Mayor when the review does not return.
- **Change:** start the whole job without those five variables, as `close hand` does. In A, also put a due time on the review's wait.
- **How sure:** high on the mechanism. Medium on how often it bites.

### 9. B · should-fix: the exit-hook command was damaged by the Docs export

- **Where:**
  - §5: `gc --city "GC_ALIAS" --notify \ --from "review:$SLUG" -s "review finished: N)" -m "exit=OUT_PATH meta=$META_PATH"`.
  - Answered from silence #7: "an EXIT trap calling gc mail send "SLUG"".
- **What is wrong:** the export dropped the `$`-expansions and the words between them. The command has no `mail send`, no recipient and no city path. A planner copying it gets a command that fails.
- **Change:** restore it, for example `gc --city "$CITY" mail send "$HAND" --from "review:$SLUG" --notify -s "review $N finished for $SLUG (exit $rc)" -m "exit=$rc out=$OUT meta=$META"`. Check every other code span for the same loss during the intake pass. (B's own rule of restoring headings after export should cover code too.)
- **How sure:** high.

### 10. both · minor: an operator's question reaches them by alert, where the decision says it waits in the queue

- **Where:**
  - A §7.2: "liaison calls alert (line of one to three lines pointing the operator directly to <slug> · <rig> …)".
  - B §6: "the liaison puts it to the operator (in conversation or via alert)".
- **What is wrong:** the decision of 23:15Z reads "it is made ready in the queue with the hand's recommendation, and the operator takes it when they come". Requirement 3 reads "When they have no window, nothing they did not ask for waits on them". An alert is not a deadline, but it is a call the operator did not ask for.
- **Change:**
  - The liaison takes the pointer as an item in its store and brings it at the operator's next exchange, with the hand's recommendation.
  - An alert goes only where the operator has asked for one.
  - The pinch route stays the release where waiting work is held.
- **How sure:** medium.

### 11. both · minor: in today's shape, the group's route is `route show`, and the city's fragment disagrees with it now

- **Where:**
  - A §6: "routes.toml or gc weforge-method route show [unverified]".
  - B §5.2: "gc weforge-method route / <city>/.gc/weforge-capacity/routes.toml".
- **What is wrong:**
  - **`route show` exists, and it is the one to read.** It reads the saved routes. Today it gives review as `claude-opus-5-5@high`, with `gpt-6.2-sol@medium` "smoke test due".
  - **The fragment disagrees.** `routes.toml`, written 2026-12-19 10:15 after the last apply, gives every review role `codex`, `gpt-6.2-sol`, medium, and gives implement Sonnet. The route help says "A route added by hand to `routes.toml` alone survives a read but does not appear in the saved routes."
  - **The fallback is not proven today.** A's fallback to "the remaining standing model" (Sol) is the one pair that is not proven right now.
- **Change:** name `gc weforge-method route show` as the source while the table is in today's shape, and let the fallback check that the pair it picks is proven.
- **Outside both specs:** the divergence between the fragment and the saved routes is worth a line to the Mayor.
- **How sure:** high.

### 12. A · minor: an invented public-text rule, which the first review already caught

- **Where:** Constraints: "weforge-method files name no host, user path, personal device, store ID, private repository …".
- **What is wrong:**
  - The hand's own prompt names Babbie and `/var/mnt/scratch`, and so do the harness files.
  - ADRs 0002, 0019, 0024, 0031 and 0034 name Babbie.
  - The only enforcer is `tests/liaison.rs::the_prompt_names_no_tool_host_person_or_path`, which covers the liaison's prompt alone.
  - A's own skill steps name `/var/mnt/scratch/<slug>/`.
- **Change:** narrow it to what exists: the liaison's prompt test, no store IDs, nothing private, no personal detail.
- **How sure:** high.

### 13. A · minor: steps the city already covers, or that belong to the plan or the liaison

- **Where:**
  - §7.3: "runs gc --city <city> session close <alias> to close only the idle chat session (preventing weforge-wake from flagging an unassigned live session)".
  - §7.2: "optionally using a read-only Sonnet subagent … in the liaison's own background turn".
  - §5: "prints it as its last line … one-line scp fetch command".
- **What is wrong:**
  - The sweep already exempts this case: "A hand whose bead closed waits for its own close after the merge, and is no fault" (`src/wake.rs`).
  - The liaison's way of checking is its own prompt's to say.
- **Change:** drop all three.
- **How sure:** high.

### 14. A · minor: the Gemini review fallback names a model, and in the wrong form

- **Where:** §6.2, "select Google's heavyweight review model gemini-4-neon-high via agy".
- **What is wrong:**
  - The decision of 2026-12-11 and `skills/harnesses/agy.md` name Orchestrator (Neon), `gemini-pro-orchestrator-neon`, for Gemini reviews.
  - A skill that names a model also breaks A's own constraint against hardcoding.
  - Under the policy, `policy run` serves Claude and Codex, so the case does not arise. The two families the hand has to choose between are both reachable.
- **Change:** use B's rule: where no standing model is eligible, ask the Mayor.
- **How sure:** high.

### 15. both · minor: one reader of the changed flow is missing, the wake's room case

- **Where:** both reader lists (A §9, B §8).
- **What is wrong:** `src/wake.rs`'s `room_design` treats a change in its brainstorm stage as "a change waits for its brainstorm or its plan". While the design meter reads behind, it mails the Mayor "Opening its design phase is yours". With designs moved off Fable, the design meter will often read behind while a design waits days on the operator. The mail then tells the Mayor to open a phase that is already open and waiting.
- **Change:** list it. B, which already changes the wake, can pass over a brainstorm whose bead waits on its owner. A should at least name it for the plan.
- **How sure:** medium. The code is clear. That the pipeline reads a blocked brainstorm as its brainstorm stage is my reading, not a run.

### 16. B · minor: the Mayor is given the pinch, but its fragment is not

- **Where:** §2.3, "The pinch is triggered either by the Mayor's charge at opening or later by mail from the Mayor". §8's bullet for the Mayor fragment lists the gate, the charge and the `weforge.wait` handling, but not the pinch.
- **What is wrong:** the fragment has no word "pinch" today, so nothing tells the Mayor to watch for it.
- **Change:** add it: the Mayor releases a held design by the pinch route when waiting work is held behind it (23:15Z decision).
- **How sure:** high.

### 17. B · minor: no step obtains the app's model, and B's own Status lacks it

- **Where:**
  - Status: "exact app model name [unverified], to be filled from the app's session record".
  - §7's record has a `Designer model:` field.
- **What is wrong:**
  - Requirement 6 needs the model, and nothing in B says how the hand gets it when the export does not carry it.
  - B's own session ran on Gemini 4 Neon. The liaison recorded that at 23:20Z.
- **Change:** graft A's one-line ask, made only when neither `Status:` nor the operator's message names the model. Fill B's `Status:` with Gemini 4 Neon.
- **How sure:** high.

### 18. both · minor: what both mark unverified about Codex hands and the phone is on record

- **Where:**
  - A §2.5: "[unverified]".
  - B §2: "whether a Codex city hand supports Remote Control or Drive access is [unverified]".
- **What is wrong:** `commands/hand/help.md` already says "Claude opens Remote Control under `<slug> · <rig>` or `<slug> · city` … The phone handover uses Claude until access to the same city-launched Codex thread is verified." Today `city.toml` patches every city hand onto Codex. A change homed in a repository no rig holds therefore cannot be reached from the phone.
- **Change:**
  - State it as fact.
  - Name the remedy until the policy lands, such as A's staging in a rig or a Claude hand by the Mayor's choice. Under the policy, `Works: alone` takes the kind's provider and `Works: with a person` takes Claude.
  - Keep the Drive connector on a Codex hand unverified.
- **How sure:** high.

### 19. B · minor: the Mayor still mails the liaison that each design's hand is ready

- **Where:** §2, "once the start report arrives, mails liaison with --notify giving the hand's Remote Control name (already standard …)".
- **What is wrong:** the packet reaches the operator by Taildrop and the hand's name is fixed, so the mail only wakes the liaison. Requirement 1 keeps design out of the liaison's conversation.
- **Change:** take A's rule: mail the liaison at opening only for no room or a conflict.
- **How sure:** medium.

### 20. both · minor: upstream mechanisms the plan should weigh first

- **Where:** B §4 checks `gc session wait` first, as it should. A weighs nothing upstream.
- **What is wrong:** gc 1.5.1 has three mechanisms neither spec weighs.
  - **`gc session pin <alias>`**, "keep a session awake by setting its durable pin override". It may bring a waiting hand back after a controller start with no Mayor step.
  - **`gc session wait --on-beads … --note`**, which wakes a session when a bead closes.
  - **`bd gate create --type=timer --timeout …`**, an upstream form of B's review net.
  - **A caution on human gates.** bd's human gate is the native wait on a person, but it does not fit: `renudge-stale-human-gates` would re-mail at every interval through a wait of days.
- **Change:** name the first two among the plan's checks under the 2026-11-17 decision, ahead of the wake's informational line.
- **How sure:** low-medium. I read the help, not the behavior.

### The mechanisms each spec names, checked

**Held:**

- **A, about the hand and the Mayor.**
  - The charge record's three lines, and that `Works: alone` needs no parser change (`charge-record` fragment).
  - A brainstorm hand's charge is `Works: with a person` today (`skills/handover/SKILL.md` line 63).
  - The Mayor's mail that a brainstorm hand is ready, and that a hand's hook takes ready work only.
- **A, about the sweep and the city.**
  - The sweep every five minutes, with `WEFORGE_WAKE_QUIET = "15m"`.
  - A live hand whose bead waits on an open blocker is not quiet.
  - `GC_REAPER_STALE_ISSUE_AGE = "876000h"`.
  - The city-hand patch to `codex`/`gpt-6.2-sol`.
  - `close hand` refuses an unmerged tip, and `--discard` removes it.
  - `close sweep` removes a closed change's scratch.
  - `PROGRAM_PATHS` (`src/` and others) and `ROUTE_DIRS` (`agents/` and others).
- **A, about the records.**
  - ADR 0001 has an ADR name no model or version. This holds, contrary to what the first review said.
  - The next free ADR is 0050.
  - `tests/liaison.rs::the_prompt_names_no_tool_host_person_or_path`.
  - `[groups.review]` standing and effort.
  - The derivation skill's three routes (part 1, lines 69 to 77).
  - `bd sync` (CONTRIBUTING, step 7).
- **B, about the sweep.**
  - A blocked status reads as waiting for a live hand.
  - The dated check mails the Mayor for an open or blocked bead past `due_at`.
  - The owed turn for an idle Mayor or liaison with mail unread past two minutes (`GRACE = 120`).
  - The boot report lists a hand that holds a bead and has no session.
- **B, about the hand, gc and bd.**
  - `max_active_sessions = 0` in `agents/hand/agent.toml`.
  - `gc mail send --notify` "can request a wake for a non-running recipient".
  - `gc session wait` exists.
  - `bd update --unset-metadata` and `--due ""`.
- **B, about the records and the packet.**
  - `docs/upstream/departures.md`.
  - ADR 0046's "stopgap transport the mirror will replace".
  - packet exit `3` for a rule's refusal.
  - `pin --check` printing `level:`.

**False:**

- A: "zero changes to weforge-wake" meets requirement 4 (finding 3).
- A: `routes.toml` is the active route (finding 11).
- A: the durable mail keeps a review alive across a restart (finding 8).
- A: `session close` is needed to avoid an "unassigned" flag (finding 13).
- A: `gemini-4-neon-high` is the Gemini review model (finding 14).
- A: no host name or path in weforge-method files (finding 12).
- A: the stale Fable comment is at `city.toml` line 219. It is at lines 233 to 236.
- B: the pinch route runs on "the design-tier model" (finding 6, against the record).
- B: the exit-hook command as exported (finding 9).
- Both: heavyweight for the hand, set by the spec (finding 2).

**Marked unverified but answerable from the live sources:**

- The Codex hand's phone reach (finding 18).
- Whether `weforge.wait` metadata exists (finding 4).
- `route show` exists.
- The earlier spec on the branch is `docs/superpowers/specs/2026-12-19-design-desk-design.md`.
- `packets.toml` is not yet in the city, and `gc weforge-method packet` is not in the pinned pack. Both specs rightly fall back to a hand cut.

## What is strong in each, and should stay

**A:**

- It is exact on the hand's charge mechanics and the Mayor's start sequence.
- It saw that a restarted hand's claim comes back empty, and amended step 3 for it.
- The two-commit approval stamp avoids a commit that has to name its own hash.
- The private-home rule keeps design packets public-only and runs a private-source design in the city.
- It keeps the raw export for the reviewer.
- It asks for the app's model only when it is missing, which is Option D in spirit.
- It drops the liaison's routine opening mail.
- Its reader list includes the stale Fable comment in `city.toml`.
- It builds no program and no store.

**B:**

- It worked the watch through every state: live, gone, city start, and the review lost to a restart. The one rule it adds has a departure-ledger entry and keeps the existing gone detection ("a blocked bead with no weforge.wait … still emits gone").
- The review runs in the background with a bound, an exit trap, a distinct sender, and a `--due` net.
- It flags the `--notify` wake of a hand honestly, with a fallback only if the plan proves it needed.
- It sends the reviewer choice to the Mayor when no standing model is eligible. That keeps the meters the Mayor's and puts no model name in the pack.
- The charge is short and points to the epic's brief.
- Its tests are for state transitions, not prose.
- Its parts run in order, and CONTRIBUTING changes only after the live smoke test.
- It is more honest about what it did not read, and it is shorter.

**Both:**

- Both honor every decision the operator closed: a hand per design, change designs only, Option D, less machinery, and the decision of 23:15Z (no deadline, no pass on silence, the pinch as the release).
- Both run the review in the background, and neither reads the meters.
- Neither repeats the first spec's over-building: no program, no state machine, no store, no root helper, no inbox.

## What I could not judge

- **What `gc hook --claim` does with an in-progress or blocked bead already assigned to the alias.** No Gas City source is on the host. The Mayor's fragment says "ready work only".
- **Whether `--notify`'s managed wake starts a hand session**, given `max_active_sessions = 0` and an explicit session.
- **Whether `gc session pin` brings a hand back after a controller start.**
- **Whether Mayor-started Claude hands carry the account's Drive connector.**
- **Taildrop on Babbie:** the phone's target name, and how the phone presents an arriving file. No target is configured in any repository I read.
- **The model policy's final shape:** what kind a spec review takes (`review` or `critique`) and what tier `design` keeps. The table is under correction, and 6.4 has not run.
- **Whose edit left `routes.toml` out of step with the saved routes**, and which one the controller has loaded.
- **The two app sessions' own text.** I took both specs' records of the operator's four corrections in Turn 2 as given. The two agree with each other.
