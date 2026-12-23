//! The pack states the Sovereignty Boundary once, as one shared fragment, and
//! its form for a person once, as a second; the liaison's prompt, the Mayor's
//! fragment and the hand's prompt render the first and then the second, each
//! with a part of its own after them, and no other text of the pack repeats
//! either. These tests check that machinery and the pointers at the two
//! passages, and never the passages' words, so that a revision of the words
//! breaks none of them.

use regex::Regex;
use std::fs;
use std::path::Path;

/// One of the two shared passages: its file and its template's name.
struct Passage {
    source: &'static str,
    name: &'static str,
}

const BOUNDARY: Passage = Passage {
    source: "template-fragments/weforge-method-what-and-how.template.md",
    name: "weforge-method-what-and-how",
};
const PERSON: Passage = Passage {
    source: "template-fragments/weforge-method-to-a-person.template.md",
    name: "weforge-method-to-a-person",
};
const PASSAGES: [&Passage; 2] = [&BOUNDARY, &PERSON];

/// The boundary's heading is a name, as its template's is: every pointer at
/// the passage lands on it, so it is held here and changed only on purpose.
const BOUNDARY_HEADING: &str = "## The Sovereignty Boundary";
const HAND: &str = "agents/hand/prompt.template.md";
const HAND_CODEX: &str = "agents/hand-codex/prompt.template.md";
const LIAISON: &str = "agents/liaison/prompt.template.md";
const MAYOR: &str = "template-fragments/weforge-method-mayor.template.md";
const HANDOVER: &str = "skills/handover/SKILL.md";
/// The day the operator approved the two passages, from the record of that
/// approval. A later approval changes it here and in the two comments.
const APPROVED: &str = "2026-12-14";
/// The pack's text that sessions read, where a passage could be repeated.
const PACK_TEXT: &[&str] = &[
    "AGENTS.md",
    "README.md",
    "docs/reference.md",
    "pack.toml",
    "agents",
    "assets",
    "commands",
    "doctor",
    "formulas",
    "methodologies",
    "orders",
    "skills",
    "template-fragments",
];

fn read(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    assert!(path.is_file(), "{relative} is missing");
    fs::read_to_string(path).unwrap()
}

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The text of a section from its heading to the next heading of its level.
fn section(text: &str, heading: &str) -> String {
    let marks = heading.split(' ').next().unwrap();
    let (_, rest) = text
        .split_once(&format!("\n{heading}\n"))
        .unwrap_or_else(|| panic!("the section {heading:?} is missing"));
    rest.split(&format!("\n{marks} "))
        .next()
        .unwrap()
        .to_string()
}

impl Passage {
    /// The call as the renderers spell it, which their layout tests read.
    fn call(&self) -> String {
        format!("{{{{ template \"{}\" . }}}}", self.name)
    }

    /// The passage's template comment.
    fn comment(&self) -> String {
        let text = read(self.source);
        text.split_once("{{- /*")
            .expect("the template comment does not open")
            .1
            .split_once("*/ -}}")
            .expect("the template comment does not close")
            .0
            .to_string()
    }

    /// The passage as the fragment holds it, between its comment and its end.
    fn body(&self) -> String {
        let text = read(self.source);
        let (_, rest) = text
            .split_once("*/ -}}\n")
            .expect("the template comment does not close");
        rest.rsplit_once("{{- end }}")
            .expect("the template does not end")
            .0
            .to_string()
    }

    /// The passage's own heading as its first line gives it, marks included.
    fn heading_line(&self) -> String {
        let body = self.body();
        let first = body.lines().next().unwrap_or_default();
        assert!(
            first.starts_with('#'),
            "{} does not open with its heading: {first:?}",
            self.source
        );
        first.to_string()
    }

    /// The passage's own heading, without its marks.
    fn heading(&self) -> String {
        self.heading_line()
            .trim_start_matches('#')
            .trim()
            .to_string()
    }

