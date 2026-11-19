# Hand release: closing a hand returns its bead open, unassigned and routed nowhere

Date: 2026-11-19. Slug: `hand-release`. Home: weforge-method.

This short spec stands for the expedited finding in weforge-method's scope,
"close hand's release routes the hand's bead to the hand agent, which starts
hands with no alias", with its comments, and for the role's rule that nothing
is ever routed to the hand agent, which the Mayor's fragment states. It holds no
design beyond them; the plan
([2026-11-19-hand-release.md](../plans/2026-11-19-hand-release.md)) makes the
choices the change needs and gives each its reason. The Mayor opened the change
on 2026-11-19 as an expedited fix, under the operator's guideline that a defect
that breaks the build loop is fixed promptly.

## Intent

Work reaches a hand by assignment to its alias alone, and nothing is ever routed
to the hand agent: a route to it starts sessions of the hand agent with no alias
and no person, and one of them claims the routed bead. Closing a hand must not
make such a route.

It does today. On 2026-11-18 and 2026-11-19, at every close of a hand whose bead
was open or in progress, `gc weforge-method close hand` released the bead, and
within about thirty seconds the bead carried a route to the hand agent and
sessions of the hand agent with no alias started, one claiming it. The released
bead keeps the claim's work metadata (its work branch, its working directory,
the claiming session's id and name, the claim's time, and after a session close
its continuation group and session affinity), and Gas City routes an open,
unassigned bead that keeps them back to the agent of the session that last
claimed it. During the same closes a session was started again under the hand's
alias, so the worktree's directory came back holding only session files and a
new session under the alias was left open. Each time the Mayor cleared it by
hand: closing the sessions, unsetting the route and the claim's keys. It is the
one condition that holds native-continuity's completion open.

When the change is done:

- Closing a hand returns each bead its alias holds, in progress or open, to open
  and unassigned with no route and none of the claim's work metadata or the
  charge's, and leaves a bead another session holds as it is.
- At no moment during the close does the bead stand open and unassigned while
  it still carries what Gas City routes by.
- A session started again under the alias while the close runs is closed by the
  close, and what it took is released again.
- No bead the close released is left routed to the hand agent when the close
  ends, and a test in the pack holds it.
- The command's help, the README, the Mayor's fragment and the ledger of
  departures from upstream say so.

## Non-goals

- Changing upstream's release, its orphan sweep or its routing; the pack keeps
  its departure in the ledger, and a request to upstream is a later change's.
- Sessions of the hand agent with no alias that start with nothing routed to it
  and no bead released, which the finding's comments also record; their cause
  is not the release, and they are a finding of their own.
- Changing when a hand is closed, how it is proved merged, or what else the
  close removes.
- Touching the live city's routes, sessions or beads: the change is the pack's,
  and the city takes it through the pin.
