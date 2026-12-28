//! The session's end, and the wait for what Gas City does after it closes.

use super::*;

/// How long the wait for Gas City's passes lasts, and how often it looks.
const WAIT: u64 = 1200;

const POLL: &str = "WEFORGE_CLEAR_POLL";

impl Run<'_> {
    pub(super) fn close_session(
        &self,
        piece: &Piece,
        record: &mut Record,
        id: &str,
    ) -> Result<(), Stop> {
        self.gc(None).call(&["session", "close", id])?;
        record.closed = Some(self.now()?);
        self.say(&format!("closed: session {id}"));
        self.write_again(piece, record)
    }

    /// Whether every pass of Gas City's controller under way at `closed` has
    /// ended, and a full one begun after it has too.
    fn passed(&self, closed: u64) -> Result<bool, Stop> {
        let now = self.now()?;
        let since = format!("{}s", now.saturating_sub(closed) + 1800);
        let trace = self
            .gc(None)
            .json(&["trace", "show", "--since", &since, "--json"])?;
        let records = trace["records"].as_array().cloned().unwrap_or_default();
        let of = |kind: &'static str| records.iter().filter(move |r| r["record_type"] == kind);
        let ends: HashMap<&str, &Value> = of("cycle_result")
            .filter_map(|r| Some((text(r, "tick_id")?, r)))
            .collect();
        // A pass cut short because the disk was slow did no work.
        let skipped: HashSet<&str> = records
            .iter()
            .filter(|r| {
                r["site_code"] == "supervisor.fs_pressure" && r["outcome_code"] == "skipped"
            })
            .filter_map(|r| text(r, "tick_id"))
            .collect();
        let controller = records.last().map(|r| &r["controller_instance_id"]);
        let (mut under_way, mut full) = (false, false);
        for start in of("cycle_start") {
            let tick = text(start, "tick_id").unwrap_or_default();
            let began = text(start, "ts").and_then(|ts| Utc::parse(ts).ok());
            let end = ends.get(tick);
            if began.is_some_and(|began| began.0 <= closed) {
                under_way |= end.is_none() && Some(&start["controller_instance_id"]) == controller;
            } else {
                full |= !skipped.contains(tick)
                    && end.is_some_and(|end| {
                        end["fields"]["phase"] == "tick" && end["completion_status"] == "completed"
                    });
            }
        }
        Ok(full && !under_way)
    }

    /// Wait until Gas City has let go of the closed session, closing one that
    /// came back.
    pub(super) fn wait(&self, piece: &Piece, record: &mut Record) -> Result<(), Stop> {
        let Some(alias) = &piece.alias else {
            return Ok(());
        };
        let now = self.now()?;
        // Kept, so that a second run counts from the same time.
        if record.closed.is_none() {
            record.closed = Some(now);
            self.write_again(piece, record)?;
        }
        let closed = record.closed.unwrap_or(now);
        if now.saturating_sub(closed) > WAIT {
            return Ok(());
        }
        let poll = self
            .env
            .get(OsStr::new(POLL))
            .and_then(|v| v.to_str()?.parse().ok());
        let poll = poll.unwrap_or(60);
        self.say("waiting: for Gas City's passes to end");
        for _ in 0..WAIT / 60 {
            std::thread::sleep(Duration::from_secs(poll));
            if !self.passed(record.closed.unwrap_or(now))? {
                continue;
            }
            let back = self.sessions()?;
            let back = back.iter().find(|s| text(s, "alias") == Some(alias));
            match back.and_then(|session| text(session, "id")) {
                Some(id) => self.close_session(piece, record, id)?,
                None => return Ok(()),
            }
        }
        Err(Stop::Failed("Gas City had not let go of it".into()))
    }
}
