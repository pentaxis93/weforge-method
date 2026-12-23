//! The minter: the one reader of the factory's GitHub App key.
//!
//! It signs a JWT with the App's key, asks GitHub for a token of the App's
//! installation narrowed to what the forge contract needs, and leaves it in
//! the token file, which the sessions read and cannot write. The signing is
//! the host's `openssl`, and the call is `curl -q --config -`, the JWT in a
//! header on its standard input, since GitHub takes a JWT as a bearer alone,
//! which `gh` does not send. So neither the key, the JWT nor the token is ever
//! on a command line, and nothing prints one.
//!
//! On a machine with a sender it asks two tokens: one that only reads, for
//! the sessions, and then the one that writes, for the sender's account.
//!
//! The registration ends by minting in the same way.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use serde_json::{Value, json};

use crate::clock::Utc;
use crate::forge::{self, github};
use crate::github_settings::{self, Settings};
use crate::process::{self, Output};

/// What a token is asked for: the App's permissions, and no more should the
/// App ever hold more.
pub const PERMISSIONS: [(&str, &str); 9] = [
    ("contents", "write"),
    ("pull_requests", "write"),
    ("issues", "write"),
    ("workflows", "write"),
    ("actions", "read"),
    ("statuses", "read"),
    ("checks", "read"),
    ("metadata", "read"),
    ("repository_creation", "write"),
];

/// What the sessions' token is asked for where the machine has a sender:
/// every read the App has, and no write.
pub const READ_PERMISSIONS: [(&str, &str); 7] = [
    ("contents", "read"),
    ("pull_requests", "read"),
    ("issues", "read"),
    ("actions", "read"),
    ("statuses", "read"),
    ("checks", "read"),
    ("metadata", "read"),
];

/// The variable that names another file than [`SEND_FILE`].
pub const SEND_VARIABLE: &str = "WEFORGE_GITHUB_SEND";

/// The file a machine with a sender has: one line naming its directory.
pub const SEND_FILE: &str = "/etc/weforge/github-send";

/// The account the minter runs as, which takes no place from its
/// environment.
const MINTER_ACCOUNT: &str = "weforge-github";

/// What is said of a token that is not within what was asked for.
const WIDER: &str = "GitHub's token grants more than was asked of it, or does not say \
                         what it grants; it is not kept";

/// The sender's directory: the one line of the file [`SEND_VARIABLE`] names,
/// else of [`SEND_FILE`]. `None` where there is no such file. A file that is
/// there and cannot be read, or whose text is not one absolute path, is an
/// error, so that nothing is taken for a machine without a sender that may
/// have one.
pub fn send_dir() -> Result<Option<PathBuf>, String> {
    let file = std::env::var_os(SEND_VARIABLE)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| SEND_FILE.into());
    let failed = |why: String| format!("the file {}: {why}", file.display());
    // A link that leads nowhere is there all the same.
    match fs::symlink_metadata(&file) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(failed(error.to_string())),
        Ok(_) => {}
    }
    let text = fs::read_to_string(&file).map_err(|error| failed(error.to_string()))?;
    let line = text.strip_suffix('\n').unwrap_or(&text);
    if line.contains('\n') || !line.starts_with('/') {
        return Err(failed(
            "it names no directory: one line, an absolute path".into(),
        ));
    }
    Ok(Some(line.into()))
}

/// The sender's token file, in its directory.
pub fn send_token_file(dir: &Path) -> PathBuf {
    dir.join("token")
}

/// That the sender's directory is not where the sessions read their token,
/// by whatever name, so that the token that writes is never left there.
fn apart(dir: &Path, sessions: &Path) -> Result<(), String> {
    let real = |path: &Path| fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let theirs = sessions.parent().unwrap_or(Path::new("/"));
    if real(dir) == real(theirs) {
        return Err(format!(
            "the sender's directory {} is where the sessions read their token",
            dir.display()
        ));
    }
    Ok(())
}

