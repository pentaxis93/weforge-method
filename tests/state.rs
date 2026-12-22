//! The pack's programs keep their state where no move of the pin reaches.

use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

use weforge_method::state::{adopt, city_dir, evidence_dir};

fn write_at(path: &Path, text: &str, age: u64) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
    fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(SystemTime::now() - Duration::from_secs(age))
        .unwrap();
}

#[test]
fn the_state_directory_is_gas_city_s_for_the_pack() {
    // Gas City names a pack's state directory after the pack directory's last
    // element; a pack imported by its path is named `weforge-method`.
    assert_eq!(
        city_dir(Path::new("/srv/city")),
        Path::new("/srv/city/.gc/runtime/packs/weforge-method")
    );
}

#[test]
fn a_build_s_evidence_has_a_directory_by_its_slug_and_helper_root() {
    assert_eq!(
        evidence_dir(Path::new("/srv/city"), "loop-in-city", "hq-a1"),
        Path::new("/srv/city/.gc/runtime/packs/weforge-method/evidence/loop-in-city/publish-hq-a1")
    );
}

#[test]
fn the_newest_earlier_copy_is_taken_up_once() {
    let root = tempfile::tempdir().unwrap();
    let city = root.path();
    let packs = city.join(".gc/runtime/packs");
    write_at(&packs.join("a".repeat(64)).join("w.json"), "older", 7200);
    write_at(&packs.join("b".repeat(64)).join("w.json"), "newer", 60);
    // Another pack's directory and a name that is not a cache's are not ours.
    write_at(&packs.join("dolt").join("w.json"), "dolt", 0);
    write_at(&packs.join("c".repeat(63)).join("w.json"), "short", 0);
    adopt(city, "w.json").unwrap();
    assert_eq!(
        fs::read_to_string(city_dir(city).join("w.json")).unwrap(),
        "newer"
    );
    // Once the pack's own copy exists it is the state; no later copy replaces it.
    write_at(&packs.join("d".repeat(64)).join("w.json"), "later", 0);
    adopt(city, "w.json").unwrap();
    assert_eq!(
        fs::read_to_string(city_dir(city).join("w.json")).unwrap(),
        "newer"
    );
}

#[test]
fn with_no_earlier_copy_nothing_is_made() {
    let root = tempfile::tempdir().unwrap();
    adopt(root.path(), "w.json").unwrap();
    assert!(!city_dir(root.path()).exists());
}
