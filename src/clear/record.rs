//! The record on the bead, written before anything changes so that a clearing
//! that was cut off can be finished, and the bead's settlement, last.

use super::*;

/// What would let Gas City send a worker to the bead.
const ROUTES: [&str; 9] = [
    "gc.routed_to",
    "gc.run_target",
    "gc.work_branch",
    "gc.work_dir",
    "gc.session_id",
    "gc.session_name",
    "gc.claimed_at",
    "gc.continuation_group",
    "gc.session_affinity",
];

impl Run<'_> {
    pub(super) fn record(&self, piece: &Piece, found: &Found) -> Result<Record, Stop> {
        let earlier = piece.record.clone();
        let said = self.args.ending.clone();
        if said.is_none() && piece.open_bead().is_some() && earlier.is_none() {
            return Err(Stop::Refused(
                "say how it ended: --done, --set-down or --given-up".into(),
            ));
        }
        if said.is_none() && piece.bead.is_none() {
            return Err(Stop::Refused("say how it ended".into()));
        }
        let by = self
            .args
            .by
            .as_deref()
            .or(self.caller())
            .unwrap_or("a person");
        let mut record = earlier.unwrap_or_else(|| Record {
            by: by.to_string(),
            alias: piece.alias.clone(),
            ..Record::default()
        });
        record.folders = found.folders.clone();
        let unseen = found.unseen.iter().map(|unseen| unseen.0.clone());
        record.branches = found.branches.iter().cloned().chain(unseen).collect();
        if let Some((_, id, _)) = &found.proposal {
            record.proposal = Some(id.clone());
        }
        // A word said now covers what stands now; an earlier one only what it
        // covered then.
        if let Some((word, why)) = said {
            (record.word, record.why) = (Some(word), why);
            record.by = by.to_string();
            record.given = Vec::new();
            record.offered = None;
            if word == Word::GivenUp {
                let folders = found.folders.iter().filter_map(|f| f.head.clone());
                let branches = found.branches.iter();
                let branches = branches.flat_map(|b| [b.local.clone(), b.forge.clone()]);
                let parked = found.parked.iter().map(|parked| parked.2.clone());
                record.offered = found
                    .proposal
                    .as_ref()
                    .and_then(|(_, id, state)| Some((id.clone(), text(state, "head")?.into())));
                record.given = folders
                    .chain(branches.flatten())
                    .chain(parked)
                    .chain(record.offered.iter().map(|offered| offered.1.clone()))
                    .collect();
            }
        }
        Ok(record)
    }

    /// Write the record, and in the same write hand the bead to the Mayor,
    /// still in progress, only if it is held as it was read.
    pub(super) fn write(
        &self,
        piece: &Piece,
        record: &Record,
        merge: Option<&Merged>,
    ) -> Result<(), Stop> {
        let json = serde_json::to_string(record).map_err(|e| Stop::Failed(e.to_string()))?;
        let Some(bead) = &piece.bead else {
            // The log is the only record there is, so it must be written.
            let line = format!("{}: {} {json}", record.by, record.why);
            say(&line);
            return self.log(&line).map_err(failed);
        };
        let entry = format!("{RECORD}={json}");
        let merged = merge.map(|merge| format!("{MERGED_COMMIT}={}", merge.commit));
        let mut rest = vec!["update", &piece.name, "--set-metadata", &entry];
        rest.extend(merged.iter().flat_map(|m| ["--set-metadata", m]));
        if piece.open_bead().is_some() {
            let status = text(bead, "status").unwrap_or_default();
            let assignee = bead["assignee"].as_str().unwrap_or_default();
            rest.extend(["--status", "in_progress", "--assignee", "mayor"]);
            rest.extend(["--if-assignee", assignee, "--if-status", status]);
            rest.extend(ROUTES.iter().flat_map(|key| ["--unset-metadata", key]));
        }
        self.bd(piece.rig.as_deref(), &rest)
    }

    /// The record alone, on the bead the Mayor now holds.
    pub(super) fn write_again(&self, piece: &Piece, record: &Record) -> Result<(), Stop> {
        if piece.bead.is_none() {
            return Ok(());
        }
        let json = serde_json::to_string(record).map_err(|e| Stop::Failed(e.to_string()))?;
        let entry = format!("{RECORD}={json}");
        self.bd(
            piece.rig.as_deref(),
            &["update", &piece.name, "--set-metadata", &entry],
        )
    }

    pub(super) fn settle(
        &self,
        piece: &Piece,
        found: &Found,
        record: &Record,
        left: &[String],
    ) -> Result<(), Stop> {
        for thing in left {
            self.say(&format!("left: {thing}"));
        }
        if piece.bead.is_none() {
            return Ok(());
        }
        let rig = piece.rig.as_deref();
        let word = match record.word {
            Some(Word::Done) => " as done",
            Some(Word::SetDown) => " as set down",
            Some(Word::GivenUp) => " as given up",
            None => "",
        };
        let mut comment = format!("Cleared{word} by {}: {}", record.by, record.why);
        for b in &record.branches {
            let at = b.local.as_ref().or(b.forge.as_ref());
            let at = at.map_or("?", String::as_str);
            let repo = b.repo.display();
            comment += &format!("\nbranch {} of {repo} stood at {at}", b.name);
        }
        for kept in self.kept.borrow().iter() {
            comment += &format!("\nkept: {kept}");
        }
        for thing in left {
            comment += &format!("\nleft: {thing}");
        }
        self.bd(rig, &["comments", "add", &piece.name, &comment])?;
        // What is left has an open bead behind it, though it was closed.
        if piece.open_bead().is_none() && left.is_empty() {
            return Ok(());
        }
        if left.is_empty() && record.word != Some(Word::SetDown) {
            let mut reason = record.why.clone();
            if let Some(merge) = &found.merge {
                reason += &format!("\nMerged as {}", merge.commit);
            }
            // The record's write gave the bead to the Mayor, and Beads closes a
            // held one for its holder alone. One taken since stays taken.
            let close = ["close", &piece.name, "--reason", &reason];
            self.bd(rig, &[&close[..], &["--actor", "mayor"]].concat())?;
            self.say(&format!("closed: {}", piece.name));
        } else {
            let rest = [
                "update",
                &piece.name,
                "--status",
                "open",
                "--assignee",
                "mayor",
            ];
            self.bd(rig, &rest)?;
            self.say(&format!("handed to the Mayor: {}", piece.name));
        }
        Ok(())
    }
}
