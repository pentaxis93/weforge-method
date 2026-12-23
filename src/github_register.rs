//! The registration of the factory's GitHub App, from the pack's manifest.
//!
//! The owner runs it once at a terminal, as the minter's account. It begins
//! where what it finds says: with nothing, with a saved state, with settings
//! that have no working key, or with settings and a key, which it takes on to
//! the installation. Everything outside it is a [`World`], so that a test can
//! answer it and stop it after any write. No case prints the code, the key, a
//! JWT or a token.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Map, Value, json};

use crate::clock::Utc;
use crate::forge::github::{Answer, Request, read_answer};
use crate::github_settings::Settings;
use crate::github_token::{
    PERMISSIONS, READ_PERMISSIONS, Token, WIDER, apart, mint_body, send_token_file, sender_gone,
    token_of, within,
};
use crate::process::Output;

/// The pack's manifest, which `name`, `description` and `redirect_url` are
/// added to.
const MANIFEST: &str = include_str!("../assets/github/manifest.json");

/// The page that posts the manifest to GitHub.
const PAGE: &str = "https://weforge.build/github-app/";

/// The most characters GitHub allows in an App's name.
const NAME_LIMIT: usize = 34;

/// How often the installation is asked for, and for how long.
const POLL: Duration = Duration::from_secs(5);
const LIMIT: Duration = Duration::from_secs(600);

/// The line that ends a private key.
const KEY_END: &str = "PRIVATE KEY-----";

/// What the command was asked for.
#[derive(Debug, Clone)]
pub struct Args {
    pub owner: String,
    pub name: Option<String>,
    pub replace_key: bool,
}

/// Where the registration keeps what it writes.
#[derive(Debug, Clone)]
pub struct Places {
    pub key: PathBuf,
    pub state: PathBuf,
    pub settings: PathBuf,
    pub token_file: PathBuf,
    /// The sender's directory, where the machine has one.
    pub send: Option<PathBuf>,
    /// The mark that this machine has minted with a sender.
    pub mark: PathBuf,
}

impl Places {
    /// The places in the minter's `home`, and its token file.
    pub fn new(home: &Path, token_file: PathBuf) -> Places {
        Places {
            key: home.join("key/app-key.pem"),
            state: home.join("key/registration.json"),
            settings: home.join("public/github.toml"),
            token_file,
            send: None,
            mark: crate::github_token::mark(home),
        }
    }
}

/// What a call to GitHub is made with.
#[derive(Clone, PartialEq, Eq)]
pub enum Auth {
    /// No credential: the code's exchange and a public read.
    None,
    Jwt(String),
    Token(String),
}

/// One call to GitHub's REST API.
pub struct Call {
    pub method: &'static str,
    pub path: String,
    pub auth: Auth,
    /// The request's body, JSON.
    pub body: Option<String>,
    /// Every page of a list; the body is then the array of pages.
    pub paginate: bool,
}

/// GitHub's answer to a [`Call`].
#[derive(Debug, Clone)]
pub struct Reply {
    pub status: u16,
    pub body: Value,
}

/// Everything outside the registration.
pub trait World {
    /// 32 random bytes in hex.
    fn random_state(&mut self) -> Result<String, String>;
    /// A free loopback port, listened on from now until [`World::redirect`]
    /// answers, so that no other program can take it in between.
    fn free_port(&mut self) -> Result<u16, String>;
    /// Listen on the saved `port` in the same way; false where another program
    /// has it.
    fn hold_port(&mut self, port: u16) -> bool;
    fn now(&mut self) -> Utc;
    fn wait(&mut self, duration: Duration);
    fn print(&mut self, line: &str);
    fn open_link(&mut self, link: &str);
    /// The address GitHub sent the browser to, from one request on the
    /// loopback `port`, where it is listened on, or typed unechoed at the
    /// terminal, whichever comes first. A request is taken only where it
    /// carries `state` and a code. The word typed is given as it is.
    fn redirect(&mut self, port: u16, state: &str) -> Result<String, String>;
    /// Text typed unechoed, up to the line that ends with `end`.
    fn secret(&mut self, end: &str) -> Result<String, String>;
    /// A JWT of the App signed with the key at `key`.
    fn jwt(&mut self, client_id: &str, key: &Path) -> Result<String, String>;
    fn call(&mut self, call: &Call) -> Result<Reply, String>;
    fn read(&mut self, path: &Path) -> Result<Option<String>, String>;
    /// Write a new file of this mode, in place of any there.
    fn write(&mut self, path: &Path, contents: &str, mode: u32) -> Result<(), String>;
    fn rename(&mut self, from: &Path, to: &Path) -> Result<(), String>;
    fn remove(&mut self, path: &Path) -> Result<(), String>;
}

