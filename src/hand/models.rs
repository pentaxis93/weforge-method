use serde_json::json;

use super::*;
use crate::models::start::{self, Choice};
use crate::supervisor_api::Api;

pub(super) struct NewHand {
    pub kind: String,
    pub choice: Choice,
    bead: Option<(String, bool)>,
}

pub(super) fn plan(
    args: &Args,
    city: &Path,
    target: &Target,
    existing: Option<&Value>,
    here: &Path,
    env: &Env,
) -> Result<Option<NewHand>, Stop> {
    let alias = &target.alias;
    let reason = args.change.reason().map_err(Stop::Refused)?;
    if args.moved.is_some() {
        return Err(Stop::Refused(
            "use --tier with --reason for a new hand".into(),
        ));
    }
    if existing.is_some() && (args.kind.is_some() || reason.is_some()) {
        return Err(Stop::Refused(format!(
            "{alias} has an open session. Attach without --kind, --on or --tier, or close it and start again"
        )));
    }
    let beads = alias_beads(args, city, alias, here, env)?;
    if beads.len() > 1 {
        return Err(Stop::Refused(format!(
            "{} beads are assigned to {alias}; a hand works one charge",
            beads.len()
        )));
    }
    let charge = beads.first();
    let works = charge_works(charge, args, city, alias, here, env)?;
    if let Some(session) = existing {
        let template = session["template"].as_str().unwrap_or_default();
        let remote = matches_role("hand", template.rsplit('/').next().unwrap_or(template))
            || crate::harness::ALL
                .iter()
                .any(|h| h.phone_reachable && template.ends_with(h.hand_template));
        if !remote && works == Some(Works::WithPerson) {
            return Err(Stop::Refused(format!(
                "{alias} needs Claude Remote Control for its charge. Run `gc session close {alias}` and start it again"
            )));
        }
        return Ok(None);
    }
    let phase = charge.and_then(|charge| phase_of(&charge.bead));
    let from_phase = phase.as_deref().and_then(kind_of_phase);
    let kind = match (from_phase, args.kind.as_deref()) {
        (Some(kind), None) | (None, Some(kind)) => kind,
        (Some(kind), Some(_)) => {
            return Err(Stop::Refused(format!(
                "the bead's phase gives kind {kind}; leave out --kind"
            )));
        }
        (None, None) => {
            return Err(Stop::Refused(format!(
                "no assigned phase gives a kind for {alias}; pass --kind"
            )));
        }
    };
    let bead =
        charge.and_then(|charge| Some((charge.bead["id"].as_str()?.to_owned(), charge.in_rig)));
    if reason.is_some() && bead.is_none() {
        return Err(Stop::Refused(format!(
            "assign a bead to {alias} before moving its model; the choice and reason go there"
        )));
    }
    let rig = if args.target == "city" {
        ""
    } else {
        &args.target
    };
    let (choice, _) = start::choose(
        city,
        rig,
        env,
        kind,
        &args.change,
        None,
        works != Some(Works::Alone),
    )
    .map_err(Stop::Refused)?;
    Ok(Some(NewHand {
        kind: kind.into(),
        choice,
        bead,
    }))
}

impl NewHand {
    pub(super) fn record(
        &self,
        args: &Args,
        city: &Path,
        here: &Path,
        env: &Env,
    ) -> Result<(), Stop> {
        let run = &self.choice.run;
        let line = format!("{} on {}", self.kind, run);
        if let Some((id, in_rig)) = &self.bead {
            let comment = format!(
                "Hand selection for {}: {line}{}",
                args.slug,
                self.choice
                    .reason
                    .as_ref()
                    .map(|reason| format!(". Move: {reason}"))
                    .unwrap_or_default()
            );
            let mut query = bead_store(args, *in_rig);
            query.extend(["comments", "add", id, &comment]);
            call(env, here, "gc", &gc_args(city, &query), &[])?;
        }
        say(&format!("kind: {line}"));
        Ok(())
    }

    pub(super) fn create(
        &self,
        args: &Args,
        city: &Path,
        target: &Target,
        env: &Env,
    ) -> Result<String, Stop> {
        let run = &self.choice.run;
        let mut options = serde_json::Map::new();
        if let Some(model) = &run.model {
            options.insert("model".into(), model.as_str().into());
        }
        if let Some(effort) = &run.effort {
            options.insert("effort".into(), effort.as_str().into());
        }
        if crate::harness::named(&run.harness).is_some_and(|h| h.phone_reachable) {
            options.insert(
                "name".into(),
                crate::launch::name(Some(&target.alias))
                    .map_err(Stop::Failed)?
                    .into(),
            );
        }
        let request = json!({
            "kind": "agent", "name": target.template, "alias": args.slug,
            "title": args.slug, "options": options,
        });
        let api = Api::for_city(city, env).map_err(|error| Stop::Failed(error.to_string()))?;
        let path = format!("/v0/city/{}/sessions", api.city());
        let (status, body) = api
            .post(&path, &request, Duration::from_secs(30))
            .map_err(|error| Stop::Failed(error.to_string()))?;
        let answer: Value = serde_json::from_str(&body).map_err(|_| {
            Stop::Failed(format!(
                "Gas City's session API returned HTTP {status} without a JSON response"
            ))
        })?;
        if status != 202 {
            let why = answer["message"]
                .as_str()
                .or_else(|| answer["detail"].as_str())
                .unwrap_or("check the template and its session options");
            return Err(Stop::Refused(format!(
                "Gas City did not create the hand (HTTP {status}): {why}"
            )));
        }
        answer["id"]
            .as_str()
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| Stop::Failed("Gas City returned no new hand session ID".into()))
    }
}
