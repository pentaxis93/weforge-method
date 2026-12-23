//! The Mayor's proposal: its fields and their bounds, the schema of the tool
//! that takes it, and the one text it is rendered to for the bead and for the
//! carrier; and the liaison's alert, its fields and their bounds. Pure: no
//! I/O.

use std::fmt;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::clock::Utc;
use crate::settings::Span;

/// The sentence of a rendering by which silence passes its proposal.
const CONSENT: &str = "Silence by then is consent: the Mayor proceeds with the proposal.";

/// The most a preview line shows whole, in characters.
const PREVIEW_LIMIT: usize = 140;
const DEFAULT_HOURS: i64 = 72;
const MIN_HOURS: i64 = 24;

/// The fields by which a caller asks for a deadline.
pub const DEADLINE_FIELDS: [&str; 3] = ["deadline_hours", "deadline_minutes", "deadline_reason"];

const FIELDS: [&str; 8] = [
    "slug",
    "position",
    "proposal",
    "options",
    "reason",
    "deadline_hours",
    "deadline_reason",
    "waits",
];

/// An argument that breaks a rule: the field and the rule, for the caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invalid {
    pub field: String,
    pub rule: String,
}

impl Invalid {
    fn new(field: impl Into<String>, rule: impl Into<String>) -> Invalid {
        Invalid {
            field: field.into(),
            rule: rule.into(),
        }
    }
}

impl fmt::Display for Invalid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.field, self.rule)
    }
}

impl std::error::Error for Invalid {}

/// One way to go, with what it costs. The first of a proposal's choices is the
/// proposal itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice {
    pub label: String,
    pub tradeoff: String,
}

/// How long the operator has before silence is consent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Window {
    Hours(u32),
    /// Below the tool's floor: the command's, for the drill.
    Minutes(u32),
    /// A proposal that waits has none.
    None,
}

impl Window {
    /// The window in seconds; `None` for a proposal that waits.
    pub fn secs(self) -> Option<u64> {
        match self {
            Window::Hours(hours) => Some(u64::from(hours) * 3600),
            Window::Minutes(minutes) => Some(u64::from(minutes) * 60),
            Window::None => None,
        }
    }
}

/// What the Mayor intends to do, the alternatives and the time to object.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposal {
    pub slug: String,
    pub position: String,
    pub proposal: String,
    pub options: Vec<Choice>,
    pub reason: Option<String>,
    pub window: Window,
    pub deadline_reason: Option<String>,
    pub waits: bool,
    /// The hours the caller asked for, for [`Proposal::under`]; not part of
    /// the record.
    #[serde(skip)]
    pub asked_hours: Option<u32>,
    /// It waits for the operator's answer because the city sets no
    /// `proposal_deadline`, not for an act of a hand.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unclocked: bool,
}

/// The command's arguments, which are the tool's fields plus
/// `deadline_minutes`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandArgs {
    pub slug: String,
    pub position: String,
    pub proposal: String,
    pub options: Vec<Choice>,
    pub reason: Option<String>,
    pub deadline_hours: Option<i64>,
    pub deadline_minutes: Option<i64>,
    pub deadline_reason: Option<String>,
    pub waits: bool,
}

/// What the rendering needs from outside the proposal.
#[derive(Debug, Clone, Copy)]
pub struct Rendering<'a> {
    /// When silence becomes consent; none for a proposal that waits, unless it
    /// was clocked before the city's `proposal_deadline` was taken out: then
    /// the deadline it keeps, which its text names as not running.
    pub deadline: Option<Utc>,
    /// Open escalations, this one included.
    pub open: usize,
    /// The city's directory, named in the commands that answer.
    pub city: &'a Path,
}

impl Proposal {
    /// The proposal from the MCP tool's arguments, within the schema's
    /// bounds. The client does not enforce the schema, so every rule is
    /// checked here.
    pub fn from_tool(value: &Value) -> Result<Proposal, Invalid> {
        let object = value
            .as_object()
            .ok_or_else(|| Invalid::new("arguments", "must be a JSON object"))?;
        build(object, None)
    }

