//! Record every provider with one run timestamp before reporting safe names.

use std::path::Path;

use super::Env;
use super::readers;
use super::readings::{self, Reading};
use super::table::Table;
use crate::clock::Utc;

pub fn meter(table: &Table, city: &Path, env: &Env) -> i32 {
    let now = match Utc::now(env) {
        Ok(now) => now,
        Err(error) => {
            eprintln!("capacity: {error}");
            return 2;
        }
    };
    let readings: Vec<_> = table
        .providers
        .iter()
        .flat_map(|(provider, config)| {
            readers::read(&config.reader, config.socket.as_deref(), provider, env, now)
        })
        .collect();
    if readings::append(&table.dir(city), &readings, now).is_err() {
        eprintln!("capacity: could not write readings");
        return 1;
    }
    for reading in readings {
        match reading {
            Reading::Meter { meter, .. } => println!("recorded: {meter}"),
            Reading::Failure {
                provider, failure, ..
            } => println!("failed: {provider} {failure}"),
            Reading::Credit { provider, .. } => println!("recorded: {provider}"),
        }
    }
    0
}
