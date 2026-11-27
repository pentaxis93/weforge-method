# Radicle: an inventory's seeding policies are read in one transaction

WeForge's seed runs `radicle-node` 1.10.3. In the city-performance reading
of 2026-11-26 its `service` thread took about a core of `metal-1`, most of
it in file calls to the guest's state share over virtiofs, and a part of
those calls was `policies.db`, read in a transaction of its own for each
repository of every inventory a connected peer announced. The seed's own
change, seed-core in weforge-infra, removed most of that work by peering
with three static seeds, and moved the node's databases onto a volume
inside the guest; what is left on the share is these reads' path checks.
The fix belongs in Radicle's node. This document holds what goes upstream:
an issue to heartwood, and the patch that fixes it.

## The issue and its patch

**State:** posted on 2026-11-27. The patch is
`ecd3b9f972dfe8f10fe2a300fb1dd444c7d7008c` (its one revision has the same
id, head `8481b634` and base `8b053320`), and the issue that names it is
`1e87c78eb9029081944f6744e34529fe77383565`; both were read back from
`iris.radicle.xyz`'s HTTP API that day (see [Filing](#filing)). They were
drafted the same day with the reproduction, the patch and the text below,
and cold-reviewed by a session that wrote none of them, which approved
them with changes; those are applied (see [the review](#the-review)).
No other contribution goes to heartwood from this repository until they
have had their response; a revision of this patch or a reply to its
review is part of this one, and is posted as [Filing](#filing) says.

**Its base.** heartwood (`rad:z3gqcJUoA1n9HaHKufZs5FCSGazv5`) main at
`8b053320`, the head `seed.radicle.xyz` served on 2026-11-27. The code
below is the same in 1.10.3. No open issue or patch there names these
reads, by a search of that seed's HTTP API the same day.

**The failure, in the code.** When a connected peer announces its
inventory, `Service::handle_announcement`
(`crates/radicle-protocol/src/service.rs:1576`) calls
`self.policies.is_seeding(id)` for each repository in it, to decide what
to fetch. `sync_routing` (`:2083`), which runs just before, calls it again
for each repository newly routed to that peer; the branch that call
guards holds only a TODO, so it decides nothing. `Config::is_seeding` is
`Store::seed_policy`, one prepared `SELECT` on `policies.db` outside any
transaction, so each call is a read transaction of its own: SQLite takes
the shared lock, looks for a hot journal by path (`policies.db-journal`
and `policies.db-wal`), reads the database header and releases the lock.
An inventory holds up to `INVENTORY_LIMIT`, 2,973 repositories. The cost
is the connected peers that announce times the size of their
inventories, twice over for repositories new to the routing table.

**The failure, on the seed.** From weforge-infra's records
(`rad:z4UfkCMB1pmskpWMQUutj8yr7aLF3`): "The seed's continuous core" in
`docs/evidence/2026-11-city-performance-host-reading.md` (`2e469a0`), and
`docs/evidence/2026-11-seed-core.md` (`fa6bac1`).

- On 2026-11-26 at 21:06, with 17 peers, dynamic peering and
  `/var/lib/radicle/node` on virtiofs, the `service` thread ran 22.85 s of CPU in 30 s, 15.12 s of it in the
  kernel. A one-second `strace` of the thread showed a pattern of seven
  calls, the locks, the stats and the header read, repeated on
  `policies.db` once per read transaction, 1,083 times in that second;
  over 10 seconds its `fcntl` count gives about 270 a second. Most of the
  thread's other calls went to `node.db`, for the routing table's churn,
  which is not this issue.
- An hour later, with 18 sessions, a minute of the node's events held 8
  inventory announcements, six of them at the limit, and a 3-second trace
  of the thread found 3 reads of `policies.db`: the reads come in bursts,
  at connected peers' announcements. The record does not say whether the
  21:06 reading's peers announced at the limit.
- On 2026-11-27, with the node's static peering and its databases on a
  volume inside the guest, each read transaction on `policies.db` still sent six requests to the
  host: each of its two path checks crosses three of the share's
  directories before the volume. Counted by the FUSE tracepoint, they come
  in bursts such as 481 in one second, at an inventory announcement from
  a connected peer.

On local disk the same reads cost CPU and system calls rather than round
trips, so the cost shows most where storage is slow or remote, and on a
node connected to several large seeds.

**The failure, on upstream's scaffolding.** A test beside the inventory
tests in `crates/radicle-node/src/tests.rs`, `inventory_policy_reads`. It
connects Amy to Bob, has Bob announce inventories of 10, 100 and 1,000
repositories that Amy does not seed, and counts the transactions Amy's
policy store begins while she handles each. It counts through SQLite's
trace hook on the store's connection: every statement that starts while
the connection is in autocommit mode begins a transaction, whether a
`BEGIN` or a statement that is its own. Reaching the connection takes a
test-only accessor, `Store::connection`, under the `test` feature, and
`sqlite` as a dev-dependency of `radicle-node`, for its `ffi`. The test
requires that the count not depend on the inventory's size. With the
test alone on the base (`a8e3f72a`, branch `policy-reads-repro` of the
working clone):

```text
cargo test -p radicle-node --lib inventory_policy_reads
```

fails with `policy store transactions per inventory size: [(10, 20),
(100, 200), (1000, 2000)]`: two transactions per repository, the loop's
and `sync_routing`'s. It was run on `compute-1` through the compute
client, with upstream's pinned toolchain, 1.98.0.

**The fix.** Two commits. The first, `protocol/service: Read an
inventory's seeding policies in one transaction`, is the fix.
`Store::read` runs the reads it is given in one transaction, through the
crate's own `sql::transaction`. `Config::seeded` returns the
repositories, out of those given, that `is_seeding` holds seeded, the
default policy included, all inside one `Store::read`. The inventory loop
asks it once, before the loop, and checks the set. The call in
`sync_routing` is removed and its TODO kept; with it goes that place's
`expect`, which could only panic on a store error. A test in `config.rs`,
`seeded_applies_the_default_policy`, checks `seeded` against `is_seeding`
under both default policies, with one repository seeded, one blocked and
one unlisted. The second commit, `node/test: Count policy store
transactions per inventory announcement`, is the reproduction above,
which passes with the first: `[(10, 1), (100, 1), (1000, 1)]`.

The transaction holds the same prepared statement per repository as
before; what goes is each one's lock, path checks and header read.
Reading the whole `seeding` table once instead would make one statement
of it, but would cost a node that seeds many repositories a scan of all
of them at every small announcement. The Service's subscription `Filter`
is a bloom filter of the seeded repositories, so it cannot decide a fetch
alone, and it is rebuilt only on an unseed through the Service, not when the
store is written without it; a cache of the policies in the Service
would need the same invalidation. In journal mode `delete` the shared
lock is held for the loop's reads, so a writer such as `rad seed` can wait
that long, within its six-second busy timeout. WAL for `policies.db` would
remove the hot-journal checks but keep a transaction per repository, and
is not part of this.

**Checked**, on `compute-1` with toolchain 1.98.0. On the first commit
alone (`081f3ccc`): `cargo fmt --all -- --check`; `cargo clippy -p radicle
-p radicle-protocol -p radicle-node --all-targets --features
radicle/test,radicle-node/test -- -D warnings`; `cargo test -p radicle
--lib policy` (10 passed); `cargo test -p radicle-protocol` (106 passed);
`cargo test -p radicle-node --lib` (94 passed). On both commits
(`cd602edc`): the same `fmt` and `clippy`, `cargo test -p radicle --lib
policy` and `cargo test -p radicle-node --lib` (95 passed, the new test
among them). The test alone on `8b053320` (`a8e3f72a`, branch
`policy-reads-repro`) fails as above.

The first commit, `9ca1bbae` as posted, with its message:

```text
protocol/service: Read an inventory's seeding policies in one transaction

When a connected peer announces its inventory, the service checked the
seeding policy of each repository in it with `Config::is_seeding`, and
`sync_routing` checked it again for each repository newly routed to
that peer. Each check is one statement outside a transaction, so each
is a read transaction of its own on the policy store: SQLite takes and
releases its lock, checks for a hot journal and reads the database
header again, every time. An inventory holds up to `INVENTORY_LIMIT`
(2973) repositories, so a node connected to large seeds runs thousands
of read transactions per announcement. Where storage is slow, as on a
network file system, each costs file system round trips.

`Config::seeded` now reads the policies of the whole inventory in a
single transaction, through `Store::read`, which runs any reads in one.
The check in `sync_routing` decided nothing, as the branch it guarded
was empty, and could only panic on a store error; it is removed and its
TODO stays.

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
```

```diff
diff --git a/crates/radicle-protocol/src/service.rs b/crates/radicle-protocol/src/service.rs
index a544debf..1dae5087 100644
--- a/crates/radicle-protocol/src/service.rs
+++ b/crates/radicle-protocol/src/service.rs
@@ -1563,6 +1563,12 @@ where
                 // Here we handle the special case where the inventory we received is that of
                 // a connected peer, as opposed to being relayed to us.
                 if let Some(sess) = self.sessions.get_mut(announcer) {
+                    // An inventory can hold thousands of repositories, so their seeding
+                    // policies are read in one transaction, rather than one each.
+                    let seeded = self.policies.seeded(message.inventory.as_slice()).expect(
+                        "Service::handle_announcement: error accessing seeding configuration",
+                    );
+
                     for id in message.inventory.as_slice() {
                         // If we are connected to the announcer of this inventory, update the peer's
                         // subscription filter to include all inventory items. This way, we'll
@@ -1573,9 +1579,7 @@ where
 
                         // If we're seeding and connected to the announcer, and we don't have
                         // the inventory, fetch it from the announcer.
-                        if self.policies.is_seeding(id).expect(
-                            "Service::handle_announcement: error accessing seeding configuration",
-                        ) {
+                        if seeded.contains(id) {
                             // Only if we do not have the repository locally do we fetch here.
                             // If we do have it, only fetch after receiving a ref announcement.
                             match self.db.routing().entry(id, &nid) {
@@ -2080,14 +2084,8 @@ where
                     debug!(target: "service", "Routing table updated for {rid} with seed {from}");
                     events.push(Event::SeedDiscovered { rid, nid: from });
 
-                    if self
-                        .policies
-                        .is_seeding(&rid)
-                        .expect("Service::process_inventory: error accessing seeding configuration")
-                    {
-                        // TODO: We should fetch here if we're already connected, case this seed has
-                        // refs we don't have.
-                    }
+                    // TODO: If we're seeding this repository, we should fetch here if we're
+                    // already connected, case this seed has refs we don't have.
                     synced.added.push(rid);
                 }
                 InsertResult::TimeUpdated => {
diff --git a/crates/radicle/src/node/policy/config.rs b/crates/radicle/src/node/policy/config.rs
index ec673d51..47b18bdc 100644
--- a/crates/radicle/src/node/policy/config.rs
+++ b/crates/radicle/src/node/policy/config.rs
@@ -72,6 +72,23 @@ impl<T> Config<T> {
         self.seed_policy(rid).map(|entry| entry.policy.is_allow())
     }
 
+    /// Get the repositories, out of the given ones, that are seeded.
+    /// The store is read in a single transaction, however many repositories are given.
+    pub fn seeded<'a>(
+        &self,
+        rids: impl IntoIterator<Item = &'a RepoId>,
+    ) -> Result<HashSet<RepoId>, Error> {
+        self.store.read(|_| {
+            let mut seeded = HashSet::new();
+            for rid in rids {
+                if self.is_seeding(rid)? {
+                    seeded.insert(*rid);
+                }
+            }
+            Ok(seeded)
+        })
+    }
+
     /// Get a repository's seeding information.
     /// Returns the default policy if the repo isn't found.
     pub fn seed_policy(&self, rid: &RepoId) -> Result<SeedPolicy, Error> {
@@ -154,3 +171,36 @@ impl<T> ops::DerefMut for Config<T> {
         &mut self.store
     }
 }
+
+#[cfg(test)]
+#[allow(clippy::unwrap_used)]
+mod test {
+    use super::*;
+    use crate::test::arbitrary;
+
+    #[test]
+    fn seeded_applies_the_default_policy() {
+        let rids = arbitrary::vec::<RepoId>(3);
+        let (allowed, blocked, unlisted) = (&rids[0], &rids[1], &rids[2]);
+
+        for (default, expected) in [
+            (SeedingPolicy::Block, vec![*allowed]),
+            (
+                SeedingPolicy::Allow { scope: Scope::All },
+                vec![*allowed, *unlisted],
+            ),
+        ] {
+            let mut store = Store::<store::Write>::memory().unwrap();
+            store.seed(allowed, Scope::Followed).unwrap();
+            store.set_seed_policy(blocked, Policy::Block).unwrap();
+
+            let config = Config::new(default, store);
+            let seeded = config.seeded(&rids).unwrap();
+
+            assert_eq!(seeded, expected.into_iter().collect::<HashSet<_>>());
+            for rid in &rids {
+                assert_eq!(seeded.contains(rid), config.is_seeding(rid).unwrap());
+            }
+        }
+    }
+}
diff --git a/crates/radicle/src/node/policy/store.rs b/crates/radicle/src/node/policy/store.rs
index e0b3c8db..2db1350c 100644
--- a/crates/radicle/src/node/policy/store.rs
+++ b/crates/radicle/src/node/policy/store.rs
@@ -306,6 +306,15 @@ impl<T> Store<T> {
         Ok(None)
     }
 
+    /// Run the given reads in a single transaction.
+    ///
+    /// Each read outside a transaction is a transaction of its own, which takes and
+    /// releases the database lock and checks the database file again. Many reads in a
+    /// row, such as one per repository of an inventory, should be run through here.
+    pub fn read<R>(&self, reads: impl FnOnce(&Self) -> Result<R, Error>) -> Result<R, Error> {
+        crate::sql::transaction(&self.db, |_| reads(self))
+    }
+
     /// Get node follow policies.
     pub fn follow_policies(&self) -> Result<FollowPolicies<'_>, Error> {
         let stmt = self
```

The second, `8481b634`:

```text
node/test: Count policy store transactions per inventory announcement

`inventory_policy_reads` has Bob announce inventories of 10, 100 and
1000 repositories to Amy, who is connected to him, and counts the
transactions Amy's policy store begins for each, through SQLite's trace
hook: every statement that starts while the connection is in autocommit
mode begins one. The count must not depend on the inventory's size.
Before reading an inventory's policies in one transaction it was 20,
200 and 2000.

The store's connection is reached through `Store::connection`, under
the `test` feature, and `sqlite` is a dev-dependency of `radicle-node`
for its `ffi`.

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
```

```diff
diff --git a/Cargo.lock b/Cargo.lock
index ba1f181a..83b9f19f 100644
--- a/Cargo.lock
+++ b/Cargo.lock
@@ -3101,6 +3101,7 @@ dependencies = [
  "serde_json",
  "snapbox",
  "socket2",
+ "sqlite",
  "structured-logger",
  "tempfile",
  "test-log",
diff --git a/crates/radicle-node/Cargo.toml b/crates/radicle-node/Cargo.toml
index c6e355d0..22303a1b 100644
--- a/crates/radicle-node/Cargo.toml
+++ b/crates/radicle-node/Cargo.toml
@@ -61,4 +61,5 @@ radicle-log = { workspace = true, features = ["test"] }
 radicle-protocol = { workspace = true, features = ["test"] }
 radicle-crypto = { workspace = true, features = ["test", "cyphernet"] }
 snapbox = { workspace = true }
+sqlite = { workspace = true }
 test-log = "0.2.19"
diff --git a/crates/radicle-node/src/tests.rs b/crates/radicle-node/src/tests.rs
index 6c712462..84a2906c 100644
--- a/crates/radicle-node/src/tests.rs
+++ b/crates/radicle-node/src/tests.rs
@@ -284,6 +284,89 @@ fn inventory_sync() {
     }
 }
 
+/// Count the transactions a database connection begins from now on. Every statement that
+/// starts while the connection is in autocommit mode begins one: a `BEGIN`, or a statement
+/// that runs as its own transaction.
+fn count_transactions(db: &sqlite::Connection) -> &'static std::sync::atomic::AtomicUsize {
+    use std::ffi::{c_int, c_uint, c_void};
+    use std::sync::atomic::{AtomicUsize, Ordering};
+
+    unsafe extern "C" fn trace(
+        _event: c_uint,
+        counter: *mut c_void,
+        stmt: *mut c_void,
+        _sql: *mut c_void,
+    ) -> c_int {
+        // SAFETY: SQLite passes the statement that is starting, and the counter given below,
+        // which is never freed.
+        unsafe {
+            let db = sqlite::ffi::sqlite3_db_handle(stmt as *mut sqlite::ffi::sqlite3_stmt);
+            if sqlite::ffi::sqlite3_get_autocommit(db) != 0 {
+                (*(counter as *const AtomicUsize)).fetch_add(1, Ordering::Relaxed);
+            }
+        }
+        0
+    }
+    let counter: &'static AtomicUsize = Box::leak(Box::new(AtomicUsize::new(0)));
+
+    // SAFETY: The connection outlives the test's use of it, and the counter is never freed.
+    let result = unsafe {
+        sqlite::ffi::sqlite3_trace_v2(
+            db.as_raw(),
+            sqlite::ffi::SQLITE_TRACE_STMT as c_uint,
+            Some(trace),
+            counter as *const AtomicUsize as *mut c_void,
+        )
+    };
+    assert_eq!(result, sqlite::ffi::SQLITE_OK);
+
+    counter
+}
+
+#[test]
+fn inventory_policy_reads() {
+    use std::sync::atomic::Ordering;
+
+    let mut amy = Peer::amy();
+    let bob = Peer::bob();
+    let now = Timestamp::from(LocalTime::now());
+
+    amy.connect_to(&bob);
+
+    let transactions = count_transactions(amy.policies().connection());
+    let mut reads = Vec::new();
+
+    for (i, size) in [10, 100, 1000].into_iter().enumerate() {
+        let inventory = arbitrary::vec::<RepoId>(size);
+
+        transactions.store(0, Ordering::Relaxed);
+        amy.receive(
+            *bob.nid(),
+            Message::inventory(
+                InventoryAnnouncement {
+                    inventory: inventory.clone().try_into().unwrap(),
+                    timestamp: now + i as u64,
+                },
+                bob.secret_key(),
+            ),
+        );
+        for rid in &inventory {
+            let seeds = amy.database().routing().get(rid).unwrap();
+            assert!(seeds.contains(bob.nid()));
+        }
+        reads.push((size, transactions.load(Ordering::Relaxed)));
+    }
+    log::info!(target: "test", "Policy store transactions per inventory size: {reads:?}");
+
+    // How many times the policy store is read for a connected peer's inventory
+    // must not depend on the size of that inventory.
+    let (_, first) = reads[0];
+    assert!(
+        reads.iter().all(|(_, n)| *n == first),
+        "policy store transactions per inventory size: {reads:?}"
+    );
+}
+
 #[test]
 fn inventory_pruning() {
     const ONE_WEEK: LocalDuration = LocalDuration::from_mins(7 * 24 * 60);
diff --git a/crates/radicle/src/node/policy/store.rs b/crates/radicle/src/node/policy/store.rs
index 2db1350c..d36596a0 100644
--- a/crates/radicle/src/node/policy/store.rs
+++ b/crates/radicle/src/node/policy/store.rs
@@ -225,6 +225,14 @@ impl Store<Write> {
     }
 }
 
+#[cfg(any(test, feature = "test"))]
+impl<T> Store<T> {
+    /// The underlying database connection, so that tests can observe its use.
+    pub fn connection(&self) -> &sql::Connection {
+        &self.db
+    }
+}
+
 /// `Read` methods for `Config`. This implies that a
 /// `Config<Write>` can access these functions as well.
 impl<T> Store<T> {
```

**The issue's text.**

> **node: A connected peer's inventory reads the seeding policy of each
> repository in a transaction of its own**
>
> When a connected peer announces its inventory, `handle_announcement`
> (`crates/radicle-protocol/src/service.rs:1576` at `8b053320`) calls
> `self.policies.is_seeding(id)` for each repository in it, and
> `sync_routing` (`:2083`) calls it again for each repository newly routed
> to that peer. Each call is one `SELECT` on `policies.db` outside a
> transaction, so each is a read transaction of its own: SQLite takes the
> shared lock, stats `policies.db-journal` and `policies.db-wal`, reads the
> header and unlocks. An inventory holds up to `INVENTORY_LIMIT` (2973)
> repositories, so a node connected to a few large seeds runs thousands of
> these per announcement. The call in `sync_routing` decides nothing: the
> branch it guards holds only a TODO.
>
> We saw it on a seed running 1.10.3 with its `RAD_HOME` on virtiofs and 17
> peers; in another minute's reading, six of the eight inventory
> announcements it received were at the limit. A one-second `strace` of the
> node's `service` thread, then about a core busy, counted 1,083 read
> transactions on `policies.db` in that second, about seven system calls
> each; most of the thread's other calls were the routing table's, in
> `node.db`. With the node's databases moved to a local volume, the path
> checks still crossed the share, six requests to the host per transaction,
> in bursts of 481 in a second when a connected peer announced. On local
> disk the cost is CPU and system calls rather than round trips, but it
> still grows with the peers that announce times the size of their
> inventories.
>
> Patch `ecd3b9f972dfe8f10fe2a300fb1dd444c7d7008c` reads the inventory's
> seeding policies in one transaction (`Config::seeded`, through a new
> `Store::read`), keeping one
> lookup per repository so that a node seeding many repositories does not
> scan them all for a small announcement. It removes the check in
> `sync_routing`, and with it a panic there on a store error. The figures
> above were read before the fix, which has not yet run on a live node.
>
> The patch's second commit adds `inventory_policy_reads`, which counts
> the transactions Amy's policy store begins while she handles Bob's
> inventories of 10, 100 and 1,000 repositories, through SQLite's trace
> hook: 20, 200 and 2,000 on `8b053320`, 1 each with the fix. That test
> needs a test-only accessor to the store's connection and `sqlite` as a
> dev-dependency of `radicle-node`; drop the commit if you would rather not
> have them.

**Its limits.** The count is of transactions on an in-memory store in the
test, which shows how many there are but not what each costs; the cost
was read on the seed, before the fix, and the fix has not run there or on
any live node. The seed's readings were taken on 1.10.3, and the patch is
on `8b053320`; the code they touch is the same in both. The checks above
are a subset of upstream's CI, not all of it. Amending the first commit's
message after the checks, and dropping the session link before posting,
left both commits' trees as they were checked.

## Filing

The Mayor decided on 2026-11-27 to post the issue and the patch, under
[the README's rule](README.md#filing): they are one contribution, the
patch first and the issue naming it. Upstream's main was still `8b053320`
when the patch was opened, so the commits went unrebased.

Both commits are authored as `pentaxis93 <git@pentaxis93.dev>`. The Mayor
settled their trailers: each keeps its `Co-Authored-By: Claude Opus 5.5`
line, which tells maintainers truly how the code was made, and drops the
`Claude-Session` link the city's sessions add, which leads to a session no
maintainer can open. The posted commits, `9ca1bbae` and `8481b634` on
branch `policy-reads-post` of the working clone at
`/var/mnt/scratch/seed-core/heartwood` on Babbie, have the trees that were
checked. heartwood's `CONTRIBUTING.md` asks for a sign-off on significant
code; this patch is small, and it carries none.

The patch's description gives the first commit's account in brief and the
issue's account of the second commit. The issue's text is the one above,
with the patch's id in place.

**How it reached the network.** Babbie's node peers statically with the
operator's nodes and the city's seed, and none of them seeds heartwood.
The patch was pushed from a `rad checkout` at
`/var/mnt/scratch/seed-core/rad/heartwood`, after a `rad node connect` to
`seed.radicle.xyz` and to `iris.radicle.xyz`. The first announcement of
Babbie's refs went out at 07:02Z, before iris was connected; iris fetched
Babbie's namespace at 07:08Z, at the first announcement it heard.
`seed.radicle.xyz` served heartwood to Babbie but had not fetched Babbie's
namespace by 07:18Z, sixteen minutes after the first announcement; it may
yet take it from iris. Babbie's seeding policy for heartwood was then
removed, with its storage kept, since iris holds the patch and the issue.
Babbie's node was restarted (`systemctl --user restart radicle-node`, a
session's act on Babbie), because `rad node connect` makes a connection
that lasts for the node's life; its configuration was not changed.

**Answering heartwood.** A maintainer's review or comment is written into
their own namespace and reaches the seeds they sync with first, so read it
from the seeds' HTTP API rather than from Babbie's node, which no longer
fetches heartwood. The patch is at
`https://iris.radicle.xyz/api/v1/repos/rad:z3gqcJUoA1n9HaHKufZs5FCSGazv5/patches/ecd3b9f972dfe8f10fe2a300fb1dd444c7d7008c`,
and the issue at the same repository's
`issues/1e87c78eb9029081944f6744e34529fe77383565`; ask `seed.radicle.xyz`
at the same paths as well. The patch's reviews and comments are
`jq '.revisions[] | {id, oid, reviews, discussions}'`, each review with
its `verdict` and `summary`; the issue's thread is
`jq '.discussion[] | {author: .author.alias, body, replyTo}'`. One seed's
silence, or an error from its API, says nothing of heartwood's answer.

A new revision of the patch, or a reply to a review, is written from
Babbie's node. Seed heartwood there again
(`rad seed rad:z3gqcJUoA1n9HaHKufZs5FCSGazv5 --scope followed`), connect
the node to iris
(`rad node connect z6MkrLMMsiPWUcNPHcRajuMi9mDfYckSoJyPwwnknocNYPm7@iris.radicle.xyz:8776`),
and work in the `rad checkout` at `/var/mnt/scratch/seed-core/rad/heartwood`,
whose branch `policy-reads-post` holds the patch's commits. A revision is
pushed with

```text
git -c push.followTags=false push -o no-sync -o "patch.message=<what changed>" \
  rad <head>:refs/heads/patches/ecd3b9f972dfe8f10fe2a300fb1dd444c7d7008c
```

and a reply with `rad patch comment ecd3b9f9 --reply-to <comment> -m
<text>`. `rad sync --announce --seed
z6MkrLMMsiPWUcNPHcRajuMi9mDfYckSoJyPwwnknocNYPm7` then sends it to iris,
where it is read back as above. Afterwards the policy is removed and the
node restarted, as at the posting.

A push to heartwood from Babbie runs with `-c push.followTags=false`, as
above. Babbie's global Git configuration turns `push.followTags` on, and the
patch's first push took 43 of upstream's release tags into Babbie's
namespace with it. They were deleted before any announcement, so no seed
received them.

## The review

The cold review on 2026-11-27 read both commits against the base, checked
every figure against weforge-infra's two records, and ran
`inventory_policy_reads` on the patch, which passed. Its verdict was
approve with changes. It found the fix to give `is_seeding`'s answer in
every case, `Store::read` safe on read-only, in-memory and concurrently
written stores, the test's FFI sound and its count right, and the line
references correct. Its changes, all applied:

- the issue and this document had joined two readings, the 17 peers of
  21:06 and the inventories at the limit of an hour later, and tied the
  bursts of 481 to a peer count their reading does not give; they are
  now separate;
- the fix's account did not say why the Service's bloom `Filter` or a
  cache was not used; it does now;
- the removal in `sync_routing` also removes a panic on a store error;
  the commit message and the issue say so;
- the commits' trailers were a choice to make before posting; the Mayor's
  is in [Filing](#filing).

## Beside it

Two more findings from seed-core's readings, each its own contribution,
for the Mayor's queue after this one has had its response. Neither has a
document of its own yet. The relay scan's figures were read on the seed
on 2026-11-27 and are in no record; the truncation's are in
`docs/evidence/2026-11-seed-core.md`, "Static peering".

- **The relay scan.** Every `GOSSIP_INTERVAL` (6 s), unconditionally,
  `relay_announcements` runs
  `UPDATE announcements SET relay = ? WHERE relay IS ? RETURNING ...`
  (`crates/radicle-protocol/src/service/gossip/store.rs`,
  `Database::relays`). Nothing indexes `relay`, and migration 5 added it as
  the last column, after the message and signature blobs, so the scan reads
  the whole table, overflow pages included: on the seed, 882 page reads of
  `node.db` each tick, 3.5 MB, for 4,572 stored announcements, and its
  `RETURNING` spills to SQLite's temporary files. `relay = never` does not
  skip it. Migration 10 (`736d21f6`) added a comparable index to routing.
- **The truncated inventory.** `gossip::inventory` truncates a `HashSet` of
  the node's inventory to `INVENTORY_LIMIT`, so a node above the limit
  announces a different subset each time, and every receiver adds and drops
  thousands of routing rows per announcement: 12,243 each way in a minute
  on the seed. Upstream's issue `d76afc6f`, "Smarter Inventory
  Announcement", already discusses inventories over the limit; these
  figures belong there as a comment.
