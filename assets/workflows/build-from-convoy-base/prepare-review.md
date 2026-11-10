This is the `build-from-convoy-base` handoff into the inherited review suffix.

First read the drain for the implementation convoy: the drain bead under this
workflow root (`gc.kind=drain`) and its `gc.outcome`, each row of its
`gc.drain_manifest.v1` with that row's item root, the item root's status and
`gc.outcome`, and the root's `gc.build.implementation_drain_outcome` when set.

## Every item root closed `gc.outcome=pass`, and the drain has not failed

The drain has not failed when neither its `gc.outcome` nor
`gc.build.implementation_drain_outcome` is `fail`. An aggregate failure holds
the step even when every item root says pass.

Do exactly the following.

Read the drain result for the implementation convoy and record the
implementation evidence path as `gc.implementation.summary_path` or
`gc.build.implementation_summary_path` on the workflow root. Then validate the
inputs required by `build-from-review-base`.

Do not review or fix code in this step. Close only after the review suffix can
consume the implementation evidence without inspecting drain internals.

## Any item did not pass, or the drain failed

Run no review and fix no code. Record on the build root (the workflow root)
`weforge.build.failed_items`, the comma-separated source anchors of the items
that did not pass, and `weforge.build.failed_reasons`, one line per anchor with
its failure reason. When the drain failed with every item passing, record no
anchor and let `weforge.build.failed_reasons` say that the drain failed, with
its outcome.

Send one mail, quoting the complete dedup key:

```sh
gc mail send mayor --notify --dedup weforge.build.drain_failed:<build root id> \
  -s "<slug>: the convoy review is held in <rig>" -m "<body>"
```

The slug is the part's one label other than `member:*`, as the publish pointers
read it. The body names the rig, the failed tasks' titles and reasons, and the
way back: fix or re-plan the failed task, stop the build with
`gc weforge-method stop <build root>`, and re-sling the same convoy, whose
drain skips what passed. Keep bead IDs out of the subject and body except the
build root the command takes.

Then hold this step, with the park command, `<n>` being the step's previous
`weforge.park.count` (absent means zero) plus one:

```sh
gc bd update "$CLAIMED_BEAD_ID" --status blocked --assignee "" \
  --set-metadata 'gc.work_outcome=blocked' \
  --set-metadata "gc.failure_reason=drain_failed: <n> of <m> items" \
  --set-metadata "weforge.park.count=<n>"
```

Here `<n>` in the reason is the count of items that did not pass and `<m>` the
count of items in the manifest. Never close the step in this case, never write
`gc.outcome` on it, and stop after the hold.
