//! Globs over repository-relative paths. `*` matches within one segment, `**`
//! zero or more whole segments, `?` one character and `{a,b,c}` alternatives;
//! nothing else is special, so a dot is a dot. A glob is compiled to a `Regex`
//! once.

use regex::Regex;

use super::PacketError;

/// A compiled glob.
#[derive(Debug, Clone)]
pub struct Glob {
    pattern: String,
    regex: Regex,
}

impl Glob {
    pub fn new(pattern: &str) -> Result<Glob, PacketError> {
        let mut source = String::from("^");
        let chars: Vec<char> = pattern.chars().collect();
        translate(&chars, true, &mut source, pattern)?;
        source.push('$');
        let regex = Regex::new(&source)
            .map_err(|_| PacketError::Usage(format!("the glob {pattern:?} cannot be compiled")))?;
        Ok(Glob {
            pattern: pattern.to_string(),
            regex,
        })
    }

    pub fn is_match(&self, path: &str) -> bool {
        self.regex.is_match(path)
    }

    pub fn pattern(&self) -> &str {
        &self.pattern
    }
}

/// Write the regular expression for `chars` to `out`. `at_start` says whether
/// `chars` begins at the start of a path segment.
fn translate(
    chars: &[char],
    at_start: bool,
    out: &mut String,
    pattern: &str,
) -> Result<(), PacketError> {
    let mut at_start = at_start;
    let mut index = 0;
    while index < chars.len() {
        let c = chars[index];
        match c {
            '*' if chars.get(index + 1) == Some(&'*') => {
                let after = chars.get(index + 2);
                if at_start && after == Some(&'/') {
                    out.push_str("(?:[^/]+/)*");
                    index += 3;
                    continue;
                }
                out.push_str(if at_start && after.is_none() {
                    ".*"
                } else {
                    "[^/]*"
                });
                index += 2;
                at_start = false;
            }
            '*' => {
                out.push_str("[^/]*");
                index += 1;
                at_start = false;
            }
            '?' => {
                out.push_str("[^/]");
                index += 1;
                at_start = false;
            }
            '{' => {
                let close = chars[index..]
                    .iter()
                    .position(|&c| c == '}')
                    .ok_or_else(|| {
                        PacketError::Usage(format!("the glob {pattern:?} has an unclosed brace"))
                    })?
                    + index;
                out.push_str("(?:");
                for (number, alternative) in
                    chars[index + 1..close].split(|&c| c == ',').enumerate()
                {
                    if number > 0 {
                        out.push('|');
                    }
                    translate(alternative, at_start, out, pattern)?;
                }
                out.push(')');
                index = close + 1;
                at_start = false;
            }
            other => {
                let mut buffer = [0u8; 4];
                out.push_str(&regex::escape(other.encode_utf8(&mut buffer)));
                index += 1;
                at_start = other == '/';
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matches(pattern: &str, path: &str) -> bool {
        Glob::new(pattern).unwrap().is_match(path)
    }

    #[test]
    fn globs_match_as_the_decisions_say() {
        // `*` stays within one segment.
        assert!(matches("docs/*.md", "docs/a.md"));
        assert!(!matches("docs/*.md", "docs/sub/a.md"));
        assert!(!matches("*.md", "docs/a.md"));
        // `**` is zero or more whole segments.
        assert!(matches("docs/**/a.md", "docs/a.md"));
        assert!(matches("docs/**/a.md", "docs/x/a.md"));
        assert!(matches("docs/**/a.md", "docs/x/y/a.md"));
        assert!(!matches("docs/**/a.md", "docsx/a.md"));
        assert!(matches("**/a.md", "a.md"));
        assert!(matches("**/a.md", "x/y/a.md"));
        assert!(matches("docs/**", "docs/x"));
        assert!(matches("docs/**", "docs/x/y.md"));
        assert!(!matches("docs/**", "other/x"));
        assert!(matches("**", "any/path/at/all"));
        // `?` is one character, never a separator.
        assert!(matches("a?c", "abc"));
        assert!(!matches("a?c", "ac"));
        assert!(!matches("a?c", "a/c"));
        // `{a,b}` offers alternatives.
        assert!(matches("src/{a,b}.rs", "src/a.rs"));
        assert!(matches("src/{a,b}.rs", "src/b.rs"));
        assert!(!matches("src/{a,b}.rs", "src/c.rs"));
        assert!(matches("{docs,src}/**/x.md", "src/y/x.md"));
        // A dot is a dot, and the rest is literal.
        assert!(matches("a.b", "a.b"));
        assert!(!matches("a.b", "axb"));
        assert!(matches("a+(b)[c]", "a+(b)[c]"));
        assert!(matches("a,b", "a,b"));
        // A glob matches the whole path.
        assert!(!matches("a.md", "dir/a.md"));
        assert!(!matches("a", "ab"));
    }

    #[test]
    fn an_unclosed_brace_is_a_usage_error() {
        let error = Glob::new("src/{a,b").unwrap_err();
        assert_eq!(error.exit_code(), 2);
    }
}
