//! A test's program that no test writes as an executable. The integration
//! tests have it from `tests/support`; the unit tests of `src/` include this
//! file from `src/lib.rs`, so it uses the standard library alone.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

/// Make `path` a program that runs `script`, a shell script, without writing an
/// executable: `path` links the checked-in `tests/fixtures/stand-in.sh`, which
/// sources the script from `stand_in_script(path)`. A test that wrote an
/// executable and ran it could fail with ETXTBSY ("Text file busy"): another
/// test's thread may fork while the file is open for writing, and its child
/// holds that descriptor until it executes.
///
/// `path`'s directory must exist, and `path` must be absent or a stand-in
/// already, which then runs the new script; remake it only while nothing runs
/// it. The script runs under `/bin/sh` whatever its own `#!` line names.
pub fn stand_in(path: &Path, script: &str) {
    fs::write(stand_in_script(path), script).expect("the stand-in's script");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/stand-in.sh");
    if fs::read_link(path).is_ok_and(|target| target == fixture) {
        return;
    }
    symlink(fixture, path).expect("link the stand-in");
}

/// The file holding the script the stand-in at `path` runs.
pub fn stand_in_script(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".script");
    PathBuf::from(name)
}
