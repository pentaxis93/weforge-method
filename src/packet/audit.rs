//! `audit`: the lines a finished spec gives the miss ledger to judge. It reads
//! the spec and the packet's manifest and writes nothing. Each line is a
//! candidate, not a verdict: what the designer marked `[unverified]`, what
//! the designer asked for mid-session, and which files of the manifest the
//! spec cites.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::Value;

use super::PacketError;
use super::config::Config;
use super::ledger::read_manifest;

/// The longest an `unverified:` line is kept.
const LINE_LIMIT: usize = 200;
/// The mark of a claim the designer could not check against the packet.
const UNVERIFIED: &str = "[unverified]";

/// The lines `audit` prints for the spec at `spec` and the packet `packet`.
pub fn run(config: &Config, packet: &str, spec: &Path) -> Result<Vec<String>, PacketError> {
    let manifest = read_manifest(&config.dir, packet)?;
    let text = fs::read(spec)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .map_err(|error| {
            PacketError::Usage(format!(
                "the spec cannot be read ({})",
                error.kind().to_string().to_lowercase()
            ))
        })?;
    Ok(lines(&text, &manifest))
}

/// The audit's lines: `unverified:`, `ask:`, then `cited:` and `uncited:`.
pub fn lines(spec: &str, manifest: &Value) -> Vec<String> {
    let mut found: Vec<String> = spec
        .lines()
        .filter(|line| line.contains(UNVERIFIED))
        .map(|line| {
            format!(
                "unverified: {}",
                line.trim().chars().take(LINE_LIMIT).collect::<String>()
            )
        })
        .collect();
    found.extend(asks(spec).into_iter().map(|ask| format!("ask: {ask}")));
    let mut seen = BTreeSet::new();
    for file in manifest["files"].as_array().into_iter().flatten() {
        let (repo, path) = (
            file["repo"].as_str().unwrap_or_default(),
            file["path"].as_str().unwrap_or_default(),
        );
        if path.is_empty() || !seen.insert((repo, path)) {
            continue;
        }
        let label = if spec.contains(path) {
            "cited"
        } else {
            "uncited"
        };
        found.push(format!("{label}: {repo}:{path}"));
    }
    found
}

/// The list items under each heading whose text holds "mid-session", any case,
/// up to the next heading of the same or a higher level.
fn asks(spec: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut section: Option<usize> = None;
    let mut fenced = false;
    for line in spec.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        if let Some((level, title)) = heading(trimmed) {
            if section.is_some_and(|open| level <= open) || section.is_none() {
                section = title
                    .to_lowercase()
                    .contains("mid-session")
                    .then_some(level);
            }
            continue;
        }
        if section.is_some()
            && let Some(item) = list_item(trimmed)
        {
            found.push(item.to_string());
        }
    }
    found
}

/// The level and text of an ATX heading line.
fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.bytes().take_while(|&byte| byte == b'#').count();
    let rest = line.get(level..)?;
    ((1..=6).contains(&level) && rest.starts_with(' ')).then(|| (level, rest.trim()))
}

/// The text of a list item: after `-`, `*` or `+`, or a number and `.` or `)`.
fn list_item(line: &str) -> Option<&str> {
    let item = if let Some(rest) = line
        .strip_prefix("- ")
        .or_else(|| line.strip_prefix("* "))
        .or_else(|| line.strip_prefix("+ "))
    {
        rest
    } else {
        let digits = line.bytes().take_while(u8::is_ascii_digit).count();
        let rest = line.get(digits..)?;
        if digits == 0 {
            return None;
        }
        rest.strip_prefix(". ")
            .or_else(|| rest.strip_prefix(") "))?
    };
    let item = item.trim();
    (!item.is_empty()).then_some(item)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn unverified_lines_are_trimmed_and_cut() {
        let long = format!("  {} {UNVERIFIED}  ", "x".repeat(300));
        let found = lines(&format!("a\n{long}\nb {UNVERIFIED}\n"), &json!({}));
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].len(), "unverified: ".len() + 200);
        assert_eq!(found[1], "unverified: b [unverified]");
    }

    #[test]
    fn asks_are_the_items_of_a_mid_session_section_alone() {
        let spec = "# Spec\n- not an ask\n## Mid-session asks\n- the glossary\n* the voice\n1. a third\n   - nested\n\n### Why\n- inside, deeper\n## Next\n- not an ask either\n";
        assert_eq!(
            asks(spec),
            [
                "the glossary",
                "the voice",
                "a third",
                "nested",
                "inside, deeper"
            ]
        );
    }

    #[test]
    fn a_fence_hides_headings_and_items() {
        let spec = "## MID-SESSION\n```\n## Other\n- inside\n```\n- after the fence\n";
        assert_eq!(asks(spec), ["after the fence"]);
    }

    #[test]
    fn a_file_is_cited_once_when_its_path_is_in_the_text() {
        let manifest = json!({"files": [
            {"repo": "site", "path": "a.toml", "slice": "rules"},
            {"repo": "site", "path": "a.toml", "slice": "enforcing-code"},
            {"repo": "site", "path": "b.toml", "slice": "rules"},
        ]});
        assert_eq!(
            lines("see a.toml", &manifest),
            ["cited: site:a.toml", "uncited: site:b.toml"]
        );
    }
}
