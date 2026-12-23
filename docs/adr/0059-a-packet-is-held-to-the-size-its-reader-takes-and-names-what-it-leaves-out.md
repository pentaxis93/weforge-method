# 59. A packet is held to the size its reader takes, and names what it leaves out

Date: 2026-12-23

## Status

Proposed

## Context

[ADR 0048](0048-the-liaison-cuts-a-packet-by-a-program-and-one-confined-selector.md)
has the program carry every direct hit and the selector order the rest without
cutting. Nothing held the result to what reads it. An app takes a bounded
number of files a prompt, and the conversation shares its window with them, so
a packet of every relevant file of a few repositories can be several times too
large to be used at all, even for a short question with no model.

These alternatives were declined:

- **Refusing a cut that is too large.** It leaves the cutting to whoever asked,
  by hand, which the program exists to end.
- **Splitting it into more parts.** The reader's window is the bound, not the
  size of one file.
- **Trimming without saying so.** The designer would take the packet for the
  whole and design against what it cannot see.
- **Letting the selector cut.** A model that drops what it judges unneeded
  leaves nothing to check the judgment by, and a cut without a model needs the
  same bound.
- **Counting with a model's own tokenizer.** It sends the packet's text,
  private material included, to another service to be counted.

## Decision

The program holds every packet to an estimated number of tokens for the whole
of it and to a number of files, which its help states. The estimate is made on
the host and leans high for text that is not ASCII.

The selector still orders and does not cut. The program takes files in that
order until the size is reached: the rules, the enforcing code and the direct
hits before anything else, so that a direct hit is now carried or named, never
dropped unsaid. Over the size, a file that more than one slice names is taken once, so
that the size is not spent twice on it and nothing carried is also listed as
unseen. A file that does not fit is listed as left out in the packet,
where the designer reads it, and in the manifest, and the summary says that the
packet was held to its size and names the largest sources. A cut that is over
its size before any file is refused.

## Consequences

A designer may have to ask for a file the packet names, and a question over
very large repositories may reach its reader with much of the enforcing code
left out. Such a question is narrowed, or cut for fewer repositories. A file
left out is a miss like any other, put down to the size, and a precision miss
does not close because the size left the item out.