/// Whether a token call's answer names its grants and each is one that was
/// asked, at no higher level: `permissions` an object, not empty, every name
/// in `asked` and its level `asked`'s or below.
pub fn within(body: &Value, asked: &[(&str, &str)]) -> bool {
    let rank = |level: &str| match level {
        "read" => Some(1),
        "write" => Some(2),
        "admin" => Some(3),
        _ => None,
    };
    let Some(granted) = body["permissions"].as_object() else {
        return false;
    };
    !granted.is_empty()
        && granted.iter().all(|(name, level)| {
            let given = level.as_str().and_then(rank);
            let wanted = asked
                .iter()
                .find(|(asked, _)| asked == name)
                .and_then(|(_, level)| rank(level));
            matches!((given, wanted), (Some(given), Some(wanted)) if given <= wanted)
        })
}

/// The mark that this machine has minted with a sender, in the minter's home.
fn mark(home: &Path) -> PathBuf {
    home.join("key/sender-required")
}

/// Whether the mark is there. One that cannot be looked for may be.
fn marked(home: &Path) -> Result<bool, String> {
    let mark = mark(home);
    match fs::symlink_metadata(&mark) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("the mark {}: {error}", mark.display())),
    }
}

/// What is said where the mark is there and the sender is not.
fn sender_gone(mark: &Path) -> String {
    format!(
        "this machine has minted with a sender ({}) and says no longer that it has one; \
         nothing is minted. To remove the sender, root removes that file",
        mark.display()
    )
}

/// Leave the mark, where it is not there yet.
fn leave_mark(home: &Path) -> Result<(), String> {
    let mark = mark(home);
    let leave = || -> io::Result<()> {
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o400)
            .open(&mark)
        {
            Ok(file) => file.sync_all()?,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => return Ok(()),
            Err(error) => return Err(error),
        }
        // The name too is on the disk.
        fs::File::open(mark.parent().unwrap_or(home))?.sync_all()
    };
    leave().map_err(|error| format!("the mark {}: {error}", mark.display()))
}

/// Take away the token the sessions read, so that a run that cannot give them
/// one that only reads leaves them none.
pub fn withdraw(token_file: &Path) -> Result<(), String> {
    match fs::remove_file(token_file) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!(
            "the token file {} could not be removed: {error}",
            token_file.display()
        )),
    }
}

/// `why`, after the sessions' token has been taken away.
pub fn withdrawn(token_file: &Path, why: String) -> String {
    match withdraw(token_file) {
        Ok(()) => why,
        Err(kept) => format!("{why}; and {kept}"),
    }
}

/// The variable by which the minter's own account would take a place from its
/// environment, where one is set. An account that cannot be told may be it.
pub fn place_named(
    account: Option<&str>,
    env: &HashMap<OsString, OsString>,
) -> Option<&'static str> {
    if account.is_some_and(|name| name != MINTER_ACCOUNT) {
        return None;
    }
    [github_settings::VARIABLE, HOME_VARIABLE, SEND_VARIABLE]
        .into_iter()
        .find(|name| env.contains_key(OsStr::new(name)))
}

/// Refuse to start where the minter's own account would take a place from its
/// environment.
pub fn refuse_named_places() -> Result<(), String> {
    let account = forge::passwd().map(|(_, name)| name);
    let env = std::env::vars_os().collect();
    match place_named(account.as_deref(), &env) {
        Some(name) => Err(format!(
            "{name} is set, and the account {MINTER_ACCOUNT} takes no place from its \
             environment; unset it"
        )),
        None => Ok(()),
    }
}

/// How long before now a JWT says it was issued, against a slow clock here,
/// and how long after now it expires.
const BEFORE: u64 = 60;
const AFTER: u64 = 540;

/// The variable that names another home for the minter's account, for the
/// tests alone.
pub const HOME_VARIABLE: &str = "WEFORGE_GITHUB_HOME";

