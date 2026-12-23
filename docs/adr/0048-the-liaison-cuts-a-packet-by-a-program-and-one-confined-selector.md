# 48. The liaison cuts a packet by a program and one confined selector

Date: 2026-12-19

## Status

Proposed

Amended by
[ADR 0064](0064-each-change-s-brainstorm-hand-is-its-design-s-desk-and-the-liaison-keeps-the-approval.md),
which moves the cutting of a change design's packet from the liaison to the
change's brainstorm hand.

## Context

A design question, or a morning formulation, goes to a designer in an app that
cannot read the city's repositories. Its code import passes a directory
listing with no file text, holds one repository per chat and names no commit,
and reading a repository interactively is unavailable for the coming months.
What the designer reads is a plain-text packet assembled from the live
repositories, so the packet is the designer's eyes. Every drift that a design
had to be corrected for came from context the packet left out: a rule without
the code that enforces it, a reader outside the repository of a name that was
renamed, the history of a decision, and the destination a casting lands in.

The liaison cut packets by hand inside its own conversation. That spent the
liaison's tightest subscription pool, filled the conversation kept for the
operator with source files, and gave each cut whatever the liaison happened to
remember. Nothing counted what a packet missed, so a miss could not be traced
to the step that caused it, and a fix to the cutting could not be shown to
work.

The work has two kinds. Most of it is mechanical and has one right answer: pin
each repository's commit, list its tracked files, pair a rule with its
enforcer, find the readers of a name, carry a record whole, gate each file by
its privacy, split the text at file boundaries, and write the manifest. A
little of it is judgment: reading a repository's own reading list, widening
the question's vocabulary from the repositories' documents, and spotting a
reference in prose that no tool can see. The packet also touches private
material, and the packet's output may land in a public place.

These alternatives were weighed and declined:

- **A private home for the builder.** Cutting packets is craft any WeForge
  city can use. A private repository would split the liaison's command and
  skills across two homes and hide reusable selection rules behind a boundary
  that protects nothing.
- **Cutting inside the liaison's context.** It is what the city did, and it
  spends the liaison's pool and its conversation on source text for no
  better a cut.
- **Selection by a model alone, without the mechanical search.** A model
  reading a repository does not reliably find every reader of a renamed name
  or the second-hop companion of a rule's enforcer, which are the misses that
  mattered. The mechanics find those and the selector may not drop them.
- **An interim copy of the derivation method in the pack.** A second text
  drifts from the first. The method has one home
  ([ADR 0046](0046-the-derivation-method-has-one-home-a-skill-of-the-pack-and-what-carries-a-design-to-its-designer-carries-it-whole.md)),
  and a design kind waits for it.
- **A model or provider override in `packets.toml`.** It sets a model in a
  second place and breaks the rule that one table does.
- **Gating private material by the kind of packet.** Whether private text may
  enter depends on where the output lands, not on what the packet is for. A
  kind decides nothing about who reads the output.
- **Copying the repositories' reading lists into the pack or the city's
  configuration.** The copy diverges from the list it copies. The selector
  reads the list where it lives.
- **Parsing the newest standing decision of each kind.** It drops decisions
  that add to an earlier one, decisions withdrawn, and decisions with no
  header. The whole record, redacted, loses none of them.
- **One count of misses.** A missing item and a surplus one have different
  causes and different fixes, and a sum hides which to fix. They are counted
  apart and never added.

## Decision

The builder is a Rust program, `weforge-packet`, run as
`gc weforge-method packet`, and a skill of this pack, `weforge-method.packet`,
which holds the selection rules and a matrix of question kinds that names no
repository. Both are in this repository, because the cutting is general craft
that any WeForge city can use, and the program and the skill reach the
liaison by the surfaces its other commands and skills use
([ADR 0044](0044-the-liaison-s-items-are-beads-of-a-store-of-its-own-behind-one-command-and-its-note-is-removed.md)).
Everything particular to a city (its repositories and their classification,
their allow-lists, the file the derivation method is read from) is in the
city's `packets.toml`, and the program names no repository.

