//! What ends a build, as the event log and the stores show it.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::workflow::{self, StoreRead};

/// How a closed bead may end a build.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum End {
    Closed,
    Failed,
}

/// The build that `bead`'s close ended, by its root, and whether it merged;
/// none where the close ends none.
pub(crate) fn build_of(
    store: &impl StoreRead,
    bead: &Value,
    end: End,
    rigs: &Value,
) -> Result<Option<(Value, bool)>, String> {
    let passed = bead["metadata"]["gc.outcome"] == "pass";
    Ok(Some(
        match (end, text(bead, "weforge.publish.caller_root")) {
            (End::Closed, Some(caller)) => {
                // The helper's close is the build's when the build's root has
                // closed failed; while it is open, its own close reports it.
                let build = store.show(caller, rigs)?;
                if build["status"] != "closed" || build["metadata"]["gc.outcome"] != "fail" {
                    return Ok(None);
                }
                let merged = passed && (has_merged_commit(bead) || has_merged_commit(&build));
                (build, merged)
            }
            (End::Closed, None) => {
                // The commit is recorded on the bead itself or on the publish
                // helper it names.
                let merged = passed
                    && match text(bead, "weforge.publish.helper_root") {
                        _ if has_merged_commit(bead) => true,
                        Some(helper) => has_merged_commit(&store.show(helper, rigs)?),
                        None => false,
                    };
                (bead.clone(), merged)
            }
            (End::Failed, _) => (workflow::build_root(store, bead, rigs)?, false),
        },
    ))
}

/// The bead a `bead.closed` event's payload holds, and how it may end a build;
/// none for a bead that ends none.
///
/// A build ends when its root closes, whatever outcome it closed with: merged
/// only where it passed with a recorded merge commit, failed on `fail`, and
/// closed otherwise. A publish helper's root is a build end too, when it closes
/// passing after its build's root closed failed on a park: that build's root
/// never closes again, so the helper's close is the only word of it.
pub(crate) fn closed_of(payload: &Value) -> Option<(&Value, End)> {
    let bead = payload.get("bead").unwrap_or(payload);
    let metadata = &bead["metadata"];
    if metadata.get("gc.attempt").is_some() {
        return None;
    }
    let workflow = metadata["gc.kind"] == "workflow";
    if metadata["gc.outcome"] == "fail" && (workflow || metadata.get("gc.root_bead_id").is_some()) {
        return Some((bead, End::Failed));
    }
    let top_root = workflow
        && metadata.get("gc.root_bead_id").is_none()
        && metadata.get("gc.drain_control_id").is_none();
    if !top_root {
        return None;
    }
    // A publish helper's own close matters only on pass (after a failed build
    // root) or on fail (caught above); a skipped or canceled helper is left to
    // its build root.
    if metadata.get("weforge.publish.caller_root").is_some() && metadata["gc.outcome"] != "pass" {
        return None;
    }
    Some((bead, End::Closed))
}

/// Whether `bead`'s metadata records a merged commit.
fn has_merged_commit(bead: &Value) -> bool {
    let metadata = &bead["metadata"];
    [
        "weforge.forge.merge.merged_commit",
        crate::wait::MERGED_COMMIT,
    ]
    .iter()
    .any(|key| metadata[key].as_str().is_some_and(crate::wait::is_commit))
}

fn text<'a>(bead: &'a Value, key: &str) -> Option<&'a str> {
    bead["metadata"][key]
        .as_str()
        .filter(|value| !value.is_empty())
}
