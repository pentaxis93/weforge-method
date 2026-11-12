//! loop-in-city: derive rearranges the approved plan's text into build inputs.

use std::path::PathBuf;

use serde_json::{Value, json};
use weforge_method::derive::{Context, read_part, read_spec, render};

const PLAN_PATH: &str = "docs/superpowers/plans/2026-11-11-loop-in-city.md";
const SPEC_PATH: &str = "docs/superpowers/specs/2026-11-10-loop-in-city-design.md";
const PLAN: &str = include_str!("../docs/superpowers/plans/2026-11-11-loop-in-city.md");
const SPEC: &str = include_str!("../docs/superpowers/specs/2026-11-10-loop-in-city-design.md");
const FIXTURE_PLAN: &str = include_str!("fixtures/derive/plan.md");
const FIXTURE_SPEC: &str = include_str!("fixtures/derive/spec.md");
const INVALID_PLAN: &str = include_str!("fixtures/derive/invalid-plan.md");

fn fixture_context() -> Context {
    Context {
        slug: "loop-in-city".into(),
        rig: "weforge-commons".into(),
        rig_root: "/workspace/commons".into(),
        work_dir: "/builds/loop-in-city/part-8".into(),
        spec_path: "/workspace/method/tests/fixtures/derive/spec.md".into(),
        plan_path: "/workspace/method/tests/fixtures/derive/plan.md".into(),
        priority: 1,
        time: "2026-11-12T00:00:00Z".into(),
    }
}

fn fixture_files() -> weforge_method::derive::Files {
    render(
        &read_part(FIXTURE_PLAN, 8).unwrap(),
        &read_spec(FIXTURE_SPEC).unwrap(),
        &fixture_context(),
    )
}

#[test]
fn the_plan_header_supplies_the_slug_and_spec_path() {
    let part = read_part(PLAN, 8).unwrap();
    assert_eq!(part.slug, "loop-in-city");
    assert_eq!(part.spec_path, PathBuf::from(SPEC_PATH));
    let part = read_part(FIXTURE_PLAN, 8).unwrap();
    assert_eq!(part.slug, "loop-in-city");
    assert_eq!(
        part.spec_path,
        PathBuf::from("tests/fixtures/derive/spec.md")
    );
}

fn payload(tasks_md: &str) -> Value {
    serde_json::from_str(
        tasks_md
            .split_once("```yaml\n")
            .unwrap()
            .1
            .split_once("\n```")
            .unwrap()
            .0,
    )
    .unwrap()
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    text.split_once(start).unwrap().1.split_once(end).unwrap().0
}

fn brief(section: &str) -> String {
    section
        .split_inclusive('\n')
        .filter(|line| !line.starts_with("- [ ]"))
        .collect()
}

#[test]
fn a_brief_is_carried_verbatim() {
    let files = fixture_files();
    let payload = payload(&files.tasks_md);
    let source = FIXTURE_PLAN.split_once("#### Task 8.1:").unwrap().1;
    let source = format!(
        "#### Task 8.1:{}",
        source.split_once("#### Task 8.2:").unwrap().0
    );
    assert_eq!(
        payload["convoys"][0]["beads"][0]["description"],
        brief(&source)
    );
    assert!(
        payload["convoys"][0]["beads"][0]["description"]
            .as_str()
            .unwrap()
            .contains("### Part 99: ignore, this is code")
    );
    assert_eq!(payload["convoys"][0]["beads"].as_array().unwrap().len(), 2);
}

#[test]
fn the_requirements_file_is_the_specs_and_the_parts_text() {
    let files = fixture_files();
    assert_eq!(
        between(
            &files.requirements_md,
            "## Problem Statement\n",
            "## Solution\n"
        ),
        between(FIXTURE_SPEC, "## Intent\n", "## Non-goals\n")
    );
    assert_eq!(
        between(&files.requirements_md, "## Solution\n", "## User Stories\n"),
        between(
            FIXTURE_PLAN,
            "### Part 8: weforge-commons, carry the plan's text\n",
            "**Requirements**\n"
        )
    );
    assert_eq!(
        between(
            &files.requirements_md,
            "## User Stories\n",
            "## Out Of Scope\n"
        ),
        between(FIXTURE_PLAN, "**Requirements**\n", "#### Task 8.1:")
    );
    assert_eq!(
        between(
            &files.requirements_md,
            "## Out Of Scope\n",
            "## Other Notes\n"
        ),
        between(FIXTURE_SPEC, "## Non-goals\n", "## Later\n")
    );
}

