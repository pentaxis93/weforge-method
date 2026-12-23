//! "Feature" is the word for the unit of work, one piece of intent carried from a
//! brainstorm to merged code. "Change" was the word for it before, and stays the
//! ordinary word for what is done to a file or a setting. So this test holds no
//! rule against the word: it holds the closed list of the phrases in which the
//! word was the term, and fails where one returns to the text the pack ships or
//! to a string its programs print.
//!
//! Records keep their words: docs/ is not read.

use std::fs;
use std::path::Path;

use regex::Regex;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// What the pack and the Superpowers integration ship as text.
const SHIPPED: [&str; 11] = [
    "agents",
    "assets",
    "commands",
    "doctor",
    "factory",
    "formulas",
    "methodologies/superpowers",
    "orders",
    "overlay",
    "skills",
    "template-fragments",
];

/// The phrases in which "change" was the term. Each is matched without regard to
/// case, on word boundaries, and across a line's wrap.
const PHRASES: &[&str] = &[
    // The unit's own things.
    "change's",
    "change[ -]slugs?",
    "change epics?'?s?",
    "(one|city|merged|closed|city-scope) change epic",
    "change-(opened|closed)",
    "(strategy owed \\[?|owed |nothing\\. `)--change",
    "`--slug` is the change",
    "change (brief|line)",
    "(delivered|fixed|assembled) change",
    "charged change",
    "old-change(-two)?",
    // The units a city holds.
    "(open|stranded|queued) changes?",
    "stranded change",
    "changes? waits? on",
    "changes (in motion|at P[0-9]|and strategy hooks)",
    "(at P[0-9]|of) changes",
    "`changes`: the open",
    "(coordinate|city's) (the city's |WeForge )?changes",
    "route among changes",
    "findings? on (a )?changes?",
    // One unit, and what happens to it.
    "(of|strands) (a|each|the|every) change (that|is|was|or|derives|keeps)",
    "(of the|of a) change[.,;]",
    "(of the|of a) change (is|was|derives)",
    "(of the) change\\\\n",
    "of each change that",
    "(a|the|each) change (has|ends|keeps|adds|achieves|writes|works|derives|whose)",
    "(a|one) change that (has|is|a part)",
    "(a|the) change with (no|phase)",
    "(a|the) change (that began|that begins|a change began)",
    "(a|the) change that (began|the card|it lists)",
    "a change (the card lists|it lists)",
    "(a|the) change (that )?(is stopped|answers)",
    "(a|the) change this proposal",
    "for a change that (begins|began|has|is)",
    "(the|a) change (stops|stands)",
    "(stops|stop) a change",
    "change (owns|to be done)",
    "change it asks",
    "what the change (is|must)",
    "what (a )?(closed )?change (left|keeps)",
    "closed change keeps",
    "where the change stands",
    "while a change is",
    "once the change is",
    "and the change then",
    "contains only this change",
    "merged change (to|answers)",
    "the change could",
    "build's change",
    "has phase beads is a change",
    "phase bead is a change",
    "the change and its phase",
    // Naming, opening and counting it.
    "(name|names|named) (a|the|each) change (by|in|with)",
    "(mail name|tool|the tool) changes by",
    "the tool the change",
    "(shapes|opens|open|begin|begins) (every|the) change",
    "(recommend|names) the (next )?change",
    "(holds|records|bound|about) (the|a) change",
    "(reordered, deferred or dropped|deferred or dropped) (a|the) change",
    "a change was (closed|taken)",
    "a change to open",
    "the change (is ready|was taken|was opened|is stopped|is done)",
    "ready, as for any change",
    "for any change[;.]",
    "(for each|no one) change",
    "for the change to",
    "(interface another|one section for each) change",
    // What the programs print.
    "\\*\\*change\\*\\* line",
    "change  (<slug|\\{\\})",
    "changes   \\{\\}",
    "city's scope: change (id|priority|status)",
];

