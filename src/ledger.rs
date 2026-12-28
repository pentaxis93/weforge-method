//! What a run found, told when it becomes true and, while it holds, again every
//! six hours. Each reader gets one letter at a run: what is new, or, once
//! anything it was told of is six hours old, all that still stands. A letter is
//! kept until it is sent and a nudge follows it.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ORDER_MAIL_SENDER;
use crate::city::{City, text};
use crate::clock::Utc;
use crate::standing::Activity;
use crate::state::save;

/// A send and its nudge took 27.8 s on Babbie's store on 2026-11-12.
pub(crate) const MAIL_BOUND: Duration = Duration::from_secs(60);

/// gc's words for a nudge whose keys reached the pane of a session that was
/// never then seen to turn busy, which is what a stuck session does.
const UNCONFIRMED: &str = "delivered to tmux but not confirmed";
/// After this long what still stands is named again, for a letter read may be
/// lost before it is acted on.
const AGAIN: u64 = 6 * 60 * 60;

/// Something that holds at this run.
pub(crate) struct Notice {
    /// `<case>:<what it concerns>`.
    pub(crate) key: String,
    /// What to tell of it; none where it only keeps what was told.
    pub(crate) says: Option<Says>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Says {
    pub(crate) to: String,
    pub(crate) subject: String,
    /// One sentence of the letter. Mail is public: it names no store ID and no
    /// text of a pane, and a title only of a dated check or an item.
    pub(crate) line: String,
    /// The sentence that says where to look, or nothing.
    pub(crate) next: String,
}

/// What was told of one thing, and when it was last named to its reader.
#[derive(Serialize, Deserialize)]
struct Told {
    at: String,
    #[serde(flatten)]
    says: Says,
}

#[derive(Default, Serialize, Deserialize)]
pub(crate) struct Ledger {
    /// Each thing that still holds and was told, by its key.
    #[serde(default)]
    told: BTreeMap<String, Told>,
    #[serde(default)]
    letters: Vec<Letter>,
    /// Each standing session's activity apart from nudges, by its name, which
    /// the watchdog reads too.
    #[serde(default)]
    activity: BTreeMap<String, Activity>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Letter {
    to: String,
    /// The mail's dedup key, so that a send repeated writes no second copy.
    key: String,
    subject: String,
    body: String,
}

/// A state that keeps a ledger.
pub(crate) trait Kept: Serialize {
    fn ledger(&mut self) -> &mut Ledger;
}

impl Kept for Ledger {
    fn ledger(&mut self) -> &mut Ledger {
        self
    }
}

impl Ledger {
    pub(crate) fn holds(&self, key: &str) -> bool {
        self.told.contains_key(key)
    }

    /// The keys told of that open with `prefix`.
    pub(crate) fn told_under(&self, prefix: &str) -> Vec<String> {
        let keys = self.told.keys().filter(|key| key.starts_with(prefix));
        keys.cloned().collect()
    }

    /// Keep of another state's ledger what it told of `case`, and nothing
    /// else. A letter it never sent may have held any of that, so while one
    /// waits none of it counts as told.
    pub(crate) fn only(mut self, case: &str) -> Self {
        let prefix = format!("{case}:");
        let sent = self.letters.is_empty();
        self.told.retain(|key, _| sent && key.starts_with(&prefix));
        self.letters.clear();
        self.activity.clear();
        self
    }

    pub(crate) fn activity(&mut self, name: &str) -> &mut Activity {
        self.activity.entry(name.to_owned()).or_default()
    }

