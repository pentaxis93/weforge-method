# 21. The Mayor's interface is an MCP server in the pack, and Healthchecks is its first carrier

Date: 2026-11-08

## Status

Proposed

Amended 2026-11-15 by [ADR 0029](0029-the-operator-talks-with-a-liaison-which-brings-the-mayor-the-what-and-takes-a-proposal-first.md): a proposal reaches a running liaison before the carrier.

Amended 2026-12-23 by [ADR 0061](0061-a-city-s-integrations-and-its-autonomy-are-set-in-its-own-settings-file-and-the-program-that-performs-an-act-holds-its-cautious-default.md): the channel reads its ping file from the city's settings, records a proposal without one, and takes silence as consent only where the city sets a deadline.

Amended 2026-12-23 by [ADR 0066](0066-proposals-carry-their-needs-render-for-a-phone-and-support-one-read-only-report.md): a proposal carries what it needs of the operator, is rendered for a phone and is counted by one read-only report; the programs follow in a later change.

Amended 2026-12-28 by [ADR 0076](0076-the-liaison-is-the-operator-s-envoy-and-silence-never-gives-what-cannot-be-taken-back.md): a proposal that touches the operator's money, their accounts, a public commitment, or what cannot be undone is sent to wait, and silence does not pass it.

## Context

Every escalation the pack and Gas City made went to `human`, an inbox no
session reads. Fifteen messages stood unread on 2026-11-06, and when the
compute host's disk filled on 2026-11-05 nobody was told. The operator's
requirement is one escalation, declarative and reaching them wherever they
are: the operator does not approve work or hold finished work for a go, enters
by attaching to the Mayor's session, and is asked for a decision only when the
decision is a real judgement, with the options and their trade-offs set out.
Everything else writes to the Mayor, who resolves nearly all of it.

Three shapes of the Mayor's interface were weighed:

- An MCP server the Mayor loads, with a tool whose schema carries the
  proposal's framing, over one library that also runs as a command for the
  callers that are not sessions.
- An MCP server alone, with the watchdog sending directly from weforge-infra,
  which would implement the message twice.
- A command alone, with the framing left to the Mayor's prompt, which asks a
  model to keep a rule that a schema can enforce.

Three carriers were weighed: Healthchecks, which the operator already receives
on their phone, and ntfy and a Telegram bot, each a real message carrier but a
new service, a new app and a new credential to hold. Healthchecks has a cost: an
alert is a DOWN transition of a named check, so its title is the check's name,
the body's rendering belongs to the integration, and a second proposal while one
stands has to force a transition. It also gives the watchdog its hardest case
for free, since a dead-man's check alerts when the host that should ping it is
down.

The operator intends a remote work app on their phone and watch, through which
they see the city's state at a glance and act. That app will replace the
carrier, so the carrier must be easy to remove and the rest must not depend on
it.

## Decision

`weforge-channel` is one program in the pack with two faces over one library.
`weforge-channel serve` speaks MCP on standard input and output and offers one
tool, `escalate`. `weforge-channel escalate`, run as `gc weforge-method
escalate`, is the same escalation for a caller that is not a session, which is
the lifecycle's drill and nothing else.

The tool's schema enforces the proposal's framing: what the Mayor intends, at
least two options of which the first is its own, and why, unless the proposal
waits for an act only a hand outside the city can do. It also enforces the
deadline's floor of 24 hours. A proposal passes by lazy consensus, the lifecycle recorded in
weforge-commons' ADR 0016 (`docs/adr/0016-a-decision-that-needs-the-operator-is-a-proposal-that-passes-by-lazy-consensus.md`
in `rad:z4AwmzGV2fgzyck7sCvy8cwNqeJpY`). Each escalation is a bead labelled
`escalation` in the city's store, which is the proposal's record.

The carrier is one module behind `send(message)`, and it is the only code that
knows Healthchecks. A ping URL is a secret: it is read from the file an
environment variable names, handed to `curl` on standard input, and printed
nowhere.

The server offers its tool to the Mayor alone, by the `GC_TEMPLATE` that Gas City
sets in a session's environment, so a session that happens to load the same
project configuration is offered no tool. The city declares the server in its
own `.mcp.json`.

The watchdog is a pack order and the only other user of the carrier. It pings a
dead-man's check from a city that works, and carries the lifecycle's clock:
delivering a proposal whose ping failed, reminding the operator, telling the
Mayor what the operator said, and telling the Mayor when silence made a proposal
consent.

The bridge declares Gas City's order outcome, so that a scope's failure is
recorded in the order's events, and mails the Mayor once when the same error has
failed a scope on three runs in a row
([ADR 0020](0020-the-bridge-mirrors-a-scope-s-hub-to-its-forge.md)). Every other
sender of the pack mails the Mayor with `--notify`, and nothing is mailed to `human`.

An order runs in no session, so a mail an order sends is from `controller`.
Gas City takes as a sender only `human`, `controller`, an open session or a
configured named session, and refuses any other name, so an order cannot mail
under a name of its own. Mail sent with no sender is from `human`, which is
the operator. `controller` is the name Gas City reserves for its own
machinery, and the mail's subject says what it is about.

## Consequences

An escalation reaches the operator's phone as a DOWN alert, and the operator may
see an UP before it, because each proposal pings success and then `/fail`. How
the integration renders the body is the integration's setting.

When the app arrives it replaces the carrier module. The tool, the message, the
bead and the documents do not change. The server is the seat for the Mayor's
later tools, which join `escalate` without a new mechanism.

The server is loaded through the city's own `.mcp.json` because Gas City writes
that file only for MCP servers a pack declares under `mcp/`, and this pack
declares none. Gas City names the file as its own projection target for the
Mayor, so if a pack ever declares servers there, the city's server moves into
that projection and the file the city keeps is retired.

The city carries the configuration that points the channel at real checks: the
`.mcp.json`, the watchdog's two ping files, and the Mayor as the recipient of
every Gas City order that escalates. Until the city has it, the Mayor has no
tool and the watchdog has no check to ping, although the pack's senders already
mail the Mayor.
