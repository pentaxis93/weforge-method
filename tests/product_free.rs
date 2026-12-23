//! The product is for whoever holds a city, so what the pack ships and what its
//! programs print name no path or layout of a machine, no host, no secret's path,
//! no provider or model, no Radicle ID, no other repository of WeForge's and no
//! person. The places that may are named here, each with its reason.

mod shipped;

use regex::Regex;

use shipped::{Flat, plain};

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

/// A place that may hold what a pattern finds.
struct Allowed {
    /// The kinds it may hold.
    kinds: &'static [Kind],
    /// A file from the root, or a directory, ending in `/`.
    place: &'static str,
    /// Where set, only a line holding this.
    line: &'static str,
    why: &'static str,
}

const fn providers(place: &'static str, why: &'static str) -> Allowed {
    Allowed {
        kinds: &[Kind::Provider],
        place,
        line: "",
        why,
    }
}

const fn provider_line(place: &'static str, line: &'static str, why: &'static str) -> Allowed {
    Allowed {
        kinds: &[Kind::Provider],
        place,
        line,
        why,
    }
}

const PER_PROVIDER: &str = "the definition's own lines for one provider";
const OWN_FILES: &str = "reads each provider's own files, and names each provider's models";
const POLICY: &str = "the table of models by kind of work names each provider's models";
const HARNESS_STATE: &str = "a city's move carries each harness's own state";
const HARNESSES: &str = "how to run each harness's own command";
const A_HAND: &str = "a hand runs on either provider, and each harness is launched its own way";
const SETTING: &str = "a harness's own setting";
const PER_HARNESS: &str = "a worker of each harness is told what its own tools do";

const ALLOWED: &[Allowed] = &[
    providers("factory/providers/", PER_PROVIDER),
    providers("factory/defaults/claude.toml", PER_PROVIDER),
    providers("factory/defaults/codex.toml", PER_PROVIDER),
    providers("src/capacity/", OWN_FILES),
    providers("commands/capacity/help.md", OWN_FILES),
    providers(
        "doctor/models-current/help.md",
        "a capacity check must name the lists it reads",
    ),
    providers("src/policy/", POLICY),
    providers("commands/policy/help.md", POLICY),
    providers("doctor/policy/help.md", POLICY),
    providers("src/city_move/", HARNESS_STATE),
    providers("skills/harnesses/", HARNESSES),
    providers(
        "skills/README.md",
        "the table of how each harness reaches a skill",
    ),
    providers(
        "pack.toml",
        "the hand's two provider entries say which harness a hand runs on",
    ),
    providers("src/hand.rs", A_HAND),
    providers("src/launch.rs", A_HAND),
    providers("commands/hand/help.md", A_HAND),
    providers("agents/hand-codex/agent.toml", "the hand's agent on Codex"),
    providers(
        "src/packet/selector.rs",
        "the selector runs on the one harness whose read confinement is verified",
    ),
    provider_line(
        "agents/liaison/agent.toml",
        "CLAUDE_CODE_DISABLE_AUTO_MEMORY",
        SETTING,
    ),
    provider_line(
        "agents/mayor/prompt.template.md",
        "mayor-slash-note-claude",
        "Gas City's block for one provider, as its own template holds it",
    ),
    provider_line(
        "agents/mayor/prompt.template.md",
        "Claude Code slash commands",
        "Gas City's block for one provider, as its own template holds it",
    ),
    provider_line(
        "factory/manifest.toml",
        "Claude Code's",
        "the account contract names what each harness keeps",
    ),
    provider_line(
        "factory/manifest.toml",
        "Codex's own",
        "the account contract names what each harness keeps",
    ),
    providers(
        "methodologies/superpowers/README.md",
        "says what each copy changes for a worker of each harness",
    ),
    provider_line(
        "methodologies/superpowers/template-fragments/gc-role-worker.template.md",
        "in Claude Code, `timeout: 600000`",
        PER_HARNESS,
    ),
    provider_line(
        "methodologies/superpowers/template-fragments/gc-role-worker.template.md",
        "In Codex, a command still",
        PER_HARNESS,
    ),
    provider_line(
        "methodologies/superpowers/upstream.toml",
        "in Claude Code",
        PER_HARNESS,
    ),
    provider_line(
        "methodologies/superpowers/upstream.toml",
        "a Claude session",
        PER_HARNESS,
    ),
    provider_line(
        "methodologies/superpowers/assets/workflows/superpowers-task-review/",
        "session",
        PER_HARNESS,
    ),
    Allowed {
        kinds: &[Kind::Path],
        place: "src/packet/privacy.rs",
        line: "/run/secrets",
        why: "the scanner that keeps a secret's path out of a packet names it",
    },
    Allowed {
        kinds: &[Kind::Host],
        place: "assets/benchmark/figures.toml",
        line: "machine = \"babbie\"",
        why: "a benchmark's bound holds on the one machine it was set for",
    },
    Allowed {
        kinds: &[
            Kind::Host,
            Kind::Provider,
            Kind::Radicle,
            Kind::Repository,
            Kind::Address,
        ],
        place: "skills/PROVENANCE.md",
        line: "",
        why: "the provenance record of the pack's skills",
    },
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

fn holds(allowed: &Allowed, name: &str, line: &str, kind: Kind) -> bool {
    let there = if allowed.place.ends_with('/') {
        name.starts_with(allowed.place)
    } else {
        name == allowed.place
    };
    there && allowed.kinds.contains(&kind) && line.contains(allowed.line)
}

#[test]
fn the_pack_and_its_programs_name_nothing_of_one_city() {
    let mut used = vec![false; ALLOWED.len()];
    let mut failures = Vec::new();
    for file in shipped::files() {
        let lines: Vec<&str> = file.source.lines().collect();
        for (line, kind, words) in found(&file.flat) {
            let text = lines[line - 1];
            let mut allowed = false;
            for (at, entry) in ALLOWED.iter().enumerate() {
                if holds(entry, &file.name, text, kind) {
                    used[at] = true;
                    allowed = true;
                }
            }
            if !allowed {
                failures.push(format!("{}:{line}: {kind:?} {words}", file.name));
            }
        }
    }
    assert!(failures.is_empty(), "named:\n{}", failures.join("\n"));
    let unused: Vec<String> = ALLOWED
        .iter()
        .zip(used)
        .filter(|(_, used)| !used)
        .map(|(entry, _)| format!("{} {:?}: {}", entry.place, entry.line, entry.why))
        .collect();
    assert!(
        unused.is_empty(),
        "these allow nothing any longer:\n{}",
        unused.join("\n")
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
