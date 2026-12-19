//! The question-kind matrix: which builder steps each kind of question takes.
//! `skills/packet/matrix.toml` holds it, read from the pack's root. It names no
//! repository and no file; `packets.toml` does that. A value or key the program
//! does not know is a usage error, so a misspelled step never passes quietly.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::PacketError;

/// The four kinds of question a cut answers, and the only values `--kind` takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum Kind {
    #[serde(rename = "design-change")]
    DesignChange,
    #[serde(rename = "schema-and-rules")]
    SchemaAndRules,
    #[serde(rename = "rename-or-cutover")]
    RenameOrCutover,
    #[serde(rename = "formulation")]
    Formulation,
}

impl Kind {
    pub const ALL: [Kind; 4] = [
        Kind::DesignChange,
        Kind::SchemaAndRules,
        Kind::RenameOrCutover,
        Kind::Formulation,
    ];

    /// The kind's name as `--kind` and the matrix spell it.
    pub fn name(self) -> &'static str {
        match self {
            Kind::DesignChange => "design-change",
            Kind::SchemaAndRules => "schema-and-rules",
            Kind::RenameOrCutover => "rename-or-cutover",
            Kind::Formulation => "formulation",
        }
    }
}

/// Whether the cut pairs rule documents with their enforcers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Rules {
    Required,
    Off,
}

/// Whether the cut attaches the repositories' own reading lists. `Required`
/// refuses the cut when no target repository configures a list for the kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReadingLists {
    Required,
    IfConfigured,
    Off,
}

/// Whether the cut searches for readers of renamed names. `Required` refuses
/// the cut without a `--rename` or `--symbol`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Deps {
    Required,
    IfNamed,
    Off,
}

/// Whether the cut carries the derivation method. `Required` refuses the cut
/// without the method's file at its repository's `HEAD`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Method {
    Required,
    Off,
}

/// One kind's row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub rules: Rules,
    pub reading_lists: ReadingLists,
    pub deps: Deps,
    pub git_log: bool,
    pub method: Method,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMatrix {
    kinds: BTreeMap<Kind, Row>,
}

/// The matrix, with a row for each of the four kinds.
#[derive(Debug)]
pub struct Matrix {
    kinds: BTreeMap<Kind, Row>,
}

impl Matrix {
    /// Reads `<pack>/skills/packet/matrix.toml`.
    pub fn load(pack: &Path) -> Result<Matrix, PacketError> {
        let path = pack.join("skills/packet/matrix.toml");
        let text = fs::read_to_string(&path).map_err(|error| {
            PacketError::Usage(format!(
                "cannot read the question-kind matrix, skills/packet/matrix.toml in the pack: {error}"
            ))
        })?;
        Matrix::parse(&text)
    }

    /// Parses the matrix's text. A key, a kind or a value the program does not
    /// know, and a kind without a row, are usage errors.
    pub fn parse(text: &str) -> Result<Matrix, PacketError> {
        let raw: RawMatrix = toml::from_str(text).map_err(|error| {
            PacketError::Usage(format!("the question-kind matrix is invalid: {error}"))
        })?;
        for kind in Kind::ALL {
            if !raw.kinds.contains_key(&kind) {
                return Err(PacketError::Usage(format!(
                    "the question-kind matrix has no row for {}",
                    kind.name()
                )));
            }
        }
        Ok(Matrix { kinds: raw.kinds })
    }

    /// The row of a kind.
    pub fn row(&self, kind: Kind) -> &Row {
        &self.kinds[&kind]
    }
}
