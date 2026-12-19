//! The selector's plan, `selection.json`: the files it chose from a cut's
//! workspace, each with a slice, a rank and one sentence of reason. The program
//! reads it as data only; `privacy::resolve` checks every item before a byte of
//! any file is read.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::PacketError;
use super::glob::Glob;

/// The one schema version this program reads.
pub const SCHEMA: u32 = 1;

/// Which part of the packet an item belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Slice {
    ReadingList,
    Rules,
    EnforcingCode,
    ChangedTarget,
    OutsideReaders,
    DecisionHistory,
    DomainConcept,
    LiveState,
}

impl Slice {
    /// The name `scan.json` and the manifest give the slice.
    pub fn name(self) -> &'static str {
        match self {
            Slice::ReadingList => "reading-list",
            Slice::Rules => "rules",
            Slice::EnforcingCode => "enforcing-code",
            Slice::ChangedTarget => "changed-target",
            Slice::OutsideReaders => "outside-readers",
            Slice::DecisionHistory => "decision-history",
            Slice::DomainConcept => "domain-concept",
            Slice::LiveState => "live-state",
        }
    }
}

/// One file or glob the selector chose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub repo: String,
    /// A repository-relative path or a glob.
    pub path: String,
    pub slice: Slice,
    /// `1` to `4`: `1` is the mandatory core.
    pub rank: u8,
    pub reason: String,
    /// `<from>-<to>`, one-based and inclusive. Checked where the file is read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lines: Option<String>,
}

/// The selector's whole reply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub schema: u32,
    pub dest: String,
    pub items: Vec<Item>,
    #[serde(default)]
    pub extra_dep_patterns: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

impl Selection {
    /// Read `selection.json` from `bytes`: exit `1` for anything that is not
    /// this schema.
    pub fn parse(bytes: &[u8]) -> Result<Selection, PacketError> {
        let bad = |why: String| PacketError::Failed(format!("selection.json is not valid: {why}"));
        let selection: Selection =
            serde_json::from_slice(bytes).map_err(|error| bad(error.to_string()))?;
        if selection.schema != SCHEMA {
            return Err(bad(format!(
                "schema {} is not the schema {SCHEMA} this program reads",
                selection.schema
            )));
        }
        for item in &selection.items {
            if !(1..=4).contains(&item.rank) {
                return Err(bad(format!(
                    "rank {} is outside 1 to 4 for an item of {}",
                    item.rank, item.repo
                )));
            }
            // A path with glob syntax must compile; the message never repeats
            // the path, which may name a private file.
            if item.path.contains(['*', '?', '{']) && Glob::new(&item.path).is_err() {
                return Err(bad(format!(
                    "a glob of an item of {} is malformed",
                    item.repo
                )));
            }
        }
        Ok(selection)
    }

    /// Read the file at `path`.
    pub fn read(path: &Path) -> Result<Selection, PacketError> {
        let bytes = fs::read(path).map_err(|error| {
            PacketError::Failed(format!(
                "selection.json cannot be read ({})",
                error.kind().to_string().to_lowercase()
            ))
        })?;
        Selection::parse(&bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"{
        "schema": 1,
        "dest": "site",
        "items": [
            {"repo": "site", "path": "docs/*.md", "slice": "domain-concept",
             "rank": 3, "reason": "Why the question needs it.", "lines": "1-9"}
        ],
        "extra_dep_patterns": ["token"],
        "notes": "kept in the manifest"
    }"#;

    #[test]
    fn a_whole_selection_reads() {
        let selection = Selection::parse(GOOD.as_bytes()).unwrap();
        assert_eq!(selection.dest, "site");
        assert_eq!(selection.items[0].slice, Slice::DomainConcept);
        assert_eq!(selection.items[0].lines.as_deref(), Some("1-9"));
        assert_eq!(selection.extra_dep_patterns, ["token"]);
    }

    #[test]
    fn the_optional_fields_may_be_absent() {
        let selection = Selection::parse(br#"{"schema": 1, "dest": "site", "items": []}"#).unwrap();
        assert!(selection.extra_dep_patterns.is_empty());
        assert!(selection.notes.is_none());
    }

    #[test]
    fn anything_else_is_a_failure_with_exit_1() {
        for bad in [
            GOOD.replace("\"schema\": 1", "\"schema\": 2"),
            GOOD.replace("domain-concept", "elsewhere"),
            GOOD.replace("\"rank\": 3", "\"rank\": 5"),
            GOOD.replace("\"rank\": 3", "\"rank\": 0"),
            GOOD.replace("\"notes\"", "\"unknown\""),
            "not json".to_string(),
        ] {
            let error = Selection::parse(bad.as_bytes()).unwrap_err();
            assert_eq!(error.exit_code(), 1, "{bad}");
        }
    }

    #[test]
    fn every_slice_is_named_as_the_schema_spells_it() {
        for slice in [
            Slice::ReadingList,
            Slice::Rules,
            Slice::EnforcingCode,
            Slice::ChangedTarget,
            Slice::OutsideReaders,
            Slice::DecisionHistory,
            Slice::DomainConcept,
            Slice::LiveState,
        ] {
            let spelled = serde_json::to_value(slice).unwrap();
            assert_eq!(spelled, slice.name());
        }
    }
}
