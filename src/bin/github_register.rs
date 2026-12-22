//! `weforge-github-register`: register and install the factory's GitHub App.
//! It runs once, at a terminal, as the minter's account.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, IsTerminal, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::thread;
use std::time::Duration;

use clap::Parser;
use weforge_method::clock::Utc;
use weforge_method::github_register::{self, Args, Auth, Call, Places, Reply, World};
use weforge_method::github_token::{
    CURL_ARGS, HOME_VARIABLE, child_env, curl_config, curl_reply, jwt, minter_home,
};
use weforge_method::process;

/// Where the sessions read the token.
const TOKEN_FILE: &str = "/run/weforge-github/token";

#[derive(Parser)]
#[command(
    name = "weforge-github-register",
    version = weforge_method::version::commit_and_version(),
    about = "Register and install the factory's GitHub App."
)]
struct Cli {
    /// The login of the account that will own the App.
    owner: String,
    /// The App's name, `<login>-weforge` when none is given.
    #[arg(long)]
    name: Option<String>,
    /// Take a new private key although the one in place works.
    #[arg(long)]
    replace_key: bool,
}

/// The terminal's echo, off while this lives.
struct Unechoed(Option<libc::termios>);

impl Unechoed {
    fn new() -> Unechoed {
        // SAFETY: tcgetattr fills the structure it is given, and tcsetattr
        // reads it; standard input is the terminal.
        unsafe {
            let mut settings: libc::termios = std::mem::zeroed();
            if libc::tcgetattr(0, &mut settings) != 0 {
                return Unechoed(None);
            }
            let before = settings;
            settings.c_lflag &= !libc::ECHO;
            libc::tcsetattr(0, libc::TCSANOW, &settings);
            Unechoed(Some(before))
        }
    }
}

impl Drop for Unechoed {
    fn drop(&mut self) {
        if let Some(before) = self.0 {
            // SAFETY: the settings are the ones read before.
            unsafe {
                libc::tcsetattr(0, libc::TCSANOW, &before);
            }
        }
    }
}

/// Whether standard input has something to read within `timeout`.
fn typed(timeout: Duration) -> bool {
    let mut watched = libc::pollfd {
        fd: 0,
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: one descriptor, and its count.
    unsafe { libc::poll(&mut watched, 1, timeout.as_millis() as libc::c_int) > 0 }
}

/// The next line typed, without its end.
fn line() -> Result<String, String> {
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(0) => Err("The terminal closed. Run this again.".into()),
        Ok(_) => Ok(line.trim_end_matches(['\r', '\n']).to_string()),
        Err(error) => Err(format!("The terminal: {error}")),
    }
}

/// The target of the request on `stream` when it is GitHub's redirect.
fn redirected(mut stream: TcpStream) -> Option<String> {
    stream.set_nonblocking(false).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let mut request = Vec::new();
    let mut chunk = [0; 1024];
    while !request.windows(2).any(|pair| pair == b"\r\n") && request.len() < 8192 {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => request.extend_from_slice(&chunk[..n]),
        }
    }
    let text = String::from_utf8_lossy(&request);
    let target = text.split_whitespace().nth(1)?;
    let found = target.contains("code=");
    let body = if found {
        "GitHub's answer is received. Go back to the terminal."
    } else {
        "Not found."
    };
    let status = if found { "200 OK" } else { "404 Not Found" };
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    found.then(|| format!("http://127.0.0.1{target}"))
}

struct Real {
    home: PathBuf,
    env: HashMap<OsString, OsString>,
}

impl Real {
    fn program(
        &self,
        program: &str,
        args: &[String],
        env: &HashMap<OsString, OsString>,
        input: Option<&[u8]>,
    ) -> Result<process::Output, String> {
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let all: Vec<i32> = (1..=255).collect();
        process::run_bounded(
            OsStr::new(program),
            &args,
            &self.home,
            env,
            &all,
            input,
            Duration::from_secs(60),
        )
        .map_err(|error| format!("{program} could not run: {}", error.output))
    }

    /// A call with no credential or with the App's JWT, by `curl`, whose
    /// whole request is given on standard input.
    fn curl(&self, call: &Call, jwt: Option<&str>) -> Result<Reply, String> {
        let request = curl_config(call.method, &call.path, jwt, call.body.as_deref());
        let output = self.program(
            "curl",
            &CURL_ARGS.map(String::from),
            &self.env,
            Some(request.as_bytes()),
        )?;
        let (status, body) = curl_reply(&output, jwt.unwrap_or_default())?;
        Ok(Reply { status, body })
    }
}

impl World for Real {
    fn random_state(&mut self) -> Result<String, String> {
        let mut bytes = [0u8; 32];
        fs::File::open("/dev/urandom")
            .and_then(|mut random| random.read_exact(&mut bytes))
            .map_err(|error| format!("/dev/urandom: {error}"))?;
        Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
    }

