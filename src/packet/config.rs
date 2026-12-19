//! `packets.toml`: the city's repositories, what each may show, and where the
//! ledger lives. The program names no repository of its own; every one it
//! knows comes from this file. A repository nobody classified is denied.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::glob::Glob;
use super::{Env, PacketError, git};

/// The file kind a bare `allow` string gives its templated reason.
pub const ALLOW_LISTED_FILE: &str = "allow-listed file";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    dir: PathBuf,
    out_dir: Option<PathBuf>,
    selector_timeout_seconds: Option<u64>,
    derivation_method_file: Option<PathBuf>,
    #[serde(default)]
    repos: BTreeMap<String, RawRepo>,
    #[serde(default)]
    privacy: RawPrivacy,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRepo {
    path: PathBuf,
    public: bool,
    #[serde(default)]
    always: bool,
    #[serde(default)]
    local_dep_scan: bool,
    #[serde(default)]
    reading_lists: BTreeMap<String, Vec<String>>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct RawPrivacy {
    #[serde(default)]
    never_include: Vec<PathBuf>,
    #[serde(default)]
    app_reachable: BTreeMap<String, RawAppReachable>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawAppReachable {
    path: PathBuf,
    #[serde(default)]
    local_dep_scan: bool,
    stage_boundary: Option<String>,
    #[serde(default)]
    allow: Vec<RawAllow>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RawAllow {
    Pattern(String),
    Described(RawAllowEntry),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawAllowEntry {
    pattern: String,
    kind: Option<String>,
}

/// A repository declared under `[repos.<name>]`.
#[derive(Debug, Clone)]
pub struct RepoEntry {
    pub path: PathBuf,
    pub public: bool,
    pub always: bool,
    pub local_dep_scan: bool,
    pub reading_lists: BTreeMap<String, Vec<String>>,
}

/// One entry of an app-reachable repository's allow-list.
#[derive(Debug, Clone)]
pub struct Allow {
    pub glob: Glob,
    /// The file kind its templated reason gives.
    pub kind: String,
}

/// A repository declared under `[privacy.app_reachable.<name>]`.
#[derive(Debug, Clone)]
pub struct AppReachable {
    pub path: PathBuf,
    pub local_dep_scan: bool,
    pub stage_boundary: Option<String>,
    pub allow: Vec<Allow>,
}

/// How `packets.toml` classifies a repository. Every gate treats `Unknown` as
/// denied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Classified {
    Public,
    AppReachable,
    Private,
    Unknown,
}

/// A cut's destination: where its output lands, and whether that is public.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dest {
    pub name: String,
    pub public: bool,
}

/// A target repository, named by a `--repo` argument.
#[derive(Debug, Clone)]
pub struct Repo {
    pub name: String,
    pub path: PathBuf,
    pub classified: Classified,
}

/// The configuration read from `packets.toml`.
#[derive(Debug)]
pub struct Config {
    /// The file read.
    pub source: PathBuf,
    /// The SHA-256 of the file read, as lowercase hexadecimal.
    pub sha256: String,
    pub dir: PathBuf,
    pub out_dir: PathBuf,
    pub selector_timeout_seconds: u64,
    pub derivation_method_file: Option<PathBuf>,
    pub repos: BTreeMap<String, RepoEntry>,
    pub never_include: Vec<PathBuf>,
    pub app_reachable: BTreeMap<String, AppReachable>,
}

/// The city: `--city`, else `GC_CITY`, else a usage error.
pub fn resolve_city(city: Option<PathBuf>, env: &Env) -> Result<PathBuf, PacketError> {
    city.or_else(|| {
        env.get(OsStr::new("GC_CITY"))
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    })
    .ok_or_else(|| PacketError::Usage("give --city or set GC_CITY".into()))
    .and_then(|city| {
        std::path::absolute(city)
            .map_err(|error| PacketError::Failed(format!("city path: {error}")))
    })
}

fn usage(message: impl AsRef<str>) -> PacketError {
    PacketError::Usage(format!("packets.toml: {}", message.as_ref()))
}

fn absolute(path: &Path, what: &str) -> Result<(), PacketError> {
    if path.is_absolute() {
        Ok(())
    } else {
        Err(usage(format!("{what} is not an absolute path")))
    }
}

impl Config {
    /// Read `<city>/packets.toml`, or the file `config` names. Unknown keys,
    /// and so any model, provider or effort key, are refused.
    pub fn load(city: &Path, config: Option<&Path>) -> Result<Config, PacketError> {
        let source = config
            .map(Path::to_path_buf)
            .unwrap_or_else(|| city.join("packets.toml"));
        let bytes = fs::read(&source).map_err(|error| {
            usage(format!(
                "the file cannot be read ({})",
                error.kind().to_string().to_lowercase()
            ))
        })?;
        let text = std::str::from_utf8(&bytes).map_err(|_| usage("the file is not UTF-8"))?;
        let raw: RawConfig = toml::from_str(text).map_err(|error| usage(error.message()))?;
        let sha256 = sha256_hex(&bytes);

        for name in raw.repos.keys() {
            if raw.privacy.app_reachable.contains_key(name) {
                return Err(usage(format!(
                    "{name} is in repos and in privacy.app_reachable; name it in one"
                )));
            }
        }
        for (name, repo) in &raw.repos {
            absolute(&repo.path, &format!("the path of {name}"))?;
        }
        for path in &raw.privacy.never_include {
            absolute(path, "a never_include path")?;
        }
        if let Some(path) = &raw.derivation_method_file {
            absolute(path, "derivation_method_file")?;
        }
        let mut app_reachable = BTreeMap::new();
        for (name, entry) in raw.privacy.app_reachable {
            absolute(&entry.path, &format!("the path of {name}"))?;
            if let Some(boundary) = &entry.stage_boundary
                && boundary != "circle-opening"
            {
                return Err(usage(format!(
                    "{name} has a stage_boundary this program does not know"
                )));
            }
            let allow = entry
                .allow
                .into_iter()
                .map(|allow| {
                    let (pattern, kind) = match allow {
                        RawAllow::Pattern(pattern) => (pattern, None),
                        RawAllow::Described(RawAllowEntry { pattern, kind }) => (pattern, kind),
                    };
                    Ok(Allow {
                        glob: Glob::new(&pattern)?,
                        kind: kind.unwrap_or_else(|| ALLOW_LISTED_FILE.to_string()),
                    })
                })
                .collect::<Result<Vec<_>, PacketError>>()?;
            app_reachable.insert(
                name,
                AppReachable {
                    path: entry.path,
                    local_dep_scan: entry.local_dep_scan,
                    stage_boundary: entry.stage_boundary,
                    allow,
                },
            );
        }

        let resolve = |path: PathBuf| {
            if path.is_absolute() {
                path
            } else {
                city.join(path)
            }
        };
        let dir = resolve(raw.dir);
        let out_dir = raw
            .out_dir
            .map(resolve)
            .unwrap_or_else(|| dir.join("packets"));
        Ok(Config {
            source,
            sha256,
            dir,
            out_dir,
            selector_timeout_seconds: raw.selector_timeout_seconds.unwrap_or(300),
            derivation_method_file: raw.derivation_method_file,
            repos: raw
                .repos
                .into_iter()
                .map(|(name, repo)| {
                    (
                        name,
                        RepoEntry {
                            path: repo.path,
                            public: repo.public,
                            always: repo.always,
                            local_dep_scan: repo.local_dep_scan,
                            reading_lists: repo.reading_lists,
                        },
                    )
                })
                .collect(),
            never_include: raw.privacy.never_include,
            app_reachable,
        })
    }

    /// How `name` is classified: unlisted is `Unknown`, which is denied.
    pub fn classify(&self, name: &str) -> Classified {
        if self.app_reachable.contains_key(name) {
            return Classified::AppReachable;
        }
        match self.repos.get(name) {
            Some(repo) if repo.public => Classified::Public,
            Some(_) => Classified::Private,
            None => Classified::Unknown,
        }
    }

    /// The destination `name`: private when it is `Private` or `AppReachable`,
    /// public otherwise, `Unknown` included. Nothing of it is read.
    pub fn dest(&self, name: &str) -> Dest {
        Dest {
            name: name.to_string(),
            public: !matches!(
                self.classify(name),
                Classified::Private | Classified::AppReachable
            ),
        }
    }

    /// The repository a `--repo` argument names: a configured name, or a path
    /// that canonicalizes to a configured path. Nothing else.
    pub fn target(&self, arg: &str) -> Result<Repo, PacketError> {
        let configured = |name: &str, path: &Path| Repo {
            name: name.to_string(),
            path: path.to_path_buf(),
            classified: self.classify(name),
        };
        if let Some(path) = self.path_of(arg) {
            return Ok(configured(arg, path));
        }
        if let Ok(canonical) = fs::canonicalize(arg) {
            for (name, path) in self.paths() {
                if fs::canonicalize(path).is_ok_and(|candidate| candidate == canonical) {
                    return Ok(configured(name, path));
                }
            }
        }
        let shown = if arg.contains('/') { "a path" } else { arg };
        Err(PacketError::Refused(format!(
            "{shown} is not classified in packets.toml"
        )))
    }

    fn path_of(&self, name: &str) -> Option<&Path> {
        self.app_reachable
            .get(name)
            .map(|entry| entry.path.as_path())
            .or_else(|| self.repos.get(name).map(|entry| entry.path.as_path()))
    }

    fn paths(&self) -> impl Iterator<Item = (&str, &Path)> {
        self.repos
            .iter()
            .map(|(name, entry)| (name.as_str(), entry.path.as_path()))
            .chain(
                self.app_reachable
                    .iter()
                    .map(|(name, entry)| (name.as_str(), entry.path.as_path())),
            )
    }
}

/// The city's `HEAD`, or `none` when the city is not a git repository.
pub fn city_commit(city: &Path, env: &Env) -> String {
    head_of(city, env).unwrap_or_else(|| "none".to_string())
}

/// The commit of the pack the city runs: the `packs.lock` pin of its import of
/// the pack, else the `HEAD` of `WEFORGE_PACK_DIR`, else `unknown`.
pub fn pack_commit(city: &Path, env: &Env) -> String {
    let pin = crate::benchmark::reading::pack_pin(city);
    if pin != "unknown" {
        return pin;
    }
    env.get(OsStr::new("WEFORGE_PACK_DIR"))
        .filter(|dir| !dir.is_empty())
        .and_then(|dir| head_of(Path::new(dir), env))
        .unwrap_or_else(|| "unknown".to_string())
}

fn head_of(repo: &Path, env: &Env) -> Option<String> {
    let output = git::git(env, repo, &["rev-parse", "HEAD"], None, &[128]).ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    let head = text.trim();
    (output.code == 0 && !head.is_empty()).then(|| head.to_string())
}

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// The SHA-256 of `data` as lowercase hexadecimal, the digest `sha256sum`
/// prints. The crate has no hashing dependency, so this is its own.
pub fn sha256_hex(data: &[u8]) -> String {
    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for block in message.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (index, word) in block.as_chunks::<4>().0.iter().enumerate() {
            w[index] = u32::from_be_bytes(*word);
        }
        for index in 16..64 {
            let s0 = w[index - 15].rotate_right(7)
                ^ w[index - 15].rotate_right(18)
                ^ (w[index - 15] >> 3);
            let s1 = w[index - 2].rotate_right(17)
                ^ w[index - 2].rotate_right(19)
                ^ (w[index - 2] >> 10);
            w[index] = w[index - 16]
                .wrapping_add(s0)
                .wrapping_add(w[index - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for index in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choose = (e & f) ^ (!e & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(choose)
                .wrapping_add(K[index])
                .wrapping_add(w[index]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let majority = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(majority);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (slot, value) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *slot = slot.wrapping_add(value);
        }
    }
    state.iter().map(|word| format!("{word:08x}")).collect()
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;

    use super::*;

    fn config(extra: &str) -> Config {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("packets.toml"), extra).unwrap();
        Config::load(dir.path(), None).unwrap()
    }

    fn load_error(text: &str) -> PacketError {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("packets.toml"), text).unwrap();
        Config::load(dir.path(), None).unwrap_err()
    }

    const CLASSES: &str = r#"
dir = "/ledger"

[repos.open]
path = "/r/open"
public = true

[repos.closed]
path = "/r/closed"
public = false

[privacy.app_reachable.shared]
path = "/r/shared"
allow = ["docs/**", { pattern = "notes/*.md", kind = "note" }]
"#;

    #[test]
    fn the_sha256_matches_known_vectors() {
        // FIPS 180-2: the empty message, "abc" and the 448-bit message.
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        // A message spanning two blocks once padded.
        assert_eq!(
            sha256_hex(&[b'a'; 64]),
            "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb"
        );
    }

    #[test]
    fn classification_is_default_deny() {
        let config = config(CLASSES);
        // (name, classify, dest is public)
        let table = [
            ("open", Classified::Public, true),
            ("closed", Classified::Private, false),
            ("shared", Classified::AppReachable, false),
            ("nowhere", Classified::Unknown, true),
        ];
        for (name, classified, public) in table {
            assert_eq!(config.classify(name), classified, "{name}");
            assert_eq!(
                config.dest(name),
                Dest {
                    name: name.to_string(),
                    public
                },
                "{name}"
            );
        }
    }

    #[test]
    fn the_file_read_is_hashed_and_its_defaults_are_filled() {
        let config = config(CLASSES);
        assert_eq!(config.sha256, sha256_hex(CLASSES.as_bytes()));
        assert_eq!(config.dir, PathBuf::from("/ledger"));
        assert_eq!(config.out_dir, PathBuf::from("/ledger/packets"));
        assert_eq!(config.selector_timeout_seconds, 300);
        let shared = &config.app_reachable["shared"];
        assert_eq!(shared.allow[0].kind, ALLOW_LISTED_FILE);
        assert_eq!(shared.allow[1].kind, "note");
        assert!(shared.allow[1].glob.is_match("notes/a.md"));
    }

    #[test]
    fn a_relative_dir_is_the_citys_own() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("packets.toml"), "dir = \".gc/ledger\"\n").unwrap();
        let config = Config::load(dir.path(), None).unwrap();
        assert_eq!(config.dir, dir.path().join(".gc/ledger"));
    }

    #[test]
    fn unknown_keys_are_refused_everywhere() {
        for text in [
            "dir = \"/l\"\nmodel = \"m\"\n",
            "dir = \"/l\"\n[selector]\nmodel = \"m\"\n",
            "dir = \"/l\"\n[repos.a]\npath = \"/a\"\npublic = true\neffort = \"high\"\n",
            "dir = \"/l\"\n[privacy]\nmodel = \"m\"\n",
            "dir = \"/l\"\n[privacy.app_reachable.a]\npath = \"/a\"\nprovider = \"p\"\n",
            "dir = \"/l\"\n[privacy.app_reachable.a]\npath = \"/a\"\nallow = [{ pattern = \"docs/**\", kind = \"doc\", model = \"m\" }]\n",
        ] {
            let error = load_error(text);
            assert_eq!(error.exit_code(), 2, "{text}");
            assert!(error.to_string().contains("packets.toml"), "{text}");
        }
    }

    #[test]
    fn a_name_in_repos_and_app_reachable_is_refused() {
        let error = load_error(&format!(
            "{CLASSES}\n[repos.shared]\npath = \"/r/shared\"\npublic = true\n"
        ));
        assert_eq!(error.exit_code(), 2);
        assert!(error.to_string().contains("shared"));
    }

    #[test]
    fn a_relative_repository_path_and_an_unknown_boundary_are_refused() {
        for text in [
            "dir = \"/l\"\n[repos.a]\npath = \"a\"\npublic = true\n",
            "dir = \"/l\"\n[privacy]\nnever_include = [\"a\"]\n",
            "dir = \"/l\"\n[privacy.app_reachable.a]\npath = \"/a\"\nstage_boundary = \"other\"\n",
            "dir = \"/l\"\n[privacy.app_reachable.a]\npath = \"/a\"\nallow = [\"{x\"]\n",
            "",
        ] {
            assert_eq!(load_error(text).exit_code(), 2, "{text}");
        }
    }

    #[test]
    fn a_repo_is_named_by_name_or_path_and_nothing_else() {
        let root = tempfile::tempdir().unwrap();
        let site = root.path().join("site");
        let infra = root.path().join("infra");
        fs::create_dir(&site).unwrap();
        fs::create_dir(&infra).unwrap();
        let link = root.path().join("link-to-site");
        symlink(&site, &link).unwrap();
        let config = config(&format!(
            "dir = \"/l\"\n[repos.site]\npath = \"{}\"\npublic = true\n\
             [repos.infra]\npath = \"{}\"\npublic = false\n",
            site.display(),
            infra.display()
        ));

        let by_name = config.target("site").unwrap();
        assert_eq!(by_name.name, "site");
        assert_eq!(by_name.classified, Classified::Public);
        let by_path = config.target(site.to_str().unwrap()).unwrap();
        assert_eq!(by_path.name, "site");
        let by_link = config.target(link.to_str().unwrap()).unwrap();
        assert_eq!(by_link.name, "site");
        assert_eq!(
            config.target("infra").unwrap().classified,
            Classified::Private
        );

        let elsewhere = root.path().join("elsewhere");
        fs::create_dir(&elsewhere).unwrap();
        for arg in [elsewhere.to_str().unwrap(), "missing", "/no/such/place"] {
            let error = config.target(arg).unwrap_err();
            assert_eq!(error.exit_code(), 3, "{arg}");
            assert!(error.to_string().contains("not classified"), "{arg}");
            assert!(!error.to_string().contains("elsewhere"), "{arg}");
        }
    }

    #[test]
    fn the_city_is_the_flag_else_gc_city_else_a_usage_error() {
        let mut env = Env::new();
        assert_eq!(resolve_city(None, &env).unwrap_err().exit_code(), 2);
        env.insert("GC_CITY".into(), "/from/env".into());
        assert_eq!(
            resolve_city(None, &env).unwrap(),
            PathBuf::from("/from/env")
        );
        assert_eq!(
            resolve_city(Some(PathBuf::from("/flag")), &env).unwrap(),
            PathBuf::from("/flag")
        );
        env.insert("GC_CITY".into(), "".into());
        assert_eq!(resolve_city(None, &env).unwrap_err().exit_code(), 2);
    }

    #[test]
    fn a_city_that_is_not_a_repository_has_no_commit() {
        let dir = tempfile::tempdir().unwrap();
        let env: Env = std::env::vars_os().collect();
        assert_eq!(city_commit(dir.path(), &env), "none");
        assert_eq!(pack_commit(dir.path(), &Env::new()), "unknown");
    }
}
