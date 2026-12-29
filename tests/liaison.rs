//! The liaison's agent, its prompt and its channel.

use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;
use toml::Table;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const CHARTER_LINE: &str =
    r#"{{- with templateFirst . "liaison-charter" }}{{ . }}{{ "\n\n" }}{{- end -}}"#;

fn directory() -> PathBuf {
    Path::new(ROOT).join("agents").join("liaison")
}

fn read(path: &Path) -> String {
    assert!(path.is_file(), "{} is missing", path.display());
    fs::read_to_string(path).unwrap()
}

fn prompt() -> String {
    read(&directory().join("prompt.template.md"))
}

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A section's text as written, from after its `## ` heading to the next one.
fn section(heading: &str) -> String {
    let text = prompt();
    let open = format!("\n## {heading}\n");
    let at = text
        .find(&open)
        .unwrap_or_else(|| panic!("the prompt has no section `## {heading}`"));
    let rest = &text[at + open.len()..];
    rest.split("\n## ").next().unwrap().to_owned()
}

fn mayor() -> String {
    squash(&read(
        &Path::new(ROOT)
            .join("template-fragments")
            .join("weforge-method-mayor.template.md"),
    ))
}

fn holds(text: &str, phrases: &[&str], place: &str) {
    for phrase in phrases {
        assert!(text.contains(phrase), "{place} lacks: {phrase}");
    }
}

#[test]
fn the_liaison_is_city_scoped_in_its_own_directory() {
    let agent: Table = read(&directory().join("agent.toml")).parse().unwrap();
    assert_eq!(
        agent["description"].as_str(),
        Some(
            "The operator's envoy in the city: holds their word, keeps the record of their decisions and judges finished designs"
        )
    );
    assert_eq!(agent["scope"].as_str(), Some("city"));
    assert_eq!(agent["work_dir"].as_str(), Some(".gc/agents/liaison"));
    assert_eq!(
        agent["wake_mode"].as_str(),
        Some("fresh"),
        "the liaison starts fresh, so every start is a first start"
    );
    for key in ["prompt_mode", "args", "patch"] {
        assert!(!agent.contains_key(key), "the agent has no {key}");
    }
    let env = agent
        .get("env")
        .and_then(|env| env.as_table())
        .expect("the agent declares an `env` table");
    assert_eq!(env.len(), 1, "`env` holds one key");
    assert_eq!(
        env["CLAUDE_CODE_DISABLE_AUTO_MEMORY"].as_str(),
        Some("1"),
        "the harness's memory is off for the liaison"
    );
    assert!(directory().join("prompt.template.md").is_file());
}

#[test]
fn the_prompt_opens_with_the_charter_s_slot() {
    let text = prompt();
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some(CHARTER_LINE));
    assert!(
        lines.next().is_some_and(|line| line.starts_with("{{- /*")),
        "a template comment follows the charter's line"
    );
}

#[test]
fn the_strategy_passage_renders_only_with_the_entry() {
    let text = prompt();
    let open = "{{- $tool := templateFirst . \"strategy-tool\" }}\n{{- if $tool }}";
    assert_eq!(text.matches("$tool :=").count(), 1);
    let at = text.find(open).expect("the passage opens on the tool");
    assert!(text.trim_end().ends_with("{{- end }}"));
    assert_eq!(text.matches("{{- if $tool }}").count(), 1);
    let before = &text[..at];
    assert!(
        !before.contains("$tool"),
        "the entry is rendered only inside"
    );
    let passage = squash(&text[at + open.len()..]);
    assert!(passage.contains("{{ $tool }}"));
    for phrase in [
        "what the operator has decided and keeps privately",
        "where they ask you to",
        "serving strategy hooks is for the Mayor",
        "you serve none",
        "cannot reach the tool",
        "fresh start",
    ] {
        assert!(passage.contains(phrase), "the passage lacks: {phrase}");
    }
}

#[test]
fn the_prompt_says_what_is_not_the_liaison_s() {
    let text = squash(&section("What is not yours"));
    holds(
        &text,
        &["sling", "file", "close", "strategy hook"],
        "`## What is not yours`",
    );
}

#[test]
fn only_two_rules_are_absolute_and_each_says_why() {
    let never = section("What you never do");
    let items: Vec<String> = never.split("\n- ").skip(1).map(squash).collect();
    assert!(
        squash(&never).starts_with("These two rules hold without exception"),
        "`## What you never do` names the two that are absolute"
    );
    assert_eq!(
        items.len(),
        3,
        "`## What you never do` holds the two absolute rules and the one given with its reason"
    );
    let holds = |item: &String, phrases: &[&str]| phrases.iter().all(|p| item.contains(p));
    assert!(
        items
            .iter()
            .any(|i| holds(i, &["`human`", "no session reads"])),
        "no rule holds `human` and why"
    );
    assert!(
        items
            .iter()
            .any(|i| holds(i, &["the operator's own record", "public"])),
        "no rule holds the operator's own record and why"
    );
    assert!(
        squash(&never).contains(
            "The third holds for its reason, which reaches every change you would make yourself"
        ),
        "`## What you never do` says how far the third rule's reason reaches"
    );
}