/// Why the run stopped short of its end: what to tell the owner.
type Stop = String;

/// Run the registration as far as it can go.
pub fn run(world: &mut dyn World, places: &Places, args: &Args) -> i32 {
    match register(world, places, args) {
        Ok(()) => 0,
        Err(message) => {
            world.print(&message);
            1
        }
    }
}

/// `text` as JavaScript's `encodeURIComponent` writes it.
pub fn encode(text: &str) -> String {
    let mut encoded = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

/// The link that opens the page with `manifest` and `state`.
pub fn link(manifest: &str, state: &str) -> String {
    format!("{PAGE}#manifest={}&state={state}", encode(manifest))
}

/// The pack's manifest for `owner`'s App of `name`, redirecting to `port`.
pub fn manifest(owner: &str, name: &str, port: u16) -> Value {
    let mut manifest: Map<String, Value> =
        serde_json::from_str(MANIFEST).expect("the pack's manifest");
    manifest.insert("name".into(), json!(name));
    manifest.insert(
        "description".into(),
        json!(format!("{owner}'s WeForge factory")),
    );
    manifest.insert(
        "redirect_url".into(),
        json!(format!("http://127.0.0.1:{port}/")),
    );
    Value::Object(manifest)
}

/// A file written beside `path` to be renamed over it.
fn beside(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".new");
    path.with_file_name(name)
}

fn replace(world: &mut dyn World, path: &Path, contents: &str, mode: u32) -> Result<(), Stop> {
    let new = beside(path);
    world.write(&new, contents, mode)?;
    world.rename(&new, path)
}

fn write_settings(world: &mut dyn World, places: &Places, settings: &Settings) -> Result<(), Stop> {
    replace(world, &places.settings, &settings.to_toml(), 0o644)
}

/// The settings in `places`, completing a write of them that a run stopped
/// before the rename.
fn settings_in(world: &mut dyn World, places: &Places) -> Result<Option<Settings>, Stop> {
    let parse = |text: &str| Settings::parse(&places.settings, text).map_err(|error| error.0);
    if let Some(text) = world.read(&places.settings)? {
        return parse(&text).map(Some);
    }
    let new = beside(&places.settings);
    if let Some(text) = world.read(&new)?
        && let Ok(settings) = parse(&text)
    {
        world.rename(&new, &places.settings)?;
        return Ok(Some(settings));
    }
    Ok(None)
}

fn register(world: &mut dyn World, places: &Places, args: &Args) -> Result<(), Stop> {
    let login = &args.owner;
    if login.is_empty()
        || !login
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return Err(format!("{login} is no GitHub login"));
    }
    if places.send.is_none() && world.read(&places.mark)?.is_some() {
        return Err(sender_gone(&places.mark));
    }
    let settings = settings_in(world, places)?;
    let key = world.read(&places.key)?.is_some();
    let saved = world.read(&places.state)?;
    // An App just created has the key GitHub gave with it.
    let created = settings.is_none() && !key;
    let settings = match (settings, saved) {
        (Some(settings), saved) => {
            // Left by a run stopped before it removed it.
            if saved.is_some() {
                world.remove(&places.state)?;
            }
            settings
        }
        (None, _) if key => {
            return Err(format!(
                "There is a key at {} and there are no settings at {}. Nothing was changed.",
                places.key.display(),
                places.settings.display()
            ));
        }
        (None, saved) => create(world, places, args, saved)?,
    };
    let settings = if created {
        settings
    } else {
        keyed(world, places, args, settings)?
    };
    install(world, places, settings)
}

