//! Resolve workflow ancestry and a build's change through a caller's store.

use serde_json::Value;
use std::collections::HashSet;

/// Explicit store access supplied by the wake or another workflow reader.
pub trait StoreRead {
    fn json(&self, args: &[&str]) -> Result<Value, String>;
    fn show(&self, id: &str, rigs: &Value) -> Result<Value, String>;
}

/// Follow item and publish roots to the build without exposing IDs in mail.
pub fn build_root(store: &dyn StoreRead, bead: &Value, rigs: &Value) -> Result<Value, String> {
    let mut id = text(&bead["metadata"], "gc.root_bead_id")
        .or_else(|| text(bead, "id"))
        .ok_or("failed bead has no root or ID")?
        .to_owned();
    let mut seen = HashSet::new();
    loop {
        if !seen.insert(id.clone()) {
            return Err("build ancestry contains a cycle".into());
        }
        let root = store.show(&id, rigs)?;
        let metadata = &root["metadata"];
        if let Some(drain) = text(metadata, "gc.drain_control_id") {
            if !seen.insert(drain.to_owned()) {
                return Err("build ancestry contains a cycle".into());
            }
            let control = store.show(drain, rigs)?;
            id = text(&control["metadata"], "gc.root_bead_id")
                .ok_or("drain control has no build root")?
                .to_owned();
        } else if let Some(caller) = text(metadata, "weforge.publish.caller_root") {
            id = caller.to_owned();
        } else {
            return Ok(root);
        }
    }
}

pub fn slug(store: &dyn StoreRead, root: &Value, rigs: &Value) -> Result<Option<String>, String> {
    if let Some(slug) = text(&root["metadata"], "weforge.publish.slug") {
        return Ok(Some(slug.to_owned()));
    }
    let Some(convoy) = text(&root["metadata"], "gc.input_convoy_id") else {
        return Ok(None);
    };
    let (rig, _) = rig_of(convoy, rigs)?;
    let members = store.json(&[
        "bd", "--rig", rig, "dep", "list", convoy, "--type", "tracks", "--json",
    ])?;
    let members = members
        .as_array()
        .ok_or("gc bd dep list did not return a list")?;
    let Some(first) = members.first() else {
        return Ok(None);
    };
    let task = store.show(text(first, "id").ok_or("convoy member has no ID")?, rigs)?;
    let labels = task["labels"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|label| !label.is_empty() && !label.starts_with("member:"))
        .collect::<Vec<_>>();
    Ok(match labels[..] {
        [slug] => Some(slug.to_owned()),
        _ => None,
    })
}

/// Return the store's name for commands and its readable name for mail.
pub fn rig_of<'a>(id: &str, listing: &'a Value) -> Result<(&'a str, &'a str), String> {
    let prefix = id.split('-').next().unwrap_or(id);
    let rigs = listing["rigs"]
        .as_array()
        .ok_or("gc rig list did not return rigs")?;
    let matches = rigs
        .iter()
        .filter(|rig| rig["prefix"].as_str() == Some(prefix))
        .collect::<Vec<_>>();
    let [rig] = matches[..] else {
        return Err("build prefix does not identify one rig".into());
    };
    let name = text(rig, "name").ok_or("rig has no name")?;
    Ok((
        name,
        if rig["hq"].as_bool() == Some(true) {
            "the city"
        } else {
            name
        },
    ))
}

fn text<'a>(value: &'a Value, name: &str) -> Option<&'a str> {
    value
        .get(name)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
}