    /// Take what a run found: forget what no longer holds, among the cases that
    /// were judged whole, and write each reader its letter. `by` names the order
    /// that runs, so that two orders' letters never share a key, and `heading`
    /// opens the subject of a letter of more than one line.
    pub(crate) fn take(
        &mut self,
        by: &str,
        heading: &str,
        now: Utc,
        notices: Vec<Notice>,
        judged: impl Fn(&str) -> bool,
    ) {
        let found: HashSet<&str> = notices.iter().map(|notice| notice.key.as_str()).collect();
        self.told.retain(|key, _| {
            found.contains(key.as_str()) || !judged(key.split(':').next().unwrap_or_default())
        });
        // The keys of what is new, in the order the run found them.
        let mut new = Vec::new();
        for Notice { key, says } in notices {
            let Some(says) = says else { continue };
            match self.told.get_mut(&key) {
                // Its words may have changed since: a count has.
                Some(told) if told.says.to == says.to => told.says = says,
                // New, or new to this reader.
                _ => {
                    let at = now.to_string();
                    self.told.insert(key.clone(), Told { at, says });
                    new.push(key);
                }
            }
        }
        let age = |told: &Told| Utc::parse(&told.at).map_or(0, |at| now.since(at).max(0) as u64);
        let due: HashSet<String> = self
            .told
            .values()
            .filter(|told| age(told) >= AGAIN)
            .map(|told| told.says.to.clone())
            .collect();
        let standing = self
            .told
            .iter()
            .filter(|(key, told)| due.contains(&told.says.to) && !new.contains(key))
            .map(|(key, _)| key.clone())
            .collect::<Vec<_>>();
        let mut letters: BTreeMap<String, Vec<Says>> = BTreeMap::new();
        for key in new.into_iter().chain(standing) {
            let told = self.told.get_mut(&key).expect("a key that was told");
            told.at = now.to_string();
            let says = told.says.clone();
            letters.entry(says.to.clone()).or_default().push(says);
        }
        for (to, says) in letters {
            // Two things that read the same are said once.
            let mut lines: Vec<&str> = Vec::new();
            let mut next: Vec<&str> = Vec::new();
            for says in &says {
                if !lines.contains(&says.line.as_str()) {
                    lines.push(&says.line);
                }
                if !says.next.is_empty() && !next.contains(&says.next.as_str()) {
                    next.push(&says.next);
                }
            }
            let subject = match &lines[..] {
                [_] => says[0].subject.clone(),
                _ => format!("{heading}: {} things need you", lines.len()),
            };
            let body = [lines, next].map(|part| part.join("\n")).join("\n\n");
            self.letters.push(Letter {
                key: format!("weforge.wake.letter.{by}.{to}.{}", now.0),
                subject,
                body: body.trim_end().to_owned(),
                to,
            });
        }
    }
}

impl City<'_> {
    /// Mail `to` once under `dedup`, with gc's nudge where `notify`, and return
    /// gc's reply.
    pub(crate) fn post(
        &self,
        to: &str,
        dedup: &str,
        subject: &str,
        body: &str,
        notify: bool,
    ) -> Result<Value, String> {
        let mut args = vec!["mail", "send", to];
        if notify {
            args.push("--notify");
        }
        args.extend([
            "--from",
            ORDER_MAIL_SENDER,
            "--dedup",
            dedup,
            "-s",
            subject,
            "-m",
            body,
            "--json",
        ]);
        let sent = self.mail_gc(&args)?;
        let sent: Value =
            serde_json::from_str(&sent).map_err(|_| "gc mail send did not return JSON")?;
        text(&sent, "id").ok_or("gc mail send returned no message ID")?;
        Ok(sent)
    }

    /// A gc call that sends mail or a nudge, under its own longer bound.
    pub(crate) fn mail_gc(&self, args: &[&str]) -> Result<String, String> {
        self.gc_within(args, MAIL_BOUND)
    }
}

/// The words of a nudge that follows a mail of the pack's.
pub(crate) fn mail_nudge() -> String {
    format!("You have mail from {ORDER_MAIL_SENDER}")
}

/// Send each letter and nudge its reader. The state is saved before the first
/// send and after each, so that a letter cut short is finished by a later run:
/// gc suppresses a second copy under the letter's key, and the nudge is made
/// then.
pub(crate) fn post(city: &City<'_>, state: &mut impl Kept, path: &Path) -> Result<(), String> {
    save(path, state)?;
    let mut failed = Ok(());
    let mut at = 0;
    while let Some(letter) = state.ledger().letters.get(at).cloned() {
        let sent = city
            .post(
                &letter.to,
                &letter.key,
                &letter.subject,
                &letter.body,
                false,
            )
            .and_then(|_| nudge(city, state, path, &letter.to, &mail_nudge()));
        match sent {
            Ok(()) => {
                println!("mailed: {}: {}", letter.to, letter.subject);
                state.ledger().letters.remove(at);
                save(path, state)?;
            }
            Err(reason) => {
                failed = Err(format!("the letter to {}: {reason}", letter.to));
                at += 1;
            }
        }
    }
    failed
}

/// Nudge the standing session `to`, recording when, so that the echo of the
/// keys is not read as a turn of its own ([`Activity`]). A nudge gc typed and
/// never saw the session take is made.
pub(crate) fn nudge(
    city: &City<'_>,
    state: &mut impl Kept,
    path: &Path,
    to: &str,
    words: &str,
) -> Result<(), String> {
    let from = city.now()?;
    let until = Utc(from.0 + MAIL_BOUND.as_secs());
    state.ledger().activity(to).nudging(from, until);
    save(path, state)?;
    let made = city.mail_gc(&["session", "nudge", to, words]);
    let ended = city.now()?;
    state.ledger().activity(to).nudged(ended);
    match made {
        Err(reason) if !reason.contains(UNCONFIRMED) => Err(reason),
        _ => Ok(()),
    }
}
