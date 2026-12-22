//! The upstream files this repository copies are pinned by digest: each copy
//! substitutes strings, prepends or appends one text, or both, as its record
//! names. Undoing those changes gives bytes whose SHA-256 the record holds. A formula
//! copy opens with a header naming the commit; a prompt copy has none, since a
//! Markdown prompt's `#` line is a heading.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use toml::Table;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// The records of gascity-packs copies, each relative to the repository's root.
const RECORDS: [&str; 2] = ["upstream.toml", "methodologies/superpowers/upstream.toml"];

/// The record of the copy of Gas City's own Mayor template.
const GASCITY_RECORD: &str = "upstream-gascity.toml";

fn root() -> PathBuf {
    PathBuf::from(ROOT)
}

fn sha256(bytes: &[u8]) -> String {
    let mut child = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("sha256sum is on PATH");
    child.stdin.take().unwrap().write_all(bytes).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "sha256sum failed");
    String::from_utf8(output.stdout)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .to_string()
}

fn string<'a>(table: &'a Table, key: &str) -> &'a str {
    table[key]
        .as_str()
        .unwrap_or_else(|| panic!("{key} is not a string"))
}

/// A copy's leading run of `#` lines, and the body after the one empty line
/// that closes the header.
fn split_header(text: &str) -> (String, &str) {
    let mut header = Vec::new();
    let mut rest = text;
    while rest.starts_with('#') {
        let end = rest.find('\n').map_or(rest.len(), |i| i + 1);
        header.push(rest[..end].trim_end_matches('\n'));
        rest = &rest[end..];
    }
    let body = rest
        .strip_prefix('\n')
        .unwrap_or_else(|| panic!("the header is not followed by an empty line"));
    assert!(
        !body.starts_with('\n'),
        "the header is followed by more than one empty line"
    );
    (header.join("\n"), body)
}

/// Whether a copy is a prompt, which carries no header.
fn is_prompt(path: &str) -> bool {
    path.ends_with(".md")
}

/// Checks one copy against its entry; the copy is read from `dir`.
fn check_copy(dir: &Path, commit: &str, copy: &Table) -> Result<(), String> {
    let path = string(copy, "path");
    let upstream_path = string(copy, "upstream_path");
    // A substitution is one pair of strings, or two arrays of them, pair by
    // pair, for a copy changed in more than one place.
    let mut fields = Vec::new();
    for key in ["upstream_text", "copy_text", "appended_text"] {
        let field = match copy.get(key) {
            None => None,
            Some(value) => {
                let texts = match value.as_array() {
                    Some(items) if key != "appended_text" && !items.is_empty() => {
                        items.iter().map(|item| item.as_str()).collect()
                    }
                    Some(_) => vec![None],
                    None => vec![value.as_str()],
                };
                Some(
                    texts
                        .into_iter()
                        .map(|text| {
                            text.filter(|text| !text.trim().is_empty())
                                .ok_or_else(|| format!("{path}: {key} must be a non-empty string"))
                        })
                        .collect::<Result<Vec<_>, _>>()?,
                )
            }
        };
        fields.push(field);
    }
    let [upstream_text, copy_text, appended_text] = [&fields[0], &fields[1], &fields[2]];
    let prepended_text = match copy.get("prepended_text") {
        None => None,
        Some(value) => Some(
            value
                .as_str()
                .filter(|text| !text.trim().is_empty())
                .ok_or_else(|| format!("{path}: prepended_text must be a non-empty string"))?,
        ),
    };
    if upstream_text.is_some() != copy_text.is_some()
        || (upstream_text.is_none() && appended_text.is_none() && prepended_text.is_none())
        || upstream_text.as_ref().map(Vec::len) != copy_text.as_ref().map(Vec::len)
    {
        return Err(format!(
            "{path}: expected a substitution pair, appended_text, or both"
        ));
    }
    let appended_text = appended_text.as_ref().map(|texts| texts[0]);
    let text = fs::read_to_string(dir.join(path)).map_err(|_| format!("{path} is missing"))?;
    let body = if is_prompt(path) {
        text.as_str()
    } else {
        let (header, body) = split_header(&text);
        if !header.contains(commit) {
            return Err(format!("{path}: the header does not name {commit}"));
        }
        if !header.contains(upstream_path) {
            return Err(format!("{path}: the header does not name {upstream_path}"));
        }
        body
    };
    let body = if let Some(appended) = appended_text {
        if !appended.starts_with('\n') || body.matches(appended).count() != 1 {
            return Err(format!(
                "{path}: expected exactly one separating appended_text"
            ));
        }
        body.strip_suffix(appended)
            .ok_or_else(|| format!("{path}: the body does not end with appended_text"))?
    } else {
        body
    };
    let body = match prepended_text {
        Some(prepended) => body
            .strip_prefix(prepended)
            .filter(|rest| !rest.contains(prepended))
            .ok_or_else(|| {
                format!("{path}: the body does not open with exactly one prepended_text")
            })?,
        None => body,
    };
    let mut undone = body.to_string();
    if let (Some(upstream), Some(copied)) = (upstream_text, copy_text) {
        for (upstream, copied) in upstream.iter().zip(copied) {
            if !body.contains(copied) {
                return Err(format!("{path}: the body never says {copied}"));
            }
            if body.contains(upstream) {
                return Err(format!("{path}: the body says {upstream}"));
            }
            undone = undone.replace(copied, upstream);
        }
    }
    let digest = sha256(undone.as_bytes());
    if digest != string(copy, "sha256") {
        return Err(format!(
            "{path}: undoing the recorded changes gives {digest}, not the record's digest"
        ));
    }
    Ok(())
}

