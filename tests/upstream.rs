//! The gascity-packs files this repository copies are pinned by digest: each
//! copy differs from its upstream file by the one substitution its record
//! names, and undoing it gives bytes whose SHA-256 the record holds. A formula
//! copy opens with a header naming the commit; a prompt copy has none, since a
//! Markdown prompt's `#` line is a heading.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use toml::Table;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// The records, each relative to the repository's root.
const RECORDS: [&str; 2] = ["upstream.toml", "methodologies/superpowers/upstream.toml"];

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
    let upstream_text = string(copy, "upstream_text");
    let copy_text = string(copy, "copy_text");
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
    if !body.contains(copy_text) {
        return Err(format!("{path}: the body never says {copy_text}"));
    }
    if body.contains(upstream_text) {
        return Err(format!("{path}: the body says {upstream_text}"));
    }
    let undone = body.replace(copy_text, upstream_text);
    let digest = sha256(undone.as_bytes());
    if digest != string(copy, "sha256") {
        return Err(format!(
            "{path}: undoing the substitution gives {digest}, not the record's digest"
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
    let copy = copies(&data)
        .into_iter()
        .find(|c| is_prompt(string(c, "path")))
        .expect("the integration pack records a prompt copy");
    let original = fs::read_to_string(path.parent().unwrap().join(string(copy, "path"))).unwrap();
    // A prompt has no header: its first line is upstream's.
    assert!(!original.starts_with('#'), "{original}");
    let changed = original.replacen("subagents", "subagent", 1);
    assert_ne!(changed, original);
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join(string(copy, "path"));
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(&target, changed).unwrap();
    let error = check_copy(dir.path(), commit, copy).expect_err("the digest check accepted it");
    assert!(error.contains("not the record's digest"), "{error}");
}