/// The home of the minter's account: the passwd entry's.
pub fn minter_home() -> Result<PathBuf, String> {
    if let Some(named) = std::env::var_os(HOME_VARIABLE).filter(|value| !value.is_empty()) {
        return Ok(PathBuf::from(named));
    }
    forge::passwd()
        .map(|(home, _)| PathBuf::from(home))
        .ok_or_else(|| "getpwuid(): the running account has no passwd entry".into())
}

/// The environment of the children of the minter and the registration: the
/// GitHub adapter's, with no token, and `gh`'s directory under `home`.
pub fn child_env(home: &Path) -> Result<HashMap<OsString, OsString>, String> {
    let said = |error: forge::ForgeError| error.to_string();
    let env = forge::children_env(forge::passwd(), &[".local/bin"]).map_err(said)?;
    let dir = github::config_dir(&home.display().to_string()).map_err(said)?;
    let mut env = github::github_env(&env, "", &dir);
    env.remove(&OsString::from("GH_TOKEN"));
    Ok(env)
}

/// An installation's token and when it ends.
pub struct Token {
    pub token: String,
    pub expires_at: Utc,
}

/// Base64 in the URL's alphabet, unpadded.
fn base64url(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let mut word = [0u8; 4];
        word[1..=chunk.len()].copy_from_slice(chunk);
        let word = u32::from_be_bytes(word);
        for at in 0..=chunk.len() {
            out.push(ALPHABET[(word >> (18 - 6 * at)) as usize & 63] as char);
        }
    }
    out
}

/// The App's JWT at `now`, signed by the key at `key` with the `openssl` that
/// `env`'s `PATH` finds. The signing input goes to it on standard input.
pub fn jwt(
    client_id: &str,
    key: &Path,
    now: Utc,
    env: &HashMap<OsString, OsString>,
) -> Result<String, String> {
    let header = json!({"alg": "RS256", "typ": "JWT"});
    let claims = json!({
        "iat": now.0.saturating_sub(BEFORE),
        "exp": now.0 + AFTER,
        "iss": client_id,
    });
    let input = format!(
        "{}.{}",
        base64url(header.to_string().as_bytes()),
        base64url(claims.to_string().as_bytes())
    );
    // The key is read once here, so that a missing or unreadable one is said
    // as itself and not in `openssl`'s words.
    fs::File::open(key).map_err(|error| format!("the key {}: {error}", key.display()))?;
    let failed = |error: std::io::Error| format!("openssl: {error}");
    let mut child = Command::new("openssl")
        .args(["dgst", "-sha256", "-sign"])
        .arg(key)
        .env_clear()
        .envs(env)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(failed)?;
    let written = child
        .stdin
        .take()
        .expect("piped standard input")
        .write_all(input.as_bytes());
    let signed = child.wait_with_output().map_err(failed)?;
    if !signed.status.success() || signed.stdout.is_empty() {
        return Err(format!(
            "openssl could not sign with the key {}",
            key.display()
        ));
    }
    // An `openssl` that failed may have stopped before it read, so the write's
    // own error is said only of one that succeeded.
    written.map_err(failed)?;
    Ok(format!("{input}.{}", base64url(&signed.stdout)))
}

/// The body of the call that mints a token with `permissions`.
pub fn mint_body(permissions: &[(&str, &str)]) -> String {
    let permissions: serde_json::Map<String, Value> = permissions
        .iter()
        .map(|(name, level)| (name.to_string(), json!(level)))
        .collect();
    json!({"permissions": permissions}).to_string()
}

/// The arguments of every `curl` the minter and the registration run: the
/// whole request is on its standard input. `-q`, which `curl` heeds only when
/// it is first, keeps any `.curlrc` of a `HOME` from adding to it, and so from
/// tracing the JWT or the key, or sending them elsewhere.
pub const CURL_ARGS: [&str; 3] = ["-q", "--config", "-"];

