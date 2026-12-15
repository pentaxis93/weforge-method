use std::ffi::OsString;
use std::path::Path;
use std::time::Instant;

use serde_json::{Value, json};

use super::bead::{
    APPLIED, CALL_BOUND, Item, KEY, LAST_COMMENT, POINTS, Party, Pointer, SINCE, State, TAKEN_AT,
    WAITING_ON, valid_identity,
};
use super::{Env, ItemError, list, load::Load, open, store::Store};
use crate::{clock, clock::Utc, process};

pub struct Capture<'a> {
    pub title: &'a str,
    pub party: Party,
    pub priority: Option<u8>,
    pub due: Option<&'a str>,
    pub points: &'a [String],
    pub key: Option<&'a str>,
    pub private: bool,
    pub line: Option<&'a str>,
}

pub struct Captured {
    pub id: String,
    pub existing: bool,
}

pub struct Change<'a> {
    pub add: &'a [String],
    pub remove: &'a [String],
    pub priority: Option<u8>,
    pub due: Option<&'a str>,
    pub no_due: bool,
    pub to: Option<Party>,
    pub requeue: bool,
}

pub enum SetDown<'a> {
    Queued,
    WaitingOn(&'a str),
    Waiting,
}

pub struct Acts<'a> {
    store: &'a Store,
    city: &'a Path,
    env: &'a Env,
}

impl<'a> Acts<'a> {
    pub fn new(store: &'a Store, city: &'a Path, env: &'a Env) -> Self {
        Self { store, city, env }
    }

    pub fn capture(&self, input: Capture<'_>) -> Result<Captured, ItemError> {
        let _lock = self.store.lock()?;
        if input.private {
            refuse_private_input(input.line.is_some() || !input.points.is_empty())?;
            if !(1..=32).contains(&input.title.len())
                || !input
                    .title
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
            {
                return Err(ItemError::Refused(
                    "give a private item a handle of 1 to 32 lowercase letters, digits or hyphens"
                        .into(),
                ));
            }
        }
        if input.title.trim().is_empty() || input.title.chars().count() > 80 {
            return Err(ItemError::Refused(
                "give the item a title of 1 to 80 characters".into(),
            ));
        }
        let due = input.due.map(parse_due).transpose()?;
        let record = line("captured", input.line);
        let explicit_key = self.key(input.key)?;
        if let Some(key) = &explicit_key
            && let Some(item) = self.by_key(key)?
        {
            return self.finish_capture(item, &record, true);
        }
        let points = self.points(input.points)?;
        let key = match explicit_key {
            Some(key) => key,
            None => {
                let mut sorted = point_strings(&points);
                sorted.sort_unstable();
                let identity = json!([input.title, sorted]).to_string();
                let key = self.digest(&[], Some(identity.as_bytes()))?[..12].to_owned();
                if let Some(item) = self.by_key(&key)? {
                    return self.finish_capture(item, &record, true);
                }
                key
            }
        };
        if due.is_some() {
            self.check_deadlines(&points)?;
        }
        let now = self.now()?;
        let mut metadata = json!({ KEY: key });
        if !points.is_empty() {
            metadata[POINTS] = json!(point_strings(&points));
        }
        let metadata = metadata.to_string();
        let labels = if input.private {
            format!("{},private", input.party.label())
        } else {
            input.party.label().to_owned()
        };
        let priority = input.priority.unwrap_or(2).to_string();
        let mut args = vec![
            "create",
            "--title",
            input.title,
            "--labels",
            &labels,
            "--priority",
            &priority,
            "--metadata",
            &metadata,
            "--json",
        ];
        let due = due.map(|due| due.to_string());
        if let Some(due) = &due {
            args.extend(["--due", due]);
        }
        let bead = self.bd(&args)?;
        let id = string_field(&bead, "id")?.to_owned();
        let comment = self.add_line(&id, &record)?;
        self.update(&id, &comment, json!({ SINCE: now.to_string() }), &[], &[])?;
        Ok(Captured {
            id,
            existing: false,
        })
    }

