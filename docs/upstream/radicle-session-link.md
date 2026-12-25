# Radicle: the disconnect of a re-dial is dropped after an inbound session

A `radicle-node` whose last session with a persistent peer was inbound keeps
that session's link as inbound when it dials the peer again. It then drops
the disconnect of its own dial: the peer reads as connected, the node does not
dial again, and nothing more is fetched from it until one of the two nodes
restarts. Babbie's node and the peers it keeps dial each other: a reading of
its journal on 2026-12-20 found that 12 of the 13 stalls since 2026-12-14, in
keeping a second machine's copy of its repositories current, began this way. The fix belongs in Radicle's node. This
document holds what goes upstream, an issue to heartwood and the patch that
fixes it. Until a release has the fix, Babbie's node carries its two lines, a
departure that [the ledger](departures.md) lists.

## State

Prepared on 2026-12-20 with the reproduction, patch, and text below, and
cold-reviewed that day (see [the review](#the-review)). It is not posted:
entry 8 is still open at heartwood, and [one contribution is open at a
time](README.md#filing) to each project. No commit message is drafted.

**Its base.** heartwood (`rad:z3gqcJUoA1n9HaHKufZs5FCSGazv5`) `main` at
`e208dc9d`. On 2026-12-25 the patch applied with line offsets (`git apply
--check`) to `main` at `ca61c1ab` and to release 1.11.0, and the dialing paths
of both still did not set the link; it was not compiled or run on either. No
open issue or patch title on `seed.radicle.xyz` named this defect that day, by
a search of the titles its HTTP API lists.

## The reproduction

Two tests beside `persistent_peer_reconnect_success` in
`crates/radicle-node/src/tests.rs`, part of the patch below. Each drives one
service through an inbound session, its loss, and a re-dial:
`persistent_peer_reconnect_after_inbound_session`, where the re-dial is
established and then lost, and
`persistent_peer_redial_after_failed_dial_following_inbound_session`, where it
fails. Both fail on 1.10.3 and on `e208dc9d`. With the fix,
`cargo test -p radicle-protocol -p radicle-node --lib` passes on `e208dc9d`
(106 and 100 tests). The same state was reached with two `radicle-node` 1.10.3
processes on loopback; the issue's text gives the steps.

## The smallest fix

Two lines: the link is recorded when the node dials, in `Session::to_attempted`,
and when an outbound session is established, in the outbound branch of
`Service::connected`. The patch, with its two tests:

```diff
diff --git a/crates/radicle-node/src/tests.rs b/crates/radicle-node/src/tests.rs
index 067a61f3..056418f9 100644
--- a/crates/radicle-node/src/tests.rs
+++ b/crates/radicle-node/src/tests.rs
@@ -1344,6 +1344,79 @@ fn persistent_peer_reconnect_success() {
     amy.connected(*bob.nid(), bob.address(), Link::Outbound);
 }
 
+/// A persistent peer whose session was inbound is re-connected to by an outbound dial.
+/// The disconnection of that outbound connection must be handled like any other: the
+/// session is no longer connected, and the peer is dialed again.
+#[test]
+fn persistent_peer_reconnect_after_inbound_session() {
+    use indexmap::IndexSet;
+
+    let bob = Peer::bob();
+    let bob_connect = (*bob.nid(), bob.address()).into();
+    let mut amy =
+        Peer::amy_with(move |config| config.config.connect = IndexSet::from_iter([bob_connect]));
+    let reset = || {
+        DisconnectReason::Connection(Arc::new(io::Error::from(io::ErrorKind::ConnectionReset)))
+    };
+    amy.outbox().for_each(drop);
+
+    // Bob dials Amy, so Amy's session with Bob is inbound.
+    amy.connected(*bob.nid(), bob.address(), Link::Inbound);
+
+    // That connection drops, and Amy dials Bob, successfully.
+    amy.disconnected(*bob.nid(), Link::Inbound, &reset());
+    amy.elapse(service::MAX_RECONNECTION_DELTA);
+    amy.outbox()
+        .find(|o| matches!(o, Io::Connect(id, _) if id == bob.nid()))
+        .expect("Amy dials Bob after the inbound connection drops");
+    amy.attempted(*bob.nid(), bob.address());
+    amy.connected(*bob.nid(), bob.address(), Link::Outbound);
+
+    // Then the outbound connection drops.
+    amy.disconnected(*bob.nid(), Link::Outbound, &reset());
+
+    assert!(
+        !amy.sessions().connected().any(|(id, _)| id == bob.nid()),
+        "Amy no longer lists Bob as connected"
+    );
+    amy.elapse(service::MAX_RECONNECTION_DELTA);
+    amy.outbox()
+        .find(|o| matches!(o, Io::Connect(id, _) if id == bob.nid()))
+        .expect("Amy dials Bob again after the outbound connection drops");
+}
+
+/// A persistent peer whose session was inbound is dialed after that session drops, and the
+/// dial fails. The failure must lead to another dial.
+#[test]
+fn persistent_peer_redial_after_failed_dial_following_inbound_session() {
+    use indexmap::IndexSet;
+
+    let bob = Peer::bob();
+    let bob_connect = (*bob.nid(), bob.address()).into();
+    let mut amy =
+        Peer::amy_with(move |config| config.config.connect = IndexSet::from_iter([bob_connect]));
+    let reset = || {
+        DisconnectReason::Connection(Arc::new(io::Error::from(io::ErrorKind::ConnectionReset)))
+    };
+    amy.outbox().for_each(drop);
+
+    amy.connected(*bob.nid(), bob.address(), Link::Inbound);
+    amy.disconnected(*bob.nid(), Link::Inbound, &reset());
+    amy.elapse(service::MAX_RECONNECTION_DELTA);
+    amy.outbox()
+        .find(|o| matches!(o, Io::Connect(id, _) if id == bob.nid()))
+        .expect("Amy dials Bob after the inbound connection drops");
+    amy.attempted(*bob.nid(), bob.address());
+
+    // The dial fails before a session is established.
+    amy.disconnected(*bob.nid(), Link::Outbound, &reset());
+
+    amy.elapse(service::MAX_RECONNECTION_DELTA);
+    amy.outbox()
+        .find(|o| matches!(o, Io::Connect(id, _) if id == bob.nid()))
+        .expect("Amy dials Bob again after the failed dial");
+}
+
 #[test]
 fn maintain_connections() {
     // Peers Amy starts out connected to.
diff --git a/crates/radicle-protocol/src/service.rs b/crates/radicle-protocol/src/service.rs
index 6304eb95..c5b53547 100644
--- a/crates/radicle-protocol/src/service.rs
+++ b/crates/radicle-protocol/src/service.rs
@@ -1282,6 +1282,7 @@ where
 
         if link.is_outbound() {
             if let Some(peer) = self.sessions.get_mut(&remote) {
+                peer.link = link;
                 peer.to_connected(self.clock);
                 self.outbox.write_all(peer, msgs);
             }
diff --git a/crates/radicle-protocol/src/service/session.rs b/crates/radicle-protocol/src/service/session.rs
index 4e896075..760cf816 100644
--- a/crates/radicle-protocol/src/service/session.rs
+++ b/crates/radicle-protocol/src/service/session.rs
@@ -257,6 +257,7 @@ impl Session {
             return false;
         }
         self.state = State::Attempted;
+        self.link = Link::Outbound;
         self.attempts += 1;
 
         true
```

## The issue's text

````markdown
# node: a persistent peer's session keeps `Link::Inbound` after the node re-dials, so disconnects of the re-dial are dropped and no further re-dial follows

## What happens

Our two nodes list each other in `node.connect`. About once a day, both end up
listing the other as connected (`rad node status` shows ✓), but no TCP
connection exists between them. Neither node dials the other again, and
`rad sync --fetch --seed <nid>` between them fails with "peer disconnected
before fetch could start". The state lasted up to 17 hours, and each time we
cleared it by restarting one node.

The node that re-dialed logs `Connected to <nid> (...) (Outbound)` and then no
`Disconnected from <nid>` for that peer. At DEBUG level it logs, every 30
seconds, `Disconnecting unresponsive peer <nid>..` followed by
`Peer <nid> is not connected: ignoring disconnect`.

Expected: when a persistent peer's connection or dial ends, the session leaves
`Connected`/`Attempted`, and the node dials the peer again after its back-off.

The observations are on radicle-node 1.10.3 (7e1cb406). The source trace below
is on `main` (e208dc9d), where the defect is unchanged.

## Cause

`Service::disconnected` ignores a disconnection whose link differs from the
session's (`crates/radicle-protocol/src/service.rs`, in `disconnected`):

```rust
// In cases of connection conflicts, there may be disconnections of one of the two
// connections. In that case we don't want the service to remove the session.
if session.link != link {
    return;
}
```

A session's link is set when the session is created, and in the inbound branch
of `Service::connected` (`peer.link = link`). Nothing sets it when the node
dials: `Service::reconnect`, `Service::attempted` / `Session::to_attempted` and
the outbound branch of `Service::connected` leave it unchanged.

So when a persistent peer's last session was inbound, the node re-dials with
`session.link == Link::Inbound`. The wire reports the end of that dial with
`Link::Outbound`, whether the dial fails (`Wire::cleanup`, or the synchronous
dial error in `Io::Connect`) or the established connection is lost
(`handle_error`'s `TransportDisconnect`, or `handover_transport`).
`Service::disconnected` returns early for each of these. Fetches from the peer
are not cancelled, the session is not moved to `Disconnected`, and nothing
schedules a re-dial, because persistent maintenance retries only `Disconnected`
sessions. A failed dial leaves the session `Attempted`, and a lost connection
leaves it `Connected`. `disconnect_unresponsive_peers` then asks the wire to
disconnect a transport it has already removed, and the wire ignores the request.

The node does not dial again on its own. The session recovers only when the
peer's dial is accepted as inbound, because the inbound branch of `connected`
resets the link and state.

When the two nodes dial each other, both can be left in this state at once.
A has the lower NID.

1. B re-dials A after a session that A had dialed. B's session for A keeps
   `Link::Inbound` while its connection is outbound. A's session for B is
   inbound, correctly.
2. That connection is lost. A detects the loss while B still has the
   transport marked connected.
3. A re-dials, and the handshake completes on A's side. B prefers its existing
   outbound transport and closes A's new connection as a conflict. A's session
   still has `Link::Inbound`, so A drops the disconnect.
4. B detects the loss of the old transport. Its session's link is stale too, so
   it drops that disconnect.

Both services stay `Connected`, and neither dials. On 1.10.3, step 2's ordering
came easily, because a node there noticed a peer's FIN only when a later write
drew a reset. The gap was 60 to 90 seconds in our logs. On `main`, 2f930e35
terminates a transport on read EOF. So this ordering needs a loss that sends no
FIN to B, such as a path failure, but the stale link and the dropped disconnects
are unchanged. If B detects the loss before it resolves the conflict, it accepts
A's dial and the pair recovers. If A's dial fails before its handshake completes,
A stays `Attempted` rather than ✓, but still never dials again.

## Reproduction

The two tests in the patch fail on `main` and pass with it. Each drives a single
service through an inbound session, its loss, and a re-dial:

- `persistent_peer_reconnect_after_inbound_session`: the re-dial is
  established, then lost.
- `persistent_peer_redial_after_failed_dial_following_inbound_session`: the
  re-dial fails.

We also reached the two-node state on 1.10.3 with two `radicle-node` processes
on loopback. A listens on `:18776` and B on `:18777`. A dials B through relay R2
(`socat TCP-LISTEN:18797,fork TCP:127.0.0.1:18777`), and B dials A through relay
R1 (`socat TCP-LISTEN:18786,fork TCP:127.0.0.1:18776`). Each lists the other,
through its relay, in `node.connect`. Killing a relay's forked child cuts the
TCP connection it carries, and stopping the listener stops dials in that
direction.

1. With R2 stopped and R1 up, start A and then B. B's dial reaches A through
   R1.
2. Stop R1, start R2 and restart A. A's dial reaches B through R2, so B's
   session for A is inbound.
3. Stop R2 and start R1. Once B detects the end of the R2 connection, it re-dials
   through R1. A accepts the dial and closes its own old session as a conflict.
   B's session now shows the inbound arrow (↘) while B dialed.
4. Start R2. Cut the R1 connection, keeping R1 listening, and push to a
   repository on A so that A writes first. On 1.10.3 that made A detect the loss
   before B did. A logged `Connected to B (...) (Outbound)`, B logged `Closing
   conflicting session with A..`, and then neither logged `Disconnected from`
   for the other.
5. Five minutes later, both `rad node status` lists still showed the other as
   connected and `ss` showed no connection between them. B's
   `rad sync --fetch --seed A` failed, although both relays were listening.
6. Restarting A cleared it, because its fresh dial reached B as inbound.

## Fix

Record the link when the node dials and when an outbound session is
established:

```diff
--- a/crates/radicle-protocol/src/service/session.rs
+++ b/crates/radicle-protocol/src/service/session.rs
@@ impl Session {
         self.state = State::Attempted;
+        self.link = Link::Outbound;
         self.attempts += 1;
--- a/crates/radicle-protocol/src/service.rs
+++ b/crates/radicle-protocol/src/service.rs
@@ where
         if link.is_outbound() {
             if let Some(peer) = self.sessions.get_mut(&remote) {
+                peer.link = link;
                 peer.to_connected(self.clock);
```

`to_attempted` covers both traces. The assignment in `connected` keeps an
established outbound session correct on its own, since the wire proceeds with a
dial even when `attempted` declines the transition.

The conflict guard keeps its purpose. Suppose an inbound connection arrives while
a dial is pending:

- **The dial wins.** The wire rejects the inbound token, and the service hears
  nothing.
- **The inbound connection wins.** The pending dial's eager `Conflict`
  disconnect now matches the session. It emits `PeerDisconnected` and queues a
  wakeup, and `connected(Inbound)` then sets the link to `Inbound`, so the
  wakeup dials nothing. The service already does the same for a session it
  created by dialing.

`cargo test -p radicle-protocol -p radicle-node --lib` passes on `main` with the
patch. A wire-level test that forces each conflict ordering against a pending
re-dial would cover more than these service tests do. We have not written one.
````

## The review

A session that wrote none of it, on `gpt-6.2-sol` at high effort and
read-only, reviewed the issue and patch on 2026-12-20. It confirmed the defect
and the fix, and found that the fix tears down no live session in any ordering
of a connection conflict. The corrections it asked for are applied: the timing
condition for the state in which both nodes are stale, that main's `2f930e35`
now notices a peer's FIN on read, the sequence through the relays, claims
qualified to what was observed, and what each of the two assignments does. It
suggested a wire-level test that forces each conflict ordering against a
pending re-dial; that test is not written, and the issue says so.

## The city's copy

Babbie's node is the packaged `radicle-node` 1.10.3 with the two lines applied,
without the tests, as `modules/radicle/stale-session-link.patch` of
pentaxis93-nix-config (`rad:z4CJuBukmtGdmNLCdVSGj5dRAWn5s`, merged at
`5a49b5a0`): a package override, which that repository's node, its system path
and the unit that keeps the second machine's copy all take. Babbie has run it since 2026-12-24 15:45Z.
The lines sit at other offsets in 1.10.3, and its `to_attempted` differs from
`main`'s, so the copy is made against 1.10.3. It goes when the host takes a
release that has the fix. Release 1.11.0 does not.

Whether the stalls have ended is not yet proved: on 2026-12-25 the patched node
had run for less than a day. A lab of two nodes on loopback, joined through
relays so that one side of a connection can be reset, showed the difference on
1.10.3. Without the patch (2026-12-22) the node whose dial the peer refused
listed the peer as connected, over an inbound link and with no TCP connection,
and ignored a disconnect. With it (2026-12-25) the node recorded its dial as
outbound, handled the end of the dial once it noticed it, and dialed again. A
patched node can still list a refused dial as connected for some time, until
1.10.3 notices that the peer closed it; one run saw this last about 70 seconds.

## The package's test

The package's build runs heartwood's own tests, and under load
`rad_patch_merge_unauthorized_branch` can fail: it pushes before Alice knows
that Bob seeds the repository. Without the stale-link patch it failed 8 of 112
runs under load, and with a wait for that route added, 294 of 294 runs passed.
The city's copy carries the wait as
`modules/radicle/merge-test-waits-for-seed.patch`, merged with the other at
`5a49b5a0`. It has since been rewritten to take the place of the test's
`converge` call, where the 294 runs had the wait added after it.

Nothing is owed upstream for it. heartwood's `main` has had the same wait since
`84a6d6bf` (2026-12-21, "cli: Wait for Bob to seed the patch repository"), and
release 1.11.0 has it. The city's copy of the wait goes when the host takes
1.11.0 or later. It must be taken out in that same change: a dry run of the
patch on 1.11.0 with `patch -p1` puts the wait, with fuzz, into another test.
