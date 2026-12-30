//! The Mayor's escalation channel: a proposal, its rendering, its record in
//! the city's store and its delivery to the operator, its two faces, and the
//! reading of what was asked of the operator.

pub mod asked;
pub mod carrier;
pub(crate) mod clock;
pub mod liaison;
pub mod mcp;
pub mod message;
pub mod store;

use std::collections::HashMap;
use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;

use crate::clock::Utc;
use carrier::{Carrier, CarrierError, Healthchecks, PingFileError, read_ping_file};
use message::{Alert, Invalid, Need, Proposal, Rendering, Window, render, render_reminder};
use store::{Bead, Store, StoreError};

use crate::settings::{self, Span};

/// The variable that names the file holding the escalation check's ping URL.
pub const PING_VARIABLE: &str = "WEFORGE_CHANNEL_ESCALATION_PING";

/// What a store or carrier call says when its caller's time was spent before
/// it could start.
pub const RAN_OUT: &str = "the run's time ran out";

pub const PROPOSAL: &str = "weforge.escalation.proposal";
pub const SENT_AT: &str = "weforge.escalation.sent_at";
pub const WAITS: &str = "weforge.escalation.waits";
/// When silence becomes consent. Until the proposal reaches the operator it is
/// provisional: its delivery may run the window again ([`Handover`]).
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
/// The newest comment or close of the operator's that a clock has reported to
/// the Mayor.
pub const REPORTED_THROUGH: &str = "weforge.escalation.reported_through";
/// When the Mayor last acknowledged the operator's comments on the bead.
pub const ACKNOWLEDGED_AT: &str = "weforge.escalation.acknowledged_at";
/// When the clock last reminded the operator of the proposal.
pub const REMINDED_AT: &str = "weforge.escalation.reminded_at";
/// When the proposal's pass was recorded: by the watcher, which tells of it
/// next, or by the watchdog once it had mailed the Mayor.
pub const PASSED_MAILED_AT: &str = "weforge.escalation.passed_mailed_at";
/// The Mayor sets this to `mayor` before it closes a bead.
pub const CLOSED_BY: &str = "weforge.escalation.closed_by";

/// The priority of an escalation whose change has no epic.
const DEFAULT_PRIORITY: u32 = 1;

/// The least time a first delivery leaves before silence passes a proposal.
const FLOOR_SECS: u64 = 24 * 60 * 60;

/// What an answer says of the deadline where the city's settings file sets no
/// `proposal_deadline`.
const NO_LINE: &str =
    "none (this city sets no proposal_deadline; the proposal waits for the operator)";

/// What a send needs from outside the proposal.
#[derive(Debug, Clone)]
pub struct Context {
    /// The city: where `bd` runs, and the path the rendering names.
    pub city: PathBuf,
    /// The file that holds the escalation check's ping URL; none in a city
    /// that configures none, where nothing is pinged.
    pub ping_file: Option<PathBuf>,
    /// The environment of the children: the caller's own, `BEADS_ACTOR` among
    /// it.
    pub env: HashMap<OsString, OsString>,
    pub now: Utc,
}

/// Whether the operator's channel took the proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Delivered,
    /// The proposal is recorded and the ping failed; the clock delivers it.
    Queued,
    /// A liaison runs and was mailed the proposal; the channel delivered
    /// nothing, and the liaison settles it or pushes the button.
    Liaison,
    /// The proposal is recorded, and the city names no ping file.
    Recorded,
}

impl fmt::Display for Delivery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Delivery::Delivered => "delivered",
            Delivery::Queued => "queued",
            Delivery::Liaison => "liaison",
            Delivery::Recorded => "recorded",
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
    /// The city sets no `proposal_deadline`, so the proposal waits whatever
    /// was asked.
    pub no_line: bool,
}

impl Receipt {
    /// What an answer says of the deadline.
    pub fn deadline_text(&self) -> String {
        match self.deadline {
            Some(deadline) => deadline.to_string(),
            None if self.no_line => NO_LINE.to_string(),
            None => "none".to_string(),
        }
    }
}

/// Why a send failed before the proposal was recorded and delivered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendError {
    /// The ping file is missing, unreadable or empty; nothing was created.
    PingFile(PingFileError),
    /// The deadline asked for breaks the city's line; nothing was created.
    Invalid(Invalid),
    /// The city's store could not be read or written.
    Store(StoreError),
    /// These open escalations each record the proposal, with what the city no
    /// longer keeps between them; nothing was created or sent.
    Ambiguous(Vec<String>),
}

