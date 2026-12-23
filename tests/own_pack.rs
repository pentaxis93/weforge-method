//! The example of a person's own pack, `assets/own-pack/`: what a stranger
//! copies, and the fixture of `checks.x86_64-linux.own-pack`. Its words are its
//! own, so nothing here asserts them: the tests read the names it shares with
//! the factory and what it must never hold.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const EXAMPLE: &str = "assets/own-pack";

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(ROOT).join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Every file of the example, as its path under the repository.
fn example_files() -> Vec<String> {
    fn walk(dir: &Path, found: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, found);
            } else {
                found.push(path);
            }
        }
    }
    let mut found = Vec::new();
    walk(&Path::new(ROOT).join(EXAMPLE), &mut found);
    let mut names: Vec<String> = found
        .iter()
        .map(|path| path.strip_prefix(ROOT).unwrap().display().to_string())
        .collect();
    names.sort();
    names
}

/// The templates the example defines, each with its body.
fn definitions() -> BTreeMap<String, String> {
    let define = Regex::new(
        r#"(?s)\{\{-?\s*(?:define|block)\s+"([^"]+)"[^}]*?-?\}\}(.*?)\{\{-?\s*end\s*-?\}\}"#,
    )
    .unwrap();
    let mut found = BTreeMap::new();
    for file in example_files() {
        if !file.ends_with(".template.md") {
            continue;
        }
        for captured in define.captures_iter(&read(&file)) {
            let previous = found.insert(captured[1].to_owned(), captured[2].trim().to_owned());
            assert!(previous.is_none(), "{} is defined twice", &captured[1]);
        }
    }
    found
}

/// The text of `path` from `heading` to the next heading of its level or above.
fn section(path: &str, heading: &str) -> String {
    let text = read(path);
    let (_, after) = text
        .split_once(&format!("\n{heading}\n"))
        .unwrap_or_else(|| panic!("{path}: no {heading:?}"));
    let level = heading.split(' ').next().unwrap().len();
    let next = Regex::new(&format!(r"(?m)^#{{1,{level}}} ")).unwrap();
    let end = next.find(after).map_or(after.len(), |found| found.start());
    after[..end].to_owned()
}

/// The names each table row or list item of `text` opens with, as `opening`
/// captures them.
fn listed(text: &str, opening: &str) -> Vec<String> {
    let found: Vec<String> = Regex::new(opening)
        .unwrap()
        .captures_iter(text)
        .map(|captured| captured[1].to_owned())
        .collect();
    assert!(!found.is_empty(), "nothing listed: {text}");
    found
}

const ROW: &str = r"(?m)^\| `([a-z-]+)` \|";

/// The strategy hooks, as the Mayor's fragment holds their table.
fn hooks() -> Vec<String> {
    let fragment = "template-fragments/weforge-method-mayor.template.md";
    listed(&section(fragment, "### The operator's strategy tool"), ROW)
}

const README_SECTION: &str = "## A person's own pack";