/// What a saved state holds.
struct Saved {
    state: String,
    port: u16,
    manifest: Value,
}

impl Saved {
    fn read(text: &str) -> Option<Saved> {
        let saved: Value = serde_json::from_str(text).ok()?;
        Some(Saved {
            state: saved["state"].as_str()?.to_string(),
            port: u16::try_from(saved["port"].as_u64()?).ok()?,
            manifest: saved.get("manifest")?.clone(),
        })
    }
}

/// The value of `name` in `address`'s query.
pub fn query(address: &str, name: &str) -> Option<String> {
    let (_, query) = address.split_once('?')?;
    query
        .split('#')
        .next()?
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value.to_string())
}

/// Create the App, from a saved state where there is one, and write its
/// settings and key.
fn create(
    world: &mut dyn World,
    places: &Places,
    args: &Args,
    saved: Option<String>,
) -> Result<Settings, Stop> {
    let name = args
        .name
        .clone()
        .unwrap_or_else(|| format!("{}-weforge", args.owner));
    let mut saved = saved.as_deref().and_then(Saved::read);
    loop {
        let resumed = saved.is_some();
        let current = match saved.take() {
            Some(current) => current,
            None => {
                // The name is for a new manifest alone; a run over an App
                // already asked for or made needs none.
                if name.chars().count() > NAME_LIMIT {
                    return Err(format!(
                        "The name {name} is over {NAME_LIMIT} characters. Give a shorter one with --name."
                    ));
                }
                let state = world.random_state()?;
                let port = world.free_port()?;
                let manifest = manifest(&args.owner, &name, port);
                let text = json!({"state": state, "port": port, "manifest": manifest});
                world.write(&places.state, &text.to_string(), 0o600)?;
                Saved {
                    state,
                    port,
                    manifest,
                }
            }
        };
        // The link names the port the code comes back to, so it is shown only
        // while this run listens there.
        if !resumed || world.hold_port(current.port) {
            let link = link(&current.manifest.to_string(), &current.state);
            world.print("Open this link in a browser, on a phone or here:");
            world.print(&link);
            world.open_link(&link);
            if resumed {
                world.print("If you already created the App, paste the address your");
                world.print("browser ended on. If that address is lost, type new.");
            } else {
                world.print("Create the App. If your browser then shows a page that");
                world.print("does not load, paste its address here.");
            }
        } else {
            world.print("Another program on this machine holds the port of your");
            world.print("saved link. Do not create the App from that link.");
            world.print("If you already created the App, paste the address your");
            world.print("browser ended on. If you did not, type new.");
        }
        world.print("Paste it only here, and send it nowhere else.");
        let address = world.redirect(current.port, &current.state)?;
        let address = address.trim();
        if resumed && address == "new" {
            discard(world, places)?;
            continue;
        }
        if query(address, "state").as_deref() != Some(current.state.as_str()) {
            return Err(
                "That address carries another state than this run's. Nothing was done.".into(),
            );
        }
        let code = query(address, "code")
            .filter(|code| {
                !code.is_empty()
                    && code
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            })
            .ok_or("That address carries no code. Run this again.")?;
        // Whoever exchanges the code gets the App's key, so no failure says it.
        let unsaid = |text: &str| text.replace(&code, "<secret>");
        let reply = world
            .call(&Call {
                method: "POST",
                path: format!("app-manifests/{code}/conversions"),
                auth: Auth::None,
                body: None,
                paginate: false,
            })
            .map_err(|error| unsaid(&error))?;
        if reply.status / 100 != 2 {
            if resumed && (400..500).contains(&reply.status) {
                world.print("GitHub refused that address.");
                discard(world, places)?;
                continue;
            }
            return Err(format!(
                "GitHub did not give the App: {} (HTTP {}). Run this again.",
                unsaid(reply.body["message"].as_str().unwrap_or("no message")),
                reply.status
            ));
        }
        return keep(world, places, args, &current.manifest, &reply.body);
    }
}

