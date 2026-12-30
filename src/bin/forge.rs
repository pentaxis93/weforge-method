//! The WeForge pack's forge contract: parse, open the project's forge, print.
//!
//! Prints one JSON line and exits 0 (a result), 1 (`{"error"}`) or 3
//! (`{"refused"}`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{ArgGroup, Parser, Subcommand};
use serde_json::{Value, json};
use weforge_method::forge::{self, ForgeError, NewRepository, Proposal, Review};
use weforge_method::settings;
use weforge_method::store_ids::Scopes;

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
    /// Create a repository in the owner's account. No checkout holds it yet, so
    /// name its forge with `--forge github`.
    #[command(group(ArgGroup::new("visibility").required(true).args(["private", "public"])))]
    CreateRepository {
        name: String,
        #[arg(long)]
        private: bool,
        #[arg(long)]
        public: bool,
        #[arg(long)]
        description_file: Option<String>,
    },
    DefaultBranch,
    Issues {
        #[arg(long)]
        all: bool,
        #[arg(long = "in")]
        repository: Option<String>,
    },
    Issue {
        id: String,
        #[arg(long = "in")]
        repository: Option<String>,
    },
    /// Open an issue, refused `exists` where the factory has an open one of
    /// that title.
    OpenIssue {
        #[arg(long, required = true)]
        title: String,
        #[arg(long, required = true)]
        body_file: String,
        #[arg(long = "in")]
        repository: Option<String>,
    },
    /// Mark an open issue as held by the change `--slug` names.
    TakeUpIssue {
        id: String,
        #[arg(long, required = true)]
        slug: String,
        #[arg(long = "in")]
        repository: Option<String>,
    },
    /// Close an issue: `--solved` with `--slug` and `--proposal`, or
    /// `--answered` with `--body-file`.
    CloseIssue {
        id: String,
        #[arg(long)]
        solved: bool,
        #[arg(long)]
        slug: Option<String>,
        /// The merged proposal of the checkout's repository that solved it.
        #[arg(long)]
        proposal: Option<String>,
        #[arg(long)]
        answered: bool,
        #[arg(long)]
        body_file: Option<String>,
        #[arg(long = "in")]
        repository: Option<String>,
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
        #[arg(long)]
        resolves: Vec<String>,
        /// The city whose store IDs are refused, when GC_CITY does not name it.
        #[arg(long)]
        city: Option<PathBuf>,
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
        /// Also bring the newest revision, whoever published it, into the
        /// repository as `refs/weforge/proposals/<id>/newest`, answered in
        /// `newest` with its publisher.
        #[arg(long)]
        newest: bool,
    },
    /// Announce the repository's refs again, and say whether its home holds
    /// them.
    Announce,
    /// Push the repository's `main` to its home, the remote `main` tracks, only
    /// where every address of it is a private Radicle repository.
    PushHome {
        /// Replace the home's `main`, as after its whole history was rewritten.
        #[arg(long)]
        replace: bool,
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
        /// The city whose store IDs are refused, when GC_CITY does not name it.
        #[arg(long)]
        city: Option<PathBuf>,
    },
    /// The reviews written on the patch, with whether each counts.
    Reviews {
        id: String,
    },
    /// Record that a program made the proposal's change, which moves a pin, and
    /// that no session read it, so that it merges. Not for work a session wrote.
    Unread {
        id: String,
        /// The head the program proposed; refused `head-moved` where the
        /// proposal has another.
        #[arg(long, required = true)]
        head: String,
        /// The commit the pin moves to.
        #[arg(long, required = true)]
        to: String,
    },
    /// Merge the proposal, where the city's weforge.toml sets
    /// `[autonomy] merge = "factory"`; refused `operator-merge` without it. On
    /// Radicle, refused `unreviewed` where no review that counts accepts its
    /// work.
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
    // Answered before a checkout is opened: there is none to open.
    if let Verb::CreateRepository {
        name,
        private,
        description_file,
        ..
    } = &cli.verb
    {
        return forge::owner(cli.forge.as_deref())?.create_repository(&NewRepository {
            name,
            private: *private,
            description_file: description_file.as_deref(),
        });
    }
    // What would be public is judged before the forge is opened.
    let body = match &cli.verb {
        Verb::Propose {
            title,
            body_file,
            city,
            ..
        } => published(city.as_deref(), Some(title), body_file)?,
        Verb::Review {
            body_file, city, ..
        } => published(city.as_deref(), None, body_file)?,
        _ => String::new(),
    };
    let adapter = forge::open(Path::new(&cli.repo), cli.forge.as_deref())?;
    match &cli.verb {
        Verb::CreateRepository { .. } => unreachable!("answered above"),
        Verb::Issue { id, repository } => {
            let issue = adapter.issue(repository.as_deref(), id)?;
            let taken = forge::issues::taken_up(&issue);
            let mut answer = serde_json::to_value(issue)
                .map_err(|error| ForgeError::Failed(error.to_string()))?;
            answer
                .as_object_mut()
                .expect("issue object")
                .remove("factory");
            answer["taken_up"] = json!(taken);
            Ok(answer)
        }
        Verb::Issues { all, repository } => {
            let issues = adapter.issues(repository.as_deref(), *all)?;
            Ok(
                json!({"issues": issues.iter().map(|issue| json!({"id":issue.id, "reference":issue.reference, "title":issue.title, "status":issue.status, "labels":issue.labels})).collect::<Vec<_>>()}),
            )
        }
        Verb::OpenIssue {
            title,
            body_file,
            repository,
        } => forge::issues::open(adapter.as_ref(), repository.as_deref(), title, body_file),
        Verb::TakeUpIssue {
            id,
            slug,
            repository,
        } => forge::issues::take_up(adapter.as_ref(), repository.as_deref(), id, slug),
        Verb::CloseIssue {
            id,
            solved,
            slug,
            proposal,
            answered,
            body_file,
            repository,
        } => {
            let repository = repository.as_deref();
            match (solved, slug, proposal, answered, body_file) {
                (true, Some(slug), Some(proposal), false, None) => {
                    forge::issues::close_solved(adapter.as_ref(), repository, id, slug, proposal)
                }
                (false, None, None, true, Some(body_file)) => {
                    forge::issues::close_answered(adapter.as_ref(), repository, id, body_file)
                }
                _ => Err(ForgeError::Failed(
                    "close-issue takes --solved --slug <slug> --proposal <proposal>, \
                     or --answered --body-file <file>"
                        .into(),
                )),
            }
        }
        Verb::Propose {
            head,
            base,
            title,
            id,
            lease,
            branch,
            resolves,
            ..
        } => adapter.propose(&Proposal {
            head,
            base,
            title,
            body: &body,
            id: id.as_deref(),
            lease: lease.as_deref(),
            branch: branch.as_deref(),
            resolves,
        }),
        Verb::PushRef { r#ref, lease } => adapter.push_ref(r#ref, lease.as_deref()),
        Verb::DeleteRef { r#ref, lease } => adapter.delete_ref(r#ref, lease),
        Verb::Branches => adapter.branches(),
        Verb::DefaultBranch => adapter.default_branch(),
        Verb::State {
            id, fetch, newest, ..
        } => forge::state_waiting(adapter.as_ref(), id, wait, *fetch, *newest),
        Verb::Announce => adapter.announce_refs(),
        Verb::PushHome { replace } => adapter.push_home(*replace),
        Verb::Review {
            id,
            head,
            verdict,
            fingerprint,
            ..
        } => adapter.review(
            id,
            &Review {
                head,
                verdict,
                fingerprint,
                body: &body,
            },
        ),
        Verb::Reviews { id } => adapter.reviews(id),
        Verb::Unread { id, head, to } => adapter.unread(id, head, to),
        Verb::Merge { id, head, .. } => adapter.merge(id, head.as_deref()),
        Verb::Delete { id } => adapter.delete(id),
    }
}

/// The city `--city` or else `GC_CITY` names.
fn city_named(flag: Option<&Path>) -> Option<PathBuf> {
    flag.map(Path::to_path_buf).or_else(|| {
        std::env::var_os("GC_CITY")
            .filter(|city| !city.is_empty())
            .map(PathBuf::from)
    })
}

/// The body in `body_file`, where neither it nor `title` names an ID of any of
/// the city's stores. What cannot be read or judged is not sent.
fn published(
    city: Option<&Path>,
    title: Option<&str>,
    body_file: &str,
) -> Result<String, ForgeError> {
    let body = std::fs::read_to_string(body_file)
        .map_err(|error| ForgeError::Failed(format!("{body_file}: {error}")))?;
    let city = city_named(city)
        .ok_or_else(|| ForgeError::Failed("there is no city: give --city or set GC_CITY".into()))?;
    let env: HashMap<_, _> = std::env::vars_os().collect();
    let scopes = Scopes::of(&city, &env)
        .map_err(|error| ForgeError::Failed(format!("the city's scopes: {error}")))?;
    let named: Vec<String> = [("title", title.unwrap_or_default()), ("body", &body)]
        .into_iter()
        .flat_map(|(part, text)| {
            scopes
                .named_in(text)
                .into_iter()
                .map(move |(line, id)| format!("{id} in the {part}, line {line}"))
        })
        .collect();
    if named.is_empty() {
        return Ok(body);
    }
    Err(ForgeError::RefusedWith {
        reason: "store-id".into(),
        message: format!(
            "a proposal's text names no store ID: {}. Name each by what it is, or by its feature's slug, and send again",
            named.join("; ")
        ),
    })
}

/// Why the factory may not merge in this city, or `None` where its owner set
/// the line. It is read here, in the contract's layer, before any adapter.
fn merge_held(city: Option<&Path>) -> Option<String> {
    let why = match city_named(city) {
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
            println!("{}", json!({"error": error.to_string().trim()}));
            return ExitCode::from(1);
        }
    };
    if let Verb::Merge { city, .. } = &cli.verb
        && let Some(detail) = merge_held(city.as_deref())
    {
        println!("{}", json!({"refused": "operator-merge", "detail": detail}));
        return ExitCode::from(3);
    }
    let (line, status) = answer(execute(&cli));
    println!("{line}");
    ExitCode::from(status)
}
