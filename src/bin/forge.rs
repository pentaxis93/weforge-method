//! The WeForge pack's forge contract: parse, open the project's forge, print.
//!
//! Prints one JSON line and exits 0 (a result), 1 (`{"error"}`) or 3
//! (`{"refused"}`).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use serde_json::ser::{Formatter, Serializer};
use serde_json::{Value, json};
use weforge_method::forge::{self, ForgeError, Proposal, Review};
use weforge_method::settings;

#[derive(Parser)]
#[command(
    name = "weforge-forge",
    version = weforge_method::version::commit_and_version(),
    about = "The WeForge pack's forge contract.",
    disable_help_subcommand = true
)]
struct Cli {
    /// The forge to use in place of the one the project's
    /// `.weforge/config.toml` names.
    #[arg(long)]
    forge: Option<String>,
    #[arg(long, default_value = ".")]
    repo: String,
    #[command(subcommand)]
    verb: Verb,
}

#[derive(Subcommand)]
enum Verb {
    DefaultBranch {
        /// Also say whether the owner can merge and whether their word is read there.
        #[arg(long)]
        owner: bool,
    },
    Propose {
        #[arg(long, required = true)]
        head: String,
        #[arg(long, required = true)]
        base: String,
        #[arg(long, required = true)]
        title: String,
        #[arg(long, required = true)]
        body_file: String,
        #[arg(long)]
        id: Option<String>,
        /// With `--id`, a rewrite replaces the patch's head only while it is this
        /// commit, the head the caller last proposed.
        #[arg(long)]
        lease: Option<String>,
        /// The branch the proposal is made from, which GitHub needs for a new
        /// one; Radicle needs none.
        #[arg(long)]
        branch: Option<String>,
    },
    State {
        id: String,
        /// Also bring the head into the repository as `refs/weforge/proposals/<id>/head`.
        #[arg(long)]
        fetch: bool,
        /// Read again while the checks are pending, for this long at most:
        /// `<n>`, `<n>s` or `<n>m`, 300 seconds when no duration is given.
        #[arg(
            long,
            value_name = "DURATION",
            num_args = 0..=1,
            require_equals = true,
            default_missing_value = "300s"
        )]
        wait: Option<String>,
    },
    /// What is written on a patch, oldest first, with whose each entry is.
    Comments {
        id: String,
    },
    /// Write one comment on the patch, as written, under the factory's identity.
    Comment {
        id: String,
        #[arg(long, required = true)]
        body_file: String,
    },
    /// Record the factory's review of the patch at its head, as the review's record.
    Review {
        id: String,
        /// The head reviewed; refused `head-moved` where it is no longer the patch's.
        #[arg(long, required = true)]
        head: String,
        /// `accept` or `reject`.
        #[arg(long, required = true)]
        verdict: String,
        /// The fingerprint of what was reviewed: 64 hex digits alone.
        #[arg(long, required = true)]
        fingerprint: String,
        #[arg(long, required = true)]
        body_file: String,
    },
    /// The reviews written on the patch, with whether each counts.
    Reviews {
        id: String,
    },
    /// Merge the proposal, where the city's weforge.toml sets
    /// `[autonomy] merge = "factory"`; refused `operator-merge` without it.
    Merge {
        id: String,
        /// The head that was tested; refused `head-moved` where the proposal
        /// has another.
        #[arg(long)]
        head: Option<String>,
        /// The city whose line is read, when GC_CITY does not name it.
        #[arg(long)]
        city: Option<PathBuf>,
    },
    Delete {
        id: String,
    },
    PushRef {
        r#ref: String,
        /// Replace the ref only while the forge's storage holds this commit.
        #[arg(long)]
        lease: Option<String>,
    },
    /// Delete one ref of the node's namespace, only while the forge holds the leased commit.
    DeleteRef {
        r#ref: String,
        #[arg(long, required = true)]
        lease: String,
    },
    /// List the node's branches but the default branch and the patches' heads.
    Branches,
}

/// The answer's layout: one line, `", "` and `": "` separators, and every
/// character outside ASCII escaped as `\uXXXX`. Every caller parses the line
/// as JSON, so nothing reads the layout, though the bridge copies the line into
/// its own output; it is kept so that no answer changes.
struct OneLine;

impl Formatter for OneLine {
    fn begin_array_value<W: ?Sized + Write>(
        &mut self,
        w: &mut W,
        first: bool,
    ) -> std::io::Result<()> {
        if first { Ok(()) } else { w.write_all(b", ") }
    }
    fn begin_object_key<W: ?Sized + Write>(
        &mut self,
        w: &mut W,
        first: bool,
    ) -> std::io::Result<()> {
        if first { Ok(()) } else { w.write_all(b", ") }
    }
    fn begin_object_value<W: ?Sized + Write>(&mut self, w: &mut W) -> std::io::Result<()> {
        w.write_all(b": ")
    }
    fn write_string_fragment<W: ?Sized + Write>(
        &mut self,
        w: &mut W,
        fragment: &str,
    ) -> std::io::Result<()> {
        for c in fragment.chars() {
            if c.is_ascii() && c != '\u{7f}' {
                w.write_all(&[c as u8])?;
            } else {
                let mut units = [0u16; 2];
                for unit in c.encode_utf16(&mut units) {
                    write!(w, "\\u{unit:04x}")?;
                }
            }
        }
        Ok(())
    }
}

