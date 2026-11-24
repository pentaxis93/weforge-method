//! The owner's identities on Radicle, read from the factory's settings.
//!
//! Each test gives the reader a passwd entry and a root, as
//! `Radicle::with_passwd` takes its entry, so that none reads or writes the
//! account's own file: the root stands for `/`, and the passwd home is a
//! directory of the test's own.

use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;
use weforge_method::forge::owners;
use weforge_method::radicle_settings::owner_dids;

const OWNER: &str = "did:key:z6Mkj8Xj5E73628Jhxv2JgTkhWqPod7LNqZsiw9JP5kC6JBD";
const OTHER: &str = "did:key:z6MkpTHR8VNsBxYAAWHut2Geadd9jSwuBV8xRoAnwWsdvktH";
const FACTORY: &str = "did:key:z6MksFqXN3Yhqk8pTJdUGLwATkRfQvwZXPqR2qMEhbS9wzpT";

/// A root standing for `/` and a home the passwd entry names, both the test's own.
struct Place {
    _dir: TempDir,
    root: PathBuf,
    home: PathBuf,
}

impl Place {
    fn new() -> Place {
        let dir = tempfile::Builder::new()
            .prefix("weforge-radicle-settings-")
            .tempdir()
            .expect("temporary directory");
        let base = dir.path().canonicalize().expect("canonical path");
        let root = base.join("root");
        let home = base.join("home");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&home).unwrap();
        Place {
            _dir: dir,
            root,
            home,
        }
    }

    fn passwd(&self) -> Option<(String, String)> {
        Some((self.home.display().to_string(), "factory".into()))
    }

    fn etc_file(&self) -> PathBuf {
        self.root.join("etc/weforge/radicle.toml")
    }

    fn home_file(&self) -> PathBuf {
        self.home.join(".config/weforge/radicle.toml")
    }

    fn read(&self, variable: Option<&Path>) -> Result<Vec<String>, String> {
        owner_dids(&self.root, self.passwd(), variable).map_err(|error| error.to_string())
    }
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[test]
fn an_absent_radicle_toml_is_an_empty_list() {
    let place = Place::new();
    assert_eq!(place.read(None), Ok(Vec::new()));
}

#[test]
fn owner_dids_are_read_from_the_file_where_it_is_found() {
    let place = Place::new();
    // Under the passwd home, which the entry names: the reader is given no
    // `HOME`, and a session's own `HOME` could not move it.
    write(
        &place.home_file(),
        &format!("owner_dids = [\"{OWNER}\", \"{OTHER}\"]\n"),
    );
    assert_eq!(place.read(None), Ok(vec![OWNER.into(), OTHER.into()]));

    // `/etc/weforge/radicle.toml`, where it exists, is found before the home's.
    write(&place.etc_file(), &format!("owner_dids = [\"{OTHER}\"]\n"));
    assert_eq!(place.read(None), Ok(vec![OTHER.into()]));
}

#[test]
fn an_unusable_system_path_is_an_error_and_does_not_select_the_home_file() {
    let place = Place::new();
    write(&place.home_file(), &format!("owner_dids = [\"{OWNER}\"]\n"));

    // A directory where the system file belongs is not an absent file.
    fs::create_dir_all(place.etc_file()).unwrap();
    let error = place
        .read(None)
        .expect_err("an unusable system path is refused");
    assert!(
        error.contains("etc/weforge/radicle.toml"),
        "the path is named: {error}"
    );

    // A file where the system directory belongs cannot be searched.
    let blocked = Place::new();
    write(
        &blocked.home_file(),
        &format!("owner_dids = [\"{OWNER}\"]\n"),
    );
    write(&blocked.root.join("etc/weforge"), "not a directory\n");
    let error = blocked
        .read(None)
        .expect_err("an unsearchable system path is refused");
    assert!(
        error.contains("etc/weforge/radicle.toml"),
        "the path is named: {error}"
    );
}

#[test]
fn the_variable_names_the_file_in_their_place() {
    let place = Place::new();
    write(&place.home_file(), &format!("owner_dids = [\"{OWNER}\"]\n"));
    write(&place.etc_file(), &format!("owner_dids = [\"{OWNER}\"]\n"));
    let named = place.root.join("scratch/radicle.toml");
    write(&named, &format!("owner_dids = [\"{OTHER}\"]\n"));
    assert_eq!(place.read(Some(&named)), Ok(vec![OTHER.into()]));
}

#[test]
fn an_unknown_key_is_an_error() {
    let place = Place::new();
    write(
        &place.home_file(),
        &format!("owner_dids = [\"{OWNER}\"]\nowner_did = \"{OTHER}\"\n"),
    );
    let error = place.read(None).expect_err("an unknown key is refused");
    assert!(error.contains("owner_did"), "the key is named: {error}");
}

#[test]
fn a_list_that_holds_the_factory_s_identity_is_named() {
    let held = owners(&[OWNER.into(), FACTORY.into()], FACTORY);
    assert!(held.holds_factory);
    assert_eq!(held.factory, FACTORY);
    assert_eq!(
        held.owner_dids,
        vec![OWNER.to_string(), FACTORY.to_string()]
    );

    let apart = owners(&[OWNER.into(), OTHER.into()], FACTORY);
    assert!(!apart.holds_factory);

    let empty = owners(&[], FACTORY);
    assert!(!empty.holds_factory);
}
