use std::collections::HashMap;
use std::ffi::OsString;
use std::fmt;
use std::path::Path;
use std::time::Duration;

use crate::clock::Utc;

pub mod acts;
pub mod backup;
pub mod bead;
mod list;
pub mod load;
pub mod open;
pub mod status;
pub mod store;

type Env = HashMap<OsString, OsString>;

pub(crate) struct Due {
    pub id: String,
    pub title: String,
    pub due_at: Utc,
}

/// Items whose own due time calls for a turn, from the liaison's store alone.
pub(crate) fn due(
    city: &Path,
    env: &Env,
    now: Utc,
    bound: Duration,
) -> Result<Option<Vec<Due>>, String> {
    let store = store::Store::at(city);
    if !store.exists() {
        return Ok(None);
    }
    let items = list::read_bounded(&store, env, bound).map_err(|error| error.to_string())?;
    Ok(Some(
        items
            .into_iter()
            .filter(|item| matches!(item.state, bead::State::Queued | bead::State::Waiting))
            .filter_map(|item| {
                let due_at = item.due.filter(|due| *due <= now)?;
                Some(Due {
                    id: item.id,
                    title: item.title,
                    due_at,
                })
            })
            .collect(),
    ))
}

#[derive(Debug)]
pub enum ItemError {
    Usage(String),
    Refused(String),
    Failed(String),
    NoStore,
}

impl ItemError {
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Failed(_) => 1,
            Self::Usage(_) => 2,
            Self::Refused(_) | Self::NoStore => 3,
        }
    }
}

impl fmt::Display for ItemError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) | Self::Refused(message) | Self::Failed(message) => {
                formatter.write_str(message)
            }
            Self::NoStore => formatter.write_str("the city has no liaison store. Run item init"),
        }
    }
}

impl std::error::Error for ItemError {}
