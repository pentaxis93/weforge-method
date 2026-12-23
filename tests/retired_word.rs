//! "Feature" is the word for the unit of work, one piece of intent carried from a
//! brainstorm to merged code. "Change" was the word for it before, and stays the
//! ordinary word for what is done to a file or a setting. So this test holds no
//! rule against the word: it holds the closed list of the phrases in which the
//! word was the term, and fails where one returns to the text the pack ships or
//! to a string its programs print.
//!
//! Records keep their words: docs/ is not read.

mod shipped;

use regex::Regex;

use shipped::{Flat, plain, printed};

/// The phrases in which "change" was the term. Each is matched without regard to
/// case, on word boundaries, and across a line's wrap.
const PHRASES: &[&str] = &[
    // The unit's own things.
    "change's",
    "change[ -]slugs?",
    "change epics?'?s?",
    "(one|city|merged|closed|city-scope) change epic",
    "change-(opened|closed)",
    "--change",
    "changes? in flight",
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
    // A heading that ends a printed string.
    "of the change *\\|",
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

#[test]
fn the_retired_term_stands_in_no_shipped_text_and_no_printed_string() {
    let patterns = patterns();
    let mut failures = Vec::new();
    for file in shipped::files() {
        for (line, phrase) in found(&file.flat, &patterns) {
            let allowed = ALLOWED
                .iter()
                .any(|(name, text)| *name == file.name && phrase == *text);
            if !allowed {
                failures.push(format!("{}:{line}: {phrase}", file.name));
            }
        }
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
fn an_option_a_build_under_way_and_a_heading_are_found() {
    let patterns = patterns();
    for (source, phrase) in [
        ("Ask before a change in flight.\n", "change in flight"),
        ("  --change <slug>  Narrow to one.\n", "--change"),
    ] {
        assert_eq!(found(&plain(source), &patterns), [(1, phrase.to_owned())]);
    }
    let heading = "const H: &str = \"## Beads of the change\\n\\n\";\n";
    assert_eq!(found(&printed(heading), &patterns).len(), 1);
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
