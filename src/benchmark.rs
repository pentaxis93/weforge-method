//! The benchmark: `weforge-benchmark`, the program that measures what the city
//! spends on coordinating its own work. Each subcommand is a module here.
//!
//! `counts` counts: the config loads of the commands the city runs most.
//!
//! `ledger` is the process ledger: what the city's processes cost it, read from
//! `/proc`.
//!
//! `session` is the benchmark's session: the identity a reading runs under.
//!
//! `reading` is the reading: the load check, the schedule, the judging and the
//! kept result.
//!
//! `events` is the event log's tail: the one reader of it, across a rotation.
//!
//! `trace` is the tick's durations: the one reader of the controller's trace.
//!
//! `watch` is the watch: it tells the Mayor a breach of the tick or the hooks and its
//! clear, reading only files the city writes.
//!
//! `trigger` is the reading's trigger: after the watch it starts one timed reading
//! where one is due.
//!
//! `figures` are the figures a reading is judged against, and `result` is a
//! reading's kept result.

use std::path::Path;

use crate::close::Env;

pub mod counts;
pub mod events;
pub mod figures;
pub mod ledger;
pub mod reading;
pub mod result;
pub mod session;
pub mod trace;
pub mod trigger;
pub mod watch;

/// `env` with `BEADS_DIR` naming `store`'s own beads. `bd` takes `BEADS_DIR`
/// over its working directory, and every session in the city carries one, so a
/// direct `bd` call that did not set it would answer from the caller's store.
pub fn in_store(env: &Env, store: &Path) -> Env {
    let mut env = env.clone();
    env.insert("BEADS_DIR".into(), store.join(".beads").into_os_string());
    env
}
