//! The pack is public, and a machine, a model and a path change under it, each
//! set in the city's own files. So what the pack ships and what its programs
//! print name no path or layout of a machine, no host, no secret's path, no
//! provider or model, no Radicle ID, no other repository of WeForge's and no
//! person. The places that may are named here, each with its reason.

mod shipped;

use regex::Regex;

use shipped::{Flat, plain, printed};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Path,
    Host,
    Provider,
    Radicle,
    Repository,
    Address,
}

/// Each kind's pattern. A match counts where no letter or digit runs into it.
const PATTERNS: [(Kind, &str); 6] = [
    (
        Kind::Path,
        r"/home/|/var/home/|/Users/|/root/|/run/secrets|/var/mnt/",
    ),
    (Kind::Host, r"babbie|metal-1|compute-1|oreb|mani|\.ts\.net"),
    (
        Kind::Provider,
        r"claude|codex|opus|sonnet|haiku|fable|gpt-|sol",
    ),
    (Kind::Radicle, r"rad:z[1-9A-HJ-NP-Za-km-z]{8,}"),
    (
        Kind::Repository,
        r"weforge-(commons|infra|internal|explorer|docket)|pentaxis93-(nix-config|babbie-ops)|gazette-works",
    ),
    (
        Kind::Address,
        r"[A-Za-z0-9_.+-]+@[A-Za-z0-9-]+(\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}",
    ),
];

const PROVIDER: &[Kind] = &[Kind::Provider];

/// The places that may hold a name: the kinds, a file or a directory ending in
/// `/`, and the text its line must hold, or none for any line.
const ALLOWED: &[(&[Kind], &str, &str)] = &[
    // Reads each provider's own files, or names each provider's models.
    (PROVIDER, "src/capacity/", ""),
    (PROVIDER, "commands/capacity/help.md", ""),
    (PROVIDER, "src/harness/", ""),
    (PROVIDER, "commands/models/help.md", ""),
    (PROVIDER, "doctor/models-current/help.md", ""),
    (PROVIDER, "src/policy/", ""),
    (PROVIDER, "commands/policy/help.md", ""),
    (PROVIDER, "doctor/policy/help.md", ""),
    (PROVIDER, "src/watch/harness.rs", ""),
    (PROVIDER, "src/watch/codex.rs", ""),
    (PROVIDER, "commands/watch/help.md", "Claude Code's"),
    // Runs each harness its own way.
    (PROVIDER, "skills/harnesses/", ""),
    (PROVIDER, "skills/README.md", ""),
    (PROVIDER, "pack.toml", ""),
    (PROVIDER, "src/hand.rs", ""),
    (PROVIDER, "src/launch.rs", ""),
    (PROVIDER, "commands/hand/help.md", ""),
    // Looks for the process of the one harness whose state files it reads.
    (PROVIDER, "src/bin/alarm.rs", "pgrep"),
    // Says which provider's paid runs it refuses.
    (PROVIDER, "commands/route/help.md", "Codex"),
    (PROVIDER, "agents/hand-codex/agent.toml", ""),
    // New hands bind their template to Gas City's provider of that harness.
    (PROVIDER, "agents/hand-on-claude/agent.toml", "provider = "),
    (PROVIDER, "agents/hand-on-codex/agent.toml", "provider = "),
    // Claude's permission rules name the harness commands they match.
    (
        PROVIDER,
        "overlay/per-provider/claude/.claude/settings.json",
        "Bash(",
    ),
    // A harness's own setting.
    (
        PROVIDER,
        "agents/liaison/agent.toml",
        "CLAUDE_CODE_DISABLE_AUTO_MEMORY",
    ),
    // Gas City's block for one provider, as its own template holds it.
    (
        PROVIDER,
        "agents/mayor/prompt.template.md",
        "mayor-slash-note-claude",
    ),
    (
        PROVIDER,
        "agents/mayor/prompt.template.md",
        "Claude Code slash commands",
    ),
    // A worker of each harness is told what its own tools do.
    (PROVIDER, "methodologies/superpowers/README.md", ""),
    (
        PROVIDER,
        "methodologies/superpowers/template-fragments/gc-role-worker.template.md",
        "in Claude Code, `timeout: 600000`",
    ),
    (
        PROVIDER,
        "methodologies/superpowers/template-fragments/gc-role-worker.template.md",
        "In Codex, a command still",
    ),
    (
        PROVIDER,
        "methodologies/superpowers/upstream.toml",
        "in Claude Code",
    ),
    (
        PROVIDER,
        "methodologies/superpowers/upstream.toml",
        "a Claude session",
    ),
    (
        PROVIDER,
        "methodologies/superpowers/assets/workflows/superpowers-task-review/",
        "session",
    ),
    // What keeps a secret out of a packet names where secrets are.
    (&[Kind::Path], "skills/packet/SKILL.md", "/run/secrets"),
    // The provenance record of the pack's skills.
    (
        &[
            Kind::Host,
            Kind::Provider,
            Kind::Radicle,
            Kind::Repository,
            Kind::Address,
        ],
        "skills/PROVENANCE.md",
        "",
    ),
];

