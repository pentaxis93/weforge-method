# gemini-api, the paid Gemini API behind its gate

Reported, not yet shown by the live CLI: every fact here comes from the gate's
design (`gemini-api-credits`). The installed program is right where it differs:
check a fact a run depends on, and change this file by a change to WeForge
Method with how the difference was established.

This is the Gemini API paid for by the monthly Google Cloud credits of the
operator's subscription and a small prepay. It is not a harness Gas City
starts: it has no entry in the city's agent configuration, takes no coding-agent
work, and is reached by the `weforge-gemini` client, which talks to a gate on
the host. The gate's account holds the API key, which no session reads, prints
or copies, and keeps a ledger of every call. Its credit appears on the capacity
card as the Gemini API row.

## When to use it

- A script's model call, such as a packet's selection pass.
- A review by a model of another family when `gc weforge-method policy room`
  finds no provider with room.

Do not use it where the operator's own quota or a subscription covers the work
first. The city takes its models through flat-rate subscriptions while they have
room (the decision of 2026-12-05), and this route is the pool beside them, not
a way past a subscription that has room. Moving a workload onto it is the
Mayor's decision.

## A call

```sh
RUN="$(mktemp -d)" &&
cat "$DIR/review-prompt.md" "$DIR/spec-packet.md" |
  weforge-gemini generate "$MODEL" "review:spec" 16384 \
  > "$RUN/review.md" 2> "$RUN/call.json"
```

- The three arguments are the model, a short tag of what the call is for, which
  the ledger keeps, and the most tokens the answer may take, thinking included.
  The prompt is standard input, text alone.
- The answer goes to standard output. Standard error gets the call's line of the
  ledger: `id`, `cost_micros` (millionths of a dollar), `usage` and
  `model_version`, the model that Google says answered.
- A review counts as another family's only where the run's own record shows the
  model that ran: name the `model_version` in the review's report, not the model
  asked for.
- Use the answer only after the command exits `0`. On any other exit, standard
  error ends with the reason, and the answer is missing or cut short. Give each
  call a fresh directory, as `RUN` does, so that a file of an earlier call is
  not taken for this one's.

`weforge-gemini status` prints the figures the capacity card reads.

## When it fails

A reason that begins `refused:` is the gate's guard working, and nothing was
sent. Do not retry in a loop or look for a way round the gate.

- Google asked for payment: the credits and the prepay are spent. The call that
  found it out ends with `not answered: HTTP 402`, and the gate refuses every
  later one until the operator lifts its latch. The Mayor is told once. Say so
  on the item and take the work elsewhere, as when the gate has no key yet.
- Over a call's cap of US$1.50, at the most the call could cost: send less input
  or ask for fewer tokens.
- Over a day's cap of US$15, counting the last 24 hours and the calls under way:
  the call is sound, and there is room as earlier calls leave the 24 hours.
- No price for the model: do not swap in another model on your own judgment.
  Take the alternate from the source that names the model, or put the question to
  the Mayor.

Any other reason is a failure of the call or of Google's. A call that broke off
stays in the ledger at the most it could cost, since nobody can tell whether
Google billed it: read that figure as an estimate.

The gate sends no images, audio, files, tools, functions, response schemas or
streaming.

## Choosing the model

The city's table, `capacity.toml`, is the one place that sets which model each
kind of work runs on (the decision of 2026-12-13), and the model is the latest
version of its line (the decision of 2026-12-11): never a name taken from
memory, and never an older version kept for being known. The table does not yet
resolve the model for a call to this route, because model policy has not given
non-harness API work a place. Until it does, a caller takes its model from its
reviewed spec or its task's charge, and that source obeys the
latest-version rule and, on a magical working, the decision of 2026-12-05
below. Where neither names a model, put the question to the Mayor rather
than choosing.

The gate calls only the models it holds a price for, which is a price list and
not a choice of model.

On a magical working, the Escape Wheel's crafting circle, the decision of
2026-12-05 governs: model intelligence is not shortcut there, and the model is
chosen one by one for the working, not by cost or by what the credit has left.
