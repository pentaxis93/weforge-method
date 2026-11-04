//! Every relative link in the repository's Markdown resolves.
//! Carried from `checks/check.py`. The tree is walked, so the check also runs in
//! the Nix build, where there is no git repository.

use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn markdown(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let kind = entry.file_type().unwrap();
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            if name.starts_with('.') || name == "target" {
                continue;
            }
            if path == Path::new(ROOT).join("docs/superpowers") {
                continue;
            }
            markdown(&path, found);
        } else if name.ends_with(".md") {
            found.push(path);
        }
    }
}

#[test]
fn every_relative_link_resolves() {
    let link = Regex::new(r"\[[^]\n]+\]\(([^)\s]+)\)").unwrap();
    let fence = Regex::new(r"(?ms)^(```|~~~).*?^(```|~~~)").unwrap();
    let code = Regex::new(r"`[^`\n]*`").unwrap();
    let mut documents = Vec::new();
    markdown(Path::new(ROOT), &mut documents);
    let mut count = 0;
    for path in documents {
        let relative = path
            .strip_prefix(ROOT)
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let text = fs::read_to_string(&path).unwrap();
        let unfenced = fence.replace_all(&text, "");
        let text = code.replace_all(&unfenced, "code");
        for captured in link.captures_iter(&text) {
            let target = &captured[1];
            if target.contains("://") || target.starts_with('#') || target.starts_with("mailto:") {
                continue;
            }
            let file = target.split('#').next().unwrap();
            assert!(
                path.parent().unwrap().join(file).exists(),
                "{relative}: missing {target}"
            );
            count += 1;
        }
    }
    assert!(count > 0);
}
