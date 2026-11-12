---
schema: gc.build.requirements.v1
workflow:
  id: clean-close-1
  formula: superpowers-build-from-convoy
methodology:
  pack: weforge
  name: WeForge Method
producer:
  formula: planning-session
  stage: requirements
  attempt: 1
status: approved
trace:
  upstream: []
  coverage: []
---

# weforge-method requirements: the programs (clean-close, part 1)

## Problem Statement

When work merges in the weforge city, what it used to get there stays: the item worktrees, delivery worktrees and branches, untracked reports and open convoys of merged parts in the rigs; the worktrees, branches and returned directories of merged hands; 45 branches on the forge whose work is on `main`; and a city pin twelve commits behind the pack, with orders run from a scratch path. The change `clean-close` makes the step that confirms a merge remove what the work left, for a dispatched part and for a hand alike, by one program that removes only what it can prove merged or empty, and makes the city's pin follow the pack by an order. This part builds the programs, the order, the commands, the two checks and the two records in the WeForge pack. The spec is `docs/superpowers/specs/2026-11-12-clean-close-design.md`, revised from the plan's spike; the plan, `docs/superpowers/plans/2026-11-12-clean-close.md`, Part 1, carries each task's complete brief into its bead.

## W6H

Who: the city's Superpowers implementer per task. What: `delete-ref` and `branches` on the forge contract's Radicle adapter; the build commit every program prints; `hand` taking a directory of a session's litter as absent and printing the real path; `weforge-close` with `hand`, `build` and `sweep`, its command and help, and the `left-behind` check; `weforge-pin`, its `pin` order, its command and the `pin-level` check; the two new programs' names in the README's and the delivery procedure's lists; two records. Why: so that cleaning up is a property of the system and not a Mayor's habit, and the pin never names a pack whose programs are not installed. Where: the pack's root. When: on `main` as it stands at the sling, before the programs' delivery to Babbie. How: as the eight briefs say, in one chain, test first, with the pack's test double.

## User Stories

As the Mayor, after a part or a hand merges, nothing of the work is left on the machine, and a check names whatever is.

As a person whose hand's work merged, one command removes the session, the worktree, the branch and its copy on the forge, and never a commit no merge holds.

## Technical Stories

As `weforge-close`, I remove only what I can prove merged or empty, list what I leave with its reason, and run again to finish what a failed step left.

As `weforge-pin`, I move the city's pin to the pack's head only when the installed programs are the head's, after installing and checking it in a scratch copy of the city that touches none of the running city's stores.

## Behavior Requirements

- R1: `weforge-forge delete-ref <ref> --lease <commit>` removes one ref of the node's namespace on Radicle by a push under git's lease, reading the ref in storage first and its absence back after; it answers `{"deleted": false}` for an absent ref, refuses a stale lease, and errs on the default branch and a patch's head. `weforge-forge branches` lists the namespace's branches but the default and the patches.
- R2: Every program prints `<name> <commit>` for `--version`, the commit the flake built it from or `unknown`, and `weforge-forge`'s help describes the forge contract with no pilot framing.
- R3: `hand` replaces a directory at the worktree's path that holds nothing but `.gc`, `.claude`, `.agents` or `.codex` and refuses any other, and prints the worktree's real path.
- R4: `weforge-close hand` refuses unmerged commits, any change to a tracked file and any untracked file but a session's litter, then closes the session (detaching first when it is that session), removes the worktree and a directory that comes back holding only litter within the look-again, deletes the local and forge branches at the proved tip, and brings the main checkout level; `--discard` withdraws an open proposal before anything is removed, skips the proof and removes the branches at any tip.
- R5: `weforge-close build` refuses a build not merged at its tested commit, then brings the rig's checkout level, removes the delivery worktree and branch, the item worktrees and parked refs, and the working directory or the untracked reports, closes the convoy and the part or records the merge on it; `--discard` does so for a build given up, leaving the part.
- R6: `weforge-close sweep` removes and closes what merged work already left in every rig and the city's worktrees root, stops a removed scope's store processes, prunes the pack cache, brings checkouts level and writes the litter's exclusion, never touching an open session's worktree, an open task's or an unmerged commit; `--dry-run` lists, and the `left-behind` check runs it.
- R7: `weforge-pin`, run by the city-scoped `pin` order and as `gc weforge-method pin`, compares the pin, the forge's head and the installed build; resumes an unfinished move first; moves the pin through a scratch copy with its rigs bound to empty directories and an environment naming no city but the copy, opening the route audit when the route changes; or waits with one task and one mail; `--check` and the `pin-level` check read it.
- R8: Two records in the series state that the step that confirms a merge removes what the work left, amending ADR 0011, and that the pin follows the pack by an order and never names a pack whose programs are not installed, amending ADR 0019.

## Example Mapping

Given a hand's branch whose tip is on the forge's head, then `close hand` closes its session, removes its worktree and deletes both branches. Given one commit past the head, then it refuses with exit 2 and changes nothing. Given the directory back after removal holding only `.gc/tmp/skill-catalog-x.b64`, then it is removed again. Given `close hand` run by that session, then it prints `detached:` and the child finishes. Given a merged build whose part has an open deploy task, then the part stays open with `weforge.close.merged_commit`. Given a forge branch at another tip, then the sweep leaves it. Given installed programs that differ from the head in `src/`, then the pin waits with one task and one mail, and a later head rewrites the task and mails nothing. Given a move whose diff touches `assets/`, then one route-audit task opens before the commit.

## Acceptance Criteria

R1 to R8 hold under the tests the briefs name, each written to fail before its change; `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` pass; `nix flake check` passes on the proposed tree at the preflight.

## Out Of Scope

The callers: publish's prompts, the pointers, `ship`, the hand's prompt, the `radicle` skill, the fragment and the documents (part 5); the GitHub adapter's two verbs; the delivery to Babbie (parts 2 and 3); the pin's first move and the sweep's first run (part 4); weforge-commons' record (part 6); the pointer's wait on `gc session wait`; any upstream change or contribution.

## Open Questions

None.