#[test]
fn every_path_is_absolute() {
    let files = fixture_files();
    let context = fixture_context();
    for text in [
        &files.requirements_md,
        &files.implementation_plan_md,
        &files.tasks_md,
    ] {
        let front = text
            .strip_prefix("---\n")
            .unwrap()
            .split_once("\n---\n")
            .unwrap()
            .0;
        for line in front.lines() {
            let (key, value) = line.split_once(": ").unwrap();
            if matches!(
                key,
                "rig_root" | "artifact_root" | "requirements_file" | "implementation_plan_file"
            ) {
                let value: String = serde_json::from_str(value).unwrap();
                assert!(std::path::Path::new(&value).is_absolute(), "{line}");
                let expected = match key {
                    "rig_root" => context.rig_root.clone(),
                    "artifact_root" => context.work_dir.clone(),
                    "requirements_file" => context.work_dir.join("requirements.md"),
                    "implementation_plan_file" => context.work_dir.join("implementation-plan.md"),
                    _ => unreachable!(),
                };
                assert_eq!(PathBuf::from(value), expected);
            }
        }
    }
    assert!(files.requirements_md.contains(&format!(
        "Spec: {}. Plan: {}, Part 8.",
        context.spec_path.display(),
        context.plan_path.display()
    )));
}

#[test]
fn nothing_is_composed() {
    let files = fixture_files();
    let requirements = files.requirements_md.split_once("\n---\n").unwrap().1;
    let context = fixture_context();
    let prose = between(
        FIXTURE_PLAN,
        "### Part 8: weforge-commons, carry the plan's text\n",
        "**Requirements**\n",
    );
    let list = between(FIXTURE_PLAN, "**Requirements**\n", "#### Task 8.1:");
    let intent = between(FIXTURE_SPEC, "## Intent\n", "## Non-goals\n");
    let non_goals = between(FIXTURE_SPEC, "## Non-goals\n", "## Later\n");
    assert_eq!(
        requirements,
        format!(
            "\n# Requirements: carry the plan's text\n\n## Problem Statement\n{intent}## Solution\n{prose}## User Stories\n{list}## Out Of Scope\n{non_goals}## Other Notes\n\nSpec: {}. Plan: {}, Part 8.\n",
            context.spec_path.display(),
            context.plan_path.display()
        )
    );
    let implementation = files
        .implementation_plan_md
        .split_once("\n---\n")
        .unwrap()
        .1;
    assert_eq!(
        implementation,
        format!(
            "\n# Implementation Plan: carry the plan's text\n\n## Summary\n{prose}## Current System\n\nAs each task's brief describes it.\n\n## Proposed Implementation\n\nTask 8.1: carry `text: # literal` (requirements 1)\nTask 8.2: chain the second task (requirements 2)\n\n## Testing\n\nTask 8.1:\n\nVerify: `cargo test --test derive`\nwith the fixture's exact text.\n\nTask 8.2:\n\nVerify: `cargo test --test derive`.\n\n## Rollout\n\nOne convoy of the part's tasks in order, slung through the city's continuation; publish merges it through the forge.\n\n## Open Questions\n\nThe approved plan, {}, Part 8, leaves none open.\n",
            context.plan_path.display()
        )
    );
    let tasks = files.tasks_md.split_once("\n---\n").unwrap().1;
    assert!(
        tasks.starts_with(
            "\n# Tasks: carry the plan's text\n\n## Bead Creation Payload\n\n```yaml\n"
        )
    );
    assert!(tasks.ends_with("\n```\n"));
    let payload = payload(&files.tasks_md);
    assert_eq!(payload["convoys"][0]["description"], prose);
    assert_eq!(
        payload["convoys"][0]["beads"][0]["title"],
        "carry `text: # literal`"
    );
    assert_eq!(
        payload["convoys"][0]["beads"][1]["title"],
        "chain the second task"
    );
}

#[test]
fn a_missing_part_is_named() {
    assert_eq!(
        read_part(FIXTURE_PLAN, 7).unwrap_err().to_string(),
        "no part 7"
    );
}

#[test]
fn a_missing_requirements_list_is_named() {
    assert_eq!(
        read_part(INVALID_PLAN, 8).unwrap_err().to_string(),
        "part 8 has no **Requirements** list"
    );
}

#[test]
fn a_missing_covers_line_is_named() {
    let plan = FIXTURE_PLAN.replace("**Covers:** 2\n", "");
    assert_eq!(
        read_part(&plan, 8).unwrap_err().to_string(),
        "task 8.2 names no **Covers:**"
    );
}