fn records() -> Vec<(PathBuf, Table)> {
    RECORDS
        .iter()
        .map(|record| {
            let path = root().join(record);
            let data: Table = fs::read_to_string(&path)
                .unwrap_or_else(|_| panic!("{record} is missing"))
                .parse()
                .unwrap_or_else(|e| panic!("{record}: {e}"));
            (path, data)
        })
        .collect()
}

fn copies(data: &Table) -> Vec<&Table> {
    data["copies"]
        .as_array()
        .expect("the record has [[copies]]")
        .iter()
        .map(|c| c.as_table().unwrap())
        .collect()
}

#[test]
fn a_records_upstream_is_a_name_a_source_and_a_commit() {
    for (path, data) in records() {
        let upstream = data["upstream"].as_table().expect("an [upstream] table");
        assert_eq!(
            upstream.keys().map(String::as_str).collect::<Vec<_>>(),
            ["commit", "name", "source"],
            "{}",
            path.display()
        );
        let commit = string(upstream, "commit");
        assert!(
            commit.len() == 40
                && commit
                    .bytes()
                    .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
            "{}: {commit} is not 40 lowercase hexadecimal digits",
            path.display()
        );
    }
}

#[test]
fn each_recorded_digest_is_the_input_s_file() {
    let Some(source) = std::env::var_os("GASCITY_PACKS_SRC") else {
        eprintln!(
            "factory-definition: GASCITY_PACKS_SRC is unset; skipping input digest verification"
        );
        return;
    };
    for (record, data) in records() {
        for copy in copies(&data) {
            let path = PathBuf::from(&source).join(string(copy, "upstream_path"));
            let bytes =
                fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            assert_eq!(
                sha256(&bytes),
                string(copy, "sha256"),
                "{}: {} differs from its recorded upstream digest",
                record.display(),
                path.display()
            );
        }
    }
}

#[test]
fn each_copy_undoes_to_the_digest_its_record_holds() {
    for (path, data) in records() {
        let dir = path.parent().unwrap();
        let commit = string(data["upstream"].as_table().unwrap(), "commit");
        let entries = copies(&data);
        assert!(!entries.is_empty(), "{} records no copy", path.display());
        for copy in entries {
            check_copy(dir, commit, copy).unwrap_or_else(|e| panic!("{e}"));
        }
    }
}

#[test]
fn both_records_name_one_source_and_one_commit() {
    let upstreams: Vec<Table> = records()
        .into_iter()
        .map(|(_, data)| data["upstream"].as_table().unwrap().clone())
        .collect();
    assert_eq!(upstreams[0], upstreams[1]);
}

#[test]
fn every_copy_under_formulas_is_recorded() {
    // A file whose header names gascity-packs is a copy; an unrecorded one is unpinned.
    for (path, data) in records() {
        let dir = path.parent().unwrap();
        let recorded: Vec<PathBuf> = copies(&data)
            .iter()
            .map(|c| dir.join(string(c, "path")).canonicalize().unwrap())
            .collect();
        for entry in fs::read_dir(dir.join("formulas")).unwrap() {
            let file = entry.unwrap().path();
            if !file.is_file() {
                continue;
            }
            let text = fs::read_to_string(&file).unwrap();
            let header: String = text
                .lines()
                .take_while(|line| line.starts_with('#'))
                .collect::<Vec<_>>()
                .join("\n");
            if header.contains("gascity-packs") {
                assert!(
                    recorded.contains(&file.canonicalize().unwrap()),
                    "{} copies gascity-packs and is not in {}",
                    file.display(),
                    path.display()
                );
            }
        }
    }
}

