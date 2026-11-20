//! The model policy: the vocabulary the city's `capacity.toml` is read
//! against, the pack's defaults for it, and the resolver that turns a kind of
//! work into a provider, a model and an effort.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::capacity::table::Class;

pub mod program;
pub mod resolve;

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

/// The classes, lowest first, each with the name `capacity.toml` writes it by.
pub const TIERS: [(Class, &str); 4] = [
    (Class::Lightweight, "lightweight"),
    (Class::Middleweight, "middleweight"),
    (Class::Heavyweight, "heavyweight"),
    (Class::Premium, "premium"),
];

/// The name `capacity.toml` writes a class by.
pub fn tier_name(class: Class) -> &'static str {
    TIERS
        .iter()
        .find_map(|&(tier, name)| (tier == class).then_some(name))
        .expect("every class is in TIERS")
}

/// The Claude short name of a class.
pub fn short_name(class: Class) -> &'static str {
    SHORT_NAMES
        .iter()
        .find_map(|&(tier, name)| (tier == class).then_some(name))
        .expect("every class has a short name")
}

/// The pack's default for one kind of work.
#[derive(Debug, Deserialize)]
pub struct KindDefault {
    pub tier: Class,
    pub why: String,
}

/// The pack's defaults, a tier and a reason for each of the nine kinds. The
/// file is the program's own, installed with it, so its defaults move with the
/// pack's pin and no city can lose them.
pub fn defaults() -> &'static BTreeMap<String, KindDefault> {
    static DEFAULTS: OnceLock<BTreeMap<String, KindDefault>> = OnceLock::new();
    DEFAULTS.get_or_init(|| {
        let text = include_str!("defaults.toml");
        let defaults: BTreeMap<String, KindDefault> =
            toml::from_str(text).expect("the pack's defaults.toml is well formed");
        assert!(
            KINDS.iter().all(|kind| defaults.contains_key(*kind)) && defaults.len() == KINDS.len(),
            "the pack's defaults.toml holds exactly the nine kinds"
        );
        defaults
    })
}

/// The pack's default for `kind`, or none for a name outside the vocabulary.
pub fn default_of(kind: &str) -> Option<&'static KindDefault> {
    defaults().get(kind)
}