    /// Every template action in a text that names the passage, whatever the
    /// action: `template`, `templateFirst`, `define` or `block`.
    fn actions(&self, text: &str) -> Vec<String> {
        Regex::new(&format!(
            r#"\{{\{{[^{{}}]*"{}"[^{{}}]*\}}\}}"#,
            regex::escape(self.name)
        ))
        .unwrap()
        .find_iter(text)
        .map(|found| found.as_str().to_string())
        .collect()
    }

    /// The actions that render the passage: those that name it and do not
    /// define it.
    fn calls(&self, text: &str) -> usize {
        self.actions(text)
            .iter()
            .filter(|action| !is_definition(action))
            .count()
    }

    /// Whether a text defines the passage, however it is spelled.
    fn defines(&self, text: &str) -> bool {
        self.actions(text)
            .iter()
            .any(|action| is_definition(action))
    }

    /// The labels a pointer can name inside the passage: the labels of its
    /// list items and the terms it sets in bold, read from the fragment.
    fn labels(&self) -> Vec<String> {
        let label = Regex::new(r"^\* \*\*([^(:*]+)").unwrap();
        let bold = Regex::new(r"\*\*([^*]+)\*\*").unwrap();
        let mut labels = Vec::new();
        for line in self.body().lines() {
            if let Some(found) = label.captures(line) {
                labels.push(found[1].trim().trim_end_matches('.').to_lowercase());
            }
            for found in bold.captures_iter(line) {
                labels.push(found[1].trim().trim_end_matches(['.', ':']).to_lowercase());
            }
        }
        labels
    }

    /// The headings the passage holds, each as its line gives it.
    fn headings(&self) -> Vec<String> {
        self.body()
            .lines()
            .filter(|line| line.starts_with('#'))
            .map(|line| line.trim_end().to_string())
            .collect()
    }
}

fn is_definition(action: &str) -> bool {
    Regex::new(r"^\{\{-?\s*(define|block)\s")
        .unwrap()
        .is_match(action)
}

/// Text with its markdown emphasis and list marks taken out, and its
/// whitespace squashed, so that a repetition is found whatever its markup.
fn plain(text: &str) -> String {
    squash(&text.replace(['*', '`', '#'], ""))
}

