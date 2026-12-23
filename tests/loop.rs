//! The loop's skill gives the commands a session copies to open a feature.

/// A feature's record is an epic with a bead for each phase. A bead of the
/// store's own `feature` type would be handed out as work.
#[test]
fn the_copied_commands_make_an_epic_and_its_three_phases() {
    let skill = include_str!("../skills/loop/SKILL.md");
    let creates: Vec<&str> = skill
        .lines()
        .filter(|line| line.starts_with("gc bd --city <city> create ") && !line.contains("member:"))
        .collect();
    assert_eq!(creates.len(), 4, "{creates:#?}");
    assert!(creates[0].contains(" -t epic -l <slug> "), "{}", creates[0]);
    for (line, phase) in creates[1..].iter().zip(["brainstorm", "plan", "build"]) {
        assert!(
            line.contains(&format!(" --parent <epic> -l phase:{phase} ")),
            "{line}"
        );
    }
    assert!(!skill.contains("-t feature"));
}