impl fmt::Display for SendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SendError::PingFile(error) => error.fmt(f),
            SendError::Invalid(invalid) => invalid.fmt(f),
            SendError::Store(error) => write!(f, "the city's store: {error}"),
            SendError::Ambiguous(beads) => write!(
                f,
                "which open proposal is meant cannot be told: {} record it with different deadlines, and this city now sets no proposal_deadline. Close all but the one meant, then ask again",
                beads.join(", ")
            ),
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
    send_with(proposal, context, &healthchecks(context))
}

/// Send the proposal through `carrier`, in four steps, reporting the first
/// that fails:
///
/// 1. The city's `proposal_deadline` holds the proposal ([`Proposal::under`]):
///    without the line it waits, and a deadline that breaks the line creates
///    nothing. The ping file, where there is one, is then read; a fault here
///    creates nothing.
/// 2. The bead: the open escalation of this proposal is reused, whether or not
///    the city's `proposal_deadline` was set when it was recorded, else one is
///    created, due at its lapse, and the metadata not yet set is set. Only a
///    proposal with no bead is held to [`Proposal::check_new`]. One recorded
///    with no line goes on waiting when the city sets one. Where the line was
///    taken out and open proposals differ only in the deadlines they recorded,
///    which is meant cannot be told, and the send fails naming them.
/// 3. The liaison, unless the bead says it was pinged or already mailed: when
///    a liaison runs, the proposal is mailed to it, the mail is recorded
///    (`liaison_mailed_at`) and the receipt is `liaison`, with nothing sent to
///    the carrier. When none runs, or the mail fails, the next step follows.
/// 4. The carrier, unless the bead, read again just before, says it was
///    pinged meanwhile or is no longer open; on success the record
///    (`pinged_at`, `delivered_by`) is set, and with it what the delivery does
///    to the clock ([`Handover`]). A ping that fails leaves the bead and the
///    receipt `queued`. With no ping file, or for a bead closed or lapsed
///    meanwhile, nothing is pinged, and the receipt is `recorded`.
///
/// Whoever is sent the proposal is sent the bead as it then stands: its
/// record, its dates, the open count, and an answer to the liaison where one
/// runs, else to the Mayor. The text stored on the bead is the first such
/// rendering, for a reader of the store.
pub fn send_with(
    proposal: &Proposal,
    context: &Context,
    carrier: &dyn Carrier,
) -> Result<Receipt, SendError> {
    let line = settings::load_or_report(&context.city)
        .autonomy
        .proposal_deadline;
    let asked = proposal;
    let proposal = asked.under(line.as_ref()).map_err(SendError::Invalid)?;
    if let Some(file) = &context.ping_file {
        read_ping_file(file)?;
    }

    let store = Store::new(&context.city, &context.env);
    let title = proposal.title();
    let json = serde_json::to_string(&proposal).expect("a proposal is JSON");

    let open = store.open_escalations()?;
    let existing = open_bead_of(&open, asked, line.is_some(), &title, &json)?.cloned();
    // A proposal recorded with no line waits for the operator's answer, and
    // the watchdog holds it to that when the city sets one.
    let proposal = &existing
        .as_ref()
        .and_then(recorded)
        .filter(Proposal::waits_for_word)
        .unwrap_or(proposal);
    let created = existing.is_none();
    if created {
        proposal
            .check_new(context.now)
            .map_err(SendError::Invalid)?;
    }
    let liaison_runs = || liaison::running(&context.city, &context.env, None);
    // Read once before the first rendering, and not at all for a proposal
    // that needs none.
    let mut runs = None;
    let (id, held) = match existing {
        Some(bead) => (bead.id.clone(), bead),
        None => {
            let running = liaison_runs();
            runs = Some(running);
            let rendering = render(
                proposal,
                &Rendering {
                    deadline: proposal.window.secs().map(|secs| context.now.plus(secs)),
                    open: open.len() + 1,
                    due: proposal.lapses_at,
                    liaison: running,
                },
            );
            let priority = store
                .epic_priority(&proposal.slug)?
                .unwrap_or(DEFAULT_PRIORITY);
            let id = store.create(
                &title,
                &proposal.slug,
                priority,
                &rendering,
                proposal.lapses_at,
            )?;
            // A due date is gone by as the store holds it, so the new row is
            // read back.
            let row = match proposal.lapses_at {
                Some(_) => open_row(&store, &id)?,
                None => blank(id.clone()),
            };
            (id, row)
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

    let receipt = |delivery, deadline| Receipt {
        bead: id.clone(),
        deadline,
        delivery,
        no_line: line.is_none(),
    };
    // A bead delivered as one that waits keeps a deadline that does not run.
    let stated = deadline.filter(|_| held.meta_bool(WAITS) != Some(true));
    if held.metadata.contains_key(PINGED_AT) {
        return Ok(receipt(Delivery::Delivered, stated));
    }
    if held.metadata.contains_key(LIAISON_MAILED_AT) {
        return Ok(receipt(Delivery::Liaison, stated));
    }
    // A due date that is not a time authorizes no delivery.
    if let Err(written) = held.lapse(proposal.lapses_at) {
        return Err(StoreError::Unreadable(format!(
            "the due date of {id} is not a time: {written:?}"
        ))
        .into());
    }
    // The bead as it stands, and how many are open: what is sent is rendered
    // from these.
    let current = || -> Result<(Option<Bead>, usize), StoreError> {
        let open = store.open_escalations()?;
        let count = open.len();
        Ok((open.into_iter().find(|bead| bead.id == id), count))
    };
    let mut runs = runs.unwrap_or_else(liaison_runs);
    if runs {
        let (row, count) = current()?;
        let message = row
            .filter(|row| {
                !row.metadata.contains_key(PINGED_AT)
                    && handover(row, line.as_ref(), context.now, false) != Handover::Lapsed
            })
            .and_then(|row| text_to_send(&row, line.as_ref(), count, true));
        if let Some(message) = message {
            let body = format!(
                "{message}\n\nTo find it: gc bd --city {} list --label escalation --label {}",
                context.city.display(),
                proposal.slug
            );
            let dedup = format!("weforge-channel:{}:{sent}:liaison", proposal.slug);
            if liaison::mail(&context.city, &context.env, &title, &body, &dedup).is_ok() {
                store.set_metadata(&id, &[(LIAISON_MAILED_AT, &context.now.to_string())])?;
                return Ok(receipt(Delivery::Liaison, stated));
            }
            runs = liaison_runs();
        }
    }
    // The liaison calls above can take a minute and a half, in which the clock
    // or the button may have delivered, or the item been answered: take the
    // sender's turn, read the bead again, and send only what is still open,
    // unanswered and undelivered. Where the turn cannot be had, the clock
    // delivers.
    let Ok(Some(_turn)) = clock::turn(&context.city, clock::TURN_WAIT) else {
        return Ok(receipt(Delivery::Queued, stated));
    };
    let (row, count) = current()?;
    let Some(row) = row else {
        return Ok(receipt(Delivery::Recorded, stated));
    };
    if row.metadata.contains_key(PINGED_AT) {
        // The other delivery may have moved the clock.
        let stated = window.and(running_deadline(&row));
        return Ok(receipt(Delivery::Delivered, stated));
    }
    let handover = handover(&row, line.as_ref(), context.now, false);
    if context.ping_file.is_none()
        || handover == Handover::Lapsed
        || clock::answered(&row, &store.comments(&id)?, None)
    {
        return Ok(receipt(Delivery::Recorded, stated));
    }
    let message = handover
        .applied(&row)
        .and_then(|row| Some((text_to_send(&row, line.as_ref(), count, runs)?, row)));
    let Some((message, row)) = message else {
        return Ok(receipt(Delivery::Queued, stated));
    };
    match carrier.send(&message) {
        Ok(()) => {
            record_delivery(&store, &id, context.now, "escalate", &handover)?;
            let stated = window.and(running_deadline(&row));
            Ok(receipt(Delivery::Delivered, stated))
        }
        Err(_) => Ok(receipt(Delivery::Queued, stated)),
    }
}

/// What a first delivery does to a proposal's clock. The clock runs only from
/// a delivery, so what the bead holds until then is provisional.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Handover {
    /// It has lapsed: nothing of it is delivered for the first time, and the
    /// dated wake takes it.
    Lapsed,
    /// The bead's clock, or its wait, stands.
    Stands,
    /// Less than the floor was left: the window runs again from the delivery.
    Renewed { deadline: Utc, remind_at: Utc },
    /// No clock can run: it is delivered as one that waits for a word.
    Waits,
}

impl Handover {
    /// What the delivery writes of the clock, with its receipt.
    fn stamps(&self) -> Vec<(&'static str, String)> {
        match self {
            Handover::Lapsed | Handover::Stands => Vec::new(),
            Handover::Renewed {
                deadline,
                remind_at,
            } => vec![
                (DEADLINE, deadline.to_string()),
                (REMIND_AT, remind_at.to_string()),
            ],
            Handover::Waits => vec![(WAITS, true.to_string())],
        }
    }

    /// The bead as the delivery will leave its clock, to be rendered; none
    /// where it has lapsed.
    pub(crate) fn applied(&self, bead: &Bead) -> Option<Bead> {
        if *self == Handover::Lapsed {
            return None;
        }
        let mut bead = bead.clone();
        for (key, value) in self.stamps() {
            bead.metadata.insert(key.into(), value.into());
        }
        Some(bead)
    }
}

/// What a delivery of `bead` at `now` does to its clock, for one that holds no
/// `pinged_at`. `told` says that the operator has already been told of it, in
/// conversation, with the deadline the bead holds.
///
/// Less than 24 hours before the deadline runs the window again from `now`,
/// except for the minutes of the drill, which the operator chose. Where the
/// deadline then falls after the lapse, or one that was told has gone by, the
/// proposal waits for a word.
pub(crate) fn handover(bead: &Bead, line: Option<&Span>, now: Utc, told: bool) -> Handover {
    // What cannot be read is left as it is: nothing renders it.
    let Some(proposal) = recorded(bead) else {
        return Handover::Stands;
    };
    let Ok(lapse) = bead.lapse(proposal.lapses_at) else {
        return Handover::Stands;
    };
    let lapsed = lapse.is_some_and(|at| at <= now);
    let clocked = line.is_some() && !bead.meta_bool(WAITS).unwrap_or(proposal.waits);
    let clock = bead.meta_time(DEADLINE).zip(proposal.window.secs());
    let Some((deadline, secs)) = clock.filter(|_| clocked) else {
        return if lapsed && !told {
            Handover::Lapsed
        } else {
            Handover::Stands
        };
    };
    if told && (lapsed || deadline <= now) {
        return Handover::Waits;
    }
    if lapsed {
        return Handover::Lapsed;
    }
    let drill = matches!(proposal.window, Window::Minutes(_) if secs < FLOOR_SECS);
    let renewed = !drill && deadline < now.plus(FLOOR_SECS);
    let in_force = if renewed { now.plus(secs) } else { deadline };
    if lapse.is_some_and(|at| in_force > at) {
        Handover::Waits
    } else if renewed {
        Handover::Renewed {
            deadline: in_force,
            remind_at: now.plus(secs * 2 / 3),
        }
    } else {
        Handover::Stands
    }
}

/// Record a delivery at `now` by `by`, and in the same write what it does to
/// the clock.
pub(crate) fn record_delivery(
    store: &Store,
    id: &str,
    now: Utc,
    by: &str,
    handover: &Handover,
) -> Result<(), StoreError> {
    let now = now.to_string();
    let stamps = handover.stamps();
    let mut pairs: Vec<(&str, &str)> = stamps
        .iter()
        .map(|(key, value)| (*key, value.as_str()))
        .collect();
    pairs.push((PINGED_AT, &now));
    pairs.push((DELIVERED_BY, by));
    store.set_metadata(id, &pairs)
}

/// The deadline that runs on the bead: none where it waits.
fn running_deadline(bead: &Bead) -> Option<Utc> {
    bead.meta_time(DEADLINE)
        .filter(|_| bead.meta_bool(WAITS) != Some(true))
}

/// What the liaison's button did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlertOutcome {
    /// The alert went through the carrier; on a proposal's bead, `liaison`
    /// is recorded as its deliverer.
    Delivered,
    /// The liaison's line went without the proposal, whose record cannot be
    /// read or has no deadline, or which has lapsed; nothing was recorded.
    LineAlone,
    /// The proposal was put to the operator in conversation; recorded, and
    /// nothing was sent.
    InConversation,
    /// As `InConversation`, with less than 24 hours left of the deadline that
    /// was told: the window runs again, to this deadline.
    ConversationRenewed { deadline: Utc },
    /// As `InConversation`, too late for the deadline that was told: the
    /// proposal now waits for a word.
    ConversationWaits,
    /// The proposal had been delivered already; nothing was sent.
    Already { at: String, by: String },
    /// The operator has answered the proposal on its bead; nothing was sent.
    Answered,
}

