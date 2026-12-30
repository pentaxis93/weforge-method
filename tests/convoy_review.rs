//! The neutral pack's `prepare-review` for the convoy review shadows the
//! base's step at its path, and the Superpowers integration ships nothing over
//! it.

use std::path::PathBuf;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const HOLD: &str = "assets/workflows/build-from-convoy-base/prepare-review.md";

fn root() -> PathBuf {
    PathBuf::from(ROOT)
}

#[test]
fn the_hold_shadows_the_bases_step_at_its_path() {
    assert!(root().join(HOLD).is_file(), "{HOLD} is missing");
    assert!(
        !root()
            .join("methodologies/superpowers/assets/workflows/build-from-convoy-base")
            .exists(),
        "the integration pack ships nothing under build-from-convoy-base"
    );
}
