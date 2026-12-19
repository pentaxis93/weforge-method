//! `stats`: what the packets and their misses add up to. Recall (what a
//! packet lacked) and precision (what it carried without use) are counted
//! apart and never summed: a packet that lacks nothing and carries too much,
//! and one that carries little and lacks much, are different failures.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use super::config::Config;
use super::ledger::packet_lines;
use super::miss::{Miss, misses};
use super::{Env, PacketError};
use crate::clock::Utc;

const SECONDS_PER_DAY: i64 = 86_400;

/// `days` days in seconds, saturating where the count is too large to hold.
fn window(days: u64) -> i64 {
    i64::try_from(days)
        .ok()
        .and_then(|days| days.checked_mul(SECONDS_PER_DAY))
        .unwrap_or(i64::MAX)
}

/// The filters of `stats`.
pub struct Args<'a> {
    /// Only the packets cut in the last `n` days.
    pub since_days: Option<u64>,
    /// Only the packets of this kind.
    pub kind: Option<&'a str>,
}

/// `<n>d` as a number of days.
pub fn parse_since(text: &str) -> Result<u64, PacketError> {
    text.strip_suffix('d')
        .filter(|days| !days.is_empty() && days.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|days| days.parse().ok())
        .ok_or_else(|| {
            PacketError::Usage(format!(
                "--since takes a number of days like 30d, not {text:?}"
            ))
        })
}

/// One packet's counts.
#[derive(Debug, PartialEq)]
pub struct PacketStats {
    pub packet: String,
    pub kind: String,
    pub files: u64,
    pub recall_misses: u64,
    pub precision_misses: u64,
}

impl PacketStats {
    /// The precision misses over the packet's files; none for a packet with
    /// no files.
    pub fn precision_ratio(&self) -> Option<f64> {
        (self.files > 0).then(|| self.precision_misses as f64 / self.files as f64)
    }
}

/// A cause and how widely it recurs.
#[derive(Debug, PartialEq)]
pub struct CauseStats {
    pub cause: String,
    pub packets: u64,
    pub misses: u64,
}

#[derive(Debug, PartialEq)]
pub struct Report {
    pub packets: Vec<PacketStats>,
    /// Recall misses by the material they lacked.
    pub recall_by_material: BTreeMap<String, u64>,
    /// Causes, most recurrent first (by the packets they recur in).
    pub causes: Vec<CauseStats>,
    pub open: Vec<Miss>,
}

pub fn run(env: &Env, config: &Config, args: &Args) -> Result<Report, PacketError> {
    let cutoff = match args.since_days {
        Some(days) => {
            let now = crate::clock::now(env)
                .map_err(|error| PacketError::Failed(format!("the clock: {error}")))?;
            Some((now, days))
        }
        None => None,
    };
    let kept = |line: &Value| {
        args.kind.is_none_or(|kind| line["kind"] == kind)
            && cutoff.is_none_or(|(now, days)| {
                line["cut_at"]
                    .as_str()
                    .and_then(|at| Utc::parse(at).ok())
                    .is_some_and(|at| now.since(at) <= window(days))
            })
    };
    let cuts: Vec<Value> = packet_lines(&config.dir)?
        .into_iter()
        .filter(|line| line["packet"].is_string() && kept(line))
        .collect();
    let in_scope: BTreeSet<&str> = cuts
        .iter()
        .filter_map(|line| line["packet"].as_str())
        .collect();
    let all = misses(&config.dir)?;
    let scoped: Vec<&Miss> = all
        .iter()
        .filter(|miss| in_scope.contains(miss.packet.as_str()))
        .collect();
    Ok(report(&cuts, &scoped))
}

fn report(cuts: &[Value], scoped: &[&Miss]) -> Report {
    let packets = cuts
        .iter()
        .map(|line| {
            let id = line["packet"].as_str().unwrap_or_default();
            let count = |recall: bool| {
                scoped
                    .iter()
                    .filter(|miss| miss.packet == id && miss.is_recall() == recall)
                    .count() as u64
            };
            PacketStats {
                packet: id.to_string(),
                kind: line["kind"].as_str().unwrap_or_default().to_string(),
                files: line["files_count"].as_u64().unwrap_or(0),
                recall_misses: count(true),
                precision_misses: count(false),
            }
        })
        .collect();

    let mut recall_by_material: BTreeMap<String, u64> = BTreeMap::new();
    for miss in scoped.iter().filter(|miss| miss.is_recall()) {
        *recall_by_material.entry(miss.material.clone()).or_default() += 1;
    }

    let mut by_cause: BTreeMap<&str, (BTreeSet<&str>, u64)> = BTreeMap::new();
    for miss in scoped {
        for cause in &miss.causes {
            let entry = by_cause.entry(cause).or_default();
            entry.0.insert(&miss.packet);
            entry.1 += 1;
        }
    }
    let mut causes: Vec<CauseStats> = by_cause
        .into_iter()
        .map(|(cause, (packets, misses))| CauseStats {
            cause: cause.to_string(),
            packets: packets.len() as u64,
            misses,
        })
        .collect();
    causes.sort_by(|a, b| {
        b.packets
            .cmp(&a.packets)
            .then_with(|| a.cause.cmp(&b.cause))
    });

    let open = scoped
        .iter()
        .filter(|miss| miss.is_open())
        .map(|miss| (*miss).clone())
        .collect();
    Report {
        packets,
        recall_by_material,
        causes,
        open,
    }
}