/// Give up the saved state, telling the owner what to remove at GitHub.
fn discard(world: &mut dyn World, places: &Places) -> Result<(), Stop> {
    world.print("If GitHub made an App, delete it there. It was never installed");
    world.print("and holds nothing. Beginning again.");
    world.remove(&places.state)
}

/// How the App GitHub created differs from the manifest it was asked for.
/// GitHub's answer does not always name the redirect or the visibility, which
/// are compared where it does.
fn differences(manifest: &Value, app: &Value) -> Vec<&'static str> {
    let mut found = Vec::new();
    if app["permissions"] != manifest["default_permissions"] {
        found.push("permissions");
    }
    if app["events"].as_array().is_none_or(|e| !e.is_empty()) {
        found.push("events");
    }
    if !app["redirect_url"].is_null() && app["redirect_url"] != manifest["redirect_url"] {
        found.push("redirect_url");
    }
    if app["public"] == true {
        found.push("public");
    }
    found
}

/// Write the settings and the key of the App in `app`, GitHub's answer to the
/// code; its client secret and webhook secret are never kept.
fn keep(
    world: &mut dyn World,
    places: &Places,
    args: &Args,
    manifest: &Value,
    app: &Value,
) -> Result<Settings, Stop> {
    let different = differences(manifest, app);
    if !different.is_empty() {
        let page = app["slug"]
            .as_str()
            .map(|slug| format!(" at https://github.com/settings/apps/{slug}"))
            .unwrap_or_default();
        return Err(format!(
            "GitHub's App differs from the pack's manifest in {}. Nothing was written. \
             Delete that App{page}, then run this again and type new.",
            different.join(", ")
        ));
    }
    let text = |value: &Value| {
        value
            .as_str()
            .filter(|text| !text.is_empty())
            .map(String::from)
            .ok_or("GitHub's answer for the App is incomplete. Run this again.")
    };
    let slug = text(&app["slug"])?;
    let settings = Settings {
        client_id: text(&app["client_id"])?,
        installation_id: None,
        bot_login: format!("{slug}[bot]"),
        slug,
        bot_id: None,
        owner_id: app["owner"]["id"]
            .as_u64()
            .ok_or("GitHub's answer for the App is incomplete. Run this again.")?,
        owner_login: text(&app["owner"]["login"])?,
        key_path: places.key.clone(),
        token_file: places.token_file.clone(),
    };
    let key = text(&app["pem"])?;
    // The App of another account is one whose owner can make its keys: a
    // browser signed in as someone else, or an address this run did not ask
    // for.
    if !settings.owner_login.eq_ignore_ascii_case(&args.owner) {
        return Err(format!(
            "GitHub made the App for {}, not {}. Nothing was written. If it is yours, \
             delete it at https://github.com/settings/apps/{}, sign in as {}, then run \
             this again and type new.",
            settings.owner_login, args.owner, settings.slug, args.owner
        ));
    }
    write_settings(world, places, &settings)?;
    replace(world, &places.key, &key, 0o400)?;
    world.remove(&places.state)?;
    Ok(settings)
}

/// What `GET app` says of the key at `key`.
enum Key {
    Works,
    Wrong,
}

fn check_key(world: &mut dyn World, settings: &Settings, key: &Path) -> Result<Key, Stop> {
    let jwt = world.jwt(&settings.client_id, key)?;
    ask_app(world, settings, jwt)
}

