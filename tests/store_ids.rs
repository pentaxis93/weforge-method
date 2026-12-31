//! Public proposal text is checked against every scope's store IDs.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;

use weforge_method::store_ids::Scopes;

fn scopes(listing: &str) -> Result<Scopes, String> {
    let city = tempfile::tempdir().unwrap();
    let gc = city.path().join("gc");
    fs::write(&gc, "#!/bin/sh\nprintf '%s' \"$LISTING\"\n").unwrap();
    fs::set_permissions(&gc, fs::Permissions::from_mode(0o755)).unwrap();
    let env = HashMap::from([
        (OsString::from("PATH"), city.path().as_os_str().to_owned()),
        (OsString::from("LISTING"), OsString::from(listing)),
    ]);
    Scopes::of(city.path(), &env)
}

#[test]
fn unreadable_scope_prefixes_cannot_be_used_to_judge_text() {
    for listing in [
        "{}",
        r#"{"rigs": []}"#,
        r#"{"rigs": [{}]}"#,
        r#"{"rigs": [{"prefix": ""}]}"#,
        r#"{"rigs": [{"prefix": "  "}]}"#,
    ] {
        assert!(scopes(listing).is_err(), "{listing}");
    }
}

#[test]
fn ids_match_the_scope_and_word_boundaries() {
    let scopes = scopes(r#"{"rigs": [{"prefix": "wm"}]}"#).unwrap();
    assert!(
        scopes
            .named_in("wm- wmx-1 swm-a1 _wm-a1 éwm-a1 wm-a1_ wm-a1Z WM-a1")
            .is_empty()
    );
    assert_eq!(
        scopes.named_in("First line\nwm-a1.2"),
        vec![(2, "wm-a1.2".into())]
    );
}