/// The request [`CURL_ARGS`] reads: a call of GitHub's REST API, with the
/// App's JWT as its bearer where one is given. So neither a JWT nor a code in
/// its URL is on a command line.
pub fn curl_config(method: &str, path: &str, jwt: Option<&str>, body: Option<&str>) -> String {
    let quoted = |value: &str| value.replace('\\', "\\\\").replace('"', "\\\"");
    let mut config = format!(
        "url = \"https://api.github.com/{}\"\nrequest = \"{}\"\n\
         header = \"Accept: application/vnd.github+json\"\n",
        quoted(path),
        quoted(method)
    );
    if let Some(jwt) = jwt {
        config.push_str(&format!(
            "header = \"Authorization: Bearer {}\"\n",
            quoted(jwt)
        ));
    }
    if let Some(body) = body {
        config.push_str(&format!(
            "header = \"Content-Type: application/json\"\ndata = \"{}\"\n",
            quoted(body)
        ));
    }
    config.push_str("silent\nshow-error\nmax-time = 60\nwrite-out = \"\\n%{http_code}\"\n");
    config
}

/// GitHub's status and body, from what `curl` gave. A failure of `curl`'s own
/// is said by its first line, without `secret`.
pub fn curl_reply(output: &Output, secret: &str) -> Result<(u16, Value), String> {
    if output.status != 0 {
        let said = output
            .stderr
            .lines()
            .find(|line| !line.trim().is_empty())
            .map(|line| match secret {
                "" => line.to_string(),
                secret => line.replace(secret, "<secret>"),
            })
            .unwrap_or_else(|| format!("exit {}", output.status));
        return Err(format!("curl could not reach GitHub: {said}"));
    }
    let (body, status) = output
        .stdout
        .rsplit_once('\n')
        .ok_or("curl gave no status")?;
    let status = status.trim().parse().map_err(|_| "curl gave no status")?;
    Ok((status, serde_json::from_str(body).unwrap_or(Value::Null)))
}

impl Token {
    /// The token file's two lines.
    pub fn lines(&self) -> String {
        format!("{}\n{}\n", self.token, self.expires_at)
    }
}

/// The token GitHub's answer to the minting holds.
pub fn token_of(body: &Value) -> Option<Token> {
    let token = body["token"].as_str().filter(|token| !token.is_empty())?;
    let expires_at = Utc::parse(body["expires_at"].as_str()?).ok()?;
    Some(Token {
        token: token.into(),
        expires_at,
    })
}

/// Replace `file` whole with `token`'s two lines, readable by its group and
/// writable by no one: written beside it, then renamed over it.
fn write_token(file: &Path, token: &Token) -> Result<(), String> {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let beside: PathBuf = file.with_file_name(format!(".{name}.{}", std::process::id()));
    let write = || -> std::io::Result<()> {
        let mut new = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o440)
            .open(&beside)?;
        // Whatever the umask took away.
        new.set_permissions(fs::Permissions::from_mode(0o440))?;
        new.write_all(token.lines().as_bytes())?;
        new.sync_all()?;
        fs::rename(&beside, file)
    };
    write().map_err(|error| {
        let _ = fs::remove_file(&beside);
        format!("the token file {}: {error}", file.display())
    })
}

/// What the calls of one minting are made with.
struct Asking<'a> {
    home: &'a Path,
    env: HashMap<OsString, OsString>,
    jwt: String,
    installation_id: u64,
}