/// Every file of the pack's text, with its path.
fn pack_files() -> Vec<(String, String)> {
    fn walk(root: &Path, path: &Path, out: &mut Vec<(String, String)>) {
        if path.is_dir() {
            let mut entries: Vec<_> = fs::read_dir(path)
                .unwrap()
                .map(|e| e.unwrap().path())
                .collect();
            entries.sort();
            for entry in entries {
                walk(root, &entry, out);
            }
        } else if let Ok(text) = fs::read_to_string(path) {
            let relative = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            out.push((relative, text));
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut out = Vec::new();
    for entry in PACK_TEXT {
        let path = root.join(entry);
        assert!(path.exists(), "{entry} is missing");
        walk(root, &path, &mut out);
    }
    out
}

/// The two calls as every renderer lays them out: the boundary, a blank line,
/// its form for a person, a blank line.
fn pair() -> String {
    format!("{}\n\n{}\n\n", BOUNDARY.call(), PERSON.call())
}

/// A renderer's own part: the text under the third-level heading that
/// directly follows the two calls, to the next second-level heading.
fn own_part(path: &str) -> String {
    let text = read(path);
    let (_, after) = text
        .split_once(&pair())
        .unwrap_or_else(|| panic!("{path} does not render the two passages in order"));
    assert!(
        after.starts_with("### "),
        "{path}: its own part does not follow the two passages under a heading of its own"
    );
    let own = after.split("\n## ").next().unwrap();
    let body = own.split_once('\n').map_or("", |(_, body)| body);
    assert!(!body.trim().is_empty(), "{path}: its own part is empty");
    own.to_string()
}

#[test]
fn each_passage_is_one_named_template() {
    let define = Regex::new(r"\{\{-?\s*(define|block)\s").unwrap();
    for passage in PASSAGES {
        let text = read(passage.source);
        assert!(
            text.starts_with(&format!("{{{{ define \"{}\" -}}}}\n", passage.name)),
            "{} does not open with its definition",
            passage.source
        );
        let second = text.lines().nth(1).unwrap_or_default();
        assert!(
            second.starts_with("{{- /*"),
            "{}: the second line is not the template comment: {second:?}",
            passage.source
        );
        assert!(text.trim_end().ends_with("{{- end }}"));
        assert_eq!(
            define.find_iter(&text).count(),
            1,
            "{}: more than one define",
            passage.source
        );
        // No action of any kind stands in the passage itself, so it renders
        // whole wherever it is called.
        assert!(
            !passage.body().contains("{{"),
            "{} holds a template action in its passage",
            passage.source
        );
    }
    assert_eq!(
        BOUNDARY.heading_line(),
        BOUNDARY_HEADING,
        "the boundary does not keep its heading"
    );
    assert!(
        PERSON.heading_line().starts_with("### "),
        "the form for a person does not open as a part of the boundary's section"
    );
}

#[test]
fn each_comment_assigns_approval_to_thinking_and_wording_to_revision() {
    for passage in PASSAGES {
        let comment = squash(&passage.comment()).to_lowercase();
        for concept in ["operator", "thinking", APPROVED, "approve", "wording"] {
            assert!(
                comment.contains(concept),
                "{}: the comment lacks {concept:?}",
                passage.source
            );
        }
        for pointer in ["operator's words", "words change"] {
            assert!(
                !comment.contains(pointer),
                "{}: the comment retains {pointer:?}",
                passage.source
            );
        }
    }
}

#[test]
fn four_texts_render_the_two_passages_once_each_and_in_order() {
    let mut renderers = Vec::new();
    for (path, text) in pack_files() {
        for passage in PASSAGES {
            if path != passage.source {
                assert!(
                    !passage.defines(&text),
                    "{path} defines {} again",
                    passage.name
                );
            }
        }
        let counts = PASSAGES.map(|passage| passage.calls(&text));
        if counts == [0, 0] {
            continue;
        }
        assert_eq!(
            counts,
            [1, 1],
            "{path} does not render each passage exactly once"
        );
        assert!(
            text.contains(&pair()),
            "{path} does not render the form for a person directly after the boundary, by `template`"
        );
        renderers.push(path);
    }
    assert_eq!(
        renderers,
        [HAND, HAND_CODEX, LIAISON, MAYOR],
        "the passages' renderers"
    );
}

#[test]
fn no_other_text_repeats_a_passage() {
    for passage in PASSAGES {
        // Every clause of six words or more, taken from the fragment itself.
        // The passage is read as one text, so that the clauses are the same
        // however its lines are wrapped.
        let body: Vec<String> = passage
            .body()
            .lines()
            .filter(|line| !line.starts_with('#'))
            .map(str::to_string)
            .collect();
        let clauses: Vec<String> = plain(&body.join("\n"))
            .split(['.', '?', ';', ':', '—', '(', ')'])
            .map(|clause| clause.trim().to_string())
            .filter(|clause| clause.split(' ').count() >= 6)
            .collect();
        assert!(
            clauses.len() >= 6,
            "{} yields too few clauses to check",
            passage.source
        );
        for (path, text) in pack_files() {
            if path == passage.source {
                continue;
            }
            let text = plain(&text);
            for clause in &clauses {
                assert!(!text.contains(clause.as_str()), "{path} repeats {clause:?}");
            }
        }
    }
}

#[test]
fn the_liaison_renders_the_passages_after_its_opening() {
    let text = read(LIAISON);
    let (before, _) = text
        .split_once(&format!("\n\n{}", pair()))
        .expect("the two calls do not stand in order between blank lines");
    let opening = before
        .split_once("\n# Liaison\n\n")
        .expect("the prompt's title does not precede the passages")
        .1;
    assert!(
        !opening.contains("\n## "),
        "a section stands between the opening and the passages"
    );
    let first = opening.split("\n\n").next().unwrap();
    assert!(
        squash(first).contains(&format!("`{BOUNDARY_HEADING}`")),
        "the opening's first paragraph does not point at the boundary by its heading"
    );
    let own = own_part(LIAISON);
    assert!(
        own.starts_with("### At your crossings\n"),
        "the liaison's own part does not follow the passages"
    );
    let after = text.split_once(own.as_str()).unwrap().1;
    assert!(
        after.starts_with("\n## The operator's part\n"),
        "the operator's part does not follow the liaison's own part"
    );
}

#[test]
fn the_mayor_s_fragment_opens_with_the_passages() {
    let text = read(MAYOR);
    assert!(
        text.starts_with(&format!(
            "{{{{ define \"weforge-method-mayor\" -}}}}\n{}",
            pair()
        )),
        "the passages do not open the Mayor's fragment"
    );
    let own = own_part(MAYOR);
    assert!(
        own.starts_with("### At the Mayor's crossings\n"),
        "the Mayor's own part does not follow the passages"
    );
    let after = text.split_once(own.as_str()).unwrap().1;
    assert!(
        after.starts_with("\n## Your WeForge role\n"),
        "the Mayor's role does not follow its own part"
    );
}

#[test]
fn the_hand_renders_the_passages_between_its_charge_and_what_it_keeps() {
    let text = read(HAND);
    let (before, _) = text
        .split_once(&format!("\n\n{}", pair()))
        .expect("the two calls do not stand in order between blank lines");
    let heading = before
        .rfind("\n## ")
        .expect("a section precedes the passages");
    assert!(
        before[heading..].starts_with("\n## Your charge\n"),
        "the passages do not follow the hand's charge"
    );
    assert!(
        before.ends_with("{{- end }}"),
        "the slot for a person's own pack is not the charge's last line"
    );
    let claim = text
        .find("gc hook --claim --json")
        .expect("the prompt does not give the claim");
    assert!(
        claim < before.len(),
        "the claim does not come before the passages"
    );
    let own = own_part(HAND);
    let after = text.split_once(own.as_str()).unwrap().1;
    assert!(
        after.starts_with("\n## What a hand keeps\n"),
        "what a hand keeps does not follow the hand's own part"
    );
    // The Codex hand reads the same prompt, as `tests/pack.rs` holds.
    assert_eq!(read(HAND_CODEX), text, "the two hands' prompts differ");
}

#[test]
fn every_pointer_names_a_place_the_passages_hold() {
    let liaison = read(LIAISON);
    let mayor = read(MAYOR);
    let hand = read(HAND);
    let handover = read(HANDOVER);
    // The skill's introduction, above its first section, is where it points.
    let introduction = handover.split("\n## ").next().unwrap().to_string();
    let opening = liaison
        .split_once("\n# Liaison\n\n")
        .expect("the liaison's prompt has no title")
        .1
        .split(&pair())
        .next()
        .unwrap()
        .to_string();

    // The places that point at the boundary by its heading. A skill names it
    // without marks, since its reader's prompt gives the heading its level.
    for (place, text, pointer) in [
        (
            "the liaison's opening",
            opening.clone(),
            format!("`{BOUNDARY_HEADING}`"),
        ),
        (
            "the liaison's mail",
            section(&liaison, "## Your mail"),
            format!("`{BOUNDARY_HEADING}`"),
        ),
        (
            "what the liaison answers and brings",
            section(&liaison, "## What you answer and what you bring"),
            format!("`{BOUNDARY_HEADING}`"),
        ),
        (
            "the Mayor's section on the liaison",
            section(&mayor, "### The liaison"),
            format!("`{BOUNDARY_HEADING}`"),
        ),
        (
            "the handover skill",
            introduction.clone(),
            format!("`{}`", BOUNDARY.heading()),
        ),
    ] {
        assert!(
            squash(&text).contains(&pointer),
            "{place} does not point at {pointer}"
        );
    }

    // A span of code that names a heading by its marks is a pointer: it is a
    // heading one of the passages holds, at the level it claims, or a heading
    // of its own file. In a sentence that names a passage by its heading, a
    // span that reads as a label (it opens with a capital and holds a space)
    // is a pointer into that passage: it is one of that passage's labels.
    // Headings and labels are read from the fragments, so the check rests on
    // no wording.
    let span = Regex::new(r"`([^`]+)`").unwrap();
    for (place, file, text) in [
        ("the liaison's opening", &liaison, opening),
        (
            "the liaison's mail",
            &liaison,
            section(&liaison, "## Your mail"),
        ),
        (
            "what the liaison answers and brings",
            &liaison,
            section(&liaison, "## What you answer and what you bring"),
        ),
        ("the liaison's own part", &liaison, own_part(LIAISON)),
        (
            "the Mayor's section on the liaison",
            &mayor,
            section(&mayor, "### The liaison"),
        ),
        ("the Mayor's own part", &mayor, own_part(MAYOR)),
        ("the hand's own part", &hand, own_part(HAND)),
        ("the handover skill", &handover, introduction),
    ] {
        let text = squash(&text);
        for sentence in text.split(". ") {
            let names: Vec<&str> = span
                .captures_iter(sentence)
                .map(|found| found.get(1).unwrap().as_str())
                .collect();
            // The passages this sentence names, by a heading with its marks
            // or, as a skill does, without them.
            let named: Vec<&Passage> = PASSAGES
                .into_iter()
                .filter(|passage| {
                    names
                        .iter()
                        .any(|name| *name == passage.heading_line() || *name == passage.heading())
                })
                .collect();
            for name in names {
                if name.starts_with('#') {
                    assert!(
                        PASSAGES.iter().any(|passage| passage
                            .headings()
                            .iter()
                            .any(|line| line.as_str() == name))
                            || file.contains(&format!("\n{name}\n")),
                        "{place} names the heading {name:?}, which neither passage nor its own file holds"
                    );
                } else if !named.is_empty()
                    && name.starts_with(char::is_uppercase)
                    && name.contains(' ')
                {
                    assert!(
                        named.iter().any(|passage| {
                            passage.heading() == name
                                || passage.labels().contains(&name.to_lowercase())
                        }),
                        "{place} names {name:?}, which the passage it points at does not hold"
                    );
                }
            }
        }
    }

    // The liaison's mail names the rule it puts its lines to by its label,
    // and the Mayor's and the hand's own parts name a test the boundary sets
    // in bold. Which label and which test are read from the fragment.
    let labels = BOUNDARY.labels();
    let mail = squash(&section(&liaison, "## Your mail"));
    assert!(
        span.captures_iter(&mail)
            .any(|found| labels.contains(&found[1].to_lowercase())),
        "the liaison's mail names no label of the boundary"
    );
    let bold = Regex::new(r"\*\*([^*]+)\*\*").unwrap();
    let boundary = BOUNDARY.body();
    let tests: Vec<String> = boundary
        .lines()
        .filter(|line| line.starts_with("* "))
        .flat_map(|line| {
            // A term set in bold inside an item, not the item's own label.
            bold.captures_iter(line)
                .filter(|found| found.get(0).unwrap().start() > 2)
                .map(|found| found[1].to_lowercase())
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(!tests.is_empty(), "the boundary sets no test in bold");
    for path in [MAYOR, HAND] {
        let own = squash(&own_part(path)).to_lowercase();
        assert!(
            tests.iter().any(|test| own.contains(test.as_str())),
            "{path}: its own part names none of the boundary's tests"
        );
    }
}

#[test]
fn the_handover_skill_keeps_no_test_of_its_own() {
    let text = read(HANDOVER);
    assert!(
        !text.contains("{{"),
        "the skill holds template syntax, which a skill does not render"
    );
    assert!(
        !text.contains("## One test"),
        "the skill keeps a test of its own"
    );
    let ways = section(&text, "## How a handover goes wrong");
    let listed = ways.lines().filter(|line| line.starts_with("- ")).count();
    assert!(
        listed >= 6,
        "the skill lists {listed} ways: the thin handover is not added to the five it had"
    );
}
