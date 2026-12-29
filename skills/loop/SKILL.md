---
name: loop
description: Use when reading, finding, claiming, filing, closing or syncing a feature's work, or when making a feature's epic, phase beads, parts or tasks.
---

# The loop

How a feature runs in a city: what records it, who works and closes each
record, and how a session finds and files work. In the commands, `<city>` is
the city's directory.

## A feature and its record

A feature is one piece of work, from an idea to its merge, named by one slug.
Its record is in the city's planning store, which is
[Beads](https://github.com/gastownhall/beads): an epic, with its phase beads,
its parts and their tasks. Git holds its spec, plan, patches and evidence. A
session asks the store what is ready and who holds what, and does not rebuild
that picture from the repositories.

The store's bead type `feature` is something else: the ready list hands out a
bead of that type as work.

The store has one scope for the city and one for each rig. The city's scope
keeps every feature's epic, and a rig's scope keeps that repository's part and
tasks. No parent or blocking edge crosses scopes; the slug joins them.

| Scope | From anywhere | From a checkout |
| --- | --- | --- |
| The city's | `gc bd --city <city>` | |
| A rig's | `gc --city <city> bd --rig <rig>` | `gc bd` in the rig's checkout |

## The home and the parts

Every feature has one home repository, where most of it lands. The home holds
its spec, plan and evidence, so a feature whose substance is private has a
private home. The brainstorm confirms the home.

A feature lands in one or more repositories, and each landing is a part: what
its patches to that repository deliver, usually one patch. A part is an epic,
since it holds that repository's tasks and is not itself work to claim. It is
labelled `member:<repository>` and carries the slug. Its description says in
full what it changes there and what completes it, so that someone who cannot
read the home can work the part and judge it done. A part of a rig's
repository is in that rig's scope; any other part is in the city's scope,
beneath the feature's epic.

A part builds in one stacked worktree, so its tasks form one chain, each
blocked by the one before, and each task commits its own work because the
next task's worktree starts from that commit. Never defer a task's commit
to a later task; fold commits together with `weforge-method.reshape` when
the history should have fewer. Work that can run in parallel goes in
separate parts.

## Intent: the feature is opened

A feature arrives as a slug from the operator, by way of the liaison or in
conversation with the Mayor, from an issue, or as work a session notices. The Mayor makes its
epic and phase beads when its handover brief is written:

```sh
gc bd --city <city> create "<title>" -t epic -l <slug> -p <N> -d "<brief>"
gc bd --city <city> create "<title>: brainstorm" --parent <epic> -l phase:brainstorm -p <N>
gc bd --city <city> create "<title>: plan" --parent <epic> -l phase:plan -p <N>
gc bd --city <city> create "<title>: build" --parent <epic> -l phase:build -p <N>
gc bd --city <city> dep add <plan> <brainstorm>
gc bd --city <city> dep add <build> <plan>
```

A feature has three phases, brainstorm, plan and build, or only those its work
needs. The epic's description is the feature's brief: the request, the home,
the parts in each repository and their order, the completion condition and the
spec's path on its branch, each filled in as the design settles it. A feature
that waits on another is linked to it with `dep add <this epic> <other epic>`,
and one opened from an issue carries the issue as the epic's external
reference.

## The three phases

A phase bead goes to in progress when its work starts: the brainstorm's and
the plan's by their hand's claim, the build's by the Mayor at the first part's
sling or its first hand's charge.

**Brainstorm.** A fresh session starts from the handover brief, which the
liaison or the Mayor wrote. It ends at the approved spec on the
slug's branch in the home, with the epic's brief rewritten to match. A spec is
approved once it has passed [the elegance gate](#the-elegance-gate), a model of
another family than its author's has reviewed it and each finding is triaged.
The liaison approves a design desk's spec and the spec of a brainstorm it
carried as the operator's envoy; the operator approves a spec they shape with a
hand. The brainstorm's session closes its phase bead with the spec's commit in
the reason.

**Plan.** A fresh session in the home writes the plan, its parts, one for each
repository, and each part's tasks. `gc weforge-method derive <plan> --part <n>`
makes a part's beads from the plan, at the epic's priority. The Mayor approves
the plan when it has passed the elegance gate and its review, and closes the
plan's phase bead once the approved plan is merged and every part's beads are
made. Nothing of a feature is slung while its plan bead is open.

**Build.** The Mayor slings a part's tasks to the pool, or charges a hand with
them. A session claims each task as it starts and closes it as it completes:

```sh
bd update <task> --claim
bd close <task> --reason "<what was done>"
```

`gc weforge-method derive` writes the order between parts as a wait. For a part
the plan says nothing of, record what it waits for, or that it waits for
nothing, since the queue holds back a part with no record:

```sh
gc weforge-method wait <part> --for <bead>:merged
gc weforge-method wait <part> --for-none
```

## The elegance gate

Later sessions copy the work we keep and multiply it, so nothing is kept unless
it deserves to exist and is as small and plain as its purpose allows. The gate
only takes away. A model of another family than the author's holds it, reading
only (`gc weforge-method policy room review --author <family>` says which has
room), and the author makes the cuts. Their own judgement overrules none: where
they hold one wrong, they tell the Mayor what a person would lose by it, and
the Mayor decides.

**At the design**, of a spec and of its plan, it asks whether the thing should
exist, and how big it deserves to be. The design says what it is worth to a
person or to the city, and what size that earns. What would cost more to build
and keep than to go without is taken out, however true the need. The review of
the spec or plan holds the gate.

**At the review**, before anyone asks what is wrong or missing, it asks whether
this is the simplest form that does the job. Before you open the code, write
down who uses the thing and what they need of it, what would be lost without
it and what already bounds that loss, and the form you would build from
nothing, with about how many lines it takes. Then read the code and its
callers. What it holds beyond your form earns its place piece by piece, or
goes; that it is planned, written or tested earns nothing. Straightening our own
code on the task's path, and taking out what the change made unnecessary, is part
of the task and not unrelated work, and is held to this same measure.

1. Do without the guard whose failure would cost little, the second guard
   behind one that holds, the case nobody has met, the option nobody sets, and
   whatever the code base, the standard library or a tool already does.
2. Write the least that reads plainly. Dense is not small, and the same code
   arranged another way is no cut.
3. Keep every test of something a person relies on. A test of the code's shape,
   a second proof, and a test of a piece that went, go.
4. Drop comments and documents that repeat the code or tell its history, and
   keep the reason that the code cannot show.

A cut costs a commit, its checks and another reading. Where what could go costs
less than that to keep, the work stands, though it could be smaller: say so and
change nothing. Otherwise name what goes and why, and why each large piece
stays. Where it should not exist, or trimming would leave it several times your
form, name no cuts: it goes back to the design with your form written out, and
is reviewed no further.

The author takes out what is named, in one commit, and the gate is not held on
that change again. The review that follows is given the list, and checks that
each thing on it is gone or was let stand by the Mayor.

A factory's build meets the gate in its code review, and a proposal that a hand
ships meets it in `weforge-method.ship`. Any other hand has it held on its
branch before it asks for the merge.

**A review that asks what is missing** leaves a true gap open, with its reason,
where its cure costs more than the gap would. Money, private data and acts that
cannot be undone are always guarded, once.

## Merge and close

A part's work is proposed on the forge its project names, and passes the
elegance gate, its checks and its review before it merges. The operator merges
it, unless the city lets the factory. Whoever finishes a piece clears away what
it leaves, with `gc weforge-method clear`: publish a part it built, a hand its
own piece as its last act, and the Mayor a hand whose work another merged, and
the feature.

| Record | Closed by | When, and with what reason |
| --- | --- | --- |
| Task | The session that did it | Its work is done: what was done |
| Hand's piece | Its clear | Nothing of it is left: what was done |
| Part | Publish, or whoever merges its branch | Merged with no task open: `Merged as <commit>` |
| Build's phase bead | The Mayor | Every part with the slug is closed, in every scope |
| Epic | The Mayor, by its clear | The completion condition is met: the path of the committed evidence |

A part with a task still open at its merge stays open, and `bd` refuses to
close it. Whoever merged it records the commit on the part as
`weforge.close.merged_commit`, which is what a later part's wait reads, and
whoever closes the last task clears the part with
`gc weforge-method clear <part> --done "Merged as <commit>"`.

The Mayor checks the epic's completion condition against the build's final
report, which publish commits under the slug. Once the epic is closed, the
Mayor recommends the feature to lift next, and has a session delete the feature's
spec, its plan and its builds' requirements, plans and tasks by a patch to its
home. What a later reader still needs moves first, to a guide or beside the code
it concerns, and a document that still refers to one names a commit of the
default branch that holds it. The evidence stays.

## Decisions on the way

The approved spec is the decision, and everything after it follows from that
approval: no later step holds finished work for a formal one. A session that
meets a decision the spec does not settle takes it to the Mayor. What the
Mayor cannot settle it puts in a proposal, with `escalate`. `gc weforge-method
autonomy` prints what the city lets the factory do without the operator, and
its `--help` says what each setting does.

A proposal reaches the liaison first where one runs. A question is answered by
whoever can see its truth best: the liaison answers from a decision on record,
or by its own judgment on what the system shows where the step is easy to undo,
and records whose answer it is. What only the operator can decide goes to them.

## Finding, claiming and filing work

A session given a charge works it, and a hand takes only what its hook holds.
A session told a slug finds the epic and reads its brief, then its
repository's part and the part's ready tasks:

```sh
gc bd --city <city> list --label <slug> -t epic --no-parent
gc --city <city> bd --rig <rig> list --label <slug> --label member:<repository>
gc --city <city> bd --rig <rig> ready --parent <part> --exclude-type epic
```

A session a person asks what to take lists the ready work, in one scope with
`bd ready --exclude-type epic` or across every scope with `gc --city <city>
ready`, proposes what it would take and why, and claims once the person agrees.

File work the moment it is noticed, linked to the work that revealed it. A
tangle in our own code off a hand's path is not filed: it is one line on the
hand's bead. In the part's scope, work of this feature is a task of the part,
and other work stands alone:

```sh
bd create "<title>" --parent <part> --no-inherit-labels -l <slug> --deps discovered-from:<id> -p <N>
bd create "<title>" --deps discovered-from:<id> -p 3
```

A part and its tasks made by hand have these forms, the first in a rig and the
second for a repository that is not one:

```sh
gc --city <city> bd --rig <rig> create "<title>" -t epic -l <slug> -l member:<repository> -p <N> -d "<the part and what completes it>"
gc bd --city <city> create "<title>" -t epic --parent <epic> -l member:<repository> -p <N> -d "<the part and what completes it>"
bd create "<title>" --parent <part> --no-inherit-labels -l <slug> -p <N>
bd dep add <later task> <earlier task>
```

A write reaches the store as it is made, and the pack's bridge order syncs the
stores, so a session runs no sync. It checks a claim, a close or any other
write by reading the bead back with `bd show <id>` in the scope it wrote to.

## Priority

Priority orders the queue and nothing else. The Mayor takes the piece at its
head, the first under `Next` in `gc weforge-method capacity`, whose `--help`
gives the order.

| Priority | Meaning | Who sets it |
| --- | --- | --- |
| P0 | Broken and preempting everything | The operator, or a session at once, saying so |
| P1 | On the route to the next milestone | The Mayor, by the route the operator set |
| P2 | Beside the route | The Mayor or the operator |
| P3 | Filed and waiting | The default for a new epic or standalone bead |
| P4 | Parked | The operator |

Every bead under an epic carries the epic's priority. `bd` gives a new bead P2
unless told otherwise, so every bead is created with its priority named. When a
feature's priority changes, its epic and open beads move together, in the
city's scope and in each rig's scope that holds a part. The command below is
the city's; run it again for each such rig, with `--rig <rig>` on both of its
`gc bd` calls:

```sh
gc bd --city <city> list --label <slug> -n 0 --json | jq -r '.[].id' |
  xargs -I{} gc bd --city <city> update {} -p <N>
```

## The slug

The slug is the one name by which a feature is pointed at in Git, on the forge
and in every record. It is short, usually two or three words in kebab case,
and pairs the feature's subject with its point, as `public-planning` does. It
names the thing: not its state, not its place in a larger unit, and not an
action on an object such as `fix-labels`. Slugs are one flat namespace, unique
across every repository the city works in.

It is chosen when the feature is first named, at the latest in its brainstorm,
and does not change once it is in Git. It appears, unchanged, in:

- the branch's name and the worktree's, in every repository with a part;
- the stem of the spec's and plan's file names, after the date, and a `Slug:`
  line in the spec's header;
- a label on the epic, on each part and on each task;
- a label on each issue the feature answers, with a comment saying it was
  taken up under that slug.

Public text names a feature by its slug and never by a bead's ID.