    /// The proposal from the command's arguments: the tool's rules, and
    /// `deadline_minutes` in place of hours.
    pub fn from_command(args: &CommandArgs) -> Result<Proposal, Invalid> {
        let mut object = Map::new();
        object.insert("slug".into(), json!(args.slug));
        object.insert("position".into(), json!(args.position));
        object.insert("proposal".into(), json!(args.proposal));
        object.insert("options".into(), json!(args.options));
        object.insert("waits".into(), json!(args.waits));
        if let Some(reason) = &args.reason {
            object.insert("reason".into(), json!(reason));
        }
        if let Some(hours) = args.deadline_hours {
            object.insert("deadline_hours".into(), json!(hours));
        }
        if let Some(reason) = &args.deadline_reason {
            object.insert("deadline_reason".into(), json!(reason));
        }
        build(&object, args.deadline_minutes)
    }

    /// The proposal as it stands under the city's `proposal_deadline`. With
    /// the line, the window is its duration unless shortened, which needs a
    /// reason. Without it, the proposal waits, whatever was asked.
    pub fn under(&self, line: Option<&Span>) -> Result<Proposal, Invalid> {
        let mut held = self.clone();
        let Some(line) = line else {
            held.unclocked = self.unclocked || !self.waits;
            held.waits = true;
            held.window = Window::None;
            held.deadline_reason = None;
            return Ok(held);
        };
        // Minutes are the operator's own decision, and stand.
        if !matches!(self.window, Window::Hours(_)) {
            return Ok(held);
        }
        held.window = match self.asked_hours {
            None if line.secs % 3600 == 0 => Window::Hours((line.secs / 3600) as u32),
            None => Window::Minutes((line.secs / 60) as u32),
            Some(hours) => {
                let secs = u64::from(hours) * 3600;
                if secs > line.secs {
                    return Err(Invalid::new(
                        "deadline_hours",
                        format!(
                            "must be {MIN_HOURS} to the city's proposal_deadline, {}",
                            line.text
                        ),
                    ));
                }
                if secs < line.secs && self.deadline_reason.is_none() {
                    return Err(Invalid::new(
                        "deadline_reason",
                        format!(
                            "is required when deadline_hours is shortened below the city's proposal_deadline, {}",
                            line.text
                        ),
                    ));
                }
                Window::Hours(hours)
            }
        };
        Ok(held)
    }

    /// Whether `record` is this proposal recorded under the other setting of
    /// the city's `proposal_deadline`: one of the two waits only because the
    /// city had no line, the other was clocked, and they agree in all that a
    /// city with no line keeps of them.
    pub fn is_across_the_line_from(&self, record: &Proposal) -> bool {
        let crossed = (self.unclocked && !record.waits) || (record.unclocked && !self.waits);
        // Compared as recorded, so that what was asked and is not part of the
        // record counts for nothing.
        let kept = |proposal: &Proposal| {
            let held = proposal.under(None).ok()?;
            serde_json::to_value(held).ok()
        };
        crossed && kept(self) == kept(record)
    }

    /// The escalation bead's title, which also names a repeated call as the
    /// same proposal.
    pub fn title(&self) -> String {
        format!("Proposal: {}: {}", self.slug, self.first_line())
    }

    fn first_line(&self) -> &str {
        self.proposal.lines().next().unwrap_or("").trim()
    }
}

/// The JSON Schema of the tool's input, which [`Proposal::from_tool`] enforces.
pub fn input_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["slug", "position", "proposal"],
        "properties": {
            "slug": {
                "type": "string",
                "minLength": 1,
                "pattern": "^[A-Za-z0-9_.][A-Za-z0-9_.-]*$",
                "description": "The feature this proposal is about, as one branch name: letters, digits, '-', '_' and '.', not starting with '-'.",
            },
            "position": {
                "type": "string",
                "minLength": 1,
                "description": "Where the feature stands: which part, what stands, what waits.",
            },
            "proposal": {
                "type": "string",
                "minLength": 1,
                "description": "What the Mayor intends to do, stated declaratively. Its first line is shown in the preview.",
            },
            "options": {
                "type": "array",
                "description": "The options, each with its trade-off; two at least unless the proposal waits. The first option is the proposal, the Mayor's default.",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["label", "tradeoff"],
                    "properties": {
                        "label": {"type": "string", "minLength": 1},
                        "tradeoff": {"type": "string", "minLength": 1},
                    },
                },
            },
            "reason": {
                "type": "string",
                "description": "Why the Mayor's default, the first option, is the default. Required unless the proposal waits.",
            },
            "deadline_hours": {
                "type": "integer",
                "minimum": MIN_HOURS,
                "description": "Hours until silence is consent, where the city sets proposal_deadline: that long unless shortened, never under 24 hours nor over it. Not given for a proposal that waits. Where the city sets none, every proposal waits for the operator.",
            },
            "deadline_reason": {
                "type": "string",
                "description": "Required when the deadline is shortened: why it is. Not given for a proposal that waits.",
            },
            "waits": {
                "type": "boolean",
                "default": false,
                "description": "True for an act only a hand outside the city can do: a physical act at a device, restarting the host the city runs on, a credential or an unlock only the operator receives, a payment, or a decision that is the operator's alone. Such a proposal never passes by silence and has no deadline; options and reason are optional for it.",
            },
        },
    })
}

