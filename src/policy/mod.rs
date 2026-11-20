//! The model policy: the vocabulary the city's `capacity.toml` is read
//! against. The resolver joins this module in a later task; for now it holds
//! the constants that the table's check reads.

use crate::capacity::table::Class;

/// The kinds of work, the pack's fixed vocabulary. A city sets a kind's tier,
/// reason, tie and roles, and adds no kind of its own.
pub const KINDS: [&str; 9] = [
    "design",
    "plan",
    "critique",
    "orchestrate",
    "implement",
    "review",
    "research",
    "upkeep",
    "deploy",
];

/// The efforts a class may take, lowest first: the five Claude Code takes and
/// the five Codex's catalog lists for every model the city names.
pub const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

/// The Claude short name of each class: the four names Claude Code's agent
/// tool takes, one for each class.
pub const SHORT_NAMES: [(Class, &str); 4] = [
    (Class::Premium, "fable"),
    (Class::Heavyweight, "opus"),
    (Class::Middleweight, "sonnet"),
    (Class::Lightweight, "haiku"),
];

/// The hand's agent, which no kind lists: a hand's kind is its charge's.
pub const HAND: &str = "weforge-method.hand";
