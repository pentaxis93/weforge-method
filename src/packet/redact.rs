//! Store-ID redaction: one pattern from every store prefix the city has, which
//! turns each store ID in a text into `[store-id]` and refuses a text in which
//! one remains. The prefixes come from the city's rig listing; a listing that
//! cannot be read fails the cut (exit `1`), so that redaction fails closed.

use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::time::Duration;

use regex::Regex;
use serde_json::Value;

use super::{Env, PacketError};
use crate::process;

/// What replaces a store ID.
pub const MARK: &str = "[store-id]";

/// How long a read of the city's rigs may take.
const LISTING_BOUND: Duration = Duration::from_secs(20);

/// The pattern of every store prefix of a city.
pub struct Redactor {
    pattern: Regex,
}

impl Redactor {
    /// The redactor for stores with these `prefixes`: a prefix, a dash, an
    /// optional `wisp-` and a word of three or more letters or digits, then
    /// any `.<number>` suffixes. A word such as `hq-adjacent` is redacted too,
    /// which costs a word and leaks nothing.
    pub fn new(prefixes: &[String]) -> Redactor {
        let mut escaped: Vec<String> = prefixes
            .iter()
            .filter(|prefix| !prefix.is_empty())
            .map(|prefix| regex::escape(prefix))
            .collect();
        escaped.sort();
        escaped.dedup();
        let source = if escaped.is_empty() {
            // No store has a prefix: nothing can match.
            r"[^\s\S]".to_string()
        } else {
            format!(
                r"\b(?:{})-(?:wisp-)?[a-z0-9]{{3,}}(?:\.[0-9]+)*\b",
                escaped.join("|")
            )
        };
        Redactor {
            pattern: Regex::new(&source).expect("an escaped prefix list is a valid pattern"),
        }
    }

    /// The redactor for every store `listing` (the city's `gc rig list --json`)
    /// names, and the liaison's own store.
    pub fn from_listing(listing: &Value) -> Result<Redactor, PacketError> {
        let rows = listing["rigs"]
            .as_array()
            .filter(|rows| !rows.is_empty())
            .ok_or_else(|| {
                PacketError::Failed(
                    "the rig listing has no rigs, so no store ID can be redacted".into(),
                )
            })?;
        let mut prefixes = vec![crate::item::store::PREFIX.to_string()];
        for row in rows {
            match row["prefix"]
                .as_str()
                .filter(|prefix| !prefix.trim().is_empty())
            {
                Some(prefix) => prefixes.push(prefix.to_string()),
                None => {
                    return Err(PacketError::Failed(
                        "a rig in the listing has no store prefix, so no store ID can be redacted"
                            .into(),
                    ));
                }
            }
        }
        Ok(Redactor::new(&prefixes))
    }

    /// `text` with every store ID replaced by `[store-id]`.
    pub fn redact(&self, text: &str) -> String {
        self.pattern.replace_all(text, MARK).into_owned()
    }

    /// Refuse (exit `3`) a `text` in which a store ID remains.
    pub fn check(&self, text: &str) -> Result<(), PacketError> {
        if self.pattern.is_match(text) {
            return Err(PacketError::Refused(
                "a store ID remains in the standing decisions, the beads context or the history"
                    .into(),
            ));
        }
        Ok(())
    }
}

/// The city's rigs: from its files where they give the whole answer, else from
/// `gc rig list --json`. Either failing is `PacketError::Failed`.
pub fn listing(env: &Env, city: &Path) -> Result<Value, PacketError> {
    crate::rigs::listing_or(city, || {
        let args: Vec<OsString> = [OsStr::new("--city"), city.as_os_str()]
            .into_iter()
            .chain(["rig", "list", "--json"].map(OsStr::new))
            .map(OsString::from)
            .collect();
        let output =
            process::run_bounded(OsStr::new("gc"), &args, city, env, &[], None, LISTING_BOUND)
                .map_err(|error| {
                    if error.status == -1 {
                        PacketError::Failed(format!("gc rig list: {}", error.output.trim()))
                    } else {
                        PacketError::Failed(format!("gc rig list exited {}", error.status))
                    }
                })?;
        serde_json::from_str(&output.stdout)
            .map_err(|_| PacketError::Failed("gc rig list: no JSON answer".into()))
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn redactor() -> Redactor {
        Redactor::new(&["hq".to_string(), "ab".to_string(), "lia".to_string()])
    }

    #[test]
    fn every_kind_of_id_becomes_the_mark() {
        assert_eq!(
            redactor().redact("hq-12ab, ab-x9y8z.3, hq-wisp-q1w2e3, lia-7h6g5 and ab-x.1.2."),
            "[store-id], [store-id], [store-id], [store-id] and ab-x.1.2."
        );
        assert_eq!(redactor().redact("ab-e1f2g.4.5."), "[store-id].");
    }

    #[test]
    fn a_short_word_and_an_unknown_prefix_are_left() {
        let text = "hq-ok and foo-12ab and xhq-12ab and hq12ab";
        assert_eq!(redactor().redact(text), text);
        assert!(redactor().check(text).is_ok());
    }

    #[test]
    fn a_prefix_is_matched_literally() {
        let odd = Redactor::new(&["a.b".to_string()]);
        assert_eq!(
            odd.redact("a.b-1234 and axb-1234"),
            "[store-id] and axb-1234"
        );
    }

    #[test]
    fn no_prefix_matches_nothing() {
        let none = Redactor::new(&[]);
        assert_eq!(none.redact("hq-12ab"), "hq-12ab");
    }

    #[test]
    fn the_listing_gives_every_prefix_and_the_liaisons() {
        let listing = json!({"rigs": [
            {"name": "town", "prefix": "hq", "hq": true},
            {"name": "site", "prefix": "ab"},
        ]});
        let redactor = Redactor::from_listing(&listing).unwrap();
        assert_eq!(
            redactor.redact("hq-12ab ab-12ab lia-12ab zz-12ab"),
            "[store-id] [store-id] [store-id] zz-12ab"
        );
    }

    #[test]
    fn a_listing_without_a_prefix_cannot_redact() {
        for listing in [
            json!({}),
            json!({"rigs": [{"name": "site"}]}),
            json!({"rigs": []}),
            json!({"rigs": [{"name": "site", "prefix": ""}]}),
            json!({"rigs": [{"name": "site", "prefix": "   "}]}),
        ] {
            let error = Redactor::from_listing(&listing).err().expect("an error");
            assert_eq!(error.exit_code(), 1);
        }
    }
}
