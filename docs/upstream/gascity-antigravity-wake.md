# Gas City: a queued nudge reaches an idle Antigravity session

For gastownhall/gascity. **Not ready to post**: the filing text has had no cold
review.

## What happens

A nudge to a session on the antigravity provider is queued, as is the notice of
a mail sent with `--notify`. The dispatcher delivers a queued nudge once the
session's terminal has been silent for the quiescence window, 3 seconds
(`pollerSessionIdleEnough`, `defaultNudgePollQuiescence`). It takes the silence
from tmux's `#{window_activity}`.

An idle Antigravity CLI is never silent that long. Every 2.1 seconds it writes
the same 15 bytes, `ESC[?2004h ESC[>4;2m`, which turn bracketed paste and key
reporting on again. The screen does not change, but tmux counts any output as
activity. The nudge is therefore held at every tick, and waits until a person or
an immediate nudge opens a turn.

`cmd/gc/idle_tracker.go` meets the same fault for Claude, whose status line
repaints while it idles, and answers it for the idle timeout alone.

## Reproduction

On Gas City 1.5.1 and agy 1.5.20 (2026-12-26), with the supervisor's dispatcher:

1. Start a session on the antigravity provider and let its first turn end.
2. Run `gc session nudge <session> "Answer ok"`.
3. Watch the session's pane and the supervisor's log.

In 35 seconds the pane did not change, the time since the window's last activity
never passed 2 seconds, and each tick logged
`cmd=nudge-dispatch-tick route=skip reason=not-delivered`. A mail sent with
`--notify` in a second idle spell waited in the same way. A nudge with
`--delivery immediate`, which does not ask for silence, opened a turn at once.

`TestPollerSessionIdleEnoughReadsAntigravityFooter` holds the case without a
terminal: sessions active one second ago and, with a draft, a minute ago, with
the footers agy shows.

## The fix

[`nix/gascity-antigravity-wake.patch`](../../nix/gascity-antigravity-wake.patch),
and [the same change on the main
line](../../nix/gascity-main/gascity-antigravity-wake.patch): for a session of
the antigravity family, the footer alone decides. The gate opens when the last
line of the pane starts with `? for shortcuts`, and the activity clock is not
read. tmux reports activity in whole seconds, so a write every 2.1 seconds can
read as 3 seconds old, and a clock left beside the footer would now and then
open the gate on a draft or a running turn.

agy shows that hint only while its composer is empty and no turn runs:

| The session | The last line starts with |
|---|---|
| waits for input | `? for shortcuts` |
| runs a turn, or has a menu open | `esc to cancel` |
| holds a message queued behind a turn | `Press up to edit` |
| holds text a person has typed and not sent | nothing |

So the sign keeps the dispatcher from typing into a running turn or a person's
half-typed line. Sampled about every 50 ms through turns that called a tool,
the hint did not appear before a turn's end. A pane that cannot be read, or
whose footer says anything else, holds the nudge. A release of agy that words
the hint otherwise therefore brings the wait back, and types nothing where it
should not.

In v1.5.1 `Peek` reads the pane that has the focus, while a nudge is typed into
the agent's pane. In a session a person has split, another pane showing the same
hint would open the gate on a draft or a running turn behind it. So on the
release line `Peek` reads the agent's pane, as a nudge does; `main` reads the
pane it marked as the agent's when it started the session.

Two limits remain. The footer is read before gc claims the nudge and types it,
and not again while tmux waits its turn to type, so a line a person begins in
between goes out with the nudge. A session made from the provider alone, with no
agent, names no family: it is judged by the clock as before, which an idle agy
seldom passes.

With the patch, on an agy session on 2026-12-26: a nudge queued to a session
idle for 10 seconds opened a turn after 8; one queued during a turn waited for
its end and opened the next; and a mail's notice waited 40 seconds behind an
unsent line, leaving it as it was, and opened a turn 7 seconds after the line was
cleared. The session ran a Claude model, `claude-sonnet-5-5-low`. The footer and
the gate do not depend on the model, and turns on `gemini-4-hydrogen-low` showed
the same footer that day.

A nudge queued during a turn does not always wait for the gate. gc's
`gascity-nudge-drain` hook runs before each model call, so where the turn calls
the model again it may take the nudge into that turn, and no turn of its own
opens. Seen on 2026-12-27, in a turn that waited on a command.

The hint also shows for about 3 seconds while a session starts, before agy runs
the prompt it was started with. A line typed in that moment does not displace the
prompt: agy ran the prompt first and the line after it.

Two other readers of the same clock are left as they are, since neither is the
nudge's path. The execution backstop (`sessionIsQuiet`, 90 seconds) never finds
a pool session on agy quiet, and the idle timeout never finds one idle.

## The issue text

> **nudge: a queued nudge never reaches an idle Antigravity session**
>
> The dispatcher holds a queued nudge until the session's terminal has been
> silent for 3 seconds. An idle Antigravity CLI (1.5.20) writes the same 15
> bytes, `ESC[?2004h ESC[>4;2m`, every 2.1 seconds, and tmux counts them as
> `window_activity`, so `pollerSessionIdleEnough` answers false for as long as
> the session idles. `gc mail send --notify` waits in the same way.
> `idle_tracker.go` already meets a repainting idle screen, for Claude's idle
> timeout. We carry a patch against v1.5.1, which also applies to `main` at
> `ffd9f6b0` with its context adjusted: for the antigravity family the gate reads
> the pane in place of the clock, and opens when the pane's last line starts with
> agy's `? for shortcuts`, which it shows only for an empty composer with no turn
> running. On v1.5.1 it also has `Peek` read the agent's pane of a split session,
> as `main` already does.