fn dumps(value: &Value) -> String {
    let mut out = Vec::new();
    serde::Serialize::serialize(value, &mut Serializer::with_formatter(&mut out, OneLine))
        .expect("a JSON value serializes");
    String::from_utf8(out).expect("ASCII")
}

fn execute(cli: &Cli) -> Result<Value, ForgeError> {
    let wait = match &cli.verb {
        Verb::State {
            wait: Some(text), ..
        } => Some(forge::duration(text)?),
        _ => None,
    };
    if let Verb::Merge {
        head: Some(head), ..
    } = &cli.verb
        && !forge::is_full_sha(head)
    {
        return Err(ForgeError::Failed(
            "a full head commit SHA is required".into(),
        ));
    }
    let adapter = forge::open(Path::new(&cli.repo), cli.forge.as_deref())?;
    match &cli.verb {
        Verb::Propose {
            head,
            base,
            title,
            body_file,
            id,
            lease,
            branch,
        } => adapter.propose(&Proposal {
            head,
            base,
            title,
            body_file,
            id: id.as_deref(),
            lease: lease.as_deref(),
            branch: branch.as_deref(),
        }),
        Verb::PushRef { r#ref, lease } => adapter.push_ref(r#ref, lease.as_deref()),
        Verb::DeleteRef { r#ref, lease } => adapter.delete_ref(r#ref, lease),
        Verb::Branches => adapter.branches(),
        Verb::DefaultBranch { owner } => adapter.default_branch(*owner),
        Verb::State { id, fetch, .. } => forge::state_waiting(adapter.as_ref(), id, wait, *fetch),
        Verb::Comments { id } => adapter.comments(id),
        Verb::Comment { id, body_file } => adapter.comment(id, body_file),
        Verb::Review {
            id,
            head,
            verdict,
            fingerprint,
            body_file,
        } => adapter.review(
            id,
            &Review {
                head,
                verdict,
                fingerprint,
                body_file,
            },
        ),
        Verb::Reviews { id } => adapter.reviews(id),
        Verb::Merge { id, head, .. } => adapter.merge(id, head.as_deref()),
        Verb::Delete { id } => adapter.delete(id),
    }
}

/// Why the factory may not merge in this city, or `None` where its owner set
/// the line. It is read here, in the contract's layer, before any adapter.
fn merge_held(city: Option<&Path>) -> Option<String> {
    let city = city.map(Path::to_path_buf).or_else(|| {
        std::env::var_os("GC_CITY")
            .filter(|city| !city.is_empty())
            .map(PathBuf::from)
    });
    let why = match city {
        None => "there is no city: give --city or set GC_CITY".to_string(),
        Some(city) => match settings::load(&city) {
            Ok(settings) if settings.autonomy.merge => return None,
            Ok(_) => "the city's weforge.toml sets no merge = \"factory\"".to_string(),
            Err(error) => format!("the city's settings file is invalid: {error}"),
        },
    };
    Some(format!(
        "the proposal waits to be merged by the operator: {why}"
    ))
}

/// The line to print for `result`, and the status to exit with.
fn answer(result: Result<Value, ForgeError>) -> (Value, u8) {
    match result {
        Ok(result) => (result, 0),
        Err(ForgeError::Refused(reason)) => (json!({"refused": reason}), 3),
        Err(ForgeError::RefusedWith { reason, message }) => {
            (json!({"refused": reason, "message": message}), 3)
        }
        Err(ForgeError::Exists { reason, id }) => (json!({"refused": reason, "id": id}), 3),
        Err(ForgeError::StaleLease(held)) => (json!({"refused": "stale-lease", "held": held}), 3),
        Err(ForgeError::ProposalMoved(head)) => {
            (json!({"refused": "proposal-moved", "head": head}), 3)
        }
        Err(ForgeError::Failed(message)) => (json!({"error": message}), 1),
    }
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) if !error.use_stderr() => {
            let _ = error.print();
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            println!("{}", dumps(&json!({"error": error.to_string().trim()})));
            return ExitCode::from(1);
        }
    };
    if let Verb::Merge { city, .. } = &cli.verb
        && let Some(detail) = merge_held(city.as_deref())
    {
        println!(
            "{}",
            dumps(&json!({"refused": "operator-merge", "detail": detail}))
        );
        return ExitCode::from(3);
    }
    let (line, status) = answer(execute(&cli));
    println!("{}", dumps(&line));
    ExitCode::from(status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_with_a_message_prints_both_and_exits_3() {
        let (line, status) = answer(Err(ForgeError::RefusedWith {
            reason: "blocked".into(),
            message: "Repository rule violations found".into(),
        }));
        assert_eq!(
            dumps(&line),
            r#"{"refused": "blocked", "message": "Repository rule violations found"}"#
        );
        assert_eq!(status, 3);
    }
}