    pub fn take_up(&self, id: &str, until: Instant) -> Result<String, ItemError> {
        let lock = self.store.lock()?;
        let mut item = Item::read(self.store, self.env, id)?;
        if item.state == State::Closed {
            return Err(ItemError::Refused("the item is closed".into()));
        }
        self.check_in_hand(item.party, id)?;
        if item.state != State::InHand {
            let now = self.now()?;
            if let Some(comment) = self.record(&item, "taken up", false)? {
                self.update(
                    id,
                    &comment,
                    json!({ SINCE: now.to_string(), TAKEN_AT: now.to_string() }),
                    &["--status", State::InHand.status()],
                    if item.waiting_on.is_some() {
                        &[WAITING_ON]
                    } else {
                        &[]
                    },
                )?;
            }
            item.since = Some(now);
            item.taken_at = Some(now);
        }

        // Re-run this even when the item is already in hand so a retry can
        // finish a take-up interrupted after the store update.
        let update_load = || -> std::io::Result<()> {
            let root = self.store.root();
            if let Some(mut load) = Load::read(root)?
                && load.take(id)
            {
                load.save(root)?;
            }
            Ok(())
        };
        update_load().map_err(|error| ItemError::Failed(format!("liaison load: {error}")))?;

        if item.private {
            return Ok(format!(
                "handle: {}\nstate: in hand\nthe matter is in the operator's own record under this handle",
                item.title
            ));
        }

        let comments = self.bd(&["comments", id, "--json"])?;
        drop(lock);
        let party = item.party.label().trim_start_matches("to:");
        let mut lines = vec![
            format!("item: {id}"),
            format!("title: {}", item.title),
            format!("party: {party}"),
            format!("priority: {}", item.priority),
            "state: in hand".into(),
            format!("created at: {}", item.created_at),
        ];
        for (field, time) in [
            ("due", item.due),
            ("since", item.since),
            ("taken at", item.taken_at),
        ] {
            if let Some(time) = time {
                lines.push(format!("{field}: {time}"));
            }
        }
        lines.extend(
            rows(&comments)?
                .iter()
                .map(|comment| format!("record: {comment}")),
        );
        let opened =
            open::Reader::new(self.city, self.env, until).append_pointers(&item, &mut lines);
        lines.push(format!("deadline: {opened}"));
        Ok(lines.join("\n"))
    }

    pub fn set_down(
        &self,
        id: &str,
        destination: SetDown<'_>,
        text: Option<&str>,
    ) -> Result<String, ItemError> {
        let _lock = self.store.lock()?;
        let item = Item::read(self.store, self.env, id)?;
        if item.private {
            refuse_private_input(text.is_some() || matches!(destination, SetDown::WaitingOn(_)))?;
        }
        if item.state == State::Closed {
            return Err(ItemError::Refused("the item is closed".into()));
        }
        let (state, state_text, waiting, word) = match destination {
            SetDown::Queued => (State::Queued, "queued", None, "set down".into()),
            SetDown::Waiting if item.private => (State::Waiting, "waiting", None, "waiting".into()),
            SetDown::Waiting => {
                return Err(ItemError::Refused("give --waiting-on for this item".into()));
            }
            SetDown::WaitingOn(pointer) => {
                let pointer = self.waiting_pointer(pointer)?;
                let word = format!("waiting on {pointer}");
                (State::Waiting, "waiting", Some(pointer), word)
            }
        };
        let name = if item.private { &item.title } else { id };
        let answer = format!("set down: {name} {state_text}");
        if item.state != State::InHand {
            return if item.state == state && item.waiting_on == waiting {
                Ok(answer)
            } else {
                Err(ItemError::Refused("the item is not in hand".into()))
            };
        }

        let now = self.now()?;
        let record = line(&word, text);
        if let Some(comment) = self.record(&item, &record, false)? {
            let mut metadata = json!({ SINCE: now.to_string() });
            let mut unset = Vec::new();
            if let Some(waiting) = waiting {
                metadata[WAITING_ON] = json!(waiting);
            } else if item.waiting_on.is_some() {
                unset.push(WAITING_ON);
            }
            self.update(
                id,
                &comment,
                metadata,
                &["--status", state.status()],
                &unset,
            )?;
        }
        Ok(answer)
    }

