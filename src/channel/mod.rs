//! The Mayor's escalation channel: a proposal, its rendering, its record in
//! the city's store and its delivery to the operator, and in later modules
//! its two faces.

pub mod carrier;
pub mod liaison;
pub mod mcp;
pub mod message;
pub mod store;

use std::collections::HashMap;
use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;

use crate::clock::Utc;
use carrier::{Carrier, Healthchecks, PingFileError, read_ping_file};
use message::{Proposal, Rendering, render};
use store::{Bead, Store, StoreError};

/// The variable that names the file holding the escalation check's ping URL.
pub const PING_VARIABLE: &str = "WEFORGE_CHANNEL_ESCALATION_PING";

/// What a store or carrier call says when its caller's time was spent before
/// it could start.
pub const RAN_OUT: &str = "the run's time ran out";

pub const PROPOSAL: &str = "weforge.escalation.proposal";
pub const SENT_AT: &str = "weforge.escalation.sent_at";
pub const WAITS: &str = "weforge.escalation.waits";
pub const DEADLINE: &str = "weforge.escalation.deadline";
pub const REMIND_AT: &str = "weforge.escalation.remind_at";
/// When the proposal reached the operator: whoever delivers sets it, and
/// reads it first.
pub const PINGED_AT: &str = "weforge.escalation.pinged_at";
/// Who delivered the proposal: `escalate` here. A bead with `pinged_at` and
/// no `delivered_by` was delivered by `escalate` or the watchdog before the
/// liaison.
pub const DELIVERED_BY: &str = "weforge.escalation.delivered_by";
/// When `escalate` mailed the proposal to the running liaison.
pub const LIAISON_MAILED_AT: &str = "weforge.escalation.liaison_mailed_at";
/// The newest comment or close of the operator's that the watchdog has
/// reported to the Mayor.
pub const REPORTED_THROUGH: &str = "weforge.escalation.reported_through";
/// When the Mayor last acknowledged the operator's comments on the bead.
pub const ACKNOWLEDGED_AT: &str = "weforge.escalation.acknowledged_at";
/// When the watchdog last reminded the operator of the proposal.
pub const REMINDED_AT: &str = "weforge.escalation.reminded_at";
/// When the watchdog mailed the Mayor that the proposal passed.
pub const PASSED_MAILED_AT: &str = "weforge.escalation.passed_mailed_at";
/// The Mayor sets this to `mayor` before it closes a bead.
pub const CLOSED_BY: &str = "weforge.escalation.closed_by";

/// The priority of an escalation whose change has no epic.
const DEFAULT_PRIORITY: u32 = 1;

/// What a send needs from outside the proposal.
#[derive(Debug, Clone)]
pub struct Context {
    /// The city: where `bd` runs, and the path the rendering names.
    pub city: PathBuf,
    /// The file that holds the escalation check's ping URL.
    pub ping_file: PathBuf,
    /// The environment of the children: the caller's own, `BEADS_ACTOR` among
    /// it.
    pub env: HashMap<OsString, OsString>,
    pub now: Utc,
}

/// Whether the operator's channel took the proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Delivered,
    /// The proposal is recorded and the ping failed; the watchdog delivers it.
    Queued,
    /// A liaison runs and was mailed the proposal; the channel delivered
    /// nothing, and the liaison settles it or pushes the button.
    Liaison,
}

impl fmt::Display for Delivery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Delivery::Delivered => "delivered",
            Delivery::Queued => "queued",
            Delivery::Liaison => "liaison",
        })
    }
}

/// What a send reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    /// The escalation bead's ID, for the Mayor's own store operations.
    pub bead: String,
    /// When silence becomes consent; none for a proposal that waits.
    pub deadline: Option<Utc>,
    pub delivery: Delivery,
}

/// Why a send failed before the proposal was recorded and delivered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendError {
    /// The ping file is missing, unreadable or empty; nothing was created.
    PingFile(PingFileError),
    /// The city's store could not be read or written.
    Store(StoreError),
}

impl fmt::Display for SendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SendError::PingFile(error) => error.fmt(f),
            SendError::Store(error) => write!(f, "the city's store: {error}"),
        }
    }
}

impl std::error::Error for SendError {}

impl From<PingFileError> for SendError {
    fn from(error: PingFileError) -> SendError {
        SendError::PingFile(error)
    }
}

impl From<StoreError> for SendError {
    fn from(error: StoreError) -> SendError {
        SendError::Store(error)
    }
}

/// Send the proposal through Healthchecks, a second between its two pings.
pub fn send(proposal: &Proposal, context: &Context) -> Result<Receipt, SendError> {
    let carrier = Healthchecks {
        ping_file: context.ping_file.clone(),
        env: context.env.clone(),
        pause: carrier::PAUSE,
        deadline: None,
    };
    send_with(proposal, context, &carrier)
}

