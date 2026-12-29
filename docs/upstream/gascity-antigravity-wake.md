# Gas City queued delivery to an idle Antigravity terminal

For gastownhall/gascity. Based on Gas City `main` at
`67a0c21ba0ca19de2e1cfdff4febe2906351aa60`.
[Patch](patches/gascity-antigravity-wake.patch).

## Reproduction

Start an Antigravity CLI session in tmux, let its first turn end, then
run `gc session nudge <session> "Answer ok"`. Watch the pane and the
dispatcher. A mail notice sent with `--notify` takes the same queued
delivery path.

In the original terminal observation on agy 1.5.20, the idle CLI rewrote
terminal modes about every 2.1 seconds without changing the displayed
screen. The composer showed `? for shortcuts` with an empty input line,
`esc to cancel` during a turn or menu, and no shortcuts hint over an
unsent draft. The patch tests the quiet check with recent terminal activity and with
an unreadable composer after the quiet window. The tmux tests check the
visible footer from idle, busy and draft screens.

## Issue text

> **Queued nudges can stall in an idle Antigravity tmux session**
>
> The queued dispatcher waits for three seconds of terminal quiet by
> default. An idle Antigravity CLI can emit terminal mode updates more
> frequently than that. tmux records them as activity even though the
> composer is waiting for input. The older-delivery fallback also needs
> a definitive turn reading, which tmux does not provide for this family.
>
> For the Antigravity family on tmux, use the agent pane's visible
> shortcuts footer for the quiet check. The footer starts with
> `? for shortcuts` when the observed composer is empty and ready.
> A draft, a running turn and an unreadable pane all hold delivery.
> Join wrapped screen rows before checking the last nonblank line.
> Other runtimes and unknown routes use their existing activity checks.
>
> The check is a snapshot. Input typed after it is read can race with
> delivery. A different CLI footer can also make the check hold.