    fn waiting_pointer(&self, input: &str) -> Result<String, ItemError> {
        if let Some(name) = input.strip_prefix("party:") {
            if !valid_identity(name) {
                return Err(ItemError::Refused(
                    "give the name of the party the item waits on".into(),
                ));
            }
            return Ok(input.to_owned());
        }
        self.point(input).map(|point| point.to_string())
    }

    pub fn list(&self) -> Result<String, ItemError> {
        let items = list::read(self.store, self.env)?;
        Ok(list::render(&items, self.city, self.env, self.now()?))
    }

    pub fn start(&self) -> Result<String, ItemError> {
        let lock = self.store.lock()?;
        let mut items = list::read(self.store, self.env)?;
        let now = self.now()?;
        let mut lines = Vec::new();
        for item in items.iter_mut().filter(|item| item.state == State::InHand) {
            let record = "left in hand by a session that ended";
            if let Some(comment) = self.record(item, record, false)? {
                self.update(
                    &item.id,
                    &comment,
                    json!({ SINCE: now.to_string() }),
                    &["--status", State::Queued.status()],
                    if item.waiting_on.is_some() {
                        &[WAITING_ON]
                    } else {
                        &[]
                    },
                )?;
            }
            item.state = State::Queued;
            item.since = Some(now);
            item.waiting_on = None;
            lines.push(format!("returned: {}", item.id));
        }
        drop(lock);
        lines.push(list::render(&items, self.city, self.env, now));
        Ok(lines.join("\n"))
    }

    pub fn boundary(&self) -> Result<(), ItemError> {
        let items = list::read(self.store, self.env)?;
        let in_hand: Vec<_> = items
            .iter()
            .filter(|item| item.state == State::InHand)
            .map(|item| {
                if item.private {
                    item.title.as_str()
                } else {
                    item.id.as_str()
                }
            })
            .collect();
        if in_hand.is_empty() {
            Ok(())
        } else {
            Err(ItemError::Failed(format!(
                "in hand: {}",
                in_hand.join(", ")
            )))
        }
    }

    pub fn note(
        &self,
        id: &str,
        key: Option<&str>,
        arrived: bool,
        text: Option<&str>,
    ) -> Result<(), ItemError> {
        let _lock = self.store.lock()?;
        let mut item = Item::read(self.store, self.env, id)?;
        if item.private {
            refuse_private_input(text.is_some())?;
        }
        if !arrived && text.is_none_or(|text| text.trim().is_empty()) {
            return Err(ItemError::Refused(
                "give the note text or use --arrived".into(),
            ));
        }
        let key = self.key(key)?;
        if key.as_ref().is_some_and(|key| item.applied.contains(key)) {
            return Ok(());
        }
        let record = line(if arrived { "arrived" } else { "note" }, text);
        let repeat_if_finished = key.is_none();
        let metadata = if let Some(key) = key {
            item.applied.push(key);
            json!({ APPLIED: item.applied })
        } else {
            json!({})
        };
        if let Some(comment) = self.record(&item, &record, repeat_if_finished)? {
            self.update(id, &comment, metadata, &[], &[])?;
        }
        Ok(())
    }

