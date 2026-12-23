//! Public text names no store id. These files once held real ones; what they
//! hold now is made up, or a description in words.

use std::fs;
use std::path::Path;

use regex::Regex;

/// The made-up bodies the fixtures use.
const MADE_UP: [&str; 2] = ["abcde", "fghij"];

#[test]
fn the_files_that_held_store_ids_hold_made_up_ones_or_none() {
    let id = Regex::new(r"\b(?:ew|sc|wc|wf|wi|wm|wx)-(?:wisp-)?([a-z0-9]{3,})(?:\.[0-9]+)*\b")
        .expect("a valid pattern");
    let mut held = Vec::new();
    for file in [
        "src/watchdog.rs",
        "tests/watchdog.rs",
        "tests/capacity_route.rs",
        "docs/upstream/departures.md",
    ] {
        let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
            .unwrap_or_else(|error| panic!("{file}: {error}"));
        for (number, line) in text.lines().enumerate() {
            for found in id.captures_iter(line) {
                if !MADE_UP.contains(&&found[1]) {
                    held.push(format!("{file}:{}", number + 1));
                }
            }
        }
    }
    assert!(
        held.is_empty(),
        "a store id, or an id not made up, at {held:?}"
    );
}
