# 50. A credit pool is a provider read from its gate's socket and shown as a row of its own

Date: 2026-12-21

## Status

Proposed

It extends [ADR 0026](0026-a-city-s-capacity-is-its-subscriptions-burn-read-by-a-meter-shown-by-a-card-and-steered-by-the-mayor.md):
the table gains a reader, the readings a record, the card a row and the wake
one condition, and every existing shape keeps its meaning.

## Context

[ADR 0026](0026-a-city-s-capacity-is-its-subscriptions-burn-read-by-a-meter-shown-by-a-card-and-steered-by-the-mayor.md)
reads capacity as subscription windows: a percent used, a window and a reset.
The paid Gemini API is a different kind of capacity. It is a prepaid balance
spent by calls, with no window and no percent. Google answers no query for what
is left; what the city knows of it is its own ledger of what its calls cost.
That ledger and the API key are kept by a gate, a service of its own that every
call to the paid API goes through, so that a runaway script meets a cap before
it meets Google.

The meter must not hold or read that key: a reader that could would be a second
route to the paid API, outside the ledger. The gate also already answers a
`status` request without touching Google or its key. So the meter asks the gate
what the ledger says, and treats the answer as the gauge.

Two other forms were set aside. Fitting a balance into a window reading, with a
made-up window and a percent of the prepay, would show a spend as a pace and
send the Mayor's projections off a number that means nothing. A second program
for credit, apart from the meter, would give the card and the wake two readers
of one provider.

The gate is built and deployed from another repository, so what its `status`
answer carries is a contract between two repositories. This record decides the
pack's side of it.

## Decision

A provider whose table entry names the reader `credit-ledger` is a credit pool.
Its entry also names a `socket`, the Unix socket of its gate, and may name a
`label` for the card. A table that names the reader with no socket does not
load. The other readers and their shapes are as they were.

The meter asks the gate for its `status` as weforge-commons ADR 0043 gives the
exchange. An absent or refused socket is `unreachable`, no answer within two
seconds, or what the meter or the card has left of its own, is a `timeout`, and
an answer that is not a status is `shape`, never a reading with a field taken to
be zero or clear.

A successful read is one more kind of line in `readings.jsonl`, a credit
reading, which carries the answer's figures in millionths of a dollar and the
time the gate answered as its gauge time. Lines of the other kinds, and the
failure line, are unchanged, and a reader of the record that knows only them
still reads each as it did.

The card shows a credit pool as one row of its own. It gives the verified
remaining credit and the next expiry when the gate supplies them, or the
monthly pace from an older gate, beside the last day's spend.
Its JSON row has `kind` `credit`, where a window's has `window`, and a
`credit` object of the figures in dollars, with a `verified_credit` object
when the gate supplies a verified estimate. The row's `kind` follows the
provider's reader, not whether a reading has come: a pool the gate has never
answered is a `credit` row in state `missing` with its failure and no figures,
and the card never makes a balance up for it. Rows of windows keep every field
they had.

The wake tells the Mayor, once for each turning on, of a pool whose gate has
latched on Google's 402. It keeps the latch as it was told while a reading is old
or failed, since a stopped meter is the wake's to tell as it already is, and
counts it as clear only on a valid reading that lacks it. A pool with no key yet
is waiting on the operator and is told by neither.

## Consequences

The Mayor sees the paid API's pace beside the subscriptions, and hears of its
latch without the city spending anything to find out. A city that names no
credit pool sees no change.

The gate's `status` answer is now a dependency of the pack. A gate that drops
or renames a required field turns its pool's reading into `shape` failures, which
the wake tells as a stopped meter; the fields are not defaulted so that a
change of the answer can never pass as a quiet one. A consumer of the card's
JSON that selects rows by `kind` gets a credit row for a pool from its first
run.

The status exchange and the answer's fields bind the gate's repository and this
one, so they are recorded in weforge-commons, which holds the decisions that
bind more than one WeForge repository: ADR 0043, "A credit gate's status answer
carries its estimate under one of three bases, as the capacity meter reads it"
(`rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`,
`docs/adr/0043-a-credit-gate-s-status-answer-carries-its-estimate-under-one-of-three-bases-as-the-capacity-meter-reads-it.md`,
as amended on 2026-12-27). This record decides the meter's side, and a change to
the answer's fields is made there first.
