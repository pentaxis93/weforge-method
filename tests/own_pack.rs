//! The example of a person's own pack, `assets/own-pack/`, which the template
//! check copies and renders: what it must never hold.

use std::fs;
use std::path::Path;

use regex::Regex;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(ROOT).join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn the_example_names_no_tool_host_or_person() {
    let mut texts = Vec::new();
    for file in [
        "pack.toml",
        "strategy.md",
        "template-fragments/mayor-charter.template.md",
        "template-fragments/strategy-tool.template.md",
    ] {
        texts.push((file, read(&format!("assets/own-pack/{file}"))));
    }
    for pattern in [
        r"/(?:var/)?home/|/Users/|/root/|/run/secrets|/var/mnt/",
        r"(?i)\b(?:babbie|metal-1|compute-1|oreb|mani)\b|\.ts\.net\b",
        r"(?i)\b(?:claude|codex|opus|sonnet|haiku|fable|sol)\b|\bgpt-",
        r"rad:z[1-9A-HJ-NP-Za-km-z]{8,}",
        r"\bweforge-(?:commons|infra|internal|explorer|docket)\b|\bpentaxis93\b|\bgazette-works\b",
        r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}",
    ] {
        let pattern = Regex::new(pattern).unwrap();
        for (name, text) in &texts {
            let found = text.lines().find(|line| pattern.is_match(line));
            assert_eq!(found, None, "{name}: {pattern}");
        }
    }
}