impl fmt::Display for AlertOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AlertOutcome::Delivered => f.write_str("delivered"),
            AlertOutcome::LineAlone => f.write_str(
                "sent your line alone, not the proposal: its record or due date cannot be read, it has no deadline, or it has lapsed",
            ),
            AlertOutcome::InConversation => {
                f.write_str("recorded as on its way to the operator without a ring")
            }
            AlertOutcome::ConversationRenewed { deadline } => write!(
                f,
                "recorded as on its way to the operator without a ring. Less than 24 hours were left, so the deadline is now {deadline}: pass that on with the proposal"
            ),
            AlertOutcome::ConversationWaits => f.write_str(
                "recorded as on its way to the operator without a ring, too late for its deadline: it now waits for their answer and silence does not pass it. Pass that on with the proposal",
            ),
            AlertOutcome::Already { at, by } => write!(f, "already delivered at {at} by {by}"),
            AlertOutcome::Answered => f.write_str(
                "sent nothing: the operator has answered this proposal on its bead",
            ),
        }
    }
}

/// Why the button did not do what it was asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlertError {
    /// The ping file is missing, unreadable or empty; nothing was sent.
    PingFile(PingFileError),
    /// The city names no ping file; nothing was sent.
    NoPingFile,
    /// The city's store could not be read or written.
    Store(StoreError),
    /// The ID is not that of an open escalation bead.
    NotAnEscalation(String),
    /// The carrier did not take the alert; nothing was recorded.
    Carrier(CarrierError),
    /// The alert was sent and its record could not be written.
    Unrecorded(StoreError),
    /// Another sender held the turn too long; nothing was sent.
    Busy,
}