#[test]
fn an_unknown_requirement_is_named() {
    let plan = FIXTURE_PLAN.replace("**Covers:** 2", "**Covers:** 3");
    assert_eq!(
        read_part(&plan, 8).unwrap_err().to_string(),
        "task 8.2 covers 3, which the part does not list"
    );
}

#[test]
fn task_numbers_must_be_in_order() {
    let plan = FIXTURE_PLAN.replace("#### Task 8.2:", "#### Task 8.3:");
    assert_eq!(
        read_part(&plan, 8).unwrap_err().to_string(),
        "task numbers are not 8.1, 8.2, … in order"
    );
}

#[test]
fn this_plans_part_8_reads_and_renders() {
    let part = read_part(PLAN, 8).expect("the approved loop-in-city plan's Part 8");
    let spec = read_spec(SPEC).expect("the approved loop-in-city spec");
    let source_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let context = Context {
        slug: "loop-in-city".into(),
        rig: "weforge-commons".into(),
        rig_root: PathBuf::from("/var/mnt/scratch/loop-in-city/rig"),
        work_dir: PathBuf::from("/var/mnt/scratch/loop-in-city/weforge-build.loop-in-city.8"),
        spec_path: source_root.join(SPEC_PATH),
        plan_path: source_root.join(PLAN_PATH),
        priority: 2,
        time: "2026-11-12T00:00:00Z".into(),
    };
    let files = render(&part, &spec, &context);

    // This sibling heading ends Part 8; the Mayor's drill is not build work.
    let part_source = PLAN
        .split_once("### Part 8: weforge-commons, the loop's record and CONTRIBUTING\n")
        .unwrap()
        .1
        .split_once("### The final drill (the Mayor, part 8's run)\n")
        .unwrap()
        .0;
    let (prose, rest) = part_source.split_once("**Requirements**\n").unwrap();
    let requirements = rest.split_once("#### Task 8.1:").unwrap().0;
    let user_stories = files
        .requirements_md
        .split_once("## User Stories\n")
        .expect("requirements contain the part's list")
        .1
        .split_once("## Out Of Scope\n")
        .unwrap()
        .0;
    assert_eq!(user_stories.trim(), requirements.trim());
    assert_eq!(
        requirements
            .lines()
            .filter(|line| {
                line.as_bytes().first().is_some_and(u8::is_ascii_digit) && line.contains(". ")
            })
            .count(),
        5
    );

    assert!(
        files
            .tasks_md
            .split_once("\n---\n")
            .unwrap()
            .0
            .lines()
            .any(|line| { line == "status: approved" || line == "status: \"approved\"" }),
        "the upstream creation script requires approved tasks"
    );
    let payload_text = files
        .tasks_md
        .split_once("## Bead Creation Payload\n")
        .unwrap()
        .1
        .split_once("```yaml\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let payload: Value = serde_json::from_str(payload_text).expect("JSON inside the YAML fence");
    assert_eq!(payload["target_rig"], "weforge-commons");
    assert_eq!(payload["labels"], json!(["loop-in-city"]));
    let convoys = payload["convoys"].as_array().unwrap();
    assert_eq!(convoys.len(), 1);
    let convoy = &convoys[0];
    assert_eq!(convoy["key"], "part-8");
    assert_eq!(
        convoy["title"],
        "weforge-commons: the loop's record and CONTRIBUTING (loop-in-city)"
    );
    assert_eq!(convoy["description"].as_str().unwrap().trim(), prose.trim());
    let beads = convoy["beads"].as_array().unwrap();
    assert_eq!(beads.len(), 2, "the drill's 8.0 and 8.3 are outside Part 8");
    assert_eq!(beads[0]["key"], "8.1");
    assert_eq!(beads[1]["key"], "8.2");
    assert_eq!(beads[0]["dependencies"], json!([]));
    assert_eq!(beads[1]["dependencies"], json!(["8.1"]));

    // Compare the actual source sections byte for byte after dropping checklist
    // lines, retaining their headings, paragraph spacing and final newlines.
    let first_start = part_source.find("#### Task 8.1:").unwrap();
    let second_start = part_source.find("#### Task 8.2:").unwrap();
    let sections = [
        &part_source[first_start..second_start],
        &part_source[second_start..],
    ];
    for (bead, section) in beads.iter().zip(sections) {
        let brief: String = section
            .split_inclusive('\n')
            .filter(|line| !line.starts_with("- [ ]"))
            .collect();
        assert_eq!(bead["description"].as_str().unwrap(), brief);
        assert_eq!(bead["type"], "task");
        assert_eq!(bead["priority"], 2);
    }
}