/// The most lines the liaison's line of its own may hold.
pub const ALERT_MAX_LINES: usize = 6;

const ALERT_FIELDS: [&str; 3] = ["line", "bead", "in_conversation"];

/// What the liaison asks of the button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alert {
    /// What is asked and why it needs the operator, one to six lines.
    pub line: String,
    /// The ID of the escalation bead the alert is about; the liaison's own
    /// store operation, never published.
    pub bead: Option<String>,
    /// The proposal was put to the operator in the conversation: record that
    /// and send nothing. Only with `bead`.
    pub in_conversation: bool,
}

impl Alert {
    /// The alert from the MCP tool's arguments, within the schema's bounds.
    /// The client does not enforce the schema, so every rule is checked here.
    pub fn from_tool(value: &Value) -> Result<Alert, Invalid> {
        let object = value
            .as_object()
            .ok_or_else(|| Invalid::new("arguments", "must be a JSON object"))?;
        if let Some(unknown) = object
            .keys()
            .find(|key| !ALERT_FIELDS.contains(&key.as_str()))
        {
            return Err(Invalid::new(unknown, "is not a field of an alert"));
        }
        let line = required_text(object, "line")?;
        if line.lines().count() > ALERT_MAX_LINES {
            return Err(Invalid::new(
                "line",
                format!("must be at most {ALERT_MAX_LINES} lines"),
            ));
        }
        let bead = optional_text(object, "bead")?;
        let in_conversation = optional_bool(object, "in_conversation")?;
        if in_conversation && bead.is_none() {
            return Err(Invalid::new(
                "in_conversation",
                "is only given with a bead: it records that the proposal was put to the operator",
            ));
        }
        Ok(Alert {
            line,
            bead,
            in_conversation,
        })
    }

    /// The text sent to the operator for this alert: the liaison's line, and
    /// under it the proposal's rendering when there is one.
    pub fn message(&self, rendered: Option<&str>) -> String {
        match rendered {
            Some(rendered) => format!("From the liaison: {}\n\n{rendered}", self.line),
            None => format!("From the liaison: {}", self.line),
        }
    }
}

/// The JSON Schema of the liaison's tool input, which [`Alert::from_tool`]
/// enforces.
pub fn alert_input_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["line"],
        "properties": {
            "line": {
                "type": "string",
                "minLength": 1,
                "description": "What is asked and why it needs the operator, in one to six lines. It is sent to the operator's phone.",
            },
            "bead": {
                "type": "string",
                "description": "The ID of an open escalation bead, to deliver its proposal with your line above it. Without it, only your line is sent and nothing is recorded.",
            },
            "in_conversation": {
                "type": "boolean",
                "default": false,
                "description": "True when you put the proposal to the operator in the conversation: it is recorded as delivered and nothing is sent. Only with bead.",
            },
        },
    })
}

/// Whether a rendering says silence passes its proposal: its deadline section,
/// the one before how to answer, ends in that promise. A proposal that quotes
/// the sentence does not make it.
pub(crate) fn promises_silence(rendered: &str) -> bool {
    rendered
        .rsplit_once("\n\nHow to answer:\n")
        .is_some_and(|(before, _)| before.ends_with(CONSENT))
}