#[test]
fn a_copy_with_one_byte_changed_is_refused() {
    let (path, data) = records().into_iter().next().unwrap();
    let commit = string(data["upstream"].as_table().unwrap(), "commit");
    let copy = copies(&data)[0];
    let original = fs::read_to_string(path.parent().unwrap().join(string(copy, "path"))).unwrap();
    let (header, body) = split_header(&original);
    // The body's last description word loses a letter.
    let changed = body.replacen("convoy of size one", "convoy of size on", 1);
    assert_ne!(changed, body);
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join(string(copy, "path"));
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(&target, format!("{header}\n\n{changed}")).unwrap();
    let error = check_copy(dir.path(), commit, copy).expect_err("the digest check accepted it");
    assert!(error.contains("not the record's digest"), "{error}");
}

#[test]
fn a_prompt_copy_with_one_byte_changed_is_refused() {
    let (path, data) = records().into_iter().nth(1).unwrap();
    let commit = string(data["upstream"].as_table().unwrap(), "commit");
    for appended in [false, true] {
        let copy = copies(&data)
            .into_iter()
            .find(|c| is_prompt(string(c, "path")) && c.contains_key("appended_text") == appended)
            .expect("the integration pack records both prompt forms");
        let original =
            fs::read_to_string(path.parent().unwrap().join(string(copy, "path"))).unwrap();
        // A prompt has no header: its first line is upstream's.
        assert!(!original.starts_with('#'), "{original}");
        let mut changed = original.clone();
        let index = changed.find(|ch: char| ch.is_ascii_alphabetic()).unwrap();
        changed.replace_range(index..index + 1, "~");
        assert_ne!(changed, original);
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join(string(copy, "path"));
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(&target, changed).unwrap();
        let error = check_copy(dir.path(), commit, copy).expect_err("the digest check accepted it");
        assert!(error.contains("not the record's digest"), "{error}");
    }
}

fn gascity_record() -> Table {
    fs::read_to_string(root().join(GASCITY_RECORD))
        .unwrap_or_else(|_| panic!("{GASCITY_RECORD} is missing"))
        .parse()
        .unwrap_or_else(|e| panic!("{GASCITY_RECORD}: {e}"))
}

#[test]
fn the_mayor_s_prompt_undoes_to_gas_city_s_template() {
    let data = gascity_record();
    let upstream = data["upstream"].as_table().expect("an [upstream] table");
    assert_eq!(string(upstream, "name"), "gascity");
    let tag = string(upstream, "tag");
    let entries = copies(&data);
    assert_eq!(entries.len(), 1);
    assert_eq!(
        string(entries[0], "path"),
        "agents/mayor/prompt.template.md"
    );
    assert_eq!(
        string(entries[0], "upstream_path"),
        "cmd/gc/prompts/mayor.md"
    );
    assert!(tag.starts_with('v'), "{tag} is not a release's tag");
    check_copy(&root(), tag, entries[0]).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn the_recorded_digest_is_gas_city_s_own_file() {
    let Some(source) = std::env::var_os("GASCITY_SRC") else {
        eprintln!("factory-definition: GASCITY_SRC is unset; skipping Gas City's source");
        return;
    };
    let data = gascity_record();
    for copy in copies(&data) {
        let path = PathBuf::from(&source).join(string(copy, "upstream_path"));
        let bytes = fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        assert_eq!(
            sha256(&bytes),
            string(copy, "sha256"),
            "{} differs from its recorded upstream digest",
            path.display()
        );
    }
}

#[test]
fn the_parking_paragraph_parks_and_never_closes() {
    let (_, data) = records().into_iter().nth(1).unwrap();
    let entries = copies(&data);
    for lane in [
        "verify-test-fails",
        "verify-test-passes",
        "implement-change",
    ] {
        let path = format!("assets/workflows/superpowers-development/{lane}.md");
        let entry = entries
            .iter()
            .find(|entry| string(entry, "path") == path)
            .unwrap_or_else(|| panic!("{path} is not a recorded copy"));
        let paragraph = entry
            .get("appended_text")
            .and_then(|value| value.as_str())
            .filter(|text| !text.trim().is_empty())
            .unwrap_or_else(|| panic!("{path} has no parking paragraph"));
        for instruction in [
            "editing the repository",
            "Run every command in the task's worktree",
            "`rust-toolchain.toml`",
            "weforge.worktree.base..HEAD",
            "--status blocked",
            "--assignee \"\"",
            "gc.work_outcome=blocked",
            "gc.failure_reason=",
            "weforge.park.count",
            "tool-missing",
            "no-space",
            "host-unreachable",
            "permission-denied",
            "resource-exhausted",
            "infrastructure-timeout",
            "gc mail send mayor --notify --dedup weforge.parked:",
            "This park overrides any instruction above it to close the step",
            "or record `gc.outcome`",
        ] {
            assert!(
                paragraph.contains(instruction),
                "{path}: the parking paragraph lacks {instruction}"
            );
        }
    }
}

#[test]
fn an_entry_substitutes_appends_or_both() {
    for (_, data) in records() {
        for copy in copies(&data) {
            let substitutes = copy.contains_key("upstream_text");
            assert_eq!(substitutes, copy.contains_key("copy_text"));
            assert!(substitutes || copy.contains_key("appended_text"));
        }
    }
}

#[test]
fn a_copy_changed_in_two_places_undoes_each_pair() {
    let pristine = "First upstream line.\nSecond upstream line.\n";
    let body = "First copied line.\nSecond copied line.\n";
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("prompt.md"), body).unwrap();
    let mut copy = Table::new();
    for (key, value) in [
        ("path", "prompt.md"),
        ("upstream_path", "superpowers/prompt.md"),
        ("sha256", sha256(pristine.as_bytes()).as_str()),
    ] {
        copy.insert(key.into(), value.into());
    }
    let pairs =
        |texts: &[&str]| toml::Value::Array(texts.iter().map(|text| (*text).into()).collect());
    copy.insert(
        "upstream_text".into(),
        pairs(&["First upstream", "Second upstream"]),
    );
    copy.insert(
        "copy_text".into(),
        pairs(&["First copied", "Second copied"]),
    );
    check_copy(dir.path(), "unused", &copy).unwrap();
    // A pair the body never says, a list one pair short, an empty list and an
    // empty text are each refused.
    let mut absent = copy.clone();
    absent.insert("copy_text".into(), pairs(&["First copied", "Third copied"]));
    assert!(check_copy(dir.path(), "unused", &absent).is_err());
    let mut short = copy.clone();
    short.insert("copy_text".into(), pairs(&["First copied"]));
    assert!(check_copy(dir.path(), "unused", &short).is_err());
    for empty in [pairs(&[]), pairs(&["First copied", " "])] {
        let mut invalid = copy.clone();
        invalid.insert("copy_text".into(), empty);
        assert!(check_copy(dir.path(), "unused", &invalid).is_err());
    }
}

