Reviewed by GPT-6 (Codex)

**Verdict — Not approvable.**

- **2. Open.** The rotation fix feeds both logs to `jq`. The lock rationale fails because `wake-sweep` sets `no_work_gate = true`, bypassing Gas City’s open-run gate. Even with the current four-minute timeout and five-minute interval, a manual sweep can hold the lock when a scheduled run fires. That scheduled run exits successfully without judging anything and counts as whole.
- **4. Open.** Task 2.3 now collects archive output and calls for another restart if the archive finds zero matches. Gas City can still exit zero with `Already archived`, and the time-only prefix can match a different broadcast. Record the broadcast’s copy IDs, require positive archive evidence for at least one of those IDs, and check that none remain unread.
- **5. Open.** The cost account now acknowledges the extra comments read but leaves it unmeasured and still promises one fewer store call on every run. A proposal wait with a cold charge cache can consume that saving. A row without `comment_count` cannot reuse the count-based cache.
- **7. Open.** Patch 1.3 now sets the `hands` marker after successful queueing or an open-key match. A failed `sessions` case still loses its markers while its queued notices survive, allowing duplicate notices. An older quiet notice still suppresses a newly lost crossing, contrary to Design 2’s same-run rule.
- **8. Settled.** The Mayor fragment requires a charge record showing that the hand works alone before a nudge.
- **11. Open.** The remote archive has a kill grace. A responsive SSH server can still stall before the remote `timeout` starts and hold the deploy. The test stub consumes the timeout arguments without exercising a stall.
- **12. Open.** Task 1.4’s fixture still answers only the new query. Its red test can reach the missing-mail assertion after a failed bead read. Unit tests cover the judgment but cannot establish that the old integration run received valid rows.
- **14. Partly settled.** The hand keeps its full slug. Publish verifies the slug on its own workflow rows, but `holder_owed` takes the field from the first assigned bead without checking that provenance. The library rationale remains sound.
- **15. Partly settled.** The fragment supplies a working runtime-name lookup for an empty alias inbox. It misses the mixed-inbox case below, and the staged tests lack a runtime-name-only fixture.
- **16. Partly settled.** The new test covers one city override and an item between thresholds. The reader still differs from Gas City’s effective override resolution.
- **17. Settled.** Each Part 1 brief names the plan and spec by repository-relative path, and Task 2.3 points directly to Task 2.1’s measure.

**Faults introduced since `7d1b8ffa`**

- The new fallback in patch 1.6 runs only when the alias inbox has no unread mail. A newer unread alias-addressed message can keep the Mayor from looking up the older runtime-addressed message that triggered the alarm. Run the fallback when the reported mail is missing.
- Patch 1.5’s `limit_of` takes the first override named `wake-sweep` regardless of rig scope. Gas City applies matching overrides in order, and the last assignment to the key wins. For example, an interval-only override followed by a `120m` quiet override makes `lost` use 15 minutes while the sweep uses 120. A conflicting caller environment also wins only in `lost`.

Verified by reading the diff, staged trees, and upstream source. No builds or live checks were run.