/// Send the proposal through `carrier`, in four steps, reporting the first
/// that fails:
///
/// 1. The ping file is read; a fault here creates nothing.
/// 2. The bead: the open escalation of this proposal is reused, else one is
///    created, and the metadata not yet set is set.
/// 3. The liaison, unless the bead says it was pinged or already mailed: when
///    a liaison runs, the proposal is mailed to it, the mail is recorded
///    (`liaison_mailed_at`) and the receipt is `liaison`, with nothing sent to
///    the carrier. When none runs, or the mail fails, the next step follows.
/// 4. The carrier, unless the bead, read again just before, says it was
///    pinged meanwhile; on success the record (`pinged_at`, `delivered_by`) is
///    set. A ping that fails leaves the bead
///    and the receipt `queued`.
pub fn send_with(
    proposal: &Proposal,
    context: &Context,
    carrier: &dyn Carrier,
) -> Result<Receipt, SendError> {
    read_ping_file(&context.ping_file)?;

    let store = Store::new(&context.city, &context.env);
    let title = proposal.title();
    let json = serde_json::to_string(proposal).expect("a proposal is JSON");

    let open = store.open_escalations()?;
    let existing = open
        .iter()
        .find(|bead| is_this_proposal(bead, proposal, &title, &json))
        .cloned();
    let created = existing.is_none();
    let (id, held) = match existing {
        Some(bead) => (bead.id.clone(), bead),
        None => {
            let rendering = render(
                proposal,
                &Rendering {
                    deadline: proposal.window.secs().map(|secs| context.now.plus(secs)),
                    open: open.len() + 1,
                    city: &context.city,
                },
            );
            let priority = store
                .epic_priority(&proposal.slug)?
                .unwrap_or(DEFAULT_PRIORITY);
            let id = store.create(&title, &proposal.slug, priority, &rendering)?;
            (id.clone(), blank(id))
        }
    };

    // What is not yet set on the bead, so that a bead left half made by an
    // interrupted send is completed and not duplicated.
    let sent = held.meta_time(SENT_AT).unwrap_or(context.now);
    let window = proposal.window.secs();
    let deadline = window.map(|secs| held.meta_time(DEADLINE).unwrap_or(sent.plus(secs)));
    let mut settings: Vec<(&str, String)> = Vec::new();
    let mut set = |key: &'static str, value: String| {
        if !held.metadata.contains_key(key) {
            settings.push((key, value));
        }
    };
    set(PROPOSAL, json.clone());
    set(SENT_AT, sent.to_string());
    set(WAITS, proposal.waits.to_string());
    if let (Some(secs), Some(deadline)) = (window, deadline) {
        set(DEADLINE, deadline.to_string());
        set(REMIND_AT, sent.plus(secs * 2 / 3).to_string());
    }
    if !settings.is_empty() {
        let pairs: Vec<(&str, &str)> = settings
            .iter()
            .map(|(key, value)| (*key, value.as_str()))
            .collect();
        store.set_metadata(&id, &pairs)?;
    }

    let receipt = |delivery| Receipt {
        bead: id.clone(),
        deadline,
        delivery,
    };
    if held.metadata.contains_key(PINGED_AT) {
        return Ok(receipt(Delivery::Delivered));
    }
    if held.metadata.contains_key(LIAISON_MAILED_AT) {
        return Ok(receipt(Delivery::Liaison));
    }
    let message = render(
        proposal,
        &Rendering {
            deadline,
            open: open.len() + usize::from(created),
            city: &context.city,
        },
    );
    if liaison::running(&context.city, &context.env, None) {
        let body = format!(
            "{message}\n\nTo find it: gc bd --city {} list --label escalation --label {}",
            context.city.display(),
            proposal.slug
        );
        let dedup = format!("weforge-channel:{}:{sent}:liaison", proposal.slug);
        if liaison::mail(&context.city, &context.env, &title, &body, &dedup).is_ok() {
            store.set_metadata(&id, &[(LIAISON_MAILED_AT, &context.now.to_string())])?;
            return Ok(receipt(Delivery::Liaison));
        }
    }
    // The liaison calls above can take a minute and a half, in which the
    // watchdog or the button may have delivered: read the bead again, and send
    // only when it still holds no `pinged_at`.
    let delivered = store
        .open_escalations()?
        .iter()
        .any(|bead| bead.id == id && bead.metadata.contains_key(PINGED_AT));
    if delivered {
        return Ok(receipt(Delivery::Delivered));
    }
    match carrier.send(&message) {
        Ok(()) => {
            store.set_metadata(
                &id,
                &[
                    (PINGED_AT, &context.now.to_string()),
                    (DELIVERED_BY, "escalate"),
                ],
            )?;
            Ok(receipt(Delivery::Delivered))
        }
        Err(_) => Ok(receipt(Delivery::Queued)),
    }
}

/// A bead that was created in this call: it holds nothing yet.
fn blank(id: String) -> Bead {
    Bead {
        id,
        title: String::new(),
        status: "open".into(),
        labels: Vec::new(),
        metadata: serde_json::Map::new(),
        description: String::new(),
        closed_at: None,
        close_reason: None,
    }
}

/// Whether the open bead is this proposal's: the same slug and title, and its
/// recorded proposal, if it has one yet, the same.
fn is_this_proposal(bead: &Bead, proposal: &Proposal, title: &str, json: &str) -> bool {
    bead.title == title
        && bead.labels.contains(&proposal.slug)
        && bead
            .meta_text(PROPOSAL)
            .is_none_or(|recorded| recorded == json)
}