/// The message as text: the preview line, then the headings. The bead's
/// description and the carrier's body are this text. It carries no bead ID
/// and no secret.
pub fn render(proposal: &Proposal, rendering: &Rendering<'_>) -> String {
    let line = preview(proposal, "", &tail(proposal, rendering));
    assemble(&line, proposal, rendering)
}

/// The same message for a reminder, whose preview says the time `left_secs`
/// left, or that a proposal that waits still waits.
pub fn render_reminder(proposal: &Proposal, rendering: &Rendering<'_>, left_secs: u64) -> String {
    let line = if proposal.unclocked {
        preview(proposal, "still waiting for your answer: ", "")
    } else if proposal.waits {
        preview(proposal, "still waiting on a hand: ", "")
    } else {
        preview(
            proposal,
            &format!("{} left: ", time_left(left_secs)),
            &tail(proposal, rendering),
        )
    };
    assemble(&line, proposal, rendering)
}

fn build(object: &Map<String, Value>, minutes: Option<i64>) -> Result<Proposal, Invalid> {
    if let Some(unknown) = object.keys().find(|key| !FIELDS.contains(&key.as_str())) {
        return Err(Invalid::new(unknown, "is not a field of a proposal"));
    }
    let slug = required_text(object, "slug")?;
    check_slug(&slug)?;
    let position = required_text(object, "position")?;
    let proposal = required_text(object, "proposal")?;
    let waits = optional_bool(object, "waits")?;
    let reason = optional_text(object, "reason")?;
    let options = options(object)?;
    let hours = optional_integer(object, "deadline_hours")?;
    let deadline_reason = optional_text(object, "deadline_reason")?;

    let window = if waits {
        if hours.is_some() {
            return Err(Invalid::new(
                "deadline_hours",
                "is refused when the proposal waits: it has no deadline",
            ));
        }
        if minutes.is_some() {
            return Err(Invalid::new(
                "deadline_minutes",
                "is refused when the proposal waits: it has no deadline",
            ));
        }
        if deadline_reason.is_some() {
            return Err(Invalid::new(
                "deadline_reason",
                "is refused when the proposal waits: it has no deadline",
            ));
        }
        Window::None
    } else {
        if options.len() < 2 {
            return Err(Invalid::new(
                "options",
                "needs at least two, the first being the proposal, unless the proposal waits",
            ));
        }
        if reason.is_none() {
            return Err(Invalid::new(
                "reason",
                "is required unless the proposal waits",
            ));
        }
        match minutes {
            Some(minutes) => {
                if hours.is_some() {
                    return Err(Invalid::new(
                        "deadline_minutes",
                        "cannot be given together with deadline_hours",
                    ));
                }
                let minutes = u32::try_from(minutes)
                    .ok()
                    .filter(|minutes| *minutes >= 1)
                    .ok_or_else(|| {
                        Invalid::new("deadline_minutes", "must be 1 or more, and fit in 32 bits")
                    })?;
                if deadline_reason.is_none() {
                    return Err(Invalid::new(
                        "deadline_reason",
                        "is required with deadline_minutes",
                    ));
                }
                Window::Minutes(minutes)
            }
            None => {
                // The most is the city's line, which `Proposal::under` holds;
                // 72 stands until it does.
                let given = u32::try_from(hours.unwrap_or(DEFAULT_HOURS))
                    .ok()
                    .filter(|hours| i64::from(*hours) >= MIN_HOURS)
                    .ok_or_else(|| {
                        Invalid::new("deadline_hours", format!("must be {MIN_HOURS} or more"))
                    })?;
                Window::Hours(given)
            }
        }
    };

    Ok(Proposal {
        slug,
        position,
        proposal,
        options,
        reason,
        window,
        deadline_reason,
        waits,
        asked_hours: hours.and_then(|hours| u32::try_from(hours).ok()),
        unclocked: false,
    })
}

/// A slug is one component of a git branch name: letters, digits, `-`, `_`
/// and `.`, not starting with `-`, and none of git's refusals among them
/// (a leading `.`, `..`, a trailing `.` or `.lock`).
fn check_slug(slug: &str) -> Result<(), Invalid> {
    let rule = "must be one branch-name component: letters, digits, '-', '_' and '.', not starting with '-' or '.', with no '..' and not ending in '.' or '.lock'";
    let characters = slug
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    let shape = !slug.starts_with(['-', '.'])
        && !slug.contains("..")
        && !slug.ends_with('.')
        && !slug.ends_with(".lock");
    if characters && shape {
        Ok(())
    } else {
        Err(Invalid::new("slug", rule))
    }
}