    pub fn change(&self, id: &str, input: Change<'_>) -> Result<(), ItemError> {
        let _lock = self.store.lock()?;
        let item = Item::read(self.store, self.env, id)?;
        if item.private {
            refuse_private_input(!input.add.is_empty() || !input.remove.is_empty())?;
        }
        if item.state == State::Closed {
            return Err(ItemError::Refused("the item is closed".into()));
        }
        if input.requeue && item.state == State::InHand {
            return Err(ItemError::Refused(
                "set down the item to return it to the queue".into(),
            ));
        }
        let mut points = item.points.clone();
        let remove = input
            .remove
            .iter()
            .map(|point| point.parse())
            .collect::<Result<Vec<Pointer>, _>>()?;
        points.retain(|point| !remove.iter().any(|remove| removes(remove, point)));
        for point in self.points(input.add)? {
            if !points.contains(&point) {
                points.push(point);
            }
        }
        let due = match (input.due, input.no_due) {
            (Some(due), _) => Some(parse_due(due)?),
            (None, false) => item.due,
            (None, true) => None,
        };
        let to = input.to.filter(|&to| to != item.party);
        if let Some(to) = to
            && item.state == State::InHand
        {
            self.check_in_hand(to, id)?;
        }
        if due.is_some() && (input.due.is_some() || !input.add.is_empty()) {
            self.check_deadlines(&points)?;
        }

        let mut args = Vec::new();
        let mut unset = Vec::new();
        let mut metadata = json!({});
        if item.points != points {
            if points.is_empty() {
                unset.push(POINTS);
            } else {
                metadata[POINTS] = json!(point_strings(&points));
            }
        }
        let priority = input
            .priority
            .filter(|&priority| priority != item.priority)
            .map(|priority| priority.to_string());
        if let Some(priority) = &priority {
            args.extend(["--priority", priority]);
        }
        let due_text = due.map(|due| due.to_string()).unwrap_or_default();
        if due != item.due {
            args.extend(["--due", &due_text]);
        }
        if let Some(to) = to {
            args.extend([
                "--remove-label",
                item.party.label(),
                "--add-label",
                to.label(),
            ]);
        }
        if input.requeue && item.state == State::Waiting {
            args.extend(["--status", State::Queued.status()]);
            unset.push(WAITING_ON);
            metadata[SINCE] = json!(self.now()?.to_string());
        }
        let same_fields = args.is_empty() && unset.is_empty() && metadata == json!({});
        if let Some(comment) = self.record(&item, "changed", same_fields)? {
            self.update(id, &comment, metadata, &args, &unset)?;
        }
        Ok(())
    }

    pub fn close(&self, id: &str, reason: Option<&str>) -> Result<(), ItemError> {
        let _lock = self.store.lock()?;
        let item = Item::read(self.store, self.env, id)?;
        if item.private {
            refuse_private_input(reason.is_some())?;
        }
        if item.state == State::Closed {
            return Ok(());
        }
        if !item.private && reason.is_none_or(|reason| reason.trim().is_empty()) {
            return Err(ItemError::Refused(
                "give the reason for closing the item".into(),
            ));
        }
        let now = self.now()?;
        let record = line("closed", reason);
        if let Some(comment) = self.record(&item, &record, true)? {
            let unset = if item.waiting_on.is_some() {
                &[WAITING_ON][..]
            } else {
                &[]
            };
            self.update(id, &comment, json!({ SINCE: now.to_string() }), &[], unset)?;
        }
        self.store
            .bd_plain(
                self.env,
                &["close", id, "--reason", reason.unwrap_or("closed")],
                CALL_BOUND,
            )
            .map_err(ItemError::Failed)
    }

    fn bd(&self, args: &[&str]) -> Result<Value, ItemError> {
        self.store
            .bd(self.env, args, CALL_BOUND)
            .map_err(ItemError::Failed)
    }

    fn now(&self) -> Result<Utc, ItemError> {
        clock::now(self.env).map_err(|error| ItemError::Failed(error.to_string()))
    }

