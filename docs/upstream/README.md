# Contributions prepared for upstream

WeForge Method carries a few pieces of glue that belong in the projects it builds
on. This directory holds the contribution prepared for each, so that the work to
ask upstream for it is done before the asking starts and the pack's own copy has a
date on which it leaves.

Each contribution has one document, in this form:

- the failure, reproduced on upstream's own test scaffolding;
- the smallest fix, as a patch in upstream's style;
- the text of the issue or pull request that would carry it; and
- a review by a session that wrote none of it, whose result sets the entry's state
  below.

Where a pack in this repository carries a copy of the fix, the copy is the patch.
The pin bump that takes upstream's fix retires the copy.

The departures from upstream that the city keeps, each with its reason and what
would retire it, are listed in [the ledger of departures](departures.md).

What upstream ships, mechanism by mechanism and pack by pack, is in
[the inventory](inventory.md). Read it before building or keeping a mechanism
of WeForge's own.

## Filing

The Mayor posts each contribution once its review has passed, without the
operator reading it first: the operator trusts the Mayor to see what is out of
the ordinary. A contribution that commits the operator, takes a position for
them, or touches anything private goes to the operator first. Patches go before
issues, and only one contribution is open at a time to each upstream project.
The next waits for the first's response, so that a maintainer is never asked to
read two of ours at once. A contribution follows the public-text rules, as all
public text does.

Entries 1 and 2 are both taken against gascity-packs `0b0d962`, and each adds a
test at the same place in `gascity/tests/test_derived_pack_compatibility.py`.
Whichever is filed second is rebased onto the first, keeping both tests.

## The entries, in the order to file them