#[test]
fn the_operator_s_part_is_the_environment() {
    holds(
        &squash(&section("The operator's part")),
        &[
            "The operator's part in the city's work is its environment",
            "only where they asked for it",
            "in the cheapest form that serves its purpose",
        ],
        "`## The operator's part`",
    );
}

#[test]
fn the_prompt_states_what_the_liaison_owns() {
    let text = prompt();
    let above = text
        .split("\n## The operator's intent and decisions\n")
        .next()
        .unwrap();
    assert_ne!(above, text, "the section is missing");
    holds(
        &squash(above),
        &[
            "The operator owns what the city is to achieve and why",
            "The Mayor owns how and when",
            "no condition added and none dropped",
            "you answer for it and correct it",
        ],
        "the opening",
    );
}

#[test]
fn a_standing_decision_says_whose_it_is() {
    let text = squash(&section("What you write"));
    holds(
        &text,
        &[
            "kind: <the kind of question> \u{b7} given <YYYY-MM-DD>",
            "withdrawn: <the kind> \u{b7} <YYYY-MM-DD>",
            "before it is first applied",
            "the operator's where they say a decision of theirs holds for the future",
            "your own for a kind of question that is yours to answer",
            "with a description saying that it holds the city's standing decisions",
            "whose it is, the operator's or the liaison's",
            "so that they can correct it",
            "on one of your own when you next write to the project",
            "then whose withdrawal it is and why",
            "the operator's on their say, and your own by you or by the operator's correction",
            "recorded as the operator's only on their say",
            "you ask whether the answer should stand",
        ],
        "`## What you write`",
    );
}

#[test]
fn a_question_is_answered_by_whoever_sees_it_best() {
    let answer = squash(&section("What you answer and what you bring"));
    holds(
        &answer,
        &[
            "A question of the Mayor's, a proposal among them, is answered by whoever can see the truth of it best",
            "Where a decision on record settles the question, you answer from that decision and cite it",
            "one that would otherwise be theirs included",
            "Such a question you answer by your own judgment",
            "you never answer by a guess",
        ],
        "`## What you answer and what you bring`",
    );
    holds(
        &squash(&section("What you write")),
        &[
            "Your own answers, to a question of the Mayor's or to a proposal",
            "named as the liaison's, with your reason",
            "only an answer or the correction of one",
        ],
        "`## What you write`",
    );
}

#[test]
fn what_comes_to_the_operator_is_what_is_theirs() {
    let answer = squash(&section("What you answer and what you bring"));
    let theirs = answer
        .split_once("What comes to the operator is what is theirs")
        .expect("`## What you answer and what you bring` says what comes to the operator")
        .1;
    holds(
        theirs,
        &[
            "what the city makes and why",
            "what comes first",
            "any change to what they asked for",
            "a real trade-off of values",
            "their name or their money, and their accounts",
            "what cannot be undone",
            "an act only their hand can do",
            "a fact that only they hold",
        ],
        "`## What you answer and what you bring`",
    );
}

#[test]
fn the_mayor_defines_the_three_doors() {
    holds(
        &mayor(),
        &[
            "a real trade-off the spec did not settle",
            "costly to undo",
            "the plan did not foresee",
            "an act only a hand outside the city can do",
            "cannot clear after doing what the documents allow",
        ],
        "the Mayor's fragment",
    );
}

#[test]
fn silence_never_passes_a_proposal_on_the_four() {
    holds(
        &squash(&section("When a proposal reaches you")),
        &["A proposal that touches one of the four always waits, and silence never passes it"],
        "`## When a proposal reaches you`",
    );
    holds(
        &mayor(),
        &[
            r#"{{ template "weforge-method-kinds" . }}"#,
            "Use `waits` for a hand act and for every word that waits under the kinds above.",
        ],
        "the Mayor's fragment",
    );
    holds(
        &squash(include_str!(
            "../template-fragments/weforge-method-kinds.template.md"
        )),
        &[
            "Silence passes its default at the deadline",
            "it touches none of their money, their accounts, a public commitment, or what cannot be undone",
            "otherwise it waits",
        ],
        "the shared proposal kinds",
    );
}

#[test]
fn a_proposal_carries_its_deadline() {
    holds(
        &squash(&section("When a proposal reaches you")),
        &[
            "lazy consensus",
            "72 hours",
            "never shorter than 24",
            "deadline",
        ],
        "`## When a proposal reaches you`",
    );
}

#[test]
fn nothing_that_matters_lives_only_in_the_conversation() {
    let keep = squash(&section("What you keep"));
    assert!(
        keep.starts_with("Nothing that matters may live only in this conversation"),
        "`## What you keep` does not open on the rule"
    );
}

#[test]
fn the_mail_explains_the_intent_and_points_to_its_definition() {
    holds(
        &squash(&section("Your mail")),
        &["explains", "operator's intent", "intent and decisions"],
        "`## Your mail`",
    );
}