impl fmt::Display for AlertError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AlertError::PingFile(error) => error.fmt(f),
            AlertError::NoPingFile => write!(
                f,
                "{PING_VARIABLE} is not set and weforge.toml sets no [channel] escalation_ping: there is no ping file to send through"
            ),
            AlertError::Store(error) => write!(f, "the city's store: {error}"),
            AlertError::NotAnEscalation(id) => {
                write!(f, "{id} is not an open escalation bead")
            }
            AlertError::Carrier(error) => error.fmt(f),
            AlertError::Busy => {
                f.write_str("another sender is delivering proposals: nothing was sent; try again")
            }
            AlertError::Unrecorded(error) => write!(
                f,
                "the alert was delivered but its record was not written (the city's store: {error})"
            ),
        }
    }
}

impl std::error::Error for AlertError {}

impl From<PingFileError> for AlertError {
    fn from(error: PingFileError) -> AlertError {
        AlertError::PingFile(error)
    }
}

impl From<StoreError> for AlertError {
    fn from(error: StoreError) -> AlertError {
        AlertError::Store(error)
    }
}

/// Healthchecks through the context's ping file. A context with none sends
/// nothing, so its carrier is never used.
fn healthchecks(context: &Context) -> Healthchecks {
    Healthchecks {
        ping_file: context.ping_file.clone().unwrap_or_default(),
        env: context.env.clone(),
        pause: carrier::PAUSE,
        deadline: None,
    }
}