| # | Contribution | Upstream project | State |
|---|---|---|---|
| 1 | Superpowers: a continuation from a convoy, `superpowers-build-from-convoy` ([document](superpowers-build-from-convoy.md)) | gascity-packs | Cold review ran on 2026-11-09; its changes are applied, and it is ready for the Mayor to post. It depends at run time on entry 2: the formulas it drains and expands gate on launcher-relative check paths at `0b0d962`, so tried alone on a rig with no installed copy of the checks it reaches its first gate with no script there to run. Its test passes alone. |
| 2 | Superpowers: check paths that resolve to the gascity pack's scripts ([document](superpowers-check-paths.md)) | gascity-packs | Cold review ran on 2026-11-09; its changes are applied, and it is ready for the Mayor to post. |
| 3 | List `build-from-review-base`'s publish step as a stable override point | gascity-packs | Awaiting its document. |
| 4 | Document the order of a rig's formula layers and what a rig's roles import carries | gascity-packs and Gas City | Awaiting its document. |
| 5 | Gas City: native reads return the same Bead as BdStore's, a comment on #9385 and then a pull request ([document](gascity-native-reads.md)) | Gas City | The comment's cold review ran on 2026-11-22; its changes are applied, and it is ready for the Mayor to post. The pull request has its reproduction, patch, and text (gc-main-lane's plan, Task 3.3); its cold review ran on 2026-11-23 and approved it, and it is ready for the Mayor to post once the comment has had its response. The review's limits (upstream not consulted, the `BUILD.bazel` registrations made by hand, no live-city run) are in [the document](gascity-native-reads.md#2-the-pull-request). |
| 6 | Gas City: the proxied-native trial's findings on #9206, #9156, and #9173, three comments ([document](gascity-proxied-native-trial.md)) | Gas City | Cold review ran on 2026-11-22; its changes are applied, and it is ready for the Mayor to post. Evidence comments carry no patch; their bar is the trial's record. |
| 7 | Gas City: `spawn-storm-detect` reads its pool and id lists through pipes, a pull request ([document](gascity-spawn-storm.md)) | Gas City | Drafted on 2026-11-23 with its reproduction, patch, and text (gc-main-lane's plan, Task 3.5); its cold review has not run, and it is not ready for the Mayor to post until it has. |
| 8 | Radicle: an inventory's seeding policies read in one transaction, an issue and its patch ([document](radicle-policy-reads.md)) | heartwood | Posted on 2026-11-27 after its cold review: patch `ecd3b9f972dfe8f10fe2a300fb1dd444c7d7008c` and issue `1e87c78eb9029081944f6744e34529fe77383565`, read back from `iris.radicle.xyz`. Read on 2026-12-25: both open, and no delegate has reviewed or replied. A comment on the patch of 2026-12-23, from someone who is not a delegate, reports one small conflict with `main` at `4802e2b`, in the loop over the inventory, and the inventory tests passing with it resolved. It awaits heartwood's response, and the next contribution to heartwood waits for it. |
| 9 | Gas City: a skill sink for the antigravity provider, `.agents/skills`, a pull request | Gas City | The pack carries the patch (`nix/gascity-antigravity-skills.patch`) since 2026-11-28; it awaits its document. |
| 10 | Gas City: an antigravity session in a worktree receives the city's skills as copies and trusts its own directory, a pull request | Gas City | The pack carries the patch (`nix/gascity-antigravity-session.patch`) since 2026-12-07, on the release line; it awaits its document. Entry 9 goes first, since the patch builds on its sink. |
| 11 | Gas City: a config change the watcher picks up is accepted as `gc reload --soft` accepts one, by an opt-in setting, an issue and its patch ([document](gascity-soft-watched-change.md)) | Gas City | Drafted on 2026-12-22 with its reproduction, patch, and text (`merged-is-running`); its cold review ran that day and its changes are applied. Neither the tests nor the patch has been compiled or run, and a case with a named session is owed, so it is not ready for the Mayor to post. |
| 12 | Gas City: a preview of a reload that names the open sessions it would restart, an issue ([document](gascity-reload-preview.md)) | Gas City | Drafted on 2026-12-22 (`merged-is-running`); its cold review ran that day and its changes are applied. It is ready for the Mayor to post in its turn. A request for a feature carries no failure and no patch: its bar is the reading of upstream's source that shows the absence, and the smallest form proposed. |
| 13 | Gas City: a demand snapshot reads the stores side by side and looks a closed blocker up once, an issue and its patch ([document](gascity-demand-reads.md)) | Gas City | The pack carries the patch (`nix/gascity-demand-reads.patch`) since 2026-12-22, on the release line. It has not been rebased or run on `main` and its text has had no cold review, so it is not ready for the Mayor to post. |
| 14 | Radicle: the disconnect of a node's re-dial is handled after an inbound session, an issue and its patch ([document](radicle-session-link.md)) | heartwood | Drafted on 2026-12-20 with its reproduction, patch, and text; its cold review ran that day and its changes are applied. It is ready for the Mayor to post once entry 8 has had its response; the patch has not been compiled or run on current `main`, and no commit message is drafted. Babbie's node carries the two lines until a release has them ([the ledger of departures](departures.md)); release 1.11.0 does not. |
| 15 | Gas City: a scope's rig is named without composing the city, an issue and its patch ([document](gascity-rig-roster.md)) | Gas City | The pack carries the patch (`nix/gascity-rig-roster.patch`) since 2026-12-25, on the release line. Its two cases pass on `main` at `4e28f697` with the include loop taken from that base. Its filing text has had no cold review, so it is not ready for the Mayor to post. |
| 16 | Gas City: no controller tick starts a suspended agent's named session, an issue and its patch ([document](gascity-suspended-named.md)) | Gas City | The pack carries the patch (`nix/gascity-suspended-named.patch`) since 2026-12-26, on both lines. Cold reviews held its closing paragraph; it is narrowed since, and no review has passed the text. |
| 17 | Gas City: a queued nudge reaches an idle Antigravity session, an issue and its patch ([document](gascity-antigravity-wake.md)) | Gas City | The pack carries the patch (`nix/gascity-antigravity-wake.patch`) since 2026-12-26, on both lines. Its filing text has had no cold review, so it is not ready for the Mayor to post. |

Entries 3 and 4 are older proposals that [the delivery procedure](../delivery.md)
and [ADR 0018](../adr/0018-the-weforge-pack-is-founded-at-the-repository-s-root.md)
promised. The pack keeps a pointer prompt on the publish step the stable
interface does not list, and a rig's layer order is why the pack's formulas win
there; each is a reason the pack carries glue that upstream could take.