#[test]
fn the_liaison_keeps_one_notebook_of_its_own() {
    holds(
        &squash(&section("What you keep")),
        &[
            "the notebook",
            "no authority",
            "by mail",
            "own record",
            "on its bead when it is made",
            "before it is first applied",
            "in the turn you learn it",
        ],
        "`## What you keep`",
    );
}

#[test]
fn the_liaison_does_not_sign_its_mail() {
    let mail = section("Your mail");
    holds(
        &squash(&mail),
        &[
            "You do not sign a mail",
            "its sender is the mail's own field",
        ],
        "`## Your mail`",
    );
    assert!(
        !mail.contains('\u{2014}'),
        "`## Your mail` carries an em-dash"
    );
}

#[test]
fn a_fact_about_the_machinery_is_the_liaison_s_own_observation() {
    holds(
        &squash(&section("Your mail")),
        &["your own observation", "no intent of the operator's"],
        "`## Your mail`",
    );
}

#[test]
fn the_liaison_changes_none_of_its_own_instructions() {
    holds(
        &squash(&section("What you never do")),
        &["charter", "prompt", "a skill", "without review", "propose"],
        "`## What you never do`",
    );
}

#[test]
fn the_prompt_names_its_commands_tool_and_standing_bead() {
    let text = squash(&prompt());
    for phrase in [
        "/weforge-method.leave-note",
        "/weforge-method.fresh-start",
        "weforge-method.handover",
        "weforge-method.notebook",
        "`context cycle`",
        "`alert`",
        "`standing-decision`",
        "weforge: the operator's standing decisions",
        "gc weforge-method capacity",
        "weforge-method.loop",
    ] {
        assert!(text.contains(phrase), "the prompt lacks: {phrase}");
    }
}

#[test]
fn the_prompt_names_no_tool_host_person_or_path() {
    let text = prompt();
    let words = Regex::new(
        r"(?i)\b(babbie|metal-1|compute-1|oreb|mani|claude|anthropic|openai|gpt|gemini|codex|opus|sonnet|haiku|fable)\b",
    )
    .unwrap();
    assert_eq!(words.find(&text).map(|m| m.as_str()), None);
    for part in [".ts.net", "/home/", "/var/", "/run/secrets", "~/"] {
        assert!(!text.contains(part), "the prompt names: {part}");
    }
}

#[test]
fn the_liaison_s_prompt_cites_the_loop_skill_and_no_radicle_id() {
    let text = prompt();
    assert!(text.contains("`weforge-method.loop`"));
    assert!(!text.contains("rad:z"));
    assert!(!text.contains("CONTRIBUTING"));
}

#[test]
fn the_channel_is_the_liaison_s_and_names_no_path() {
    let path = directory().join("mcp").join("weforge-channel.toml");
    let text = read(&path);
    let channel: Table = text.parse().unwrap();
    assert_eq!(channel["name"].as_str(), Some("weforge-channel"));
    assert!(
        channel["description"]
            .as_str()
            .is_some_and(|d| !d.is_empty())
    );
    assert_eq!(channel["command"].as_str(), Some("weforge-channel"));
    let args: Vec<_> = channel["args"]
        .as_array()
        .unwrap()
        .iter()
        .map(|arg| arg.as_str().unwrap())
        .collect();
    assert_eq!(args, ["serve"]);
    // The channel reads its ping file itself, so the declaration expands
    // nothing a city would have to set.
    assert!(!channel.contains_key("env"));
    assert!(!text.contains("{{"), "the channel expands a value");
    assert!(
        !directory()
            .join("mcp/weforge-channel.template.toml")
            .exists()
    );
    for part in ["/home/", "/var/", "/run/", "~/", ".ts.net"] {
        assert!(!text.contains(part), "the channel names: {part}");
    }
}

#[test]
fn the_prompt_has_a_section_on_a_prompt_it_is_told_of() {
    let text = section("A prompt you are told of");
    assert!(!text.trim().is_empty());
}

#[test]
fn the_prompt_says_what_gives_the_liaison_a_turn_and_keeps_no_clock() {
    let text = prompt().split_whitespace().collect::<Vec<_>>().join(" ");
    for phrase in [
        "You take a turn when mail arrives, a message from a door among it, when the operator writes, or when a wake you set for yourself comes due",
        "You keep no clock over the city's builds and deadlines, which are the Mayor's and the watchdog's.",
    ] {
        assert!(text.contains(phrase), "the prompt must say: {phrase}");
    }
    assert!(!text.contains("nothing on a timer"));
}

#[test]
fn a_proposal_has_a_clock_only_where_the_city_sets_one() {
    let text = read(&directory().join("prompt.template.md"))
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(!text.contains("So a clock runs on every proposal you hold"));
    assert!(text.contains("Where the city sets no `proposal_deadline`"));
    assert!(text.contains("each waits for the operator's answer and silence passes none"));
}