/// What `GET app` says of the key that signed `jwt`.
fn ask_app(world: &mut dyn World, settings: &Settings, jwt: String) -> Result<Key, Stop> {
    let reply = world.call(&Call {
        method: "GET",
        path: "app".into(),
        auth: Auth::Jwt(jwt.clone()),
        body: None,
        paginate: false,
    })?;
    match reply.status {
        200 if reply.body["client_id"] == settings.client_id.as_str() => Ok(Key::Works),
        200 | 401 => Ok(Key::Wrong),
        status => Err(format!(
            "GitHub did not answer for the App: {} (HTTP {status}). Nothing was changed.",
            reply.body["message"]
                .as_str()
                .unwrap_or("no message")
                .replace(&jwt, "<secret>")
        )),
    }
}

/// The settings with a key that is the App's, taking a new one where there is
/// none, it does not work or `--replace-key` asks.
fn keyed(
    world: &mut dyn World,
    places: &Places,
    args: &Args,
    settings: Settings,
) -> Result<Settings, Stop> {
    let present = world.read(&places.key)?.is_some();
    if present
        && !args.replace_key
        && matches!(check_key(world, &settings, &places.key)?, Key::Works)
    {
        return Ok(settings);
    }
    let new = beside(&places.key);
    // GitHub gives a key once, so one that a run stopped before renaming is
    // taken up where it is the App's. One cut short signs nothing.
    if !present
        && !args.replace_key
        && world.read(&new)?.is_some()
        && let Ok(jwt) = world.jwt(&settings.client_id, &new)
        && matches!(ask_app(world, &settings, jwt)?, Key::Works)
    {
        world.rename(&new, &places.key)?;
        return Ok(settings);
    }
    world.print("The factory needs a private key of its App. Make one at:");
    world.print(&format!(
        "https://github.com/settings/apps/{}",
        settings.slug
    ));
    world.print("Then paste the downloaded file's text here, whole. It is not");
    world.print("shown. Paste it only here, and send it nowhere else.");
    let text = world.secret(KEY_END)?;
    world.write(&new, &text, 0o400)?;
    match check_key(world, &settings, &new) {
        Ok(Key::Works) => {
            world.rename(&new, &places.key)?;
            world.print("The key is in place.");
            Ok(settings)
        }
        other => {
            world.remove(&new)?;
            Err(match other {
                Err(message) => message,
                Ok(_) => "GitHub does not know that key for this App. Run this again.".into(),
            })
        }
    }
}

/// Take the settings to an installed App, mint a token and say what the
/// factory reaches.
fn install(world: &mut dyn World, places: &Places, mut settings: Settings) -> Result<(), Stop> {
    let get = |path: String, auth: Auth| Call {
        method: "GET",
        path,
        auth,
        body: None,
        paginate: false,
    };
    if settings.bot_id.is_none() {
        let reply = world.call(&get(
            format!("users/{}%5Bbot%5D", settings.slug),
            Auth::None,
        ))?;
        let Some(id) = reply.body["id"].as_u64().filter(|_| reply.status == 200) else {
            return Err(format!(
                "GitHub did not give the App's bot (HTTP {}). Run this again.",
                reply.status
            ));
        };
        settings.bot_id = Some(id);
        write_settings(world, places, &settings)?;
    }
    if settings.installation_id.is_none() {
        world.print("Install the App on the repositories the factory may reach:");
        let page = format!(
            "https://github.com/apps/{}/installations/new",
            settings.slug
        );
        world.print(&page);
        world.print("Choose Only select repositories. Waiting.");
        let started = world.now();
        let id = loop {
            let jwt = world.jwt(&settings.client_id, &places.key)?;
            let asked = world.call(&get(
                format!("users/{}/installation", settings.owner_login),
                Auth::Jwt(jwt),
            ));
            if let Ok(reply) = asked
                && reply.status == 200
                && let Some(id) = reply.body["id"].as_u64()
            {
                break id;
            }
            if world.now().since(started) >= LIMIT.as_secs() as i64 {
                return Err(
                    "The App is not installed yet. Run this again to go on from here.".into(),
                );
            }
            world.wait(POLL);
        };
        settings.installation_id = Some(id);
        write_settings(world, places, &settings)?;
    }
    let token = tokens(world, places, &settings)?;
    let mut list = get("installation/repositories".into(), Auth::Token(token.token));
    list.paginate = true;
    let reply = world.call(&list)?;
    if reply.status != 200 {
        return Err(format!(
            "GitHub did not list the repositories (HTTP {}).",
            reply.status
        ));
    }
    world.print("The factory can reach:");
    for name in reply
        .body
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|page| page["repositories"].as_array())
        .flatten()
        .filter_map(|repository| repository["full_name"].as_str())
    {
        world.print(name);
    }
    Ok(())
}