    fn by_key(&self, key: &str) -> Result<Option<Item>, ItemError> {
        let key = format!("{KEY}={key}");
        let answer = self.bd(&[
            "list",
            "--json",
            "-n",
            "0",
            "--metadata-field",
            &key,
            "--status",
            "all",
        ])?;
        match rows(&answer)? {
            [] => Ok(None),
            [bead] => Item::from_bead(bead).map(Some),
            _ => Err(ItemError::Failed(
                "the capture key matches several items".into(),
            )),
        }
    }

    fn finish_capture(
        &self,
        item: Item,
        record: &str,
        existing: bool,
    ) -> Result<Captured, ItemError> {
        if item.state != State::Closed && item.since.is_none() {
            let now = self.now()?;
            let record = if item.private { "captured" } else { record };
            if let Some(comment) = self.record(&item, record, true)? {
                self.update(
                    &item.id,
                    &comment,
                    json!({ SINCE: now.to_string() }),
                    &[],
                    &[],
                )?;
            }
        }
        Ok(Captured {
            id: item.id,
            existing,
        })
    }

    fn add_line(&self, id: &str, text: &str) -> Result<String, ItemError> {
        let comment = self.bd(&["comment", id, text, "--json"])?;
        string_field(&comment, "id").map(str::to_owned)
    }

    fn record(
        &self,
        item: &Item,
        text: &str,
        repeat_if_finished: bool,
    ) -> Result<Option<String>, ItemError> {
        let comments = self.bd(&["comments", &item.id, "--json"])?;
        if let Some(newest) = rows(&comments)?.last()
            && string_field(newest, "text")? == text
        {
            let id = string_field(newest, "id")?;
            // The comment id distinguishes an interrupted write from a fully applied
            // line with the same words, including consecutive private arrivals.
            if item.last_comment.as_deref() != Some(id) {
                return Ok(Some(id.to_owned()));
            }
            if repeat_if_finished {
                return Ok(None);
            }
        }
        self.add_line(&item.id, text).map(Some)
    }

    fn update(
        &self,
        id: &str,
        comment: &str,
        mut metadata: Value,
        fields: &[&str],
        unset: &[&str],
    ) -> Result<(), ItemError> {
        // bd requires separate updates for unsets and typed metadata. Finish
        // the unsets before marking the record complete so a retry can resume.
        if !unset.is_empty() {
            let mut args = vec!["update", id];
            for key in unset {
                args.extend(["--unset-metadata", key]);
            }
            self.store
                .bd_plain(self.env, &args, CALL_BOUND)
                .map_err(ItemError::Failed)?;
        }
        metadata[LAST_COMMENT] = json!(comment);
        let metadata = metadata.to_string();
        let mut args = vec!["update", id, "--metadata", &metadata];
        args.extend_from_slice(fields);
        self.store
            .bd_plain(self.env, &args, CALL_BOUND)
            .map_err(ItemError::Failed)
    }

    fn key(&self, key: Option<&str>) -> Result<Option<String>, ItemError> {
        key.map(|key| {
            self.digest(&[], Some(key.as_bytes()))
                .map(|digest| digest[..12].to_owned())
        })
        .transpose()
    }

    fn points(&self, inputs: &[String]) -> Result<Vec<Pointer>, ItemError> {
        let mut points = Vec::new();
        for input in inputs {
            let point = self.point(input)?;
            if !points.contains(&point) {
                points.push(point);
            }
        }
        Ok(points)
    }

    fn point(&self, input: &str) -> Result<Pointer, ItemError> {
        let mut point: Pointer = input.parse()?;
        if let Pointer::File { path, digest } = &mut point
            && digest.is_none()
        {
            let value = self
                .digest(&["--zero", "--", path], None)
                .map_err(|_| ItemError::Refused(format!("could not read file pointer {path}")))?;
            *digest = Some(value);
        }
        Ok(point)
    }

