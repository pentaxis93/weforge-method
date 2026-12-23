# Strategy

## How this file is kept

This file is its owner's record of the work. After this section it holds one
section for each change, headed `## <slug>`, and a section `## The city` for
what belongs to no one change. Make a section when it is first needed. Write
what the city's stores record, and name a change by its slug, never by an ID
of a store's. Keep what is already written unless a rule below replaces it.

A change's section has four parts: **Intent**, what the change is for, in the
owner's words where they gave them; **Stage**, one line; **Decisions**, a
dated list; and **Log**, a dated list of what happened.

At each strategy hook:

- `change-opened`: where a section already holds the change, carry its Intent
  into the change's brief and log that the change was taken. Otherwise make
  the section and write its Intent from the brief.
- `spec-approved`: log the approval, with the spec's path and commit.
- `plan-approved`: log the approval and list the plan's parts in their order.
- `decision`: add it to Decisions with its date and its reason. One that
  replaces an earlier one says so, and the earlier one stays.
- `course-changed`: log what stopped, reordered, deferred or dropped the
  change, and why.
- `change-closed`: log the close with the evidence its reason names, and set
  Stage to closed.
- `position`: set the Stage line of each change that moved to the stage the
  city now shows for it.