/// The templates the factory's prompts offer a person's pack: every name they
/// call for, those a city's facts and its methodology fill aside.
fn offered() -> BTreeSet<String> {
    let call = Regex::new(r#"templateFirst \. "([a-z-]+)""#).unwrap();
    let mut prompts = vec!["template-fragments/weforge-method-mayor.template.md".to_owned()];
    for agent in fs::read_dir(Path::new(ROOT).join("agents")).unwrap() {
        let name = agent.unwrap().file_name().into_string().unwrap();
        prompts.push(format!("agents/{name}/prompt.template.md"));
    }
    prompts
        .iter()
        .flat_map(|prompt| {
            call.captures_iter(&read(prompt))
                .map(|captured| captured[1].to_owned())
                .collect::<Vec<_>>()
        })
        .filter(|name| !["city-facts", "weforge-methodology"].contains(&name.as_str()))
        .collect()
}

#[test]
fn the_readme_states_every_template_and_every_hook() {
    let readme = section("README.md", README_SECTION);
    let (templates, _) = readme
        .split_once("\n### The strategy hooks\n")
        .expect("the hooks' heading");
    assert_eq!(
        listed(templates, ROW).into_iter().collect::<BTreeSet<_>>(),
        offered()
    );
    assert_eq!(
        listed(&section("README.md", "### The strategy hooks"), ROW),
        hooks()
    );
    let help = section("commands/strategy/help.md", "## What is owed");
    assert_eq!(listed(&help, r"(?m)^- `([a-z-]+)`[:,]"), hooks());
}

#[test]
fn the_readme_s_way_to_enable_a_pack_is_the_factory_s() {
    let readme = section("README.md", README_SECTION);
    // The import it shows is by an absolute path.
    let block = Regex::new(r"(?ms)^ *```toml\n(.*?)^ *```").unwrap();
    let table: toml::Table = block.captures(&readme).expect("a TOML block")[1]
        .parse()
        .unwrap();
    let imports = table["imports"].as_table().unwrap();
    assert_eq!(imports.len(), 1);
    for import in imports.values() {
        let source = import["source"].as_str().unwrap();
        assert!(Path::new(source).is_absolute(), "{source}");
    }
    // It copies the example from where the installed factory holds it.
    assert!(readme.contains(&format!("factory/packs/weforge-method/{EXAMPLE} ")));
    // The check and the command it names are the pack's.
    assert!(readme.contains("`weforge-method:mayor-prompt`"));
    assert!(Path::new(ROOT).join("doctor/mayor-prompt/run.sh").is_file());
    assert!(readme.contains("`gc weforge-method strategy start`"));
    assert!(Path::new(ROOT).join("commands/strategy/run.sh").is_file());
}

/// The import's binding as the README's TOML block writes it.
fn readme_binding() -> String {
    let readme = section("README.md", README_SECTION);
    let binding = Regex::new(r"(?m)^ *\[imports\.([a-z-]+)\]$").unwrap();
    binding.captures(&readme).expect("an import")[1].to_owned()
}

#[test]
fn the_readme_s_copy_is_one_the_city_s_account_can_make() {
    let readme = section("README.md", README_SECTION);
    let copy = Regex::new(r"(?m)^ *cp [^\n]* (\S+)$").unwrap();
    let destination = copy.captures(&readme).expect("a cp command")[1].to_owned();
    assert_eq!(destination, format!("\"$HOME/{}\"", readme_binding()));
    // The import takes the path this prints.
    assert!(readme.contains(&format!("realpath {destination}")));
}

#[test]
fn the_example_s_entry_names_its_import_by_the_readme_s_binding() {
    let entry = &definitions()["strategy-tool"];
    let table = format!("[imports.{}]", readme_binding());
    assert!(entry.contains(&table), "{entry}");
}

#[test]
fn the_readme_says_how_to_render_every_prompt_the_check_does_not() {
    let readme = section("README.md", README_SECTION);
    let call = Regex::new(r#"templateFirst \. "([a-z-]+)""#).unwrap();
    let mut others = 0;
    for agent in fs::read_dir(Path::new(ROOT).join("agents")).unwrap() {
        let name = agent.unwrap().file_name().into_string().unwrap();
        let prompt = read(&format!("agents/{name}/prompt.template.md"));
        let offers = call
            .captures_iter(&prompt)
            .any(|captured| offered().contains(&captured[1]));
        // The doctor check renders the Mayor's.
        if name == "mayor" || !offers {
            continue;
        }
        others += 1;
        // The city's own agent: a city with no rig can run the command.
        let command =
            Regex::new(&format!(r"`gc prime --strict (?:weforge-method\.)?{name}`")).unwrap();
        assert!(command.is_match(&readme), "no command renders {name}");
    }
    assert!(others > 0);
}

#[test]
fn the_template_s_comment_names_the_readme_s_section() {
    let template = read("factory/template/pack.toml");
    let comment: String = template
        .lines()
        .filter_map(|line| line.strip_prefix("# "))
        .collect::<Vec<_>>()
        .join(" ");
    let title = README_SECTION.strip_prefix("## ").unwrap();
    assert!(comment.contains(&format!("\"{title}\"")), "{comment}");
    section("README.md", README_SECTION);
}

#[test]
fn the_readme_s_section_names_no_tool_host_or_person() {
    // The factory's own agent for one provider is named after it.
    let readme = section("README.md", README_SECTION).replace("weforge-method.hand-codex", "");
    assert_names_nothing_of_one_installation("README.md", &readme);
}

#[test]
fn the_example_is_a_pack_that_defines_exactly_the_two_names() {
    let pack: toml::Table = read("assets/own-pack/pack.toml").parse().unwrap();
    assert_eq!(pack.keys().collect::<Vec<_>>(), ["pack"]);
    assert_eq!(pack["pack"]["name"].as_str(), Some("own-pack"));
    assert_eq!(pack["pack"]["schema"].as_integer(), Some(2));
    assert_eq!(
        definitions().keys().collect::<Vec<_>>(),
        ["mayor-charter", "strategy-tool"]
    );
}

#[test]
fn the_example_s_charter_is_one_line() {
    let charter = &definitions()["mayor-charter"];
    assert!(!charter.is_empty());
    assert_eq!(charter.lines().count(), 1, "{charter}");
}

#[test]
fn the_example_s_tool_says_how_it_is_kept_for_every_hook() {
    // The entry names a file of the pack and the heading of its first section.
    let entry = &definitions()["strategy-tool"];
    let file = "strategy.md";
    assert!(entry.contains(file), "{entry}");
    let tool = read(&format!("{EXAMPLE}/{file}"));
    let first = tool.split("\n## ").nth(1).expect("the file has a section");
    let (heading, body) = first.split_once('\n').unwrap();
    // The entry may wrap the heading it names.
    let unwrapped = entry.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(unwrapped.contains(heading), "the entry names {heading:?}");

    // Each rule is a list item that opens with the hook's name.
    let rule = Regex::new(r"(?m)^- `([a-z-]+)`:").unwrap();
    let ruled: Vec<&str> = rule
        .captures_iter(body)
        .map(|captured| captured.get(1).unwrap().as_str())
        .collect();
    assert_eq!(ruled, hooks());
}

#[test]
fn the_example_names_no_tool_host_or_person() {
    for file in example_files() {
        assert_names_nothing_of_one_installation(&file, &read(&file));
    }
}

/// The shapes by which text would name one installation: a path of a machine, a
/// host, a provider or model, a repository or a person's address.
fn assert_names_nothing_of_one_installation(name: &str, text: &str) {
    for pattern in [
        r"/(?:var/)?home/|/Users/|/root/|/run/secrets|/var/mnt/",
        r"(?i)\b(?:babbie|metal-1|compute-1|oreb|mani)\b|\.ts\.net\b",
        r"(?i)\b(?:claude|codex|opus|sonnet|haiku|fable|sol)\b|\bgpt-",
        r"rad:z[1-9A-HJ-NP-Za-km-z]{8,}",
        r"\bweforge-(?:commons|infra|internal|explorer|docket)\b|\bpentaxis93\b|\bgazette-works\b",
        r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}",
    ] {
        let pattern = Regex::new(pattern).unwrap();
        for (number, line) in text.lines().enumerate() {
            assert!(
                !pattern.is_match(line),
                "{name}:{}: {pattern} matches {line}",
                number + 1
            );
        }
    }
}

#[test]
fn the_example_lies_where_the_installed_factory_copies_it() {
    assert!(Path::new(ROOT).join(EXAMPLE).join("pack.toml").is_file());
    let copied = read("nix/packs.nix")
        .lines()
        .find_map(|line| {
            line.trim()
                .strip_prefix("for entry in ")?
                .strip_suffix("; do")
                .map(str::to_owned)
        })
        .expect("the list of a pack's directories that are installed");
    let top = EXAMPLE.split('/').next().unwrap();
    assert!(
        copied.split_whitespace().any(|entry| entry == top),
        "{copied}"
    );
}