fn required_text(object: &Map<String, Value>, field: &str) -> Result<String, Invalid> {
    match object.get(field) {
        None | Some(Value::Null) => Err(Invalid::new(field, "is required")),
        Some(Value::String(text)) if text.trim().is_empty() => {
            Err(Invalid::new(field, "must not be empty"))
        }
        Some(Value::String(text)) => Ok(text.trim().to_string()),
        Some(_) => Err(Invalid::new(field, "must be a string")),
    }
}

/// Absent, null and blank are all "not given".
fn optional_text(object: &Map<String, Value>, field: &str) -> Result<Option<String>, Invalid> {
    match object.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => {
            Ok(Some(text.trim().to_string()).filter(|text| !text.is_empty()))
        }
        Some(_) => Err(Invalid::new(field, "must be a string")),
    }
}

fn optional_bool(object: &Map<String, Value>, field: &str) -> Result<bool, Invalid> {
    match object.get(field) {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(value)) => Ok(*value),
        Some(_) => Err(Invalid::new(field, "must be true or false")),
    }
}

fn optional_integer(object: &Map<String, Value>, field: &str) -> Result<Option<i64>, Invalid> {
    match object.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value
            .as_i64()
            .map(Some)
            .ok_or_else(|| Invalid::new(field, "must be an integer")),
    }
}

fn options(object: &Map<String, Value>) -> Result<Vec<Choice>, Invalid> {
    let items = match object.get("options") {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(items)) => items,
        Some(_) => {
            return Err(Invalid::new(
                "options",
                "must be an array of {label, tradeoff}",
            ));
        }
    };
    items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let at = format!("options[{index}]");
            let fields = item.as_object().ok_or_else(|| {
                Invalid::new(&at, "must be an object with a label and a tradeoff")
            })?;
            if let Some(unknown) = fields
                .keys()
                .find(|key| !matches!(key.as_str(), "label" | "tradeoff"))
            {
                return Err(Invalid::new(
                    format!("{at}.{unknown}"),
                    "is not a field of an option",
                ));
            }
            let text = |name: &str| match fields.get(name) {
                Some(Value::String(text)) if !text.trim().is_empty() => Ok(text.trim().to_string()),
                _ => Err(Invalid::new(
                    format!("{at}.{name}"),
                    "must be a nonempty string",
                )),
            };
            Ok(Choice {
                label: text("label")?,
                tradeoff: text("tradeoff")?,
            })
        })
        .collect()
}

fn utc_text(time: Utc) -> String {
    let text = time.to_string();
    format!("{} {} UTC", &text[..10], &text[11..16])
}

fn plural(count: u64, unit: &str) -> String {
    if count == 1 {
        format!("{count} {unit}")
    } else {
        format!("{count} {unit}s")
    }
}

fn window_text(window: Window) -> String {
    match window {
        Window::Hours(hours) => plural(u64::from(hours), "hour"),
        Window::Minutes(minutes) => plural(u64::from(minutes), "minute"),
        Window::None => "none".to_string(),
    }
}

/// Hours from two hours up, else minutes (rounded up).
fn time_left(left_secs: u64) -> String {
    if left_secs < 2 * 3600 {
        plural(left_secs.div_ceil(60), "minute")
    } else {
        plural(left_secs / 3600, "hour")
    }
}

/// The preview's end: the deadline and the count.
fn tail(proposal: &Proposal, rendering: &Rendering<'_>) -> String {
    let when = if proposal.unclocked {
        "waits for your answer".to_string()
    } else if proposal.waits {
        "waits on a hand".to_string()
    } else {
        match rendering.deadline {
            Some(deadline) => format!("by {}", utc_text(deadline)),
            None => "no deadline set".to_string(),
        }
    };
    format!(" ({when} | {} open)", rendering.open)
}

