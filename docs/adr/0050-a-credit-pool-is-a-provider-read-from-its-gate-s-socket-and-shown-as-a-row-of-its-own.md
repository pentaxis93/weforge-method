# 50. A credit pool is a provider read from its gate's socket and shown as a row of its own

Date: 2026-12-21

## Status

Proposed

It extends [ADR 0026](0026-a-city-s-capacity-is-its-subscriptions-burn-read-by-a-meter-shown-by-a-card-and-steered-by-the-mayor.md):
the table gains a reader, the readings a record, the card a row and the wake
three conditions, and every existing shape keeps its meaning.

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

The meter sends the gate one line, `{"op":"status"}`, and reads one line back.
The whole exchange, the connection included, runs within one bound of two
seconds, or what the meter or the card has left of its own, and a connection
that is not made in time is a `timeout`. An absent or refused socket is
`unreachable`, and an answer that is not a status is `shape`. The reply is
`{"ok":true,"data":{...}}`, and `data` must carry `remaining_micros`,
`burn_24h_micros`, `burn_7d_micros`, `basis`, `assumed_grants`, `burn_anomaly`
and `model_drift`. It may carry `daily_rate_micros`, `days_remaining_est` and
`anchored_at`, which a gate with no history has none of. Any other field is
ignored. The three conditions the wake tells (`burn_anomaly`, `model_drift` and
an exhausted `basis`) are the gate's to give: an answer without one is a
`shape` failure, never a reading with that condition taken to be clear. The
`basis` is `ledger-est`, `unconfigured` or `exhausted-402`; an answer with any
other value is a `shape` failure too, since the card and the wake would take
it for an ordinary balance.

A successful read is one more kind of line in `readings.jsonl`, a credit
reading, which carries the answer's figures in millionths of a dollar and the
time the gate answered as its gauge time. Lines of the other kinds, and the
failure line, are unchanged, and a reader of the record that knows only them
still reads each as it did. A credit reading's `basis` is `ledger-est`,
`unconfigured` or `exhausted-402`.

The card shows a credit pool as one row of its own: the estimate left, the
rate, the anchor and what the ledger flags, with no percent or projection.
Its JSON row has `kind` `credit`, where a window's has `window`, and a
`credit` object of the figures in dollars. The row's `kind` follows the
provider's reader, not whether a reading has come: a pool the gate has never
answered is a `credit` row in state `missing` with its failure and no figures,
and the card never makes a balance up for it. Rows of windows keep every field
they had.

The wake tells the Mayor, once for each turning on, of a pool whose gate has
latched on Google's 402, of a spike in its spend and of drift in its models. It
keeps a condition as it was while a reading is old or failed, since a stopped
meter is the wake's to tell as it already is, and counts a condition as clear
only on a valid reading that lacks it. A pool with no key yet is waiting on
the operator and is told by neither.

## Consequences

The Mayor sees the paid API's estimated balance and its pace beside the
subscriptions, and hears of its three conditions without the city spending
anything to find out. A city that names no credit pool sees no change.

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
accepted in commit `7f668a3ec15d040f41ab52b67a5bc1bc356b199b`). This record
decides the meter's side, and a change to the answer's fields is made there
first.