fn ratio(value: Option<f64>) -> String {
    value.map_or_else(|| "none".to_string(), |value| format!("{value:.2}"))
}

impl Report {
    /// The report as lines, each led by what it counts.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for packet in &self.packets {
            lines.push(format!(
                "packet {} {} files={} recall_misses={} precision_misses={} precision_ratio={}",
                packet.packet,
                packet.kind,
                packet.files,
                packet.recall_misses,
                packet.precision_misses,
                ratio(packet.precision_ratio())
            ));
        }
        for (material, count) in &self.recall_by_material {
            lines.push(format!("recall {material} {count}"));
        }
        for cause in &self.causes {
            lines.push(format!(
                "cause {} packets={} misses={}",
                cause.cause, cause.packets, cause.misses
            ));
        }
        for miss in &self.open {
            lines.push(format!(
                "open {} {} {} {} {}",
                miss.id, miss.packet, miss.kind, miss.material, miss.item
            ));
        }
        lines
    }

    /// The report as one object. No field sums recall and precision.
    pub fn to_json(&self) -> Value {
        json!({
            "packets": self.packets.iter().map(|packet| json!({
                "packet": packet.packet,
                "kind": packet.kind,
                "files": packet.files,
                "recall_misses": packet.recall_misses,
                "precision_misses": packet.precision_misses,
                "precision_ratio": packet.precision_ratio(),
            })).collect::<Vec<_>>(),
            "recall_by_material": self.recall_by_material,
            "causes": self.causes.iter().map(|cause| json!({
                "cause": cause.cause, "packets": cause.packets, "misses": cause.misses,
            })).collect::<Vec<_>>(),
            "open_misses": self.open.iter().map(|miss| json!({
                "miss": miss.id, "packet": miss.packet, "kind": miss.kind,
                "material": miss.material, "item": miss.item,
            })).collect::<Vec<_>>(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn miss(
        id: &str,
        packet: &str,
        kind: &str,
        material: &str,
        causes: &[&str],
        open: bool,
    ) -> Miss {
        Miss {
            id: id.into(),
            packet: packet.into(),
            at: String::new(),
            kind: kind.into(),
            source: String::new(),
            material: material.into(),
            item: "site:a".into(),
            causes: causes.iter().map(ToString::to_string).collect(),
            note: None,
            closed: (!open).then(|| "fixed".to_string()),
        }
    }

    #[test]
    fn since_takes_days_alone() {
        assert_eq!(parse_since("30d").unwrap(), 30);
        for bad in ["30", "d", "-3d", "3 d", "3h", ""] {
            assert_eq!(parse_since(bad).unwrap_err().exit_code(), 2, "{bad}");
        }
    }

    #[test]
    fn recall_and_precision_are_counted_apart_and_causes_ranked_by_packets() {
        let cuts = vec![
            json!({"packet": "pkt-a", "kind": "formulation", "files_count": 4}),
            json!({"packet": "pkt-b", "kind": "formulation", "files_count": 0}),
        ];
        let a = miss(
            "m1",
            "pkt-a",
            "recall",
            "rules",
            &["scan:deps", "config:packets"],
            true,
        );
        let b = miss(
            "m2",
            "pkt-a",
            "precision",
            "reading-list",
            &["select:matrix"],
            false,
        );
        let c = miss("m3", "pkt-b", "recall", "rules", &["scan:deps"], true);
        let report = report(&cuts, &[&a, &b, &c]);
        assert_eq!(report.packets[0].recall_misses, 1);
        assert_eq!(report.packets[0].precision_misses, 1);
        assert_eq!(report.packets[0].precision_ratio(), Some(0.25));
        assert_eq!(report.packets[1].precision_ratio(), None);
        assert_eq!(report.recall_by_material["rules"], 2);
        assert!(!report.recall_by_material.contains_key("reading-list"));
        assert_eq!(report.causes[0].cause, "scan:deps");
        assert_eq!((report.causes[0].packets, report.causes[0].misses), (2, 2));
        assert_eq!(report.causes[1].cause, "config:packets");
        assert_eq!(report.open.len(), 2);
        assert!(report.to_json().get("misses").is_none());
    }
}