/// The places that must hold an old phrase, each by file and the text around it,
/// with why.
const ALLOWED: &[(&str, &str)] = &[
    // A strategy record holds the keys it was served under, the old hook
    // names among them, and the program reads them so that none is owed again.
    ("src/own_pack/state.rs", "change-opened"),
    ("src/own_pack/state.rs", "change-closed"),
];

/// A text as one line, and the line of the file each of its bytes came from.
struct Flat {
    text: String,
    lines: Vec<(usize, usize)>,
}

impl Flat {
    fn new() -> Self {
        Self {
            text: String::new(),
            lines: Vec::new(),
        }
    }

    /// Append one line of the file's text, its indentation dropped, so that a
    /// phrase that wraps reads as it is read.
    fn push(&mut self, line: usize, text: &str) {
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        self.lines.push((self.text.len(), line));
        self.text.push_str(text);
        self.text.push(' ');
    }

    /// End what was appended, so that no phrase is read across two literals.
    fn stop(&mut self) {
        if !self.text.is_empty() {
            self.text.push_str("| ");
        }
    }

    fn line(&self, offset: usize) -> usize {
        let after = self.lines.partition_point(|(start, _)| *start <= offset);
        self.lines[after.saturating_sub(1)].1
    }
}

fn word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn patterns() -> Vec<(&'static str, Regex)> {
    PHRASES
        .iter()
        .map(|phrase| {
            let pattern = Regex::new(&format!("(?i){phrase}")).expect("a phrase is a pattern");
            (*phrase, pattern)
        })
        .collect()
}

/// Every place a phrase stands on word boundaries: its line and its words.
fn found(flat: &Flat, patterns: &[(&str, Regex)]) -> Vec<(usize, String)> {
    let bytes = flat.text.as_bytes();
    let mut hits = Vec::new();
    for (_, pattern) in patterns {
        for hit in pattern.find_iter(&flat.text) {
            let (start, end) = (hit.start(), hit.end());
            let opens = start == 0
                || !(word(bytes[start - 1]) || bytes[start - 1] == b'-')
                || !word(bytes[start]);
            let closes = end == bytes.len() || !word(bytes[end - 1]) || !word(bytes[end]);
            if opens && closes {
                hits.push((flat.line(start), hit.as_str().to_owned()));
            }
        }
    }
    hits.sort();
    hits.dedup();
    hits
}

fn plain(source: &str) -> Flat {
    let mut flat = Flat::new();
    for (index, line) in source.lines().enumerate() {
        flat.push(index + 1, line);
    }
    flat
}

/// The text a Rust source prints: its string literals, and in a file that
/// declares a command line the `///` comments, which are its help. An item under
/// `#[cfg(test)]` is not read.
fn printed(source: &str) -> Flat {
    let help = source.contains("clap::") || source.contains("derive(Parser");
    let bytes = source.as_bytes();
    let mut flat = Flat::new();
    let mut at = 0;
    let mut line = 1;
    // Set by the attribute, and cleared once the item it marks has passed.
    let mut test = false;
    let mut depth = 0usize;
    while at < bytes.len() {
        let rest = &source[at..];
        let mut literal: Option<(usize, usize)> = None;
        let next = if rest.starts_with("//") {
            let end = rest.find('\n').map_or(bytes.len(), |end| at + end);
            if help && !test && rest.starts_with("///") {
                flat.push(line, &source[at + 3..end]);
            }
            end
        } else if rest.starts_with("/*") {
            rest.find("*/").map_or(bytes.len(), |end| at + end + 2)
        } else if rest.starts_with("#[cfg(test)]") {
            test = true;
            at + "#[cfg(test)]".len()
        } else if rest.starts_with("r\"") || rest.starts_with("r#") {
            let hashes = rest[1..].bytes().take_while(|byte| *byte == b'#').count();
            let open = 2 + hashes;
            if rest.as_bytes().get(1 + hashes) == Some(&b'"') {
                let close = format!("\"{}", "#".repeat(hashes));
                let length = rest[open..].find(&close).expect("a raw string closes");
                literal = Some((at + open, at + open + length));
                at + open + length + close.len()
            } else {
                at + 1
            }
        } else if bytes[at] == b'"' {
            let mut end = at + 1;
            while bytes[end] != b'"' {
                end += if bytes[end] == b'\\' { 2 } else { 1 };
            }
            literal = Some((at + 1, end));
            end + 1
        } else if bytes[at] == b'\'' {
            // A character, or a lifetime, which has no closing quote.
            let mut chars = rest[1..].chars();
            match (chars.next(), chars.next()) {
                (Some('\\'), _) => at + 3 + rest[3..].find('\'').expect("a character closes") + 1,
                (Some(one), Some('\'')) => at + one.len_utf8() + 2,
                _ => at + 1,
            }
        } else {
            if test {
                match bytes[at] {
                    b'{' => depth += 1,
                    b'}' => {
                        depth -= 1;
                        test = depth > 0;
                    }
                    b';' if depth == 0 => test = false,
                    _ => {}
                }
            }
            at + rest.chars().next().map_or(1, char::len_utf8)
        };
        if let Some((start, end)) = literal
            && !test
        {
            for (offset, part) in source[start..end].split('\n').enumerate() {
                let part = part.trim_end_matches('\\').replace("\\n", " ");
                flat.push(line + offset, &part);
            }
            flat.stop();
        }
        line += source[at..next].matches('\n').count();
        at = next;
    }
    flat
}

