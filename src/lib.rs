pub mod benchmark;
pub mod bridge;
pub mod calls;
pub mod capacity;
pub mod channel;
pub mod charge;
mod city;
pub mod city_check;
pub mod clear;
pub mod clock;
pub mod close;
pub mod derive;
pub mod digest;
pub mod events;
pub mod evidence;
pub mod forge;
pub mod github_send;
pub mod github_settings;
pub mod github_token;
pub mod hand;
pub mod harness;
pub mod identity;
pub mod item;
pub mod launch;
mod ledger;
pub mod litter;
pub mod machine;
pub mod merged;
pub mod models;
pub mod outcome;
pub mod own_pack;
pub mod pin;
pub mod policy;
pub mod process;
pub mod prompt;
pub mod radicle_settings;
pub mod rigs;
pub mod scratch_city;
pub mod settings;
pub mod standing;
pub mod state;
pub mod stop;
pub mod store_ids;
pub mod supervisor_api;
pub mod tidy;
pub mod version;
pub mod wait;
pub mod wake;
pub mod watch;
pub mod watchdog;
pub mod wheel_entry;
pub mod work;
pub mod workflow;
pub mod workspace;

#[cfg(test)]
#[path = "../tests/support/stand_in.rs"]
mod stand_in;

/// The `--from` of every mail the pack's orders send: the bridge's, the
/// watchdog's and the wake's. An order runs in no session, and `gc mail send`
/// takes as a sender only `human`, `controller`, an open session or a configured
/// named session, refusing any other name; with no `--from`, an order's mail
/// reads as from `human`, which is a person. `controller` is the sender Gas
/// City reserves for its own machinery and gives its own orders' mail.
pub const ORDER_MAIL_SENDER: &str = "controller";
