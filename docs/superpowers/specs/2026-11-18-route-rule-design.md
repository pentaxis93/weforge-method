# Route rule: a pin move alone leaves a proven pair proven

Date: 2026-11-18. Slug: `route-rule`. Home: weforge-method.

This short spec stands for the expedited finding of the same name in
weforge-method's scope and for the operator's decision it carries out. It holds
no design beyond them; the plan
([2026-11-18-route-rule.md](../plans/2026-11-18-route-rule.md)) makes the
choices the change needs and gives each its reason.

## Intent

The operator decided on 2026-11-18, at about 22:30Z, that the route-proof rule
no longer holds a model back, now, ahead of the change `declared-wiring`, which
replaces the rule as a whole. The decision is recorded on that change's epic in
the city's scope. A model's quality is measured by real builds' gates and by the
Mayor's reading of its record of parks and failures, and is not proven again at
each pin move. A pin move alone does not mark a model unproven. A provider still
gets a short smoke test when its harness, its model, its version or its effort
changes.

The reason the operator gave: while `declared-wiring` waits its turn, the old
rule has left every pair unproven at each pin move, and the city's second
subscription has done no work since 2026-11-17 06:49Z, though its model passed
its proof that day on the same harness, model, version and effort. An idle
subscription is the waste the city's capacity target exists to prevent. The
operator named the cost and accepted it: the wiring at the current pin goes
unchecked for that model, so a build may park where the model reads a prompt's
wiring differently; the gates show it, and the work goes to another model.

The capacity program still applies the old rule. `route show`, `route set` and
the capacity card count a pair proven only by a `route-proof` task opened after
the newest `route-audit` task, so each pin move that opens an audit leaves every
pair unproven: `route set` refuses the model, and the card calls it unproven.

When the change is done:

- A pair stays proven across pin moves once a proof of it passed.
- A pair is due a smoke test only when its harness, the harness's version, its
  model or its effort differs from what its newest passing proof recorded, and
  a passing proof records them. A different model is a different pair.
- `route show` and the card no longer call such a pair unproven, and say when a
  pair is due a smoke test and why.
- `route set` accepts a proven pair.
- The `pin` order's route audit stays, as information for the Mayor, and holds
  no pair back.
- The Mayor's role, in its Standing proofs section, says the same.

## Non-goals

- Replacing the route rule as a whole, declaring the wiring and authority as
  data, or checking them at every pack change: that is `declared-wiring`'s.
- Changing how a proving run is opened, slung, ended or rendered as temporary
  route entries, beyond what it records.
- Changing the `pin` order's move, its checks, or when it opens a route audit.
- Treating a provider's command override as part of the harness; the override
  keeps the refusals it has.
- Touching the live city's routes, state or table: the change is the pack's, and
  the city takes it through the pin.
