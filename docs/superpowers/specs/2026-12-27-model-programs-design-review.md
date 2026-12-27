<!-- Three readings by Gemini 4 Neon (High), an independent model of another family than the design's author, run 2026-12-27 through the Antigravity CLI (agy 1.5.20). The run's own transcript shows gemini-4-neon-high for all 57 steps. Kept as returned, except that links to files on the host are reduced to their text and one store ID is withheld. Line numbers in the second reading are those of the design at 2efbdb39, and in the third those of its revision, before the last answers. -->

# Review: the model programs' design

The first reading was made from the need alone, before the design was shown. The
second read the design at `2efbdb39` against Gas City 1.5.1's source.

## First reading: the form built from nothing

##### 1. The Form

One Rust binary (`dispatch`: ~860 lines source, ~520 lines tests), no daemon, no database, plus ~50 lines of TOML.

**Assumed of Gas City and the harnesses**
- **Gas City** handles session supervision, config hot-reload, beads (storing a bead's writer maker and optional override), and CLI/HTTP session creation.
- **Each harness** (Claude Code, Codex, Antigravity CLI) provides a strict model-pinning flag/env without silent fallback, a print mode, and a command or local endpoint reporting remaining allowance, reset time, and whether paid overage is enabled.
- **OS cron/systemd** runs `dispatch probe` every 15 minutes.

**Parts**
1. **Table & overrides (`models.toml` ~50 lines; `config.rs` ~170 src / ~130 tests)**
   Owner-edited table: accounts (maker, harness, Claude's standing-session reserve and final-night cutoff, `allow_paid = false`), model specs, and the 9 work kinds mapped to `(model, account)`—one changed line per new model. A separate `overrides.toml` holds dated or bead-scoped overrides with a `reason`. Invalid edits fail validation and never touch Gas City's live config.
2. **Harness adapters (`harness.rs` ~240 src / ~110 tests)**
   One `Harness` trait (`probe`, `models`, `exec_args`, `maker`) with all three implementations in one file. A fourth harness is one implementation and one match arm.
3. **Meter & alerts (`meter.rs` ~180 src / ~110 tests)**
   `probe` queries each harness, appends to a capped ~8-hour JSONL log, and fires one-shot alerts (deduped by `(account, reset_at)` or `model_id` in a tiny state file) when an account empties or a model appears. `status` prints the Mayor's glance view: left, reset time, paid flag, reading age (or explicit `STALE`/`MISSING` with reason), and last-few-hours deltas.
4. **Gate & sync (`gate.rs`, `main.rs` ~270 src / ~170 tests)**
   `sync` atomically writes valid `models.toml` settings into Gas City's TOML, leaving standing sessions untouched on any bad edit or failed probe. `run <kind> [--bead ID] [--writer MAKER] [--print] -- ...` wraps both Gas City launches and shell print-mode reviews. Before `exec`ing with strict model flags, it blocks unapproved paid runs, disallowed `(kind, model)` pairs, same-maker reviews, and non-standing Claude runs below reserve outside the final night.

##### 2. Left Out (Though Asked)

- **Hard model enforcement on harness-internal subagents.** We pass each harness's inheritance flags/env, skipping a local HTTP proxy or per-harness config compiler. *Lost:* internal subagents with hardcoded defaults—or direct shell calls to raw harness binaries—can drift from the table.
- **Cross-maker "one tier up or down" math.** Overrides require a `reason`, expiry, and per-kind allowlist, without a cross-vendor tier ladder (which slides toward the rejected capability proofs). *Lost:* no automatic rejection if the Mayor moves two tiers.
- **Scraping for new models where no catalog command exists.** Only harnesses with a clean model-list command alert on new models. *Lost:* manual notice for opaque harnesses.

##### 3. Where It Goes Wrong or Grows Too Big

1. **Fail-open availability vs. fail-closed spending.** Starting sessions despite a missing reading collides with refusing unapproved paid runs and protecting Claude's reserve. Either you rely on account-level paid lockouts and let stale readings pass (risking spend if toggled externally), or degraded-mode rules snowball into a fragile state machine.
2. **Quota probing and silent aliasing.** Flat-rate subscriptions rarely expose stable quota APIs or strict "fail rather than alias" flags. `harness.rs` can quietly rot from 240 lines into 1,500 lines of TUI scrapers, undocumented endpoints, and version shims.
3. **Gatekeeper bypass pulling you toward a proxy.** Agents have shell access and can invoke `claude` or `codex` directly. One wrong-model regression tempts someone to shadow `PATH`, run a local MITM proxy, or duplicate Gas City's session layer—turning a one-sitting tool into permanent infrastructure later agents copy.


## Second reading: the design

### First, the size

**Overall:** The architecture is **about right**—and sharper than my blind form. Turning `models.toml` into Gas City's own provider inheritance (`[providers.<tier>-<harness>]` → `[providers.<kind>]` → `[patches]`) eliminates an entire config compiler and launch wrapper. At ~640 lines of Rust + 330 of tests + ~155 of TOML/settings, a newcomer can read it in one sitting.

**Where my form was larger—and yours is right:**
- My form put a custom `models.toml` parser, a Gas City TOML renderer (`sync`), and a launch wrapper (`run`) in front of every session start (~250 extra lines). Using Gas City's native provider chains and `[patches]` removes all of that, eliminates a second source of truth, and keeps nothing between Gas City and a normal session start.
- My form used an OS cron/systemd timer; using a Gas City order keeps scheduling inside the city.
- My form left out subagent pinning altogether as too costly. Using 60 lines of declarative harness settings instead of a proxy is the right trade—at least on Claude Code, where the settings actually exist.

**Where my form was smaller, and what should shrink or go:**
- **The Gazette (`weforge-models room`, spec L229–L241):** Not in the stated need. Without it, the Gazette keeps its compiled bindings until it actually needs dynamic room checks. Keep it only if it is truly ~15 lines over the same readings struct; otherwise cut it from this page (a builder with only this spec has no idea what the Gazette or "the desk and the readers' editor" are).
- **Non-spec sections bloating a builder/Mayor page (L243–L278):** "Questions for the operator", "What is left of declared-wiring", and historical references ([a store ID], `harness-adapter` part 11, `one-watcher`, `capacity.toml`, dated incidents) belong in a decision note or PR body, not in the design a clean-room builder works from.
- **New-model listing across every harness (L212, L222–L223):** Loss without it is bounded by release notes/changelogs. Keep it only for harnesses with a clean model-list command (e.g. `agy models`) and let others return `None`, rather than inviting scraping into `harness/`.
- **Realistic line count:** `harness/` (200 lines for 3 harnesses × 5 methods) and `for_now.rs` (100 lines for overrides, expiry, hold, candidate check, and preserving human suspensions) are ~150–250 lines under-estimated. Expect ~800–900 lines of Rust; still one sitting, no architectural cut needed.

---

### Then, what is wrong

Ordered most serious first.

#### 1. False claim + silent failure: redefining `[providers.<kind>]` in `models-for-now.toml` silently drops `base` and fails strict reload
- **Finding:** The spec says `models-for-now.toml` *"moves the kind's provider"* (L135–L137) without naming the TOML syntax. In Gas City 1.5.1, `deepMergeProvider` (compose.go L1328–L1458) does **not** merge `base` (or `option_defaults`) when a second included file writes `[providers.<name>]`, and any redefined provider field emits a collision warning that fails strict-mode reload (controller.go L988–L996). Only `[[patches.providers]]` overrides `Base` cleanly (patch.go L880–L882).
- **Concrete case:** A builder copies `[providers.plan]` from L54–L55 into `models-for-now.toml`. Gas City loads it without error, and `plan` never moves.
- **Smallest mend:** State explicitly that `models-for-now.toml` writes `[[patches.providers]]` (for kinds) and `[[patches.agent]]` (for rig roles and hold suspensions), never `[providers.<name>]`. Also note that candidate validation cannot just run `gc config show --validate -f candidate.toml`, because `-f` appends *after* the existing `models-for-now.toml` (compose.go L403–L413); validate against a temp `city.toml` pointing at the candidate in place of `models-for-now.toml`.

#### 2. False claim about Gas City: `gc lint .` does not validate `models.toml` or `city.toml`
- **Finding:** L79–L82 rely on `gc lint .` to stop a broken `models.toml` before merge. In Gas City 1.5.1, `gc lint .` only searches for `pack.toml` files and runs `config.LoadPackForLint` (cmd_lint.go L57–L64, L126–L142, L178–L202). With no `pack.toml`, it fails with `"no pack.toml files found"` (L140); with a `pack.toml`, `lintFragmentSearchDirs` loads `city.toml` only best-effort and **silently discards load errors** (L235–L243).
- **Concrete case:** A malformed `models.toml` passes `gc lint .`, merges, and breaks every `gc` CLI command in the city.
- **Smallest mend:** Replace `gc lint .` with `gc config show --validate` (cmd_config.go L61–L162) for city/table merges.

#### 3. Invariant broken: "No paid run without the operator's yes" fails on four paths beyond the admitted 10-minute / already-running gap
- **Finding & concrete cases:**
  1. **Asleep manual sessions (hands) and `gc session new` bypass the hold:** `compute_awake_set.go` marks every open, non-drained `ManualSession` as `desired = "manual"` **without checking `agent.Suspended`** (compute_awake_set.go L306–L314; contrast L184, L209, L250, L290, L333), and `gc session new` does not check `agent.Suspended` (cmd_session.go L164–L250). An asleep hand waking on a held account runs anyway.
  2. **Failed readings disable the hold:** L149 says *"A failed reading holds nothing."* If paid credits are on and the meter fails at 2% left, the account spends paid credits indefinitely.
  3. **Standing sessions at 0%:** The Mayor and liaison are *"never suspended"* (L164), and Claude's floor drops to 0% in the last 12 hours (L166). With paid credits enabled on Claude, they themselves make paid runs.
  4. **`for-now` onto a held account:** L161 blocks `hand` and `run` on a held account, not `for-now`; moving a kind onto a held account leaves its agents unsuspended until the next 10-minute order tick.
- **Smallest mend:** Make `for-now` refuse a held account (and recompute hold suspensions whenever writing `models-for-now.toml`). For cases 1–3, **name them honestly as left open** under "What stays open" (closing them costs more than the gap): the real hard wall against unapproved spend is keeping paid credits switched off at the provider; the hold is a backstop, not a payment firewall.

#### 4. Invariant broken + false API assumption: "A session runs on the model it says, or does not start" and "one tier up or down"
- **Finding & concrete cases:**
  1. **Reading the table via `gc config show` lets `--tier` stack to two tiers:** `gc config show` outputs the post-patch config (cmd_config.go L185, after `ApplyPatches` at compose.go L659). After `for-now plan --tier up`, `gc config show` shows the already-raised tier; a second `for-now plan --tier up`, `hand --tier up`, or `models run plan --tier up` moves a **second** tier away from `models.toml`, breaking L127–L128.
  2. **Gas City silently starts sessions with unhonored `options`:** On launch/restart, if `ResolveExplicitOptions` rejects a session's `template_overrides` (e.g. an unsupported `effort` or closed option), `applyTemplateOverridesToConfigInfo` **logs a warning and still starts the session without those flags** (session_reconciler.go L6278–L6282). Similarly, `agy < 1.1.10` silently ignores `--model`/`--effort` (harness-recipes.md L293).
  3. **`hand --on <other-harness>` cannot work via session `options` alone:** L130–L132 says `hand` creates the session *"with the model as an option of that session."* `SessionCreateBody` (openapi.txt L7548–L7592) only overrides `OptionsSchema` keys on the chosen `name`; it cannot switch harnesses. (The spec hints at *"the hand's template"* at L213 without connecting the two.)
  4. **Print-mode verification happens *after* execution (L197–L199):** It rejects a misrouted review after the run finishes rather than refusing the start.
- **Smallest mend:** (1) Compute `--tier up/down` relative to `models.toml` (not post-`for-now` `gc config show`), e.g. by reading the base config without `models-for-now.toml` or recording `from` in `models-for-now.toml`. (2) Explain explicitly in "One hand" that `--on <harness>` selects that harness's hand template *and* passes `options = { model, effort }` validated against that provider's schema. (3) State plainly that print runs verify *after* execution (and fail closed if the record is missing/unparseable).

#### 5. Invariant broken: "Another maker reviews" fails for moved hands and non-`implement` writers
- **Finding:** L151 checks only that `implement` and `review` have different makers per rig, and honors `run --not-by <maker>` when passed.
- **Concrete case:** `implement` is Codex and `review` is Claude. The Mayor launches `hand myrig feat --on claude --reason "..."` (or uses the proposed `judgement` kind on Claude). The change is written by Claude and reviewed by the `review` role (Claude) or by `models run review` without `--not-by claude`. Neither `check` nor `for-now` catches it.
- **Smallest mend:** Record the hand's maker on the charge bead (alongside the choice at L133), require `--not-by <maker>` on `models run review` (or default it from the bead), and refuse when no other-maker account has room. Note honestly that `check` guards only the table default, not ad-hoc writes from non-`implement` kinds.

#### 6. Invariant broken: "Claude has something left for the liaison and the Mayor" ignores Claude's 5-hour window
- **Finding:** L165–L166 places the 5% hold floor only on *"5% of the week"*, even though Claude also has a 5-hour window (L91).
- **Concrete case:** Claude has 62% of the week left, so the weekly floor never fires; workers burn the 5-hour window to 0% (amplified by the 10-minute poll gap), starving the Mayor and liaison for hours.
- **Smallest mend:** Apply a reserve floor to *every* window on Claude's account (e.g. 5% weekly, lifted in the last 12 h; ~10% on the 5-hour window, lifted in its last ~30 min).

#### 7. Invariant contradicted by the spec itself: "Sessions start and stay up whatever is wrong with a table or a reading"
- **Finding:** L149 promises sessions **start** and stay up on a bad table, while L79–L80 and L141–L142 admit that a bad `models.toml` or missing `models-for-now.toml` breaks every `gc` command (including `gc session new` at cmd_session.go L179, `hand`, `gc config show`, and controller restarts at compose.go L427–L435).
- **Concrete case:** A syntax error in `models.toml` or a missing `models-for-now.toml` leaves live sessions up while the controller runs, but blocks starting any new session via CLI and blinds `weforge-models` if it depends on `gc config show`.
- **Smallest mend:** Narrow the table claim to *"Running sessions stay up on a bad reload; a failed reading never stops or blocks starts"* (accepting the CLI-load gap as the price of keeping the table inside Gas City), and make the read-only look (`gc weforge-method models`) still print account readings even if `gc config show` fails.

#### 8. Change-over hazards that can restart or misroute running sessions
- **Hazard A — Step 3 can restart the Mayor, liaison, and detached hands (L292–L294):**
  - *Concrete case:* Gas City's config-drift detector compares `runtime.CoreFingerprint(agentCfg)` (session_reconciler.go L3320–L3322, session_hash.go L14–L18), which hashes `Command`, `Env`, `PromptSuffix`, `SessionSetup`, `FingerprintExtra`, etc. (template_resolve.go L904–L950, build_desired_state.go L4050). Keeping *"today's start command"* alone does not prevent drift if env/args/resume changed, restarting the Mayor/liaison once idle (session_reconciler.go L3401–L3446). Worse, a **detached hand** (not `attached` at L3375) with no currently open assigned work bead (L3489) **is drained/restarted** at L3503–L3540, contradicting *"A hand keeps its session."*
  - *Smallest mend:* Verify full `CoreFingerprint` parity in Step 2, or run `gc reload --soft` (soft_reload.go L53–L90) at Step 3 to accept drift in place without draining live sessions.
- **Hazard B — `hand` command and harness deny rules are missing from Steps 1–5 (L285–L304):**
  - *Concrete case:* If `hand` switches to `weforge-models` before Step 3, it fails because `models.toml` isn't included in `city.toml` yet; if it switches after Step 3, hands launched in between run old launch logic against a removed fragment and misroute/fail. Rolling back Step 3 by "one line" after `hand` switches breaks `hand` again. Similarly, shipping deny rules (L202–L203) before prompts switch to `models run` breaks reviews.
  - *Smallest mend:* Sequence them explicitly: ship `hand` with a fallback (or switch `hand` only once Step 3 is live, keeping the rollback aware of it), and ship deny rules only after review prompts call `models run`.
- **Hazard C — New order running in Steps 1–2 before `models.toml` is included (L286–L287, L303–L304):**
  - *Concrete case:* Until Step 3, `gc config show` does not contain `models.toml`, so the new order cannot see kinds/models—and any hold entry written to `models-for-now.toml` before Step 3 would activate unexpectedly on the Step 3 `include` flip.
  - *Smallest mend:* Run only the read-only look in Steps 1–2 (no writes to `models-for-now.toml` until Step 3) and assert `models-for-now.toml` is empty right before Step 3.

#### 9. Dropped from the need without saying so
- **Per-kind bounds ("A run outside what its kind of work takes is refused at the start"):** Not listed under "What is left out", yet the design defines no per-kind floor/ceiling—any kind can be stepped down with `--tier down`. *Smallest mend:* Either add a one-line floor per kind (or accept ±1 from `models.toml` as the bound and say so explicitly under "What is left out").
- **Single non-hand work item ("One piece of work... can be given another model or account"):** Only a *hand* or a whole *rig* (`--rig`) can be moved (L120–L125). *Smallest mend:* State explicitly under "What is left out" that non-hand per-bead overrides are omitted because rig-scoped `for-now` covers builds.
- **Unverified harness mechanisms for Codex and Antigravity:** L185–L186 cites an unnamed Codex setting and L202–L203 claims *"Deny rules in each harness's settings refuse a print run started any other way."* Neither the Codex setting key nor any Antigravity shell-deny mechanism is named. *Smallest mend:* Name the exact setting keys/files per harness, or name any harness lacking shell-deny rules as an accepted gap.

#### 10. Sentences a builder could take two ways
- **"The 5% is the Mayor's to set" (L166–L167) vs. "A configured margin [is left out]" (L313):** A builder cannot tell whether 5% is hardcoded, a CLI command, a key in `models-for-now.toml`, or in `models.toml` (which is "the operator's"). *Mend:* Pick one (e.g. hardcoded 5% default overridden by one optional command/file field) and remove the contradiction at L313.
- **Tier ordering (L65, L127, L181):** The spec mentions `heavyweight`, `premium`, and "the research tier", but never states the ordered tier list or whether it is fixed in Rust or declared in config. *Mend:* Write the exact ordered tier names in one line.
- **"`--not-by` ... takes the kind's own account when that has another maker and room, and otherwise the account in the same tier with the most left" (L201–L202):** Ambiguous when an account has two windows (week vs. 5-hour), when a reading is missing, or when no other-maker account has room. *Mend:* Define "room" as minimum remaining across all live windows > 0% (and above Claude's floor), state what happens on missing readings, and explicitly refuse when no other-maker account has room.
- **`models run` with `--on`/`--tier` and `--reason` (L128 vs. L196):** L128 says `--reason` is required, L196 omits `[--reason]` from `models run`. *Mend:* Clarify whether `run --on/--tier` takes `--reason` (and where, if anywhere, it is recorded).

APPROVE WITH CHANGES


## The author's answers

Settled on 2026-12-27 before the present programs were opened. Each claim about
Gas City was checked in its source, and where the table says "tried", in a
throwaway city. Opening them then changed the table's form, which the next
section says.

| Finding | Answer |
| --- | --- |
| Size: the Gazette's `room` | Taken, and further than asked: the command goes. `models --json` already says which accounts have room, and it now works without a city. |
| Size: what is not for the builder | Taken. The answers to the Mayor stand apart, after the design. |
| Size: new models only from a clean list | Taken. A harness without such a command gives no list, and the design names which. |
| Size: 150 to 250 lines too few | Taken as the honest figure for the harness files and `for_now.rs`. |
| 1. `[providers.x]` in the second file loses its base | Taken. The file holds patches alone. Its other half is declined: `-f` puts the candidate after the old file, but a patch given twice is accepted and the later one wins (tried), so every new entry is tested; an entry taken out cannot be a bad one. |
| 2. `gc lint .` does not read the table | Taken. `gc config show --validate` does (tried). |
| 3. Paid runs on four paths | A move onto a held account is refused, and each write of the file works out the holds again. A failed reading changes no hold: one that stands goes on until its account renews. Left open and named: a hand that wakes, a session made by hand, the standing sessions. The author found a fifth: suspending the hands' own template would end a hand that waits, so the hold covers the pool's roles alone. |
| 4.1 Two moves add up to two tiers | Taken, by a simpler way: the program reads `models.toml` itself, so every move is counted from the table. |
| 4.2 A session starts without an option it cannot honour | Half taken. Gas City refuses such an option when the session is made (`handler_session_create.go:109`). What is left is a restart after Gas City's own list has changed, and it is named as open. |
| 4.3 `--on` cannot change a session's harness | Taken. It picks that harness's hand template. |
| 4.4 A print run is proved after it has run | Taken, and it fails where the record is missing. |
| 5. Two makers, for a moved hand | `run review` refuses to start without `--not-by`. Writing the maker on the bead is declined: the session that asks for the review knows whose work it is. |
| 6. The five-hour window | Taken: the 5% holds for each window of that account. |
| 7. "Whatever is wrong with a table" | Taken. The claim is narrowed, and the look needs neither the table nor Gas City to print the accounts. |
| 8. The change-over | Taken in substance. `gc reload --soft` is no mend here, since Gas City's own file watch reloads within a second and may come first. The steps are ordered again so that nothing that must stay up changes. |
| 9. Dropped without a word | Taken: the bound of a kind is one tier from the table, a single piece that is no hand is moved by its rig, and each harness's settings are named by key. |
| 10. Four sentences read two ways | Taken. |

## What changed after the present programs were read

The design at `2efbdb39` had each model and each kind as a provider of Gas City.
The present programs' help says that Gas City makes an agent of every provider
in every scope. Tried with the city's own roles, that gave 365 agents for 213.
The table is now a file of our own, rendered into one line for each role, which
is nearer to the form in the first reading. It changes these answers:

| Finding | Now |
| --- | --- |
| 1. The second file | There is one rendered file. Its candidate is loaded in a shadow of the city before it replaces the old, as the finding asked. |
| 2. The merge check | `refresh --check` reads the table and loads the result. |
| 7. A table that does not parse | It is refused, and Gas City keeps the last good lines, so the claim holds again in full. |
| 8. The change-over | The file lies where Gas City does not watch, so the soft reload is the only one, and it is used as the finding asked. |
| 5. Two makers | Added: no move during a build may give the review to the maker that has been implementing. |

## Third reading: the revised design

### Where the new form fails (Q2, most serious first)

1. **Pack move with `--next` breaks newly added roles and aborted moves (spec L114–L116).**
   - *Case:* On an aborted move, removed roles stay unrouted (and unheld) until the next refresh. Worse, if the new pack **adds** a role, `--next` cannot write it pre-move without breaking the running city (`ErrPatchTargetNotFound`, patch.go:490); when `pin` moves the checkout, Gas City's watcher reloads first, starting the new role on `[start]` (wrong maker or held account)—why lead.rs:121–166 had `transition`/`settle`/`back`.
   - *Mend:* Run `refresh` immediately after move and on abort; either name the brief new-role window open, or keep `lead`'s union/settle/back.

2. **The hold on `rig = "*"` breaks rig-scoped `for-now` and misses implicit/unlisted pool agents (spec L95, L203–L206).**
   - *Case:* If `plan` is on Codex except `for-now --rig r1 --on claude` and Codex runs out, `suspended = true` on `rig = "*"` suspends `r1` on Claude too because `r1`'s override has `Suspended == nil` (patch.go:49). Also, implicit provider pool agents (`<rig>/claude`, `<rig>/codex`, compose.go:710) and unlisted `[start]` agents have no kind line and are never held.
   - *Mend:* Emit per-rig lines (never `rig = "*"` with `suspended = true`) whenever a role has a rig override on another account, and suspend all non-exempt pool agents whose effective account is held.

3. **Change-over rollback, Step 4→5 gap, and Step 3 hard reload (spec L377–L401).**
   - *Case A:* Step 3 points `city.toml` at `.gc/weforge-models/in-force.toml`, but rollback (L398–L400) copies the old file there without restoring `city.toml`'s `include`; subsequent `weforge-policy apply`/`pin` writes to the old path or fails in shadow.rs:108–114.
   - *Case B:* Step 4 writes the new header (disabling `weforge-policy admit`) while Step 5's deny rules wait for the next pack version, leaving `Agent(model:*)`, `Agent(Explore)`, and bare print runs unguarded.
   - *Case C:* Moving the include path changes `config.Revision` (revision.go:46), firing a watch hard reload that drains sessions if any prior drift sat unloaded.
   - *Mend:* Rollback restores `city.toml`'s `include`; ship `Agent(...)` deny rules in Step 1; confirm zero pending drift before Step 3.

4. **The shadow is circular, path-fragile, and unlocked (spec L101–L106).**
   - *Case:* Step 2 loads the candidate before rendering it; a `/tmp` shadow breaks `../` relative paths (shadow.rs:31–45); and without a lock, concurrent order + `for-now`/`pin` refreshes race on `in-force.toml`.
   - *Mend:* Lock `.gc/weforge-models/refresh.lock`, place a unique temp shadow beside the canonical city dir, list agents with a bare provider-only file, then validate the rendered candidate.

5. **Soft reload gaps (soft_reload.go:124–127, city_runtime.go:1195–1201, L1424).**
   - *Case:* Waiting 10 minutes after an unanswered reload (L108) splits CLI starts (new file) from the controller (old config), and any watched edit triggers a **hard** reload (`manualReload == nil`) draining drifted sessions. Separately, soft reload skips open sessions absent from `desired` (soft_reload.go:124–127), so asleep `on_demand` named sessions still hit drift reset (session_reconciler.go:3627–3666).
   - *Mend:* Retry `gc reload --soft` on busy/timeout (program.rs:702–735); leave the brief watch race and asleep-named reset open and soften L107.

---

### Answers to the ten findings not true of the revised text (Q1)

- **Finding 8 (soft reload is the only load):** Fails on #3C and #5 above.
- **Finding 9 (settings named by key):** L251–L258 still omit `agents.default_subagent_reasoning_effort` (mod.rs:97), `CLAUDE_CODE_DISABLE_FAST_MODE`, `CLAUDE_CODE_DISABLE_ADVISOR_TOOL` (fragment.rs:444–449), and `features.fast_mode=false` (mod.rs:102). *Mend:* Name them.
- **Finding 10 (`models run --reason`):** L170–L171 requires `--reason` on `models run` without saying where it goes. *Mend:* State whether `run` logs it or omits `--reason`.
- *(All other answers match the revised text.)*

---

### Wrong or missing under "Taken" / "Left behind" (Q3)

- **Wrong under "Taken":** *"Codex says itself whether a run would be paid"* (L142, L284, L319). readers.rs:412 only checks `ordinaryUsageAllowed != false`, not whether paid credits are enabled (`WOULD BE PAID` vs `stops`). *Mend:* Verify Codex's credit switch in Part 1 alongside Claude and Gemini.
- **Left behind unnamed:**
  - `ANTHROPIC_DEFAULT_{OPUS,SONNET,HAIKU}_MODEL` (fragment.rs:435–442). *Mend:* Keep those three env lines in `in_force.rs`.
  - `floor_gaps` / `mismatches` checks (fragment.rs:53–212): if `city.toml` declares `[providers.claude]`, `deepMergeProvider` silently drops `in-force.toml`'s `option_defaults` (compose.go:1328–1458). *Mend:* Keep a small post-load check verifying shadow-loaded `OptionDefaults`.
  - `weforge-policy resolve`, `weforge-policy move`, the `hand` check refusing a Codex hand whose charge changed to `Works: with a person` (hand.rs:463–467), and wake.rs:33's use of `capacity::pipeline::Stores`. *Mend:* Name them (and keep `pipeline::Stores`).

---

### Bigger than it is worth (Q4)

- **Deferring `for-now` expiry while a build runs (spec L230–L232):** Couples `for_now.rs`/`refresh` to live build state and adds pending-end state for a rare case already bounded by `run review --not-by` and Mayor timing. *Mend:* Cut automatic build-wait deferral (at most refuse explicit `--end` during a build, or drop build-state checks entirely).

APPROVE WITH CHANGES

## The author's answers to the third reading

| Finding | Answer |
| --- | --- |
| 1. A pack that adds a role, or a move that fails | The refresh runs again right after either. The seconds in which a new role starts as `[start]` says are named as open. |
| 2. A hold on every rig | Taken, and confirmed by trial. A role gets a line for each rig where they differ, and agents that no kind lists are held too. |
| 3. The change-over | Taken in all three cases. For the second, the old hook stays until the deny rules replace it in one version, since a deny rule beside a hook that sets a model could refuse every agent call. |
| 4. The shadow | Taken: a lock, a place beside the city, and the agents listed from the provider lines alone. |
| 5. The soft reload | Taken: it asks again until answered. The two small gaps are named as open. |
| Settings by key, and `run --reason` | Taken. |
| What Codex says | Taken: it says that ordinary use has ended, and the city treats that as paid. |
| Left behind unnamed | Taken: the three short names and the check of what Gas City resolves are kept, and the rest is named. |
| Too big: an end that waits for a build | Cut. The rare case is named as open. |
