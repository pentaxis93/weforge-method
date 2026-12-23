//! What the pack ships as text and what its programs print, read one way by
//! each test that holds a word or a name out of them.

use std::fs;
use std::path::Path;

pub const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// What the pack and the Superpowers integration ship as text, and the
/// programs' sources. Records keep their words: no docs/ is read.
const SHIPPED: [&str; 13] = [
    "agents",
    "assets",
    "commands",
    "doctor",
    "factory",
    "formulas",
    "methodologies/superpowers",
    "orders",
    "overlay",
    "pack.toml",
    "skills",
    "src",
    "template-fragments",
];

/// One shipped file: its name from the root, its source, and what of it is read.
pub struct Shipped {
    pub name: String,
    /// Read by the test that judges a hit by its line.
    #[allow(dead_code)]
    pub source: String,
    pub flat: Flat,
}

/// Every shipped text, and every source's printed strings.
pub fn files() -> Vec<Shipped> {
    let mut files = Vec::new();
    for root in SHIPPED {
        collect(&Path::new(ROOT).join(root), &mut files);
    }
    files.sort_by(|a, b| a.name.cmp(&b.name));
    files
}

/// Whether a source file is a module its parent declares for tests alone.
fn test_module(path: &Path) -> bool {
    path.file_name().is_some_and(|name| name == "tests.rs")
        && path
            .parent()
            .and_then(|parent| fs::read_to_string(parent.with_extension("rs")).ok())
            .is_some_and(|parent| parent.contains("#[cfg(test)]\nmod tests;"))
}

fn collect(path: &Path, files: &mut Vec<Shipped>) {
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
            collect(&entry.expect("an entry").path(), files);
        }
        return;
    }
    let Ok(source) = fs::read_to_string(path) else {
        return;
    };
    let flat = if !name.ends_with(".rs") {
        plain(&source)
    } else if test_module(path) {
        Flat::new()
    } else {
        printed(&source)
    };
    files.push(Shipped { name, source, flat });
}

/// A text as one line, and the line of the file each of its bytes came from.
pub struct Flat {
    pub text: String,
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

    pub fn line(&self, offset: usize) -> usize {
        let after = self.lines.partition_point(|(start, _)| *start <= offset);
        self.lines[after.saturating_sub(1)].1
    }
}

pub fn plain(source: &str) -> Flat {
    let mut flat = Flat::new();
    for (index, line) in source.lines().enumerate() {
        flat.push(index + 1, line);
    }
    flat
}

/// The text a Rust source prints: its string literals, and in a file that
/// declares a command line the `///` comments, which are its help. An item under
/// `#[cfg(test)]` is not read.
pub fn printed(source: &str) -> Flat {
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
