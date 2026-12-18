//! The index of a repository's architecture decision records: each one's
//! number, title, status, and the numbers of the records it amends or
//! supersedes. The records themselves are rule documents (`rules.rs`).

use std::sync::LazyLock;

use regex::Regex;

use super::inventory::{Entry, Pinned};
use super::{Env, PacketError};

/// One record of `docs/adr/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adr {
    pub number: u32,
    pub path: String,
    pub title: String,
    pub status: String,
    pub links: Vec<u32>,
}

/// Index every numbered `docs/adr/[0-9]*.md` of `pinned`'s inventory, in
/// number order. An unnumbered file there, such as a `README.md`, is a rule
/// document and is not indexed.
pub fn index(env: &Env, pinned: &Pinned) -> Result<Vec<Adr>, PacketError> {
    let records: Vec<(u32, &Entry)> = pinned
        .files
        .iter()
        .filter_map(|file| {
            let name = file.path.strip_prefix("docs/adr/")?;
            if name.contains('/') || !name.ends_with(".md") {
                return None;
            }
            let digits: String = name.chars().take_while(char::is_ascii_digit).collect();
            Some((digits.parse().ok()?, file))
        })
        .collect();
    let entries: Vec<&Entry> = records.iter().map(|(_, file)| *file).collect();
    let texts = pinned.read_blobs(env, &entries)?;
    let mut adrs: Vec<Adr> = records
        .iter()
        .zip(&texts)
        .map(|((number, file), bytes)| read(*number, &file.path, &String::from_utf8_lossy(bytes)))
        .collect();
    adrs.sort_by(|a, b| (a.number, &a.path).cmp(&(b.number, &b.path)));
    Ok(adrs)
}

fn read(number: u32, path: &str, text: &str) -> Adr {
    Adr {
        number,
        path: path.to_string(),
        title: title(text),
        status: status(text),
        links: links(text),
    }
}

/// The text of the first `# ` line.
fn title(text: &str) -> String {
    text.lines()
        .find_map(|line| line.strip_prefix("# "))
        .map(|title| title.trim().to_string())
        .unwrap_or_default()
}

fn heading(line: &str) -> Option<&str> {
    let rest = line.trim_start_matches('#');
    (rest.len() < line.len() && rest.starts_with(' ')).then(|| rest.trim())
}

/// The first line after a `Status` heading, or the rest of a `Status:` line,
/// verbatim.
fn status(text: &str) -> String {
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        let after_heading =
            heading(trimmed).is_some_and(|name| name.eq_ignore_ascii_case("status"));
        let inline = trimmed
            .strip_prefix("Status:")
            .map(|rest| rest.trim().to_string());
        if after_heading || inline.as_deref() == Some("") {
            return lines
                .map(str::trim)
                .take_while(|line| heading(line).is_none())
                .find(|line| !line.is_empty())
                .unwrap_or_default()
                .to_string();
        }
        if let Some(status) = inline {
            return status;
        }
    }
    String::new()
}

/// The numbers of every `ADR <n>` in a paragraph that begins `Amends`,
/// `Amended`, `Supersedes` or `Superseded`. A paragraph runs to the next blank
/// line or heading, and its reference may wrap onto the next line, so a bare
/// number on a line is a date and not read.
fn links(text: &str) -> Vec<u32> {
    static REFERENCE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"ADR\s+0*(\d+)").expect("a valid pattern"));
    let reference = &*REFERENCE;
    let mut numbers = Vec::new();
    let mut paragraph = String::new();
    let mut flush = |paragraph: &mut String| {
        let opens = ["Amends", "Amended", "Supersedes", "Superseded"]
            .iter()
            .any(|word| paragraph.trim_start().starts_with(word));
        if opens {
            for found in reference.captures_iter(paragraph) {
                if let Ok(number) = found[1].parse() {
                    numbers.push(number);
                }
            }
        }
        paragraph.clear();
    };
    for line in text.lines() {
        if line.trim().is_empty() || heading(line.trim()).is_some() {
            flush(&mut paragraph);
        } else {
            paragraph.push_str(line);
            paragraph.push('\n');
        }
    }
    flush(&mut paragraph);
    numbers.sort_unstable();
    numbers.dedup();
    numbers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reference_wrapped_onto_the_next_line_is_read_and_a_date_is_not() {
        let text = "# T\n\n## Status\n\nAccepted\n\nAmended 2026-12-16 by\n[ADR 0014](0014-x.md), and\nADR 5.\n";
        assert_eq!(links(text), [5, 14]);
        let read = read(2, "docs/adr/0002-t.md", text);
        assert_eq!(read.title, "T");
        assert_eq!(read.status, "Accepted");
    }

    #[test]
    fn only_a_paragraph_that_begins_with_an_amending_word_links() {
        let text = "# T\n\nSee ADR 0003 for more.\n\nSupersedes ADR 0001.\n\n## Notes\n\nAmends nothing, ADR 0009 aside.\n";
        assert_eq!(links(text), [1, 9]);
        let plain = "# T\n\nAs ADR 0003 says. Amended later.\n";
        assert!(links(plain).is_empty());
    }

    #[test]
    fn a_status_is_the_line_after_its_heading_or_the_rest_of_its_line() {
        assert_eq!(
            status("# T\n\n## Status\n\n  Proposed  \n\nBody\n"),
            "Proposed"
        );
        assert_eq!(status("# T\n\nStatus: Accepted\n"), "Accepted");
        assert_eq!(status("# T\n\nStatus:\n\nDeprecated\n"), "Deprecated");
        assert_eq!(status("# T\n\nNo status here.\n"), "");
        assert_eq!(status("# T\n\n## Status\n\n## Context\n\nBody\n"), "");
    }

    #[test]
    fn the_title_is_the_first_level_one_heading() {
        assert_eq!(
            title("intro\n## Not this\n# This one\n# Nor this\n"),
            "This one"
        );
        assert_eq!(title("no heading\n"), "");
    }
}