    fn digest(&self, args: &[&str], input: Option<&[u8]>) -> Result<String, ItemError> {
        open::digest(self.city, self.env, args, input, CALL_BOUND).map_err(ItemError::Failed)
    }

    fn check_deadlines(&self, points: &[Pointer]) -> Result<(), ItemError> {
        for point in points {
            if let Pointer::Bead(id) = point {
                let bead = self.pointed_bead(id)?;
                let has_deadline = |value: &Value| !value.is_null() && value.as_str() != Some("");
                if has_deadline(&bead["due_at"])
                    || has_deadline(&bead["metadata"]["weforge.escalation.deadline"])
                {
                    return Err(ItemError::Refused(format!(
                        "{id} holds a deadline. Use the deadline on the pointed bead"
                    )));
                }
            }
        }
        Ok(())
    }

    fn pointed_bead(&self, id: &str) -> Result<Value, ItemError> {
        let args: Vec<OsString> = [
            "--city".into(),
            self.city.as_os_str().to_owned(),
            "bd".into(),
            "show".into(),
            id.into(),
            "--json".into(),
        ]
        .into();
        let unread = || ItemError::Failed(format!("could not read pointed bead {id}"));
        let mut env = self.env.clone();
        for key in ["BEADS_DIR", "BEADS_DB", "BD_DB"] {
            env.remove(&OsString::from(key));
        }
        let output =
            process::run_bounded("gc".as_ref(), &args, self.city, &env, &[], None, CALL_BOUND)
                .map_err(|_| unread())?;
        let answer: Value = serde_json::from_str(&output.stdout).map_err(|_| unread())?;
        rows(&answer)?
            .iter()
            .find(|bead| bead["id"].as_str() == Some(id))
            .cloned()
            .ok_or_else(unread)
    }

    fn check_in_hand(&self, party: Party, id: &str) -> Result<(), ItemError> {
        let answer = self.bd(&[
            "list",
            "--json",
            "-n",
            "0",
            "--status",
            State::InHand.status(),
            "--label",
            party.label(),
        ])?;
        for bead in rows(&answer)? {
            let other = string_field(bead, "id")?;
            if other != id {
                let name = if bead["labels"].as_array().is_some_and(|labels| {
                    labels.iter().any(|label| label.as_str() == Some("private"))
                }) {
                    string_field(bead, "title")?
                } else {
                    other
                };
                return Err(ItemError::Refused(format!(
                    "{name} is already in hand for that party"
                )));
            }
        }
        Ok(())
    }
}

fn parse_due(due: &str) -> Result<Utc, ItemError> {
    let invalid = || ItemError::Refused("give due time in UTC as YYYY-MM-DDTHH:MM:SSZ".into());
    if due.len() != 20 {
        return Err(invalid());
    }
    Utc::parse(due).map_err(|_| invalid())
}

fn refuse_private_input(present: bool) -> Result<(), ItemError> {
    if present {
        return Err(ItemError::Refused(
            "a private item refuses free text and pointers".into(),
        ));
    }
    Ok(())
}

fn line(word: &str, text: Option<&str>) -> String {
    text.map_or_else(|| word.to_owned(), |text| format!("{word}: {text}"))
}

fn point_strings(points: &[Pointer]) -> Vec<String> {
    points.iter().map(ToString::to_string).collect()
}

fn removes(selector: &Pointer, point: &Pointer) -> bool {
    match (selector, point) {
        (Pointer::File { path, digest: None }, Pointer::File { path: stored, .. }) => {
            path == stored
        }
        _ => selector == point,
    }
}

fn rows(answer: &Value) -> Result<&[Value], ItemError> {
    answer
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| ItemError::Failed("bd did not return a list of results".into()))
}

fn string_field<'a>(value: &'a Value, field: &str) -> Result<&'a str, ItemError> {
    value[field]
        .as_str()
        .ok_or_else(|| ItemError::Failed(format!("bd omitted {field}")))
}