/// The liaison's button, through Healthchecks.
pub fn alert(alert: &Alert, context: &Context) -> Result<AlertOutcome, AlertError> {
    alert_with(alert, context, &healthchecks(context))
}

/// Push the button through `carrier`.
///
/// Without a bead, the liaison's line is sent and nothing is recorded. With
/// one, under the sender's turn, the open escalation of that ID is read: an ID
/// that is not one is refused; a proposal already delivered is not delivered
/// again and the answer says when and by whom; one put to the operator in
/// conversation is recorded as delivered and nothing is sent; one the operator
/// has answered on its bead is not sent; any other is sent with the line above
/// it, and then recorded (`pinged_at`, `delivered_by = liaison`) at once. Either record carries what
/// the delivery does to the clock ([`Handover`]). Where nothing of the bead
/// may be sent ([`text_to_send`], or it has lapsed), the line goes alone and
/// nothing is recorded, so that the proposal is still delivered once its
/// record is complete. No comment is written: the record is metadata alone.
pub fn alert_with(
    alert: &Alert,
    context: &Context,
    carrier: &dyn Carrier,
) -> Result<AlertOutcome, AlertError> {
    let ping_file = || context.ping_file.as_ref().ok_or(AlertError::NoPingFile);
    let Some(id) = &alert.bead else {
        read_ping_file(ping_file()?)?;
        carrier
            .send(&alert.message(None))
            .map_err(AlertError::Carrier)?;
        return Ok(AlertOutcome::Delivered);
    };

    let store = Store::new(&context.city, &context.env);
    let Ok(Some(_turn)) = clock::turn(&context.city, clock::TURN_WAIT) else {
        return Err(AlertError::Busy);
    };
    let (bead, open) = open_escalation(&store, id)?;
    if let Some(already) = already_delivered(&bead) {
        return Ok(already);
    }
    let line = || {
        settings::load_or_report(&context.city)
            .autonomy
            .proposal_deadline
    };
    if alert.in_conversation {
        // A due date that is not a time authorizes no delivery.
        if let Err(written) = bead.lapse(recorded(&bead).and_then(|p| p.lapses_at)) {
            return Err(StoreError::Unreadable(format!(
                "the due date of {} is not a time: {written:?}",
                bead.id
            ))
            .into());
        }
        let handover = handover(&bead, line().as_ref(), context.now, true);
        record_delivery(&store, &bead.id, context.now, "conversation", &handover)?;
        return Ok(match handover {
            Handover::Renewed { deadline, .. } => AlertOutcome::ConversationRenewed { deadline },
            Handover::Waits => AlertOutcome::ConversationWaits,
            Handover::Stands | Handover::Lapsed => AlertOutcome::InConversation,
        });
    }

    read_ping_file(ping_file()?)?;
    let line = line();
    let handover = handover(&bead, line.as_ref(), context.now, false);
    // The button is the liaison's alone, so the answer is too.
    let text = handover
        .applied(&bead)
        .and_then(|bead| text_to_send(&bead, line.as_ref(), open, true));
    // The liaison's own notes on the bead are no answer to what it rings for.
    if text.is_some() && clock::answered(&bead, &store.comments(&bead.id)?, Some(liaison::NAME)) {
        return Ok(AlertOutcome::Answered);
    }
    carrier
        .send(&alert.message(text.as_deref()))
        .map_err(AlertError::Carrier)?;
    if text.is_none() {
        return Ok(AlertOutcome::LineAlone);
    }
    record_delivery(&store, &bead.id, context.now, "liaison", &handover)
        .map_err(AlertError::Unrecorded)?;
    Ok(AlertOutcome::Delivered)
}

