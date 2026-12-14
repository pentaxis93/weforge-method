use std::collections::HashMap;
use std::ffi::OsString;
use std::fmt;

pub mod acts;
pub mod backup;
pub mod bead;
mod list;
pub mod load;
pub mod open;
pub mod status;
pub mod store;

type Env = HashMap<OsString, OsString>;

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
