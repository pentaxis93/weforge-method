# gemini-api, the paid Gemini API's gate on Babbie

Reported, not yet shown by the live CLI: every fact here comes from the
design of 2026-12-18 (`gemini-api-credits`, weforge-infra), checked on no
installed version, because `weforge-gemini` reaches Babbie with that design's
deploy. Where `weforge-gemini --help` or `weforge-gemini status` differs, the
installed program is right: check a fact a run depends on, and change this
file by a change to WeForge Method with how the difference was established and
on which version.

This is the Gemini API paid for by the monthly Google Cloud credits of the
operator's subscription and a small prepay. It is not a harness Gas City
starts: it has no entry in the city's agent configuration, takes no coding-agent
work, and is reached by the `weforge-gemini` client, which talks to a gate on
Babbie. The gate holds the API key, which no session reads, prints or copies,
and keeps a ledger of every call. Its credit appears on the capacity card as
the Gemini API row.

## When to use it

- A script's model call, such as a packet's selection pass.
- A review by a model of another family when Antigravity's quota is short.

Do not use it where the operator's own quota or a subscription covers the work
first. The city takes its models through flat-rate subscriptions while they have
room (the decision of 2026-12-05), and this route is the pool beside them, not
a way past a subscription that has room. Moving a workload onto it is the
Mayor's decision.

## A script's call

```sh
weforge-gemini generate \
  --model "$MODEL" \
  --purpose "packet-builder:select" \
  --max-output-tokens 4096 \
  --system-file "$DIR/system.txt" \
  --input-file "$DIR/prompt.txt" \
  --json
```

- The prompt comes from `--input-file` or from stdin. `--raw-request <file|->`
  takes a structured request instead, of text only: `contents`,
  `systemInstruction` (the structured form of `--system-file`, so leave it out
  only to send no system prompt), `generationConfig` (including
  `responseMimeType`, `responseSchema` and `thinkingConfig`) and `tools[]`, each
  element of which holds only `functionDeclarations`. In `contents` and
  `systemInstruction` alike, beside text, a part may be a `functionCall` or a
  `functionResponse`, when the request declares functions.
- `--purpose` is required, a short tag of what the call is for, that the
  ledger keeps. `--caller` defaults to `$GC_ALIAS`, else `script`.
- `--json` prints one object: `request_id`, `model_requested`, `model_version`,
  `text`, `usage`, `estimated_cost_usd` and `estimated_remaining_usd`. Without
  it, the generated text goes to stdout.

## A hand's call, with the model recorded

```sh
RUN="$(mktemp -d)" &&
weforge-gemini generate \
  --model "$MODEL" \
  --purpose "review:spec" \
  --max-output-tokens 16384 \
  --system-file "$DIR/review-prompt.md" \
  --input-file "$DIR/spec-packet.md" \
  --receipt "$RUN/receipt.json" \
  > "$RUN/review.md"
```

A review is by a model of another family and counts as that family's only where
the run's own record shows the model that ran, not the model requested
(weforge-commons, ADR 0040). `--receipt` writes that record: read
`model_version`, Google's returned `modelVersion`, from the file, and name it in
the review's report. `weforge-gemini receipt <request_id>` prints the same
record later. `model_requested` is what was asked for and is not the record.

Give each call a fresh directory, as `RUN` does, because the shell creates or
empties the report before the command runs, and a fixed path can still hold a
report and receipt from an earlier call. The `&&` runs the call only once the
directory exists, so a failed `mktemp` never sends the report and receipt to
`/`. Use the report and the receipt only
after the command exits `0` and the receipt of that call holds a
`model_version`. On any other exit, the report is empty or partial and the
receipt, if there is one, records a refusal or failure, not a review.

Read-only helpers: `weforge-gemini status [--json]` (the gate's state: the
credit estimate, the spend of the last 10 minutes and 24 hours, the latch, the
active price catalog's version and the models it prices),
`weforge-gemini models [--count-only] [--check-drift] [--json]` and
`weforge-gemini receipt <request_id>`.

## Exit codes

- `0`: done.
- `1`: a runtime or upstream failure. The ledger and `weforge-gemini receipt`
  record the gate's outcome and what it booked, not what Google billed. After a
  timeout or an interrupted transfer the gate cannot know whether Google billed
  the call, so it books the worst-case cost: read that figure as an estimate,
  never as a confirmed charge.
- `2`: a usage or validation error in the command. Fix the command.
- `3`: the gate refused the call, before it reached Google. The refusal is the
  gate's guard working, so a run that gets exit status 3 does not retry in a
  loop and does not look for a way round the gate. It reads the refusal's
  `code` and acts on it:
  - `no-key`, `latched-402`: the route is not available. `latched-402` means
    Google answered HTTP 402, the credits and the prepay are spent, and calls
    are refused until the operator resumes the route, which is the operator's
    decision, by the prepared act `~/acts/gemini-api-resume.sh`. The Mayor is
    told once. Say so on the item and take the work elsewhere.
  - `rate-limit`, `spend-window-cap`: the call is sound, but another call
    needs a free slot or room under the rate or spend limit that applies.
    `rate-limit` means all 4 concurrent slots are in use or 15 requests have
    gone in the last minute; a slot or a minute clears it. `spend-window-cap`
    means this call's worst-case cost, added to what the last 10 minutes or
    the last 24 hours booked and to the calls in flight, would pass that
    window's cap. The 10-minute window clears in minutes; the 24-hour window
    may take much of a day.
  - `cap-exceeded`: the call is refused for one of two reasons. An output
    setting above the ceiling (32768 tokens): bring `--max-output-tokens`
    within it first. A worst-case cost above the single-call cap: send less
    input or ask for fewer output tokens.
  - `no-current-price`: the model has no price in force, so the gate cannot
    account for it and the model is not available through it. Do not swap in
    another model on your own judgment: take the alternate from the source that
    names the model (see "Choosing the model"), or put the question to the
    Mayor, and only then change `--model`.
  - `unsupported-input`, `feature-blocked`: the request holds something the
    route does not carry (see below). Remove it.
  - `too-large`: the request body, as serialized, is over the 4 MiB cap. Send
    less: a shorter prompt or system prompt, or fewer or smaller parts.

## What the route does not carry

The route takes text only. The gate refuses images, audio, video and files, and
server-side tools (`googleSearch`, `urlContext`, `codeExecution` and the like),
which would add tokens the request's size does not bound, and cached content,
for the same reason. Streaming and the Batch API are not offered. The only
tool is a function: `functionDeclarations` in `tools[]`, with `functionCall`
and `functionResponse` as the only parts besides text.

The gate's caps at the design: US$1.50 for one call, US$2.00 over 10 minutes and
US$15.00 over 24 hours, 15 requests a minute, 4 at once, a request body of
4 MiB, 8192 output tokens by default and 32768 at most, and a timeout of 180
seconds by default and 300 at most. A session cannot raise one; a change to a
cap is a deploy of weforge-infra. `weforge-gemini status` does not print the
caps. The deployed gate's `/etc/weforge/gemini-api.toml` holds the static
values in force, and where it differs from this paragraph, it is right.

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

The gate prices only models in its catalog, which is a price list and not a
choice of model, and checks weekly whether a newer version of a priced line has
appeared; when one has, the Mayor is told, and the source that names the model
moves, not the call.

On a magical working, the Escape Wheel's crafting circle, the decision of
2026-12-05 governs: model intelligence is not shortcut there, and the model is
chosen one by one for the working, not by cost or by what the credit has left.
