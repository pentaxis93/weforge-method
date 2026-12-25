---
name: packet
description: Use when cutting a packet for a design or a formulation that goes to a session outside the city's host, and when the design or its review shows that a packet left something out.
---

# Packets

A packet is one plain-text file of the repositories' committed files, which a
session outside the city's host reads as its eyes: that session cannot open
the repositories. The program `gc weforge-method packet` cuts it outside your
context, so that only a summary of about ten lines reaches you and your
conversation stays on its work. `gc weforge-method packet --help` is the
program's help; this skill says when and why to run it, not each flag.

## Who cuts

The liaison, or a feature's brainstorm hand. The brainstorm hand cuts the packets
of feature designs, as `weforge-method.design-desk` says; the daily circle's
formulations stay the liaison's. A feature design's packet goes to the Gemini
app, so cut it to a public `--dest` and never with `--allow-private`. A design on
the in-city route has no packet at all.

## When to cut

Cut a packet when a design or a formulation goes to a session outside the
city's host. Never cut one for a hand on the city's host: it reads the
repositories itself, and a packet would only be a staler copy.

## How to cut

The packet carries what each repository has committed at its `HEAD`: commit what
the session must see before you cut.

1. Write the question brief to a file, and any decisions of the operator that
   are not yet on a bead to another file. Do not paste either into the
   command or read the packet back into your conversation.
2. Run `gc weforge-method packet build` with:
   - `--question <file>` and `--decisions <file>` for the two files;
   - `--kind`, one of `design-change`, `schema-and-rules`,
     `rename-or-cutover` or `formulation`: the kind the question is. Choose it
     by what the question changes, not by who asks;
   - `--dest <repo>`, which is required: the repository where the output
     lands;
   - `--repo <name>` for each repository the question is about;
   - for a rename, `--rename <old name>` for each name that changes and
     `--symbol <name>` for each code symbol, so that the program finds the
     readers of the old names.
3. Read the summary and nothing else of the cut, and give the operator the
   packet's path. Where the summary says the packet was held to its size, tell
   the operator how much was left out; if the packet should carry more, narrow
   the question or its repositories and cut again. Where the summary warns, pass
   that on in your hand-off, because the session's review must cover what the
   packet could not carry. The program searches only the repositories the cut may
   read, so for a rename, have the review look in the others for readers of the
   old names.

The destination alone decides whether private material may enter. A private
destination admits `--allow-private <repo>` for a repository the city's
configuration marks as reachable by the app, and then only that repository's
allow-listed files. A public destination refuses `--allow-private`, and a
destination the configuration does not classify counts as public. Naming a
destination reads nothing of it. When a cut is refused (exit status `3`), the
message names the rule: change the question's inputs, never the rule.

## After the review

When the spec or the formulation comes back and its review against the live
repositories is triaged, ask the operator, in one line, what the session asked
for in the middle of its work. A formulation writes no spec, so the operator's
line is the only record of its asks. For each thing the design or the review
needed that the packet left out, file it with the Mayor, naming the packet, what
was missing, and the review or the ask that showed it.

## The formulation recipe

This part is the liaison's. Before the program, you kept a recipe of your own for a morning formulation.
It retires through your own comparison, because no other session reads your
notebook. On the first formulation cut with `packet build`, compare the
packet's manifest with what your recipe calls for. File each item the recipe
included and the packet missed with the Mayor, describing the kind of file and
never quoting your notebook. When one formulation runs through the program with
no such miss, remove the recipe from your notebook as the notebook's skill says,
and tell the operator in one line that it is retired.
