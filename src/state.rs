//! Where the pack's programs keep what they carry from one run to the next.
//!
//! Gas City names an order's `GC_PACK_STATE_DIR` after the pack's directory.
//! A pack imported by a pinned version lives in a cache directory named by a
//! hash, so each move of the pin gave the programs a new, empty directory. The
//! programs therefore keep their state in the directory Gas City gives a pack
//! imported by its path, which no move of the pin changes: once the city
//! imports the pack by path, it is `GC_PACK_STATE_DIR` itself.

use std::fs;
use std::path::{Path, PathBuf};

/// The pack's directory for its programs' state in `city`.
pub fn city_dir(city: &Path) -> PathBuf {
    city.join(".gc/runtime/packs/weforge-method")
}

/// The directory in `city` under which every build's evidence lies.
pub fn evidence_root(city: &Path) -> PathBuf {
    city_dir(city).join("evidence")
}

/// Where the publish helper with root `helper_root` writes the evidence of the
/// change named `slug`.
pub fn evidence_dir(city: &Path, slug: &str, helper_root: &str) -> PathBuf {
    evidence_root(city)
        .join(slug)
        .join(format!("publish-{helper_root}"))
}

/// Bring `file` into the city's directory from the directory an earlier pin
/// gave the pack, once: when the city's directory has no such file, the newest
/// copy among the hash-named directories beside it is copied in. A program
/// whose state is a cursor or a record of what it has mailed keeps its place
/// across the move that first gave it this directory. Nothing is done when no
/// earlier copy exists; a failure is the caller's to report.
pub fn adopt(city: &Path, file: &str) -> std::io::Result<()> {
    let home = city_dir(city);
    if fs::symlink_metadata(home.join(file)).is_ok() {
        return Ok(());
    }
    let Some(packs) = home.parent() else {
        return Ok(());
    };
    let Ok(entries) = fs::read_dir(packs) else {
        return Ok(());
    };
    let newest = entries
        .flatten()
        .filter(|entry| {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            name.len() == 64 && name.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
        .filter_map(|entry| {
            let path = entry.path().join(file);
            let meta = fs::metadata(&path).ok().filter(|meta| meta.is_file())?;
            Some((meta.modified().ok()?, path))
        })
        .max();
    let Some((_, earlier)) = newest else {
        return Ok(());
    };
    fs::create_dir_all(&home)?;
    let staged = home.join(format!("{file}.adopted"));
    fs::copy(&earlier, &staged)?;
    fs::rename(&staged, home.join(file))
}