/// `[<slug>] <lead><first line><tail>` within the preview limit: the first
/// line gives way, so that the deadline and the count stay whole.
fn preview(proposal: &Proposal, lead: &str, tail: &str) -> String {
    let head = format!("[{}] {lead}", proposal.slug);
    let first = proposal.first_line();
    let used = head.chars().count() + tail.chars().count();
    let line = format!("{head}{first}{tail}");
    if line.chars().count() <= PREVIEW_LIMIT {
        return line;
    }
    match PREVIEW_LIMIT.checked_sub(used) {
        Some(room) if room >= 2 => {
            let kept: String = first.chars().take(room - 1).collect();
            format!("{head}{kept}…{tail}")
        }
        _ => {
            let kept: String = line.chars().take(PREVIEW_LIMIT - 1).collect();
            format!("{kept}…")
        }
    }
}

fn assemble(line: &str, proposal: &Proposal, rendering: &Rendering<'_>) -> String {
    let mut sections = vec![
        line.to_string(),
        format!("Proposal:\n{}", proposal.proposal),
        format!("Position:\n{}", proposal.position),
    ];
    if !proposal.options.is_empty() {
        let options: Vec<String> = proposal
            .options
            .iter()
            .enumerate()
            .map(|(index, choice)| {
                let mark = if index == 0 { " (proposed)" } else { "" };
                format!("{}. {}{mark}: {}", index + 1, choice.label, choice.tradeoff)
            })
            .collect();
        sections.push(format!("Options:\n{}", options.join("\n")));
    }
    if let Some(reason) = &proposal.reason {
        sections.push(format!("Why this default:\n{reason}"));
    }
    sections.push(deadline_section(proposal, rendering));
    sections.push(answer_section(proposal, rendering));
    let mut text = sections.join("\n\n");
    text.push('\n');
    text
}

fn deadline_section(proposal: &Proposal, rendering: &Rendering<'_>) -> String {
    let mut lines = vec!["Deadline:".to_string()];
    if proposal.waits {
        match rendering.deadline.filter(|_| proposal.unclocked) {
            // The watchdog passes it by the kept deadline once a line is set.
            Some(kept) => lines.push(format!(
                "None while this city sets no proposal_deadline: this waits for the operator, and silence does not pass it.\nSet again, the line brings back the recorded deadline, {}: the watchdog passes it on a run from that time on, unless an answer waits for the Mayor.",
                utc_text(kept)
            )),
            None => lines.push(
                "None. This waits for the operator and never passes by silence.".to_string(),
            ),
        }
        return lines.join("\n");
    }
    match rendering.deadline {
        Some(deadline) => lines.push(format!(
            "{}, a window of {}.",
            utc_text(deadline),
            window_text(proposal.window)
        )),
        None => lines.push(format!(
            "A window of {}; its end is not set.",
            window_text(proposal.window)
        )),
    }
    if let Some(reason) = &proposal.deadline_reason {
        lines.push(format!("Shortened because: {reason}"));
    }
    lines.push(CONSENT.to_string());
    lines.join("\n")
}

fn answer_section(proposal: &Proposal, rendering: &Rendering<'_>) -> String {
    let city = rendering.city.display();
    [
        "How to answer:".to_string(),
        "Attach to the Mayor's session with `gc session attach mayor`.".to_string(),
        "Or from anywhere, find this proposal with".to_string(),
        format!(
            "  gc bd --city {city} list --label escalation --label {}",
            proposal.slug
        ),
        "then answer it with".to_string(),
        format!(
            "  gc bd --city {city} comment <id> -- \"<+1, -1 and why, another option, or more time>\""
        ),
        "or close it with the answer as its reason.".to_string(),
    ]
    .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_proposal_that_quotes_the_promise_of_silence_does_not_make_it() {
        let text = |waits: bool| {
            let proposal = Proposal::from_tool(&json!({
                "slug": "mayor-channel",
                "position": CONSENT,
                "proposal": "Restart the host.",
                "options": [
                    {"label": "Now", "tradeoff": "Unblocks."},
                    {"label": "Later", "tradeoff": "Costs a day."},
                ],
                "reason": "It is due.",
                "waits": waits,
            }))
            .unwrap();
            let rendering = Rendering {
                deadline: None,
                open: 1,
                city: Path::new("/city"),
            };
            render(&proposal, &rendering)
        };
        assert!(promises_silence(&text(false)));
        assert!(!promises_silence(&text(true)));
    }
}