/// The open escalation bead with this ID, and how many are open.
fn open_escalation(store: &Store, id: &str) -> Result<(Bead, usize), AlertError> {
    let open = store.open_escalations()?;
    let count = open.len();
    open.into_iter()
        .find(|bead| bead.id == id)
        .map(|bead| (bead, count))
        .ok_or_else(|| AlertError::NotAnEscalation(id.to_string()))
}

/// The answer for a bead that holds `pinged_at`: when it was delivered and by
/// whom. A bead with no `delivered_by` was delivered before the record.
fn already_delivered(bead: &Bead) -> Option<AlertOutcome> {
    let at = bead.meta_text(PINGED_AT)?;
    let by = bead
        .meta_text(DELIVERED_BY)
        .unwrap_or_else(|| "escalate or the watchdog".to_string());
    Some(AlertOutcome::Already { at, by })
}

/// The open escalation row of a bead just created.
fn open_row(store: &Store, id: &str) -> Result<Bead, StoreError> {
    store
        .open_escalations()?
        .into_iter()
        .find(|bead| bead.id == id)
        .ok_or_else(|| StoreError::Unreadable(format!("the new escalation {id} is not listed")))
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
        due_at: None,
    }
}

/// The open bead that is this proposal's: one of the same slug and title whose
/// recorded proposal is the same; failing that, one that recorded it under the
/// other setting of the city's `proposal_deadline`; failing that, one that has
/// no record yet. An error when those of the other setting differ, since which
/// is meant cannot be told: with no line, neither face passes on the deadline
/// that would say.
///
/// `asked` is the proposal as the caller gave it, `lined` whether the city
/// sets the line, and `json` the record it would be given now.
fn open_bead_of<'a>(
    open: &'a [Bead],
    asked: &Proposal,
    lined: bool,
    title: &str,
    json: &str,
) -> Result<Option<&'a Bead>, SendError> {
    let titled = || {
        open.iter()
            .filter(|bead| bead.title == title && bead.labels.contains(&asked.slug))
    };
    let same = titled().find(|bead| {
        bead.meta_text(PROPOSAL)
            .is_some_and(|record| records(&record, json))
    });
    if same.is_some() {
        return Ok(same);
    }
    let across: Vec<&Bead> = titled()
        .filter(|bead| {
            recorded(bead).is_some_and(|record| asked.is_across_the_line_from(&record, lined))
        })
        .collect();
    if across
        .windows(2)
        .any(|pair| recorded(pair[0]) != recorded(pair[1]))
    {
        let beads = across.iter().map(|bead| bead.id.clone()).collect();
        return Err(SendError::Ambiguous(beads));
    }
    Ok(across
        .first()
        .copied()
        .or_else(|| titled().find(|bead| bead.meta_text(PROPOSAL).is_none())))
}

