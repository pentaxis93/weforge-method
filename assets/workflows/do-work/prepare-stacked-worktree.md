
Resolve and publish the isolated worktree for this item. This is infrastructure
setup only. Do not edit source files in the launcher checkout.

This step makes its worktree with `git worktree add` at the path step 4 gives,
under the rig's `worktrees` root, which the rig's `.gitignore` already ignores.
Superpowers' `using-git-worktrees` skill, with its choice of directory and of
tool and its check that the directory is ignored, is not this step's to run:
run no `git check-ignore`. The root may be a symbolic link to another
filesystem, as each rig's is in WeForge's city, and git refuses a pathspec that
passes through a link: a path under the root given to a command run in the
rig's checkout fails with exit 128, "beyond a symbolic link", even when the
path is absolute. Give a worktree's path to `git worktree add` or to `git -C`,
never as a pathspec.

1. Read current step bead metadata and get `gc.root_bead_id`; hard-fail if it is
   missing. Read that do-work root with `gc bd show <root-bead-id> --json`. If
   `gc bd show --json` returns a one-element list, unwrap the first element before
   reading metadata.
2. Resolve `<source-anchor-id>` from the do-work root:
   - read root metadata `gc.input_convoy_id`; hard-fail if it is missing
   - verify `gc.input_convoy_id` matches rendered runtime convoy `{{convoy_id}}`
   - read that input convoy with `gc bd show <input-convoy-id> --json`; unwrap a
     one-element list response before reading metadata
   - if input convoy metadata has `gc.synthetic_kind=drain-unit-convoy`, use
     input convoy metadata `gc.drain_member_id`
   - do not use the synthetic drain-unit convoy id as `<source-anchor-id>`;
     hard-fail if the selected source anchor id equals the synthetic input convoy id
   - else if it has `gc.synthetic=true` (the wrapper `gc sling <item>` makes),
     use its one tracked member from `gc convoy status <input-convoy-id> --json`
     `.children` (hard-fail unless exactly one). Never use the synthetic wrapper
     convoy id as `<source-anchor-id>`; that leaves the real item open
   - otherwise use `<input-convoy-id>` as the source anchor
   - if root metadata also has `gc.drain_member_id`, it must match the selected
     drain member
   - stamp it for later steps:
     `gc bd update <root-bead-id> --set-metadata gc.source_anchor_id=<source-anchor-id>`.
     If the root already has `gc.source_anchor_id` (a retry), it must equal the
     id resolved above; hard-fail on a mismatch instead of overwriting it
3. Validate context path {{context_path}}, files ownership, and verification
   policy for the resolved source anchor.
4. Choose this item's base, then create or reuse a deterministic git worktree,
   `WORKTREE=${GC_RIG_ROOT:-$(pwd)}/worktrees/<source-anchor-id>`, at that
   base, never the launcher's local `HEAD`. `${GC_RIG_ROOT:-$(pwd)}` is the
   rig's checkout, written out in each command that needs it: a retry starts in
   the worktree an earlier attempt recorded as `work_dir`, so in a rig's
   session the directory it started in need not be the checkout, and
   `$GC_RIG_ROOT` always is. This is the WeForge pack's step:
   a task blocked on another task of the convoy being drained starts from its
   blocker's commit, and any other task from the forge's default branch,
   freshly fetched. Reach the forge only through `weforge-forge`.
   - Find the blockers. An input convoy without
     `gc.synthetic_kind=drain-unit-convoy` is not a drain's item and gives no
     blockers. A drain-unit input convoy must carry `gc.parent_convoy_id`,
     which names the convoy being drained; its items are the ids in
     `gc convoy status <parent-convoy-id> --json` `.children`, and the source
     anchor must be one of them. The source anchor's blockers are the entries
     of `gc bd show <source-anchor-id> --json` `.dependencies` whose
     `dependency_type` is `blocks` and whose `id` is one of those items. A
     blocking edge to anything outside that convoy is not a blocker here.
   - Without blockers, the base is the default branch's head: run
     `weforge-forge --repo "${GC_RIG_ROOT:-$(pwd)}" default-branch`, which fetches the forge's
     canonical default branch and prints JSON with `branch` and `head`. Use
     `head`; fail closed if the command exits nonzero or `head` is not a full
     40-character commit.
   - With blockers, check each one. `gc bd show <blocker-id> --json` must show
     `status` `closed`, and metadata `gc.outcome=pass` and `work_dir`. That
     directory must exist and be a worktree of this repository:
     `git -C <work_dir> rev-parse --path-format=absolute --git-common-dir`
     equals `git -C "${GC_RIG_ROOT:-$(pwd)}" rev-parse --path-format=absolute --git-common-dir`.
     The blocker's head is `git -C <work_dir> rev-parse HEAD`. When the
     blocker's metadata has `weforge.worktree.base`, its head must differ from
     that base and `git merge-base --is-ancestor <its base> <its head>` must
     succeed, so that the head holds a commit of the blocker's own.
   - The base is the blocker head that contains every other blocker's head:
     for each other head, `git merge-base --is-ancestor <other head> <head>`
     succeeds. If no head contains all the others, the blockers are
     independent: fail closed, since joining them would take a merge or a
     rebase that this step does not make.
   - If any read or check in this step fails, or returns something other than
     it describes, fail the step closed: record what failed and what was
     missing, make no worktree, and never fall back to the default branch,
     which would build the task without its blocker's commit.
   - If the worktree path is missing, create it detached at the base:
     `git worktree add "$WORKTREE" --detach <base>`. If it exists (a retry),
     it must be a worktree of this repository, by the same
     `--git-common-dir` comparison. The base is recomputed here from the
     blockers or the forge's head, never read from the worktree. Then:
     - First test descent:
       `git -C "$WORKTREE" merge-base --is-ancestor <base> HEAD`. A worktree
       whose HEAD does not descend from the base fails closed, whatever its
       tree holds: record which worktree it is and what its HEAD is, and change
       nothing in it, committing nothing and writing no ref. Only a worktree
       whose HEAD descends from the base, the base itself included, goes on to
       the next two cases.
     - One whose HEAD is the base and whose tree is clean (no change, no
       untracked file) is reused.
     - One that is ahead of the base, or whose tree is not clean, keeps what it
       holds at a parked ref before it is reset. When the tree is not clean,
       commit everything in it, untracked files included
       (`git -C "$WORKTREE" add -A`), onto its HEAD with a commit whose
       message names the task by its title, never a store ID, and says it was
       parked. Record the resulting head with `git update-ref` at
       `refs/weforge/parked/<source anchor id>/<UTC time as YYYYMMDDTHHMMSSZ>`,
       set `weforge.worktree.parked_ref=<that ref>` and
       `weforge.worktree.parked_head=<its commit>` on the source anchor, then
       run `git reset --hard <base>` and `git clean -fd` in the worktree, so
       the retry starts from a tree in which the task is not implemented.
5. Persist the absolute path on the source anchor with
   `gc bd update <source-anchor-id> --set-metadata work_dir=<absolute worktree path>`.
   For synthetic drain-unit convoys, never persist `work_dir` on the synthetic drain-unit convoy; the original drain member/source anchor is authoritative.
   In the same way set `weforge.worktree.base=<base>` and
   `weforge.worktree.stacked_on=<the blocker whose head is the base, or empty
   when there is none>` on the source anchor; a later blocked task and the
   publish helper read them.
   Verify the source anchor now has `work_dir`, `weforge.worktree.base` and
   `weforge.worktree.stacked_on`, and the root now has
   `gc.source_anchor_id=<source-anchor-id>`, before closing this step with
   `gc.outcome=pass`.
