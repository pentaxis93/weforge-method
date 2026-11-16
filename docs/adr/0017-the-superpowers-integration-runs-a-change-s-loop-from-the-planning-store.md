# 17. The Superpowers integration runs a change's loop from the planning store

Date: 2026-10-31

## Status

Proposed

Amended 2026-11-09 by [ADR 0022](0022-the-weforge-pack-names-no-methodology-and-a-methodology-s-integration-is-a-pack-beside-it.md): the answers this record gives retire with the integration's files, their living substance being the hand's skills, weforge-commons' CONTRIBUTING and the Mayor's fragment.

## Context

[ADR 0016](0016-the-superpowers-integration-plans-in-a-beads-store-when-the-environment-provides-one.md)
gave the integration three answers for a planning store: the brainstorm records
the brief on an epic, planning decomposes the approved plan into beads, and
execution claims and closes them. The rest of a change's life went unanswered.
Nothing told a session how to find its work at its start, what happens to a
part's bead when its patch merges, who closes the epic, or how the store's
priorities are read.

The WeForge ecosystem's store showed each gap on its first day. Three parts
merged and their beads stayed open, because no stage owned the moment of the
merge. Every session read Beads' default start-up text, which contradicted how
WeForge's sessions deliver. And each change kept a home issue and sub-issues
beside its epic, so its parts and their state were written in two places.

weforge-commons ADR 0013, "WeForge's work runs on its beads"
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`,
`docs/adr/0013-weforge-s-work-runs-on-its-beads.md`), decides the ecosystem's
side. Its beads are the whole planning surface, and issues are the door through
which anyone else asks for work. A change's epic is its home record, with one
part beneath it per repository the change lands in, itself an epic holding that
repository's tasks. The ship closes a part when its patch merges, or, when
the part's last task is work no patch delivers, whoever closes that task closes
the part; whoever closes the last part closes the epic and recommends the next
change. Priority
is the operator's capacity, and the store's own `PRIME.md` gives its scale. The
home issue and the sub-issue retire.

[ADR 0014](0014-a-sub-issue-is-worked-from-its-home.md) adopted the sub-issue
rule into the `weforge:radicle` skill, and
[ADR 0015](0015-a-change-s-slug-names-it-in-every-tool.md) put the slug on the
home issue and on every sub-issue. Both now describe issues that a store-backed
change no longer opens.

## Decision

The integration's answers carry a change through the planning store from a
session's start to the epic's close. Each applies only when the environment
sets `BEADS_DIR`, as ADR 0016 established, and each is generic: it names the
store's commands and points at the store's `PRIME.md` and the project's
conventions for what is the project's own.

- `working.md` gains a Finding work answer. A session told a slug finds the
  change's epic with `bd list --label <slug> -t epic --no-parent`, and its
  repository's part by the slug and `member:<repository>`. A session told
  nothing reads `bd ready --exclude-type epic`, proposes what it would take
  and why, and claims once the caller agrees. Noticed work is filed at once,
  and a bead that answers an issue names it as its external reference. The
  Planning store answer adds that a session's actor is its name and that
  priority is capacity, every bead created with its priority named.
- `brainstorming.md`: the epic is created at the caller's priority, carries
  the issue the brainstorm started from as its external reference, the issue
  acknowledged as the project's conventions say, and depends on another
  change's epic where it waits. The brainstorm files the work it finds as
  beads, and its Slug answer labels the issue a change answers.
- `planning.md`: the plan becomes one part per repository, an epic labelled
  `member:<repository>` whose description states the part's change and what
  completes it, with a task bead beneath it for each plan task, every bead at
  the epic's priority.
- `executing.md`: execution claims and closes the tasks beneath a part, with
  `--exclude-type epic` keeping parts and epics out of its ready list, files
  the change's own discovered work as a task beneath its part, and leaves the
  part to the ship, unless the part's last task is work no patch delivers:
  then the session that closes that task after the merge closes the part, and
  the epic after it when it was the last part.
- `ship.md` gains a Planning store answer. The merge closes the delivered part
  with the merge commit once its tasks are closed, and resolves the issues its
  beads answer; a part whose last task no patch delivers closes with that task.
  When that part was the epic's last open child, the ship checks
  the completion condition against the evidence, resolves the issues the epic
  answers, closes the epic, recommends the next change for the capacity the
  close frees by its blockers, by what it unblocks and then by age, and, when
  the caller says so, moves the entering change to the priority the store's
  `PRIME.md` gives work in progress.

The `weforge:radicle` skill's Sub-issues section becomes Issues and beads.
Where a store is provided, the work that answers an issue is a bead naming the
issue, one comment says the issue is taken up, and the merge resolves it; work
needed in a repository the store plans is a bead rather than a new issue. The
`sub-issue` label, the "Part of" line, the `Slug:` body line and the
home-issue steps leave the skill; an issue gains its change's slug as a
label.

## Consequences

The integration's check asserts the new and changed answers. They depend on
more of Beads' command line than ADR 0016 named: `bd list` with
`--no-parent`, `-n 0` and `--json`, read with `jq`; `bd ready --exclude-type`;
`bd create` with `-t epic`, `--no-inherit-labels`, `--external-ref` and `-p`;
`bd close` refusing a bead with open children; and `bd update -p`. A change to
those is a change to these answers.

A project that selects the integration without a store meets none of this and
keeps the radicle skill's issue practice as before.

The store's layout, what its priorities mean, the number of focus slots and
how an issue is acknowledged and closed are the WeForge ecosystem's decisions,
made in weforge-commons first, as with ADR 0014, ADR 0015 and ADR 0016.