fn apart(byte: u8) -> bool {
    !byte.is_ascii_alphanumeric()
}

/// Every name a text holds: its line, its kind and its words. A harness's own
/// directory, `.claude`, `.codex` or `.agents`, names no provider: a session
/// leaves it in a checkout whatever the city chose.
fn found(flat: &Flat) -> Vec<(usize, Kind, String)> {
    let directory = Regex::new(r"(?i)\.(claude|codex|agents)\b").expect("a pattern");
    let text = directory.replace_all(&flat.text, |found: &regex::Captures| {
        "_".repeat(found[0].len())
    });
    let bytes = text.as_bytes();
    let mut hits = Vec::new();
    for (kind, pattern) in PATTERNS {
        let pattern = Regex::new(&format!("(?i){pattern}")).expect("a pattern");
        for hit in pattern.find_iter(&text) {
            let (start, end) = (hit.start(), hit.end());
            let whole = match kind {
                Kind::Host | Kind::Provider => {
                    (start == 0 || apart(bytes[start - 1]) || bytes[start] == b'.')
                        && (end == bytes.len() || apart(bytes[end]) || bytes[end - 1] == b'-')
                }
                _ => true,
            };
            // The bridge's own stand-in identity, which is no person's.
            if !whole || (kind == Kind::Address && hit.as_str().ends_with("@localhost.invalid")) {
                continue;
            }
            hits.push((flat.line(start), kind, hit.as_str().to_owned()));
        }
    }
    hits.sort_by_key(|(line, _, _)| *line);
    hits
}

#[test]
fn the_pack_and_its_programs_name_nothing_of_one_city() {
    let mut unused = ALLOWED.to_vec();
    let mut failures = Vec::new();
    for file in shipped::files() {
        let lines: Vec<&str> = file.source.lines().collect();
        for (line, kind, words) in found(&file.flat) {
            let allows = |(kinds, place, text): &(&[Kind], &str, &str)| {
                kinds.contains(&kind)
                    && (file.name == *place || place.ends_with('/') && file.name.starts_with(place))
                    && lines[line - 1].contains(text)
            };
            if ALLOWED.iter().any(allows) {
                unused.retain(|entry| !allows(entry));
            } else {
                failures.push(format!("{}:{line}: {kind:?} {words}", file.name));
            }
        }
    }
    assert!(failures.is_empty(), "named:\n{}", failures.join("\n"));
    assert!(
        unused.is_empty(),
        "these allow nothing any longer: {unused:#?}"
    );
}

#[test]
fn each_kind_is_found_and_the_words_around_it_are_not() {
    let text = "Read /var/home/a on Babbie with a Sonnet or gpt-6.\n\
                A manifest is solved in .claude/ by git@localhost.invalid.\n\
                See rad:z4AwmzGV2fgzyck7s in weforge-commons, mail a@b.org.\n";
    let kinds: Vec<(usize, Kind)> = found(&plain(text))
        .into_iter()
        .map(|(line, kind, _)| (line, kind))
        .collect();
    assert_eq!(
        kinds,
        [
            (1, Kind::Path),
            (1, Kind::Host),
            (1, Kind::Provider),
            (1, Kind::Provider),
            (3, Kind::Radicle),
            (3, Kind::Repository),
            (3, Kind::Address),
        ]
    );
}

#[test]
fn only_what_a_source_prints_is_read() {
    let source = concat!(
        "// babbie in a comment\n",
        "const A: char = '\"';\n",
        "const B: &str = \"one\\n\\\n    babbie\";\n",
        "#[cfg(test)]\n",
        "mod tests {\n",
        "    const C: &str = \"babbie\";\n",
        "}\n",
        "const D: &str = r#\"the \"babbie\" host\"#;\n",
    );
    let lines: Vec<usize> = found(&printed(source))
        .into_iter()
        .map(|(line, _, _)| line)
        .collect();
    assert_eq!(lines, [4, 9]);
}
