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
//! `figures` are the figures a reading is judged against, and `result` is a
//! reading's kept result.

pub mod counts;
pub mod figures;
pub mod ledger;
pub mod reading;
pub mod result;
pub mod session;