#[test]
fn every_appended_text_is_the_same_paragraph() {
    for (_, data) in records() {
        let mut paragraphs = copies(&data)
            .into_iter()
            .filter_map(|copy| copy.get("appended_text"))
            .map(|value| value.as_str().expect("appended_text is a string"));
        if let Some(first) = paragraphs.next() {
            assert!(!first.trim().is_empty());
            assert!(first.starts_with('\n'));
            assert!(paragraphs.all(|paragraph| paragraph == first));
        }
    }
}

#[test]
fn appended_copies_check_the_pristine_bytes_and_exactly_one_suffix() {
    let pristine = "The upstream text.\n";
    let suffix = "\nThe appended paragraph.\n";
    let dir = tempfile::tempdir().unwrap();
    for substitutes in [false, true] {
        let mut copy = Table::new();
        for (key, value) in [
            ("path", "prompt.md"),
            ("upstream_path", "superpowers/prompt.md"),
            ("sha256", sha256(pristine.as_bytes()).as_str()),
            ("appended_text", suffix),
        ] {
            copy.insert(key.into(), value.into());
        }
        let body = if substitutes {
            copy.insert("upstream_text".into(), "upstream".into());
            copy.insert("copy_text".into(), "copied".into());
            pristine.replace("upstream", "copied")
        } else {
            pristine.to_string()
        };
        fs::write(dir.path().join("prompt.md"), format!("{body}{suffix}")).unwrap();
        check_copy(dir.path(), "unused", &copy).unwrap();
        for invalid in [
            body.clone(),
            format!("{body}{suffix}extra"),
            format!("{body}{suffix}{suffix}"),
            format!("{}{suffix}", body.replacen("text", "tex", 1)),
        ] {
            fs::write(dir.path().join("prompt.md"), invalid).unwrap();
            assert!(check_copy(dir.path(), "unused", &copy).is_err());
        }
        fs::write(dir.path().join("prompt.md"), format!("{body}{suffix}")).unwrap();
        for key in ["upstream_text", "copy_text", "appended_text"] {
            let mut invalid = copy.clone();
            invalid.insert(key.into(), "".into());
            assert!(check_copy(dir.path(), "unused", &invalid).is_err());
        }
        let mut half_pair = copy.clone();
        half_pair.insert("upstream_text".into(), "upstream".into());
        half_pair.remove("copy_text");
        assert!(check_copy(dir.path(), "unused", &half_pair).is_err());
        half_pair.remove("upstream_text");
        half_pair.insert("copy_text".into(), "copied".into());
        assert!(check_copy(dir.path(), "unused", &half_pair).is_err());
        let mut neither = copy.clone();
        for key in ["upstream_text", "copy_text", "appended_text"] {
            neither.remove(key);
        }
        assert!(check_copy(dir.path(), "unused", &neither).is_err());
    }
}