impl<'a> Asking<'a> {
    fn new(home: &'a Path, settings: &Settings) -> Result<Asking<'a>, String> {
        let installation_id = settings
            .installation_id
            .ok_or("the settings name no installation")?;
        let own: HashMap<OsString, OsString> = std::env::vars_os().collect();
        let now = Utc::now(&own).map_err(|error| error.to_string())?;
        let env = child_env(home)?;
        let jwt = jwt(&settings.client_id, &settings.key_path, now, &env)?;
        Ok(Asking {
            home,
            env,
            jwt,
            installation_id,
        })
    }

    /// A token of the installation with `permissions`, and GitHub's answer.
    fn ask(&self, permissions: &[(&str, &str)]) -> Result<(Token, Value), String> {
        let request = curl_config(
            "POST",
            &format!("app/installations/{}/access_tokens", self.installation_id),
            Some(&self.jwt),
            Some(&mint_body(permissions)),
        );
        let args = CURL_ARGS.map(OsString::from);
        let all: Vec<i32> = (1..=255).collect();
        let output = process::run_bounded(
            OsStr::new("curl"),
            &args,
            self.home,
            &self.env,
            &all,
            Some(request.as_bytes()),
            Duration::from_secs(90),
        )
        .map_err(|error| format!("curl could not run: {}", error.output))?;
        let (status, body) = curl_reply(&output, &self.jwt)?;
        let token = token_of(&body).filter(|_| status == 201).ok_or_else(|| {
            let message = body["message"].as_str().unwrap_or("no message");
            format!(
                "GitHub gave no token: {} (HTTP {status})",
                message.replace(&self.jwt, "<secret>")
            )
        })?;
        Ok((token, body))
    }

    /// A token [`within`] `permissions`, written to `file`.
    fn leave(&self, permissions: &[(&str, &str)], file: &Path) -> Result<Token, String> {
        let (token, body) = self.ask(permissions)?;
        if !within(&body, permissions) {
            return Err(WIDER.into());
        }
        write_token(file, &token)?;
        Ok(token)
    }
}

/// Mint a token of the installation `settings` name, as the minter's account
/// of `home`, leave it in their token file and give it. With a sender the
/// sessions get one that only reads, and the one that writes is left in the
/// sender's directory. `send` is what [`send_dir`] said: where it could not
/// say, the sessions are left no token.
pub fn mint(
    home: &Path,
    settings: &Settings,
    send: Result<Option<PathBuf>, String>,
) -> Result<Token, String> {
    if matches!(send, Ok(None)) {
        if marked(home)? {
            return Err(sender_gone(&mark(home)));
        }
        let (token, _) = Asking::new(home, settings)?.ask(&PERMISSIONS)?;
        write_token(&settings.token_file, &token)?;
        return Ok(token);
    }
    // What fails up to here may leave a token that writes where the sessions
    // read, so it takes that file away.
    let sessions = || -> Result<(Asking, PathBuf, Token), String> {
        let dir = send?.ok_or("there is no sender's directory")?;
        apart(&dir, &settings.token_file)?;
        let asking = Asking::new(home, settings)?;
        let token = asking.leave(&READ_PERMISSIONS, &settings.token_file)?;
        Ok((asking, dir, token))
    };
    let (asking, dir, token) = sessions().map_err(|why| withdrawn(&settings.token_file, why))?;
    asking.leave(&PERMISSIONS, &send_token_file(&dir))?;
    leave_mark(home)?;
    Ok(token)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_curl_request_quotes_its_values() {
        let config = curl_config("POST", "app", Some("a.jwt"), Some(r#"{"a": "\\"}"#));
        assert!(config.contains("header = \"Authorization: Bearer a.jwt\"\n"));
        assert!(config.contains(r#"data = "{\"a\": \"\\\\\"}""#), "{config}");
        assert!(config.ends_with("write-out = \"\\n%{http_code}\"\n"));
        assert!(!curl_config("GET", "app", None, None).contains("Authorization"));
    }

    #[test]
    fn base64url_is_unpadded() {
        for (bytes, expected) in [
            (&b""[..], ""),
            (b"f", "Zg"),
            (b"fo", "Zm8"),
            (b"foo", "Zm9v"),
            (b"\xfb\xff", "-_8"),
        ] {
            assert_eq!(base64url(bytes), expected);
        }
    }
}