fn check(path: &Path, patterns: &[(&str, Regex)], failures: &mut Vec<String>) {
    let name = path
        .strip_prefix(ROOT)
        .expect("under the root")
        .to_str()
        .expect("a UTF-8 path")
        .to_owned();
    if path.is_dir() {
        if name == "methodologies/superpowers/docs" {
            return;
        }
        for entry in fs::read_dir(path).expect("a directory") {
            check(&entry.expect("an entry").path(), patterns, failures);
        }
        return;
    }
    let Ok(source) = fs::read_to_string(path) else {
        return;
    };
    let flat = if name.ends_with(".rs") {
        printed(&source)
    } else {
        plain(&source)
    };
    for (line, phrase) in found(&flat, patterns) {
        let allowed = ALLOWED
            .iter()
            .any(|(file, text)| *file == name && phrase == *text);
        if !allowed {
            failures.push(format!("{name}:{line}: {phrase}"));
        }
    }
}

#[test]
fn the_retired_term_stands_in_no_shipped_text_and_no_printed_string() {
    let patterns = patterns();
    let mut failures = Vec::new();
    for root in SHIPPED.iter().chain(&["pack.toml", "src"]) {
        check(&Path::new(ROOT).join(root), &patterns, &mut failures);
    }
    failures.sort();
    assert!(
        failures.is_empty(),
        "the word for the unit of work is \"feature\":\n{}",
        failures.join("\n")
    );
}

#[test]
fn a_phrase_is_found_across_a_wrap_and_the_ordinary_word_is_not() {
    let patterns = patterns();
    let text = "Public text gives the\n  Change's slug.\nA change to a file, an exchange's rate.\n";
    assert_eq!(found(&plain(text), &patterns), [(2, "Change's".to_owned())]);
    let wrapped = "The card lists an open\nchange here.\n";
    assert_eq!(
        found(&plain(wrapped), &patterns),
        [(1, "open change".to_owned())]
    );
}

#[test]
fn only_what_a_source_prints_is_read() {
    let patterns = patterns();
    let source = concat!(
        "// a change's comment\n",
        "const A: char = '\"';\n",
        "const B: &str = \"one\\n\\\n    change's\";\n",
        "#[cfg(test)]\n",
        "mod tests {\n",
        "    const C: &str = \"change's\";\n",
        "}\n",
        "const D: &str = r#\"the \"change's\" slug\"#;\n",
    );
    let lines: Vec<usize> = found(&printed(source), &patterns)
        .into_iter()
        .map(|(line, _)| line)
        .collect();
    assert_eq!(lines, [4, 9]);
}
