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
  `generationConfig` (including `responseMimeType`, `responseSchema` and
  `thinkingConfig`) and `functionDeclarations`.
- `--purpose` is required, a short tag of what the call is for, that the
  ledger keeps. `--caller` defaults to `$GC_ALIAS`, else `script`.
- `--json` prints one object: `request_id`, `model_requested`, `model_version`,
  `text`, `usage`, `estimated_cost_usd` and `estimated_remaining_usd`. Without
  it, the generated text goes to stdout.

## A hand's call, with the model recorded

```sh
weforge-gemini generate \
  --model "$MODEL" \
  --purpose "review:spec" \
  --max-output-tokens 16384 \
  --system-file "$DIR/review-prompt.md" \
  --input-file "$DIR/spec-packet.md" \
  --receipt "$DIR/review-receipt.json" \
  > "$DIR/review.md"
```

A review is by a model of another family and counts as that family's only where
the run's own record shows the model that ran, not the model requested
(weforge-commons, ADR 0040). `--receipt` writes that record: read
`model_version`, Google's returned `modelVersion`, from the file, and name it in
the review's report. `weforge-gemini receipt <request_id>` prints the same
record later. `model_requested` is what was asked for and is not the record.

Read-only helpers: `weforge-gemini status [--json]` (the gate's state, the
credit estimate and the caps in force), `weforge-gemini models [--count-only]
[--check-drift] [--json]` and `weforge-gemini receipt <request_id>`.

## Exit codes

- `0`: done.
- `1`: a runtime or upstream failure. The call may or may not have been billed;
  the ledger says, and `weforge-gemini receipt` shows it.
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
  - `rate-limit`, `spend-window-cap`: a cap over a short window; the call is
    sound, and waiting clears it.
  - `cap-exceeded`: the call would cost more than a single call may. Send less
    input or ask for fewer output tokens.
  - `no-current-price`: the model has no price in force. Choose another from
    the table.
  - `unsupported-input`, `feature-blocked`: the request holds something the
    route does not carry (see below). Remove it.

## What the route does not carry

The route takes text only. The gate refuses images, audio, video and files, and
server-side tools (`googleSearch`, `urlContext`, `codeExecution` and the like),
which would add tokens the request's size does not bound, and cached content,
for the same reason. Streaming and the Batch API are not offered. Only a
function declaration is allowed as a tool.

The gate's caps at the design: US$1.50 for one call, US$2.00 over 10 minutes and
US$15.00 over 24 hours, 15 requests a minute, 4 at once, a request body of
4 MiB, 8192 output tokens by default and 32768 at most, and a timeout of 180
seconds by default and 300 at most. A session cannot raise one; a change to a
cap is a deploy of weforge-infra. `weforge-gemini status` shows those in force.

## Choosing the model

The model comes from the city's table, `capacity.toml`, the one place that sets
which model each kind of work runs on, and it is the latest version of its line
(the decision of 2026-12-11): never a name taken from memory, and never an
older version kept for being known. The gate prices only models in its catalog
and checks weekly whether a newer version of a priced line has appeared; when
one has, the Mayor is told, and the table moves, not the call. Where the table
names no model for the route, put the question to the Mayor rather than
choosing.

On a magical working, the Escape Wheel's crafting circle, the decision of
2026-12-05 governs: model intelligence is not shortcut there, and the model is
chosen one by one for the working, not by cost or by what the credit has left.