    fn free_port(&mut self) -> Result<u16, String> {
        TcpListener::bind("127.0.0.1:0")
            .and_then(|listener| listener.local_addr())
            .map(|address| address.port())
            .map_err(|error| format!("no free port: {error}"))
    }

    fn now(&mut self) -> Utc {
        let own = std::env::vars_os().collect();
        Utc::now(&own).unwrap_or(Utc(0))
    }

    fn wait(&mut self, duration: Duration) {
        thread::sleep(duration);
    }

    fn print(&mut self, line: &str) {
        println!("{line}");
        let _ = io::stdout().flush();
    }

    fn open_link(&mut self, link: &str) {
        // Where no browser is, the printed link is all there is.
        let _ = Command::new("xdg-open")
            .arg(link)
            .env_clear()
            .envs(std::env::vars_os())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }

    fn redirect(&mut self, port: u16) -> Result<String, String> {
        // A port that cannot be listened on leaves the pasted address.
        let listener = TcpListener::bind(("127.0.0.1", port))
            .ok()
            .filter(|listener| listener.set_nonblocking(true).is_ok());
        let _unechoed = Unechoed::new();
        self.print("Address:");
        loop {
            if let Some(listener) = &listener
                && let Ok((stream, _)) = listener.accept()
                && let Some(address) = redirected(stream)
            {
                return Ok(address);
            }
            if typed(Duration::from_millis(100)) {
                let address = line()?;
                if !address.trim().is_empty() {
                    return Ok(address);
                }
            }
        }
    }

    fn secret(&mut self, end: &str) -> Result<String, String> {
        let _unechoed = Unechoed::new();
        self.print("Key:");
        let mut text = String::new();
        loop {
            let next = line()?;
            if !next.trim().is_empty() {
                text.push_str(next.trim());
                text.push('\n');
            }
            // The first line of a key ends the same way as its last.
            if next.trim().starts_with("-----END") && next.trim().ends_with(end) {
                return Ok(text);
            }
        }
    }

    fn jwt(&mut self, client_id: &str, key: &Path) -> Result<String, String> {
        let now = self.now();
        jwt(client_id, key, now, &self.env)
    }

    fn call(&mut self, call: &Call) -> Result<Reply, String> {
        // GitHub takes a JWT as a bearer alone, which `gh` does not send; the
        // installation's token stays with `gh`.
        let token = match &call.auth {
            Auth::None => return self.curl(call, None),
            Auth::Jwt(jwt) => return self.curl(call, Some(jwt)),
            Auth::Token(token) => token,
        };
        let mut env = self.env.clone();
        env.insert("GH_TOKEN".into(), token.into());
        let output = self.program("gh", &github_register::gh_args(call), &env, None)?;
        github_register::gh_reply(&output, token)
    }

    fn read(&mut self, path: &Path) -> Result<Option<String>, String> {
        match fs::read_to_string(path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(format!("{}: {error}", path.display())),
        }
    }

    fn write(&mut self, path: &Path, contents: &str, mode: u32) -> Result<(), String> {
        let write = || -> io::Result<()> {
            match fs::remove_file(path) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(mode)
                .open(path)?;
            // Whatever the umask took away.
            file.set_permissions(fs::Permissions::from_mode(mode))?;
            file.write_all(contents.as_bytes())?;
            file.sync_all()
        };
        write().map_err(|error| format!("{}: {error}", path.display()))
    }

    fn rename(&mut self, from: &Path, to: &Path) -> Result<(), String> {
        fs::rename(from, to).map_err(|error| format!("{}: {error}", to.display()))
    }

    fn remove(&mut self, path: &Path) -> Result<(), String> {
        fs::remove_file(path).map_err(|error| format!("{}: {error}", path.display()))
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        eprintln!("weforge-github-register runs at a terminal; run it in one.");
        return ExitCode::from(1);
    }
    let home = match minter_home() {
        Ok(home) => home,
        Err(error) => {
            eprintln!("weforge-github-register: {error}");
            return ExitCode::from(1);
        }
    };
    let env = match child_env(&home) {
        Ok(env) => env,
        Err(error) => {
            eprintln!("weforge-github-register: {error}");
            return ExitCode::from(1);
        }
    };
    // Another home, which tests alone name, keeps its token beside it.
    let token_file = match std::env::var_os(HOME_VARIABLE).filter(|value| !value.is_empty()) {
        Some(_) => home.join("run/token"),
        None => PathBuf::from(TOKEN_FILE),
    };
    let places = Places::new(&home, token_file);
    let args = Args {
        owner: cli.owner,
        name: cli.name,
        replace_key: cli.replace_key,
    };
    let mut world = Real { home, env };
    ExitCode::from(github_register::run(&mut world, &places, &args) as u8)
}
