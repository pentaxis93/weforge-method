//! The benchmark: `weforge-benchmark`, the program that measures what the city
//! spends on coordinating its own work. Each subcommand is a module here.
//!
//! `counts` counts: the config loads of the commands the city runs most.
//!
//! `ledger` is the process ledger: what the city's processes cost it, read from
//! `/proc`.
//!
//! `session` is the benchmark's session: the identity a reading runs under.

pub mod counts;
pub mod ledger;
pub mod session;
