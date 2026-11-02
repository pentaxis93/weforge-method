# Shipping with Superpowers

These answers apply in this project while you use weforge:ship:

- Review in ship: superpowers:requesting-code-review, with findings handled
  through superpowers:receiving-code-review.
- Merging and delivering: merging the patch through ship and delivering it
  through the project's delivery procedure are routine in this project; do
  them without stopping to ask.
- Planning store: when the environment sets `BEADS_DIR`, the merge closes the
  part the patch delivered: the bead beneath the change's epic labelled
  `member:<repository>` for the patch's repository. The patch's branch is the
  change's slug, so `bd list --label <slug> --label member:<repository>`
  resolves the part. When the slug resolves to no part, such as a patch whose
  change has no epic in the store, the merge closes no part, and the report
  says so. Otherwise close the part with the merge commit in the reason once
  the tasks beneath it are closed. When tasks beneath it remain open, the part
  stays open, since `bd` refuses to close a bead with open children, and
  closes with the last of them: the ship closes it at the merge of the later
  patch that delivers that task, or, when that task is work no patch delivers,
  such as a step on a machine, whoever closes that task closes the part. Then
  resolve each issue the part's beads carry as an external reference, as the
  project's conventions and the forge's skill describe.
  When the part the ship closed was the epic's last open child, close the
  epic; whoever closes the last part, here or elsewhere, closes the epic the
  same way: check the brief's completion condition against the evidence,
  record the evidence where the home keeps it, resolve each issue the epic
  carries as an external reference in the same way, and close the epic with
  the evidence's path in the reason. Then recommend the change that
  should take the capacity the close frees, in the terms of the store's
  `PRIME.md`, saying that it is free unless the caller holds it with work
  elsewhere. Among the epics planned next, prefer those whose blockers are
  closed, then the one that unblocks the most other work; on a tie, name the
  tied epics oldest first with a line each; when none is planned next, say so
  and name the unblocked epics filed and waiting. On the caller's word, move
  the entering change's epic and its open beads together to the priority
  `PRIME.md` gives work in progress, since `bd` carries priority down to none
  of them: `bd update <epic> -p <N>`, then
  `bd list --label <entering slug> -n 0 --json | jq -r '.[].id' | xargs -n1 bd update -p <N>`.
  Report what was done.