/// Whether the recorded text is the record `json`: exactly, or in the older
/// form that says `unclocked`, once read and written again.
fn records(record: &str, json: &str) -> bool {
    if record == json {
        return true;
    }
    serde_json::from_str::<serde_json::Value>(record)
        .is_ok_and(|value| value.get("unclocked").is_some())
        && serde_json::from_str::<Proposal>(record)
            .and_then(|proposal| serde_json::to_string(&proposal))
            .is_ok_and(|written| written == json)
}

/// The proposal the bead records; none where it has none that reads.
pub(crate) fn recorded(bead: &Bead) -> Option<Proposal> {
    serde_json::from_str(&bead.meta_text(PROPOSAL)?).ok()
}

/// What an open proposal's bead is sent as now: its record under the city's
/// setting, with its dates as they stand. Nothing where there is no record
/// that reads, a due date that is not a time, or no deadline by which the
/// watchdog could pass it; the watchdog fails its condition on such a bead.
pub(crate) fn text_to_send(
    bead: &Bead,
    line: Option<&Span>,
    open: usize,
    liaison: bool,
) -> Option<String> {
    let (proposal, rendering) = as_it_stands(bead, line, open, liaison)?;
    Some(render(&proposal, &rendering))
}

/// The reminder of an open proposal's bead, read as [`text_to_send`] reads it.
pub(crate) fn reminder_to_send(
    bead: &Bead,
    line: Option<&Span>,
    open: usize,
    liaison: bool,
    left_secs: u64,
) -> Option<String> {
    let (proposal, rendering) = as_it_stands(bead, line, open, liaison)?;
    Some(render_reminder(&proposal, &rendering, left_secs))
}

fn as_it_stands(
    bead: &Bead,
    line: Option<&Span>,
    open: usize,
    liaison: bool,
) -> Option<(Proposal, Rendering)> {
    let mut proposal = recorded(bead)?;
    let due = bead.lapse(proposal.lapses_at).ok()?;
    let waits = bead.meta_bool(WAITS).unwrap_or(proposal.waits);
    // Recorded as clocked and since set to wait: it asks for the same word,
    // and the deadline it holds will not run.
    let given_up = waits && !proposal.waits;
    if given_up {
        proposal.needs.get_or_insert(Need::Word);
    }
    proposal.waits = waits;
    // With the line taken out, a clocked proposal keeps its deadline on the
    // bead, and the text names it as not running.
    let deadline = bead.meta_time(DEADLINE).filter(|_| !given_up);
    if line.is_none() {
        proposal = proposal.under(None).ok()?;
    }
    if !proposal.waits && deadline.is_none() {
        return None;
    }
    let rendering = Rendering {
        deadline,
        open,
        due,
        liaison,
    };
    Some((proposal, rendering))
}