/// Mint the installation's token and leave it where it is read; give the one
/// the sessions read. With a sender they read one that only reads, and the one
/// that writes is left for the sender alone.
fn tokens(world: &mut dyn World, places: &Places, settings: &Settings) -> Result<Token, Stop> {
    let installation = settings.installation_id.unwrap_or_default();
    let ask = |world: &mut dyn World, jwt: &str, permissions: &[(&str, &str)]| {
        let reply = world.call(&Call {
            method: "POST",
            path: format!("app/installations/{installation}/access_tokens"),
            auth: Auth::Jwt(jwt.to_string()),
            body: Some(mint_body(permissions)),
            paginate: false,
        })?;
        let token = token_of(&reply.body)
            .filter(|_| reply.status / 100 == 2)
            .ok_or_else(|| {
                format!(
                    "GitHub gave no token: {} (HTTP {}). Run this again.",
                    reply.body["message"]
                        .as_str()
                        .unwrap_or("no message")
                        .replace(jwt, "<secret>"),
                    reply.status
                )
            })?;
        Ok::<_, Stop>((token, reply.body))
    };
    let Some(dir) = &places.send else {
        let jwt = world.jwt(&settings.client_id, &places.key)?;
        let (token, _) = ask(world, &jwt, &PERMISSIONS)?;
        replace(world, &places.token_file, &token.lines(), 0o440)?;
        return Ok(token);
    };
    let mut sessions = || {
        apart(dir, &places.token_file)?;
        let jwt = world.jwt(&settings.client_id, &places.key)?;
        let (token, body) = ask(world, &jwt, &READ_PERMISSIONS)?;
        if !within(&body, &READ_PERMISSIONS) {
            return Err(WIDER.to_string());
        }
        replace(world, &places.token_file, &token.lines(), 0o440)?;
        Ok((jwt, token))
    };
    let (jwt, read) = match sessions() {
        Ok(done) => done,
        Err(why) => {
            // What stands where the sessions read may be a token that writes.
            if !matches!(world.read(&places.token_file), Ok(None)) {
                world.remove(&places.token_file)?;
            }
            return Err(why);
        }
    };
    let (write, body) = ask(world, &jwt, &PERMISSIONS)?;
    if !within(&body, &PERMISSIONS) {
        return Err(WIDER.into());
    }
    replace(world, &send_token_file(dir), &write.lines(), 0o440)?;
    if world.read(&places.mark)?.is_none() {
        world.write(&places.mark, "", 0o400)?;
    }
    Ok(read)
}

/// The arguments of `gh api` for `call`.
pub fn gh_args(call: &Call) -> Vec<String> {
    let mut request = Request::new(call.method, call.path.clone());
    request.paginate = call.paginate;
    request.args()
}

/// What `gh api` gave, as a [`Reply`]; a failure that is not GitHub's answer
/// is said without `token`.
pub fn gh_reply(output: &Output, token: &str) -> Result<Reply, String> {
    match read_answer(output, false) {
        Ok(Answer::Ok { body, .. }) => Ok(Reply { status: 200, body }),
        Ok(Answer::Http { code, body, .. }) => Ok(Reply { status: code, body }),
        Err(error) => Err(error.to_string().replace(token, "<secret>")),
    }
}
