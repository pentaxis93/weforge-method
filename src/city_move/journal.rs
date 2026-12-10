//! Durable progress for a move, stored outside either city directory.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StepState {
    Pending,
    Started,
    Complete,
    UndoStarted,
    Undone,
}

/// A file's exact prior contents, at the address it has while the roots are moved.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedFile {
    pub path: PathBuf,
    pub bytes: Vec<u8>,
    pub mode: u32,
}

/// Inventoried harness stores, serialized with the existing journal kind names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HarnessKind {
    Claude,
    CodexConfig,
    CodexRollout,
    CodexDb,
    AntigravityTrust,
    AntigravityCache,
    AntigravityHistory,
    AntigravityDb,
    ExportCursor,
    ExportConfig,
}

impl HarnessKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::CodexConfig => "codex-config",
            Self::CodexRollout => "codex-rollout",
            Self::CodexDb => "codex-db",
            Self::AntigravityTrust => "antigravity-trust",
            Self::AntigravityCache => "antigravity-cache",
            Self::AntigravityHistory => "antigravity-history",
            Self::AntigravityDb => "antigravity-db",
            Self::ExportCursor => "export-cursor",
            Self::ExportConfig => "export-config",
        }
    }
}

/// Typed operations carry their inverse data before any mutation begins.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Operation {
    Rename {
        from: PathBuf,
        to: PathBuf,
        device: u64,
        inode: u64,
    },
    Directory {
        path: PathBuf,
        before: Option<u32>,
        after: Option<u32>,
    },
    Link {
        path: PathBuf,
        before: Option<PathBuf>,
        after: Option<PathBuf>,
    },
    File {
        saved: SavedFile,
        after: Vec<u8>,
    },
    Notebook {
        path: PathBuf,
        before: PathBuf,
        after: PathBuf,
    },
    HarnessState {
        path: PathBuf,
        kind: HarnessKind,
        mappings: Vec<(PathBuf, PathBuf)>,
    },
    RepairWorktree {
        repository: PathBuf,
        worktree: PathBuf,
        saved: Vec<SavedFile>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalStep {
    pub name: String,
    pub state: StepState,
    #[serde(default)]
    pub operation: Option<Operation>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Journal {
    pub old_name: String,
    pub new_name: String,
    pub old_path: PathBuf,
    pub new_path: PathBuf,
    pub head_before: String,
    pub steps: Vec<JournalStep>,
    #[serde(default)]
    pub moved_roots: Vec<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<super::run::RunState>,
}

impl Journal {
    pub fn new(old: &Path, new: &Path, head: &str, steps: &[&str]) -> io::Result<Self> {
        let name = |p: &Path| {
            p.file_name()
                .and_then(|s| s.to_str())
                .map(str::to_owned)
                .ok_or_else(|| io::Error::other("city path needs a UTF-8 name"))
        };
        Ok(Self {
            old_name: name(old)?,
            new_name: name(new)?,
            old_path: old.to_owned(),
            new_path: new.to_owned(),
            head_before: head.into(),
            steps: steps
                .iter()
                .map(|name| JournalStep {
                    name: (*name).into(),
                    state: StepState::Pending,
                    operation: None,
                })
                .collect(),
            moved_roots: vec![old.to_owned(), new.to_owned()],
            run: None,
        })
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if path.starts_with(&self.old_path)
            || path.starts_with(&self.new_path)
            || self.moved_roots.iter().any(|root| path.starts_with(root))
        {
            return Err(io::Error::other("move journal must be outside the city"));
        }
        atomic_write(path, &serde_json::to_vec_pretty(self)?, 0o600)
    }

    pub fn load(path: &Path) -> io::Result<Self> {
        Ok(serde_json::from_slice(&fs::read(path)?)?)
    }
}

/// Resolve the one external journal using the XDG state directory convention.
pub fn default_path() -> io::Result<PathBuf> {
    let state = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/state")))
        .ok_or_else(|| {
            io::Error::other("neither XDG_STATE_HOME nor HOME supplies a state directory")
        })?;
    Ok(state.join("weforge-method/city-move.json"))
}

/// Publish complete bytes by rename, keeping the previous file until the new
/// contents and mode are ready. Sync both the file and its containing directory.
pub(crate) fn atomic_write(path: &Path, bytes: &[u8], mode: u32) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("file needs a parent"))?;
    fs::create_dir_all(parent)?;
    let temp = parent.join(format!(
        ".city-move-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temp)?;
    let result = (|| {
        file.write_all(bytes)?;
        file.set_permissions(fs::Permissions::from_mode(mode))?;
        file.sync_all()?;
        fs::rename(&temp, path)?;
        fs::File::open(parent)?.sync_all()
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}
