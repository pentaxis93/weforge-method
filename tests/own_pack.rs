//! The example of a person's own pack, `assets/own-pack/`: the names it and the
//! README share with the factory, and what it must never hold. The template
//! check copies it, renders it and reads what the doctor says of it.

use std::fs;
use std::path::Path;

use regex::Regex;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(ROOT).join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The README's section on a person's own pack.
fn readme() -> String {
    let text = read("README.md");
    let (_, after) = text.split_once("\n## A person's own pack\n").unwrap();
    after.split("\n## ").next().unwrap().to_owned()
}

/// The first group of each match of `pattern` in `text`.
fn named(text: &str, pattern: &str) -> Vec<String> {
    let pattern = Regex::new(pattern).unwrap();
    let names = pattern.captures_iter(text).map(|name| name[1].to_owned());
    names.collect()
}

#[test]
fn every_strategy_hook_is_in_the_readme_the_help_and_the_example() {
    let mayor = read("template-fragments/weforge-method-mayor.template.md");
    let (_, section) = mayor
        .split_once("### The operator's strategy tool")
        .unwrap();
    let row = r"(?m)^\| `([a-z-]+)` \|";
    let hooks = named(section.split("\n### ").next().unwrap(), row);
    assert_eq!(hooks.len(), 7, "{hooks:?}");
    let readme = readme();
    let (_, table) = readme.split_once("### The strategy hooks").unwrap();
    assert_eq!(named(table, row), hooks);
    for file in ["commands/strategy/help.md", "assets/own-pack/strategy.md"] {
        assert_eq!(
            named(&read(file), r"(?m)^- `([a-z-]+)`[:,]"),
            hooks,
            "{file}"
        );
    }
}

#[test]
fn every_template_the_prompts_offer_a_person_is_in_the_readme() {
    let mut offered = Vec::new();
    for prompt in [
        "agents/mayor/prompt.template.md",
        "agents/liaison/prompt.template.md",
        "agents/hand/prompt.template.md",
        "template-fragments/weforge-method-mayor.template.md",
    ] {
        offered.extend(named(&read(prompt), r#"templateFirst \. "([a-z-]+)""#));
    }
    offered.retain(|name| !["city-facts", "weforge-methodology"].contains(&name.as_str()));
    offered.sort();
    offered.dedup();
    let readme = readme();
    let (templates, _) = readme.split_once("### The strategy hooks").unwrap();
    let mut stated = named(templates, r"(?m)^\| `([a-z-]+)` \|");
    stated.sort();
    assert_eq!(stated, offered);
}

#[test]
fn the_example_and_the_readme_name_no_tool_host_or_person() {
    let mut texts = vec![(
        "README.md".to_owned(),
        // The factory's own agent for one provider is named after it.
        readme().replace("weforge-method.hand-codex", ""),
    )];
    for file in [
        "pack.toml",
        "strategy.md",
        "template-fragments/mayor-charter.template.md",
        "template-fragments/strategy-tool.template.md",
    ] {
        texts.push((file.to_owned(), read(&format!("assets/own-pack/{file}"))));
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
