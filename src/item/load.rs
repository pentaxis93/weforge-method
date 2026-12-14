use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{Env, store::Store};
use crate::clock::Utc;

pub(super) const UNREAD: &str = "load: unread";

#[derive(Deserialize)]
struct SessionStart {
    session_id: String,
    source: Source,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Source {
    Startup,
    Clear,
    Compact,
    Resume,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Load {
    pub session: String,
    pub began: String,
    pub compactions: u64,
    pub taken: Vec<String>,
}

impl Load {
    pub fn read(root: &Path) -> io::Result<Option<Self>> {
        match fs::read(root.join("load.json")) {
            Ok(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub fn take(&mut self, id: &str) -> bool {
        if self.taken.iter().any(|taken| taken == id) {
            return false;
        }
        self.taken.push(id.to_owned());
        true
    }

    pub(super) fn line(root: &Path, session: Option<&str>) -> String {
        let Some(load) = Self::read(root).ok().flatten().filter(|load| {
            !load.session.is_empty()
                && session.is_none_or(|session| session == load.session)
                && Utc::parse(&load.began).is_ok()
        }) else {
            return UNREAD.into();
        };
        format!(
            "load: since {}, {} taken up, {} compacted",
            load.began,
            load.taken.len(),
            load.compactions
        )
    }

    // The store lock serializes writers. Readers see a complete old or new load.
    pub(super) fn save(&self, root: &Path) -> io::Result<()> {
        let partial = root.join(".load.json.part");
        let bytes = serde_json::to_vec(self)?;
        fs::write(&partial, bytes)?;
        fs::rename(partial, root.join("load.json"))
    }
}

pub fn record_session(store: &Store, env: &Env, input: impl io::Read) {
    let Ok(start) = serde_json::from_reader::<_, SessionStart>(input) else {
        return;
    };
    if start.session_id.is_empty() {
        return;
    }
    let Ok(_lock) = store.lock() else {
        return;
    };
    let current = || {
        Load::read(store.root())
            .ok()
            .flatten()
            .filter(|load| load.session == start.session_id)
    };
    let load = match start.source {
        Source::Compact => {
            let Some(mut load) = current() else {
                return;
            };
            load.compactions = load.compactions.saturating_add(1);
            load
        }
        Source::Resume if current().is_some() => return,
        Source::Startup | Source::Clear | Source::Resume => {
            let Ok(now) = Utc::now(env) else {
                return;
            };
            Load {
                session: start.session_id,
                began: now.to_string(),
                compactions: 0,
                taken: Vec::new(),
            }
        }
    };
    let _ = load.save(store.root());
}
