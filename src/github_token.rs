//! The minter: the one reader of the factory's GitHub App key.
//!
//! It signs a JWT with the App's key, asks GitHub for a token of the App's
//! installation narrowed to what the forge contract needs, and leaves it in
//! the token file, which the sessions read and cannot write. The signing is
//! the host's `openssl`, and the call is `curl -q --config -`, the JWT in a
//! header on its standard input, since GitHub takes a JWT as a bearer alone,
//! which `gh` does not send. So neither the key, the JWT nor the token is ever
//! on a command line, and nothing prints one.
//! The registration uses the same JWT and the same minting.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

use crate::clock::Utc;
use crate::forge::{self, github};
use crate::process::Output;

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

/// The body of the call that mints a token.
pub fn mint_body() -> String {
    let permissions: serde_json::Map<String, Value> = PERMISSIONS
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
pub fn write_token(file: &Path, token: &Token) -> Result<(), String> {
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
