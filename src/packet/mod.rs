//! `weforge-packet`: cuts the packet a design starts from. This module holds
//! the program's error and environment types; the other modules read
//! `packets.toml`, match globs and run `git`, and `scan` composes the pinned
//! inventory, the rules and their enforcers and the decision records.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fmt;

pub mod adr;
pub mod assemble;
pub mod beads;
pub mod config;
pub mod deps;
pub mod git;
pub mod glob;
pub mod inventory;
pub mod ledger;
pub mod privacy;
pub mod redact;
pub mod rules;
pub mod scan;
pub mod selection;
pub mod selector;
pub mod stage;

/// The kind of question a cut answers, which decides the steps the cut takes.
/// Every kind pairs the rule documents with the code that enforces them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    DesignChange,
    SchemaAndRules,
    RenameOrCutover,
    Formulation,
}

impl Kind {
    /// The kind's name as `--kind` and `packets.toml` spell it.
    pub fn name(self) -> &'static str {
        match self {
            Kind::DesignChange => "design-change",
            Kind::SchemaAndRules => "schema-and-rules",
            Kind::RenameOrCutover => "rename-or-cutover",
            Kind::Formulation => "formulation",
        }
    }

    /// A formulation is written by the craft's own reading list, so a cut
    /// without one is refused.
    pub fn needs_reading_list(self) -> bool {
        self == Kind::Formulation
    }

    /// A rename is nothing without the names it changes.
    pub fn needs_names(self) -> bool {
        self == Kind::RenameOrCutover
    }

    /// A formulation changes no name, so it searches for no reader.
    pub fn searches_names(self) -> bool {
        self != Kind::Formulation
    }

    /// Whether the commit history of the changed paths is carried.
    pub fn reads_history(self) -> bool {
        self == Kind::RenameOrCutover
    }

    /// Whether the packet carries the derivation method: a design is derived by
    /// it, and a formulation is not.
    pub fn carries_method(self) -> bool {
        self != Kind::Formulation
    }
}

/// The environment a call runs in: the process's, or a test's own.
pub type Env = HashMap<OsString, OsString>;

/// Why the program stopped, with the exit code it maps to. A message names the
/// rule and the repository, never a private path or private content.
#[derive(Debug)]
pub enum PacketError {
    /// A git, bd or harness failure, or a reply that cannot be used: exit `1`.
    Failed(String),
    /// Invalid arguments or an unreadable or invalid configuration: exit `2`.
    Usage(String),
    /// A rule refused the act: exit `3`.
    Refused(String),
}

impl PacketError {
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Failed(_) => 1,
            Self::Usage(_) => 2,
            Self::Refused(_) => 3,
        }
    }
}

impl fmt::Display for PacketError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Failed(message) | Self::Usage(message) | Self::Refused(message) => {
                formatter.write_str(message)
            }
        }
    }
}

impl std::error::Error for PacketError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_error_maps_to_its_exit_code() {
        assert_eq!(PacketError::Failed("a".into()).exit_code(), 1);
        assert_eq!(PacketError::Usage("a".into()).exit_code(), 2);
        assert_eq!(PacketError::Refused("a".into()).exit_code(), 3);
        assert_eq!(PacketError::Refused("a rule".into()).to_string(), "a rule");
    }
}
