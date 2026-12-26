//! The benchmark: `weforge-benchmark`, the program that measures what the city
//! spends on coordinating its own work. Each subcommand is a module here.
//!
//! `counts` counts: the config loads of the commands the city runs most, and the
//! `bd` processes a hook and a tick start.
//!
//! `ledger` is the process ledger the `bd` counts are read from, over `/proc`.
//!
//! `session` is the benchmark's session: the identity the hook counts run under.
//!
//! `trace` is the tick's durations: the one reader of the controller's trace.
//!
//! `watch` reports performance and stop episodes to the Mayor. `journal` is
//! the sole reader of supervisor exits.

pub mod counts;
pub mod journal;
pub mod ledger;
pub mod session;
pub mod trace;
pub mod watch;
