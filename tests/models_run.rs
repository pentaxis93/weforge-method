use std::process::Command;

#[test]
fn a_review_requires_the_authors_maker_before_reading_any_account() {
    let output = Command::new(env!("CARGO_BIN_EXE_weforge-models"))
        .args(["run", "review", "--", "Read the change"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("review needs --not-by"), "{error}");
}

#[test]
fn an_account_override_requires_a_reason() {
    let output = Command::new(env!("CARGO_BIN_EXE_weforge-models"))
        .args(["run", "research", "--on", "claude", "--", "Read"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(error.contains("--on and --tier need --reason"), "{error}");
}

#[test]
fn print_guard_answers_each_shell_tools_protocol() {
    use serde_json::json;
    use std::io::Write;
    use std::process::Stdio;

    for (event, expected) in [
        (
            json!({"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"codex exec 'Read this'"}}),
            json!({"hookSpecificOutput":{"permissionDecision":"deny"}}),
        ),
        (
            json!({"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"codex review --uncommitted"}}),
            json!({"hookSpecificOutput":{"permissionDecision":"deny"}}),
        ),
        (
            json!({"hookEventName":"PreToolUse","toolCall":{"name":"run_command","args":{"CommandLine":"agy --print='Read this'"}}}),
            json!({"decision":"deny"}),
        ),
        (
            json!({"hookEventName":"PreToolUse","toolCall":{"name":"run_command","args":{"CommandLine":"gc weforge-method models run research -- 'Read this'"}}}),
            json!({"decision":"allow"}),
        ),
    ] {
        let mut guard = Command::new(env!("CARGO_BIN_EXE_weforge-models"))
            .arg("guard")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        write!(guard.stdin.take().unwrap(), "{event}").unwrap();
        let output = guard.wait_with_output().unwrap();
        assert!(output.status.success());
        let reply: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        if expected["decision"].is_null() {
            assert_eq!(reply["hookSpecificOutput"]["permissionDecision"], "deny");
        } else {
            assert_eq!(reply["decision"], expected["decision"]);
        }
    }
}
