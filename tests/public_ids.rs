//! Public text names no store id: these fixtures hold made-up ones or none.

use std::fs;
use std::path::Path;

use regex::Regex;

#[test]
fn the_files_that_held_store_ids_hold_made_up_ones_or_none() {
    let id = Regex::new(r"\b(?:ew|sc|wc|wf|wi|wm|wx)-(?:wisp-)?([a-z0-9]{3,})(?:\.[0-9]+)*\b")
        .expect("a valid pattern");
    for file in [
        "src/watchdog.rs",
        "tests/watchdog.rs",
        "tests/capacity_route.rs",
        "docs/upstream/departures.md",
    ] {
        let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
            .unwrap_or_else(|error| panic!("{file}: {error}"));
        assert!(
            id.captures_iter(&text)
                .all(|found| matches!(&found[1], "abcde" | "fghij")),
            "{file} holds a store id, or an id not made up"
        );
    }
}