Mechanics run without a model. Judgment is done by one read-only selector,
once per cut, on the model that the city's `capacity.toml` gives the `research`
kind, and nothing else sets it: neither the program nor `packets.toml` names a
model, an effort or an override
([ADR 0007](0007-capability-tiers-separate-work-from-models.md)). The program
refuses to run without a model there rather than fall back to a harness's own
default, and it reads back which model ran and says when it differs from the
one asked for. The selector may add to what the mechanics found and may not
remove a direct hit.

The privacy gate is default-deny for every repository, the city's rigs
included. A file enters a packet only when its repository is declared public,
or declared with an allow-list that names it, and only when the file is
tracked at the commit the cut pinned: an untracked or ignored file in a live
checkout never passes. Private material may enter a cut only when the cut's
output lands in a private place. Each cut names its destination, and the
destination is classified in `packets.toml` under the same default: one not
declared private, and one not classified at all, counts as public, and a
cut to it refuses private material. Naming a destination reads nothing of it.
The reason given for a private item is a template of its slice and kind, never
the selector's words. On a public destination, no text the program writes names
a repository that is not declared public, whoever brought the name in: the name
is templated, and a cut in which one would remain is refused. The public files
a packet carries are left as they are, since what they name is public already.

The selector runs on a read-confined harness, inside a staged workspace made
for the cut. The workspace holds the scan, each admitted repository's tracked
files at the pinned commit, and copies of the allow-listed private files when
the destination admits them, and it is removed at the end. No live checkout is
reachable from it. A harness whose read confinement is not shown is refused.

A repository the cut may not read can still hold readers of a renamed name.
For a repository that `packets.toml` opts in, the program searches its whole
tracked tree on the host and says in the packet only that such readers exist,
with no path and no content.

The reading lists and the derivation method stay in their own homes, and the
pack holds no copy of either. The selector reads a repository's reading list
where it lives, and the packet carries the method whole, from the file
`packets.toml` names, with the commit it carried. A design kind refuses to
build until that file is configured and clear of the gate.

The city's standing decisions are carried whole, as one record, with every
store ID redacted. They are not parsed into a newest decision for each kind.

Every cut is logged with its manifest. A miss is counted apart from waste: a
recall miss is material the design needed and the packet lacked, and a
precision miss is material the packet carried and the design never used. Each
is sliced by the kind of material and traced to every builder step that
caused it, and no figure sums the two. A miss closes as fixed only on a check
the program makes itself: a rerun whose pinned commits, for the repository the
fix belongs to, include the fix, with the installed program included when the
fix touches it, and whose manifest holds the item for a recall miss and omits
it for a precision miss; or, for a fix in the pack's own repository, a named
test that passes on a clean checkout at or after the fix.

## Consequences

The liaison no longer reads candidate files or the finished packet. It writes
a brief, runs one command and reads a summary of eight lines, so a cut costs
the same of its context however large the packet is. The mechanical part is
the same on every run and has tests; the part that varies is one bounded
model call on a pool the capacity card already meters.

The pack gains a program, so a merge that touches it needs the host's build
deployed before the command answers, and the liaison's prompt gains one
bullet that points to the skill. A city that cuts packets keeps a ledger, a
set of manifests and a misses log of its own, outside git and outside
scratch, and its `packets.toml` is part of what a miss can be traced to.

A design kind cannot be cut until the derivation method has its home and the
city names its file. That is a dependency of the design kinds alone; a
formulation does not need it. Because the pack carries no copy, a change to
the method or a reading list reaches the next cut without a change here.

When the model, tier or effort `capacity.toml` gives the `research` kind
changes, the selector follows the table with no change to this program, on
the harness the program already runs confined. A new harness is refused until
the program is changed to show its read confinement.

A fix is a hypothesis until a rerun or a test shows it, so a miss stays open
while its fix is unshown, and recurring causes are visible across packets
before they are fixed one packet at a time.
