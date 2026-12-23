//! Read an approved plan's part and rearrange its text into build inputs.
//!
//! The pure reader and renderer accept text and an explicit context. The
//! command resolves that context, preserves upstream's creation record, and
//! delegates task and convoy creation to upstream's script.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::hand::Stop;
use crate::process;
use crate::wait::{self, Change, Entry, Scopes, Until};

/// How much a part asks of its builder, on the part's bead.
pub const WEIGHT: &str = "weforge.plan.weight";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormError(pub String);

impl fmt::Display for FormError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for FormError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    pub number: u32,
    pub repository: String,
    pub title: String,
    pub slug: String,
    /// Relative to the repository holding the plan, until the caller resolves it.
    pub spec_path: PathBuf,
    pub prose: String,
    /// The original numbered list, including continuation lines and spacing.
    pub requirements: String,
    pub tasks: Vec<Task>,
    /// `None` where the plan has no such line; empty where it says `nothing`.
    pub waits_on: Option<Vec<PartWait>>,
    pub weight: Option<Weight>,
}

/// One part that a part waits for, as its plan says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartWait {
    /// The change whose part it is, where it is not this plan's.
    pub slug: Option<String>,
    pub part: u32,
    pub until: Until,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weight {
    Routine,
    Complex,
}

impl Weight {
    pub fn name(self) -> &'static str {
        match self {
            Weight::Routine => "routine",
            Weight::Complex => "complex",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub number: String,
    pub title: String,
    /// The complete task section, with only `- [ ]` lines removed.
    pub brief: String,
    pub covers: Vec<u32>,
    pub verify: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spec {
    pub intent: String,
    pub non_goals: String,
}

#[derive(Debug, Clone)]
pub struct Context {
    pub slug: String,
    pub rig: String,
    pub rig_root: PathBuf,
    pub work_dir: PathBuf,
    pub spec_path: PathBuf,
    pub plan_path: PathBuf,
    pub priority: u8,
    /// A UTC RFC 3339 timestamp supplied by the caller.
    pub time: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Files {
    pub requirements_md: String,
    pub implementation_plan_md: String,
    pub tasks_md: String,
}

struct Line<'a> {
    start: usize,
    end: usize,
    text: &'a str,
    code: bool,
}

struct Heading<'a> {
    start: usize,
    end: usize,
    level: usize,
    text: &'a str,
}

// A fenced example can contain exactly the headings and field markers we read.
// Track fences before interpreting any of those lines as part of the plan.
fn lines(text: &str) -> Vec<Line<'_>> {
    let mut result = Vec::new();
    let mut offset = 0;
    let mut fence: Option<(u8, usize)> = None;
    for raw in text.split_inclusive('\n') {
        let text = raw.trim_end_matches(['\n', '\r']);
        let unindented = text.trim_start_matches(' ');
        let indentation = text.len() - unindented.len();
        let mut code = fence.is_some();
        if indentation <= 3 {
            let marker = unindented.as_bytes().first().copied().unwrap_or(0);
            let width = unindented
                .bytes()
                .take_while(|byte| *byte == marker)
                .count();
            if let Some((open_marker, open_width)) = fence {
                if marker == open_marker
                    && width >= open_width
                    && unindented[width..].trim().is_empty()
                {
                    fence = None;
                }
            } else if matches!(marker, b'`' | b'~') && width >= 3 {
                fence = Some((marker, width));
                code = true;
            }
        }
        result.push(Line {
            start: offset,
            end: offset + raw.len(),
            text,
            code,
        });
        offset += raw.len();
    }
    result
}

fn headings(text: &str) -> Vec<Heading<'_>> {
    lines(text)
        .into_iter()
        .filter_map(|line| {
            let level = line.text.bytes().take_while(|byte| *byte == b'#').count();
            if line.code || !(1..=6).contains(&level) || !line.text[level..].starts_with(' ') {
                return None;
            }
            Some(Heading {
                start: line.start,
                end: line.end,
                level,
                text: &line.text[level + 1..],
            })
        })
        .collect()
}

fn backticked(text: &str, marker: &str) -> Option<String> {
    for line in lines(text).into_iter().filter(|line| !line.code) {
        if let Some((_, value)) = line.text.split_once(marker) {
            let value = value.trim_start().strip_prefix('`')?.split_once('`')?.0;
            return (!value.is_empty()).then(|| value.to_owned());
        }
    }
    None
}

/// The **Waits on:** and **Weight:** lines of part `n`, read from `head`, the
/// part's text above its requirements and tasks.
fn order_lines(
    head: &str,
    n: u32,
    own: Option<&str>,
) -> Result<(Option<Vec<PartWait>>, Option<Weight>), FormError> {
    let all = lines(head);
    let value_of = |marker: &str| -> Result<Option<(usize, &str)>, FormError> {
        let mut found = all
            .iter()
            .enumerate()
            .filter(|(_, line)| !line.code)
            .filter_map(|(at, line)| Some((at, line.text.strip_prefix(marker)?)));
        let first = found.next();
        if found.next().is_some() {
            return Err(FormError(format!("part {n} has more than one {marker}")));
        }
        Ok(first)
    };
    let waits_on = match value_of("**Waits on:**")? {
        None => None,
        Some((at, first)) => {
            let mut value = first.to_owned();
            for line in all[at + 1..].iter().take_while(|line| {
                !line.code
                    && !line.text.trim().is_empty()
                    && !line.text.starts_with("**")
                    && !line.text.starts_with('#')
            }) {
                value.push(' ');
                value.push_str(line.text);
            }
            Some(part_waits(value.trim(), n, own)?)
        }
    };
    let weight = match value_of("**Weight:**")?.map(|(_, value)| value.trim()) {
        None => None,
        Some("routine") => Some(Weight::Routine),
        Some("complex") => Some(Weight::Complex),
        Some(other) => {
            return Err(FormError(format!(
                "part {n}'s **Weight:** is {other:?}, not routine or complex"
            )));
        }
    };
    Ok((waits_on, weight))
}

/// `nothing`, or `[<slug>] Part <n> merged|closed`, separated by commas.
fn part_waits(value: &str, n: u32, own: Option<&str>) -> Result<Vec<PartWait>, FormError> {
    if value == "nothing" {
        return Ok(Vec::new());
    }
    let mut waits = Vec::new();
    for item in value.split(',') {
        let wrong = || {
            FormError(format!(
                "part {n}'s **Waits on:** has {:?}, not nothing or `Part <n> merged` or `closed`",
                item.trim()
            ))
        };
        let words: Vec<&str> = item.split_whitespace().collect();
        let (slug, rest) = match words.as_slice() {
            [slug, rest @ ..] if rest.len() == 3 => (Some(*slug), rest),
            rest => (None, rest),
        };
        let ["Part", number, until] = rest else {
            return Err(wrong());
        };
        let until = match *until {
            "merged" => Until::Merged,
            "closed" => Until::Closed,
            _ => return Err(wrong()),
        };
        if !number.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(wrong());
        }
        let part = number.parse().map_err(|_| wrong())?;
        if slug.is_some_and(|slug| !is_slug(slug)) {
            return Err(wrong());
        }
        let wait = PartWait {
            slug: slug.filter(|slug| Some(*slug) != own).map(String::from),
            part,
            until,
        };
        if wait.slug.is_none() && wait.part == n {
            return Err(FormError(format!("part {n} waits on itself")));
        }
        if waits.contains(&wait) {
            return Err(FormError(format!(
                "part {n}'s **Waits on:** repeats {:?}",
                item.trim()
            )));
        }
        waits.push(wait);
    }
    Ok(waits)
}

fn is_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        && slug != "."
        && slug != ".."
}

/// Metadata belongs to the plan's header, not to an example in a task brief.
fn header<'a>(plan: &'a str, all: &[Heading<'_>]) -> &'a str {
    let end = all
        .iter()
        .find(|h| h.level == 3 && h.text.starts_with("Part "))
        .map_or(plan.len(), |h| h.start);
    &plan[..end]
}

/// The order between this plan's parts, from the **Waits on:** line of every
/// part, those that cannot be derived among them. A part of the plan that no
/// heading names, and a circle, are refused.
pub fn read_orders(plan: &str) -> Result<BTreeMap<u32, Vec<PartWait>>, FormError> {
    let all = headings(plan);
    let own = backticked(header(plan, &all), "Slug:");
    let mut named = BTreeSet::new();
    let mut orders = BTreeMap::new();
    for (at, heading) in all.iter().enumerate().filter(|(_, h)| h.level == 3) {
        let Some(number) = heading
            .text
            .strip_prefix("Part ")
            .and_then(|rest| rest.split_once(':'))
            .and_then(|(number, _)| number.parse::<u32>().ok())
        else {
            continue;
        };
        named.insert(number);
        // Up to the first task or deeper heading, and to the requirements.
        let end = all.get(at + 1).map_or(plan.len(), |next| next.start);
        let section = &plan[heading.end..end];
        let head = lines(section)
            .into_iter()
            .find(|line| !line.code && line.text == "**Requirements**")
            .map_or(section, |line| &section[..line.start]);
        if let (Some(waits), _) = order_lines(head, number, own.as_deref())? {
            orders.insert(number, waits);
        }
    }
    let own_parts = |waits: &[PartWait]| -> Vec<u32> {
        waits
            .iter()
            .filter(|wait| wait.slug.is_none())
            .map(|wait| wait.part)
            .collect()
    };
    for (number, waits) in &orders {
        if let Some(missing) = own_parts(waits).into_iter().find(|n| !named.contains(n)) {
            return Err(FormError(format!(
                "part {number} waits on part {missing}, which the plan does not name"
            )));
        }
    }
    // A part is clear once each part it waits for is; what never clears lies on
    // a circle or waits on one.
    let mut clear = BTreeSet::new();
    loop {
        let next: Vec<u32> = named
            .iter()
            .filter(|n| !clear.contains(*n))
            .filter(|n| {
                orders
                    .get(n)
                    .is_none_or(|waits| own_parts(waits).iter().all(|on| clear.contains(on)))
            })
            .copied()
            .collect();
        if next.is_empty() {
            break;
        }
        clear.extend(next);
    }
    let stuck: Vec<String> = named
        .difference(&clear)
        .map(|n| format!("part {n}"))
        .collect();
    if !stuck.is_empty() {
        return Err(FormError(format!(
            "the plan's parts wait on each other in a circle: {}",
            stuck.join(", ")
        )));
    }
    Ok(orders)
}

/// Read exactly the named part, refusing missing fields and broken task chains.
pub fn read_part(plan: &str, n: u32) -> Result<Part, FormError> {
    let all_headings = headings(plan);
    let prefix = format!("Part {n}:");
    let matches: Vec<_> = all_headings
        .iter()
        .filter(|h| h.level == 3 && h.text.starts_with(&prefix))
        .collect();
    let heading = match matches.as_slice() {
        [] => return Err(FormError(format!("no part {n}"))),
        [heading] => *heading,
        _ => return Err(FormError(format!("plan has more than one part {n}"))),
    };
    let (repository, title) = heading.text[prefix.len()..]
        .trim_start()
        .split_once(", ")
        .filter(|(repository, title)| !repository.is_empty() && !title.is_empty())
        .ok_or_else(|| FormError(format!("part {n} has no repository and title")))?;
    let end = all_headings
        .iter()
        .find(|h| h.start > heading.start && h.level <= 3)
        .map_or(plan.len(), |h| h.start);
    let body = &plan[heading.end..end];
    let task_headings: Vec<_> = all_headings
        .iter()
        .filter(|h| h.start >= heading.end && h.start < end && h.level == 4)
        .collect();
    let list_end = task_headings.first().map_or(end, |h| h.start);
    let requirements_line = lines(body)
        .into_iter()
        .find(|line| {
            !line.code && line.text == "**Requirements**" && heading.end + line.start < list_end
        })
        .ok_or_else(|| FormError(format!("part {n} has no **Requirements** list")))?;
    let requirements = &plan[heading.end + requirements_line.end..list_end];
    let mut requirement_numbers = BTreeSet::new();
    for line in lines(requirements).into_iter().filter(|line| !line.code) {
        if let Some((number, text)) = line.text.split_once(". ")
            && !number.is_empty()
            && number.bytes().all(|byte| byte.is_ascii_digit())
        {
            let number: u32 = number
                .parse()
                .map_err(|_| FormError(format!("part {n} has an invalid requirement number")))?;
            if number == 0 || text.is_empty() || !requirement_numbers.insert(number) {
                return Err(FormError(format!(
                    "part {n} has an invalid **Requirements** list"
                )));
            }
        }
    }
    if requirement_numbers.is_empty() {
        return Err(FormError(format!("part {n} has no **Requirements** list")));
    }
    if task_headings.is_empty() {
        return Err(FormError(format!("part {n} has no tasks")));
    }
    let mut tasks = Vec::new();
    for (index, task_heading) in task_headings.iter().enumerate() {
        let number = format!("{n}.{}", index + 1);
        let title = task_heading
            .text
            .strip_prefix(&format!("Task {number}: "))
            .filter(|s| !s.is_empty())
            .ok_or_else(|| FormError(format!("task numbers are not {n}.1, {n}.2, … in order")))?;
        let task_end = task_headings.get(index + 1).map_or(end, |h| h.start);
        let section = &plan[task_heading.start..task_end];
        let task_lines = lines(section);
        let covers_lines: Vec<_> = task_lines
            .iter()
            .filter(|line| !line.code && line.text.starts_with("**Covers:**"))
            .collect();
        let covers_text = match covers_lines.as_slice() {
            [line] => line.text.strip_prefix("**Covers:**").unwrap().trim(),
            [] => return Err(FormError(format!("task {number} names no **Covers:**"))),
            _ => {
                return Err(FormError(format!(
                    "task {number} has more than one **Covers:**"
                )));
            }
        };
        if covers_text.is_empty() {
            return Err(FormError(format!("task {number} names no **Covers:**")));
        }
        let mut covers = Vec::new();
        for token in covers_text.split(',') {
            let covered: u32 = token
                .trim()
                .parse()
                .map_err(|_| FormError(format!("task {number} has invalid **Covers:** numbers")))?;
            if !requirement_numbers.contains(&covered) {
                return Err(FormError(format!(
                    "task {number} covers {covered}, which the part does not list"
                )));
            }
            covers.push(covered);
        }
        let verify_start = task_lines
            .iter()
            .position(|line| !line.code && line.text.starts_with("Verify:"))
            .ok_or_else(|| FormError(format!("task {number} has no Verify: paragraph")))?;
        let verify_end = task_lines
            .iter()
            .skip(verify_start + 1)
            .find(|line| line.text.trim().is_empty())
            .map_or(section.len(), |line| line.start);
        let verify = section[task_lines[verify_start].start..verify_end]
            .trim_end_matches(['\r', '\n'])
            .to_owned();
        let brief = section
            .split_inclusive('\n')
            .filter(|line| !line.starts_with("- [ ]"))
            .collect();
        tasks.push(Task {
            number,
            title: title.to_owned(),
            brief,
            covers,
            verify,
        });
    }
    let header = header(plan, &all_headings);
    let slug =
        backticked(header, "Slug:").ok_or_else(|| FormError("plan names no Slug:".into()))?;
    let spec_path = backticked(header, "**Spec:**")
        .ok_or_else(|| FormError("plan names no **Spec:** path".into()))?;
    let (waits_on, weight) = order_lines(&body[..requirements_line.start], n, Some(&slug))?;
    Ok(Part {
        number: n,
        repository: repository.to_owned(),
        title: title.to_owned(),
        slug,
        spec_path: spec_path.into(),
        prose: body[..requirements_line.start].into(),
        requirements: requirements.into(),
        tasks,
        waits_on,
        weight,
    })
}

/// Read the spec's Intent and Non-goals sections without rewriting their text.
pub fn read_spec(spec: &str) -> Result<Spec, FormError> {
    fn section(spec: &str, title: &str) -> Result<String, FormError> {
        let all = headings(spec);
        let matches: Vec<_> = all
            .iter()
            .filter(|h| h.level == 2 && h.text == title)
            .collect();
        let h = match matches.as_slice() {
            [] => return Err(FormError(format!("spec has no ## {title} section"))),
            [h] => *h,
            _ => {
                return Err(FormError(format!(
                    "spec has more than one ## {title} section"
                )));
            }
        };
        let end = all
            .iter()
            .find(|next| next.start > h.start && next.level <= 2)
            .map_or(spec.len(), |next| next.start);
        Ok(spec[h.end..end].to_owned())
    }
    Ok(Spec {
        intent: section(spec, "Intent")?,
        non_goals: section(spec, "Non-goals")?,
    })
}

fn scalar(text: &str) -> String {
    serde_json::to_string(text).expect("a string always serializes as JSON")
}

fn front_matter(context: &Context, phase: &str, references: &[(&str, PathBuf)]) -> String {
    let mut result = format!(
        "---\nplan_slug: {}\nphase: {}\nrig: {}\nrig_root: {}\nartifact_root: {}\n",
        scalar(&context.slug),
        phase,
        scalar(&context.rig),
        scalar(&context.rig_root.to_string_lossy()),
        scalar(&context.work_dir.to_string_lossy())
    );
    for (key, path) in references {
        result.push_str(&format!("{key}: {}\n", scalar(&path.to_string_lossy())));
    }
    result.push_str(&format!(
        "status: approved\ncreated_at: {}\nupdated_at: {}\n---\n",
        scalar(&context.time),
        scalar(&context.time)
    ));
    result
}

fn section(output: &mut String, title: &str, text: &str) {
    output.push_str(&format!("## {title}\n"));
    output.push_str(text);
    if !output.ends_with('\n') {
        output.push('\n');
    }
}

/// Render the Decisions' three-file layout with no filesystem or process access.
///
/// All paths in `context` must already be absolute. The caller resolves them;
/// rendering must not guess a working directory from the process environment.
///
/// # Panics
///
/// Panics if any context path is relative.
pub fn render(part: &Part, spec: &Spec, context: &Context) -> Files {
    for path in [
        &context.rig_root,
        &context.work_dir,
        &context.spec_path,
        &context.plan_path,
    ] {
        assert!(
            path.is_absolute(),
            "derive render requires absolute context paths"
        );
    }
    let mut requirements_md = front_matter(context, "requirements", &[]);
    requirements_md.push_str(&format!("\n# Requirements: {}\n\n", part.title));
    section(&mut requirements_md, "Problem Statement", &spec.intent);
    section(&mut requirements_md, "Solution", &part.prose);
    section(&mut requirements_md, "User Stories", &part.requirements);
    section(&mut requirements_md, "Out Of Scope", &spec.non_goals);
    section(
        &mut requirements_md,
        "Other Notes",
        &format!(
            "\nSpec: {}. Plan: {}, Part {}.\n",
            context.spec_path.display(),
            context.plan_path.display(),
            part.number
        ),
    );

    let requirements_file = context.work_dir.join("requirements.md");
    let mut implementation_plan_md = front_matter(
        context,
        "implementation-plan",
        &[("requirements_file", requirements_file.clone())],
    );
    implementation_plan_md.push_str(&format!("\n# Implementation Plan: {}\n\n", part.title));
    section(&mut implementation_plan_md, "Summary", &part.prose);
    section(
        &mut implementation_plan_md,
        "Current System",
        "\nAs each task's brief describes it.\n\n",
    );
    let mut proposed = String::from("\n");
    let mut testing = String::from("\n");
    for task in &part.tasks {
        let covers = task
            .covers
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        proposed.push_str(&format!(
            "Task {}: {} (requirements {covers})\n",
            task.number, task.title
        ));
        testing.push_str(&format!("Task {}:\n\n{}\n\n", task.number, task.verify));
    }
    proposed.push('\n');
    section(
        &mut implementation_plan_md,
        "Proposed Implementation",
        &proposed,
    );
    section(&mut implementation_plan_md, "Testing", &testing);
    section(
        &mut implementation_plan_md,
        "Rollout",
        "\nOne convoy of the part's tasks in order, slung through the city's continuation; publish merges it through the forge.\n\n",
    );
    section(
        &mut implementation_plan_md,
        "Open Questions",
        &format!(
            "\nThe approved plan, {}, Part {}, leaves none open.\n",
            context.plan_path.display(),
            part.number
        ),
    );

    let beads: Vec<_> = part
        .tasks
        .iter()
        .enumerate()
        .map(|(index, task)| {
            let dependencies: Vec<_> = index
                .checked_sub(1)
                .map(|previous| part.tasks[previous].number.clone())
                .into_iter()
                .collect();
            json!({
                "key": task.number,
                "title": task.title,
                "type": "task",
                "priority": context.priority,
                "description": task.brief,
                "dependencies": dependencies
            })
        })
        .collect();
    let payload = json!({
        "target_rig": context.rig,
        "labels": [context.slug],
        "convoys": [{
            "key": format!("part-{}", part.number),
            "title": format!("{}: {} ({})", part.repository, part.title, context.slug),
            "description": part.prose,
            "beads": beads
        }]
    });
    let mut tasks_md = front_matter(
        context,
        "tasks",
        &[
            ("requirements_file", requirements_file),
            (
                "implementation_plan_file",
                context.work_dir.join("implementation-plan.md"),
            ),
        ],
    );
    tasks_md.push_str(&format!(
        "\n# Tasks: {}\n\n## Bead Creation Payload\n\n```yaml\n{}\n```\n",
        part.title,
        serde_json::to_string_pretty(&payload).expect("the payload contains only JSON values")
    ));
    Files {
        requirements_md,
        implementation_plan_md,
        tasks_md,
    }
}

/// Arguments to the command half of derive. The text reader and renderer above
/// remain independent of the filesystem, process environment and store.
pub struct Args {
    pub plan: PathBuf,
    pub part: u32,
    pub city: Option<PathBuf>,
    pub dry_run: bool,
}

type Env = HashMap<OsString, OsString>;

enum Error {
    Refused(String),
    Failed(String),
}

impl From<FormError> for Error {
    fn from(error: FormError) -> Self {
        Self::Refused(error.to_string())
    }
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self::Failed(error.to_string())
    }
}

impl From<Stop> for Error {
    fn from(stop: Stop) -> Self {
        match stop {
            Stop::Refused(message) => Self::Refused(message),
            Stop::Failed(message) => Self::Failed(message),
        }
    }
}

impl From<process::CommandError> for Error {
    fn from(error: process::CommandError) -> Self {
        Self::Failed(error.to_string())
    }
}

/// Execute derive, returning 0 on success, 1 for a failed child or write, and 2
/// for an input or store state that cannot be interpreted without guessing.
pub fn run(args: Args, env: &Env) -> i32 {
    match derive(&args, env) {
        Ok(output) => {
            print!("{output}");
            0
        }
        Err(Error::Refused(message)) => {
            eprintln!("derive: {message}");
            2
        }
        Err(Error::Failed(message)) => {
            eprintln!("derive: {message}");
            1
        }
    }
}

struct DeriveGc<'a> {
    city: &'a Path,
    here: &'a Path,
    rig: &'a str,
    env: &'a Env,
}

impl DeriveGc<'_> {
    fn call(&self, rest: &[&str]) -> Result<String, Error> {
        let mut args = vec![OsString::from("--city"), self.city.into()];
        args.extend(rest.iter().map(OsString::from));
        Ok(process::run(OsStr::new("gc"), &args, self.here, self.env, &[])?.stdout)
    }

    fn json(&self, rest: &[&str]) -> Result<Value, Error> {
        serde_json::from_str(&self.call(rest)?)
            .map_err(|error| Error::Failed(format!("gc {}: {error}", rest.join(" "))))
    }

    fn bd(&self, rest: &[&str]) -> Result<String, Error> {
        let mut args = vec!["bd", "--rig", self.rig];
        args.extend(rest);
        self.call(&args)
    }

    fn show(&self, id: &str) -> Result<Value, Error> {
        let value: Value = serde_json::from_str(&self.bd(&["show", id, "--json"])?)
            .map_err(|error| Error::Failed(format!("gc bd show {id}: {error}")))?;
        if value.is_object() {
            return Ok(value);
        }
        match value.as_array().map(Vec::as_slice) {
            Some([bead]) => Ok(bead.clone()),
            _ => Err(Error::Refused(format!("expected one task for {id}"))),
        }
    }
}

/// Whether a bead is the part numbered `part`. A part made by hand holds the
/// number bd stored, a part derive made the string; both name the same part.
fn is_part(bead: &Value, part: u32) -> bool {
    match &bead["metadata"]["weforge.plan.part"] {
        Value::String(text) => *text == part.to_string(),
        Value::Number(value) => value.as_u64() == Some(u64::from(part)),
        _ => false,
    }
}

/// The beads that a plan's **Waits on:** line names, and the parts it names
/// that no store holds. A part is the one bead with its change's slug and its
/// number, closed ones included, in a rig's scope, or in the city's beneath the
/// change's epic.
fn resolve(
    gc: &DeriveGc,
    rigs: &[Value],
    slug: &str,
    epic: &str,
    waits: &[PartWait],
) -> Result<(Vec<Entry>, Vec<String>), Error> {
    let mut changes: BTreeMap<&str, Vec<Value>> = BTreeMap::new();
    let mut entries = Vec::new();
    let mut missing = Vec::new();
    for wait in waits {
        let change = wait.slug.as_deref().unwrap_or(slug);
        if !changes.contains_key(change) {
            let epic = match &wait.slug {
                None => epic.to_owned(),
                Some(other) => {
                    // A change may be done with and its epic closed. Of
                    // several epics with the slug, the one not closed is it.
                    let epics = gc.json(&[
                        "bd",
                        "list",
                        "--label",
                        other,
                        "-t",
                        "epic",
                        "--no-parent",
                        "--all",
                        "--json",
                    ])?;
                    let epics = rows(&epics)?;
                    let open: Vec<_> = epics
                        .iter()
                        .filter(|epic| field(epic, "status") != "closed")
                        .collect();
                    match (open.as_slice(), epics) {
                        ([epic], _) => id_of(epic)?.to_owned(),
                        ([], [epic]) => id_of(epic)?.to_owned(),
                        _ => String::new(),
                    }
                }
            };
            let mut beads = Vec::new();
            let scopes = std::iter::once(None).chain(
                rigs.iter()
                    .filter(|rig| rig["hq"].as_bool() != Some(true))
                    .map(|rig| Some(field(rig, "name"))),
            );
            for scope in scopes {
                let mut args = crate::workflow::bd(scope);
                args.extend(["list", "--label", change, "--all", "--json", "-n", "0"]);
                let listed = gc.json(&args)?;
                beads.extend(
                    rows(&listed)?
                        .iter()
                        .filter(|bead| {
                            scope.is_some() || (!epic.is_empty() && field(bead, "parent") == epic)
                        })
                        .cloned(),
                );
            }
            changes.insert(change, beads);
        }
        let matches: Vec<_> = changes[change]
            .iter()
            .filter(|bead| is_part(bead, wait.part))
            .collect();
        let named = match &wait.slug {
            Some(other) => format!("{other} part {}", wait.part),
            None => format!("part {}", wait.part),
        };
        match matches.as_slice() {
            [bead] => entries.push(Entry {
                bead: id_of(bead)?.to_owned(),
                until: wait.until,
            }),
            [] => missing.push(named),
            _ => {
                return Err(Error::Refused(format!("several beads are {named}")));
            }
        }
    }
    Ok((entries, missing))
}

/// Whether the key holds the same entries as the plan gives, in any order.
fn same_order(held: &Value, entries: &[Entry]) -> bool {
    let bead = json!({"metadata": {wait::FOR: held}});
    matches!(
        wait::waits_for(&bead),
        Ok(Some(held)) if held.len() == entries.len()
            && entries.iter().all(|entry| held.contains(entry))
    )
}

fn read_input(path: &Path) -> Result<String, Error> {
    fs::read_to_string(path)
        .map_err(|error| Error::Refused(format!("cannot read {}: {error}", path.display())))
}

fn absolute_input(path: &Path) -> Result<PathBuf, Error> {
    path.canonicalize()
        .map_err(|error| Error::Refused(format!("cannot resolve {}: {error}", path.display())))
}

fn rows(value: &Value) -> Result<&[Value], Error> {
    value
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| Error::Failed("expected a JSON list".into()))
}

fn field<'a>(value: &'a Value, name: &str) -> &'a str {
    value[name].as_str().unwrap_or("")
}

fn id_of(value: &Value) -> Result<&str, Error> {
    let id = field(value, "id");
    if id.is_empty() {
        Err(Error::Refused("a bead has no ID".into()))
    } else {
        Ok(id)
    }
}

/// Keep upstream's creation record across a fresh rendering. Store raw front
/// matter lines: PyYAML may quote a value that our original renderer did not.
#[derive(Clone, Default)]
struct Created {
    status: Option<String>,
    at: Option<String>,
    section: String,
    ids: BTreeMap<String, String>,
}

impl Created {
    fn read(text: &str) -> Self {
        let mut record = Self::default();
        if let Some(front) = text
            .strip_prefix("---\n")
            .and_then(|s| s.split_once("\n---").map(|(front, _)| front))
        {
            for line in front.lines() {
                if line.starts_with("status:") {
                    record.status = Some(line.to_owned());
                }
                if line.starts_with("created_beads_at:") {
                    record.at = Some(line.to_owned());
                }
            }
        }
        let all = headings(text);
        if let Some(h) = all
            .iter()
            .find(|h| h.level == 2 && h.text == "Created Beads")
        {
            let end = all
                .iter()
                .find(|next| next.start > h.start && next.level <= 2)
                .map_or(text.len(), |next| next.start);
            record.section = text[h.start..end].to_owned();
            for line in record.section.lines().filter(|line| line.starts_with('|')) {
                let cells: Vec<_> = line
                    .trim()
                    .trim_matches('|')
                    .split('|')
                    .map(str::trim)
                    .collect();
                if cells.len() < 2
                    || cells[0] == "Key"
                    || cells[0].bytes().all(|b| b == b'-' || b == b':')
                {
                    continue;
                }
                let id = if cells.len() >= 4 { cells[2] } else { cells[1] };
                if !cells[0].is_empty() && !id.is_empty() {
                    record.ids.insert(cells[0].to_owned(), id.to_owned());
                }
            }
        }
        record
    }

    fn created(&self) -> bool {
        self.status
            .as_deref()
            .and_then(|line| line.split_once(':'))
            .is_some_and(|(_, value)| value.trim().trim_matches(['\'', '"']) == "created")
    }

    fn carry(&self, mut text: String) -> String {
        if let Some(status) = &self.status {
            text = text.replacen("status: approved", status, 1);
        }
        if let Some(at) = &self.at {
            let end = text[4..].find("\n---").expect("rendered front matter") + 4;
            text.insert_str(end, &format!("\n{at}"));
        }
        if !self.section.is_empty() {
            text.push_str(&format!("\n{}", self.section));
        }
        text
    }
}

fn derive(args: &Args, env: &Env) -> Result<String, Error> {
    let city = args
        .city
        .clone()
        .or_else(|| {
            env.get(OsStr::new("GC_CITY"))
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
        })
        .ok_or_else(|| Error::Refused("pass --city or set GC_CITY".into()))?;
    let city = absolute_input(&city)?;
    let plan_path = absolute_input(&args.plan)?;
    let plan = read_input(&plan_path)?;
    let part = read_part(&plan, args.part)?;
    // The plan's own parts are checked by themselves, before any store is read.
    read_orders(&plan)?;
    if !is_slug(&part.slug) {
        return Err(Error::Refused(
            "the plan's slug is not a directory name".into(),
        ));
    }
    let root = process::run(
        OsStr::new("git"),
        &["rev-parse".into(), "--show-toplevel".into()],
        plan_path.parent().expect("absolute file's parent"),
        env,
        &[],
    )?;
    let repository = absolute_input(Path::new(root.stdout.trim()))?;
    let spec_path = absolute_input(&repository.join(&part.spec_path))?;
    let spec = read_spec(&read_input(&spec_path)?)?;
    let mut gc = DeriveGc {
        city: &city,
        here: &repository,
        rig: &part.repository,
        env,
    };
    let listing = crate::rigs::listing_or(gc.city, || gc.json(&["rig", "list", "--json"]))?;
    let rigs = rows(listing.get("rigs").unwrap_or(&listing))?;
    let matches: Vec<_> = rigs
        .iter()
        .filter(|rig| field(rig, "name") == part.repository)
        .collect();
    let rig = match matches.as_slice() {
        [rig] => *rig,
        [] => {
            return Err(Error::Refused(format!(
                "{} is not a rig; upstream's script makes beads in a rig's scope alone",
                part.repository
            )));
        }
        _ => {
            return Err(Error::Refused(format!(
                "several rigs are named {}",
                part.repository
            )));
        }
    };
    let epics = gc.json(&[
        "bd",
        "list",
        "--label",
        &part.slug,
        "-t",
        "epic",
        "--no-parent",
        "--json",
    ])?;
    let epic = match rows(&epics)? {
        [epic] => epic,
        _ => {
            return Err(Error::Refused(format!(
                "expected exactly one feature epic for {}",
                part.slug
            )));
        }
    };
    let priority = epic["priority"]
        .as_u64()
        .filter(|p| *p <= 4)
        .ok_or_else(|| Error::Refused("feature epic has no valid priority".into()))?
        as u8;
    let member = format!("member:{}", part.repository);
    let parts: Value = serde_json::from_str(&gc.bd(&[
        "list", "--label", &part.slug, "--label", &member, "-t", "epic", "--all", "--json",
    ])?)
    .map_err(|error| Error::Failed(format!("part list: {error}")))?;
    let number = part.number.to_string();
    let matches: Vec<_> = rows(&parts)?
        .iter()
        .filter(|bead| is_part(bead, part.number))
        .collect();
    let existing = match matches.as_slice() {
        // A superseded part can still have a Created Beads table on disk.
        // Reusing its keys would assign the amended plan to closed tasks.
        [bead] if bead["status"] == "closed" => {
            return Err(Error::Refused(format!(
                "part {} is closed and its tasks cannot be reused",
                part.number
            )));
        }
        [bead] => Some(*bead),
        [] => None,
        _ => {
            return Err(Error::Refused(format!(
                "several epics match part {}",
                part.number
            )));
        }
    };
    let existing_id = existing.map(id_of).transpose()?;

    // What the plan says of the part's order and weight, checked before any
    // write. A key that is there is left as it is, since the Mayor may have
    // mended it.
    let held = |key: &str| existing.and_then(|bead| bead["metadata"].get(key));
    let mut report = Vec::new();
    let mut left = Vec::new();
    let mut scopes = None;
    let mut order: Option<(Vec<Entry>, Change)> = None;
    if let Some(waits) = &part.waits_on {
        let epic_id = id_of(epic)?;
        let (entries, missing) = resolve(&gc, rigs, &part.slug, epic_id, waits)?;
        if !missing.is_empty() && !args.dry_run {
            return Err(Error::Refused(format!(
                "{} not made yet: make each part that part {} waits on first",
                missing.join(" and ") + if missing.len() == 1 { " is" } else { " are" },
                part.number
            )));
        }
        for name in &missing {
            report.push(format!("waits on: {name}, not made yet"));
        }
        match held(wait::FOR) {
            Some(value) => {
                if !missing.is_empty() || !same_order(value, &entries) {
                    left.push(format!("left: part {} {}", part.number, wait::FOR));
                }
            }
            None => {
                let mut checked =
                    Scopes::new(env, &repository, city.clone(), json!({"rigs": rigs}));
                let change = match existing_id {
                    Some(id) => checked.check(id, &entries)?,
                    None => checked.check_new(&part.repository, &entries)?,
                };
                scopes = Some(checked);
                order = Some((entries, change));
            }
        }
    }
    let weight = match (part.weight, held(WEIGHT)) {
        (Some(weight), None) => Some(weight.name()),
        (Some(weight), Some(value)) => {
            if value.as_str() != Some(weight.name()) {
                left.push(format!("left: part {} {WEIGHT}", part.number));
            }
            None
        }
        (None, _) => None,
    };

    let part_id = match existing_id {
        Some(id) => Some(id.to_owned()),
        None if args.dry_run => None,
        None => {
            let title = format!("{}: {} ({})", part.repository, part.title, part.slug);
            let mut metadata = json!({"weforge.plan.part": number});
            if let Some(weight) = weight {
                metadata[WEIGHT] = weight.into();
            }
            let metadata = metadata.to_string();
            let id = gc.bd(&[
                "create",
                &title,
                "-t",
                "epic",
                "-l",
                &part.slug,
                "-l",
                &member,
                "-p",
                &priority.to_string(),
                "-d",
                &part.prose,
                "--metadata",
                &metadata,
                "--silent",
            ])?;
            let id = id.trim();
            if id.is_empty() {
                return Err(Error::Failed("part create returned no ID".into()));
            }
            Some(id.to_owned())
        }
    };
    if args.dry_run {
        if let Some((_, change)) = &order {
            report.extend(change.add.iter().map(|on| format!("would link: {on}")));
            report.push(format!("would record: {}", wait::FOR));
        }
        if weight.is_some() {
            report.push(format!("would record: {WEIGHT}"));
        }
    } else {
        let id = part_id.as_deref().expect("real run's part");
        if let Some(weight) = weight {
            // A new part took it as it was made.
            if existing_id.is_some() {
                gc.bd(&[
                    "update",
                    id,
                    "--set-metadata",
                    &format!("{WEIGHT}={weight}"),
                ])?;
            }
            report.push(format!("recorded: {WEIGHT}"));
        }
        if let (Some(scopes), Some((entries, mut change))) = (scopes.as_mut(), order) {
            // The part is there now, to be checked as any bead is.
            if existing_id.is_none() {
                change = scopes.check(id, &entries)?;
            }
            scopes.write(id, &change, &mut |line| report.push(line.to_owned()))?;
        }
    }
    report.append(&mut left);
    let rig_root = absolute_input(Path::new(field(rig, "path")))?;
    let worktrees = absolute_input(&rig_root.join("worktrees"))?;
    if !worktrees.is_dir() {
        return Err(Error::Refused("the rig has no worktrees directory".into()));
    }
    let work = worktrees.join(format!("weforge-build.{}.{}", part.slug, part.number));
    if !args.dry_run {
        fs::create_dir_all(&work)?;
    }
    let work = if work.exists() {
        absolute_input(&work)?
    } else {
        work
    };
    let tasks_path = work.join("tasks.md");
    let before = match fs::read_to_string(&tasks_path) {
        Ok(text) => Created::read(&text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Created::default(),
        Err(error) => return Err(error.into()),
    };
    let after = if args.dry_run {
        before.clone()
    } else {
        let files = render(
            &part,
            &spec,
            &Context {
                slug: part.slug.clone(),
                rig: part.repository.clone(),
                rig_root,
                work_dir: work.clone(),
                spec_path,
                plan_path,
                priority,
                time: crate::clock::now(env)
                    .map_err(|error| Error::Failed(error.to_string()))?
                    .to_string(),
            },
        );
        fs::write(work.join("requirements.md"), files.requirements_md)?;
        fs::write(
            work.join("implementation-plan.md"),
            files.implementation_plan_md,
        )?;
        fs::write(&tasks_path, before.carry(files.tasks_md))?;
        let formula = gc.json(&["formula", "show", "build-from-convoy", "--json"])?;
        let script = formula["search_paths"].as_array().into_iter().flatten().filter_map(Value::as_str)
            .map(|path| Path::new(path).join("../assets/scripts/create_beads_from_tasks.py"))
            .find(|path| path.is_file()).ok_or_else(|| Error::Refused("upstream's create_beads_from_tasks.py script cannot be found in formula search_paths".into()))?;
        let script = absolute_input(&script)?;
        gc.here = &work;
        for dry in [true, false] {
            let mut script_args = vec![
                script.clone().into_os_string(),
                tasks_path.clone().into_os_string(),
                "--city".into(),
                city.clone().into_os_string(),
            ];
            if dry {
                script_args.push("--dry-run".into());
            }
            if before.created() {
                script_args.push("--force".into());
            }
            let python = env
                .get(OsStr::new("WEFORGE_PYTHON"))
                .map(OsString::as_os_str)
                .unwrap_or(OsStr::new("python3"));
            process::run(python, &script_args, &work, env, &[])?;
        }
        Created::read(&read_input(&tasks_path)?)
    };
    let convoy_key = format!("part-{}", part.number);
    let convoy = after
        .ids
        .get(&convoy_key)
        .map(String::as_str)
        .or(args.dry_run.then_some("would be made"))
        .ok_or_else(|| Error::Refused("upstream's Created Beads table names no convoy".into()))?;
    let mut output = format!(
        "part: {}\nconvoy: {convoy}\n",
        part_id.as_deref().unwrap_or("would be made")
    );
    for line in &report {
        output.push_str(&format!("{line}\n"));
    }
    for task in &part.tasks {
        let Some(id) = after.ids.get(&task.number) else {
            if args.dry_run {
                output.push_str(&format!("made: {} would be made\n", task.number));
                continue;
            }
            return Err(Error::Refused(format!(
                "Created Beads table names no task {}",
                task.number
            )));
        };
        let bead = gc.show(id)?;
        if field(&bead, "parent").is_empty() {
            if args.dry_run {
                output.push_str(&format!("would parent: {} {id}\n", task.number));
            } else {
                gc.bd(&[
                    "update",
                    id,
                    "--parent",
                    part_id.as_deref().expect("real run's part"),
                ])?;
            }
        }
        if !before.ids.contains_key(&task.number) {
            output.push_str(&format!("made: {} {id}\n", task.number));
        } else if field(&bead, "description") != task.brief {
            if field(&bead, "status") == "open" && field(&bead, "assignee").is_empty() {
                if !args.dry_run {
                    gc.bd(&["update", id, "--description", &task.brief])?;
                }
                output.push_str(&format!(
                    "rewrote: {} {id}{}\n",
                    task.number,
                    if args.dry_run { " would rewrite" } else { "" }
                ));
            } else {
                output.push_str(&format!("left: {} {id} claimed\n", task.number));
            }
        }
    }
    for (key, id) in &before.ids {
        if key != &convoy_key && !part.tasks.iter().any(|task| &task.number == key) {
            output.push_str(&format!("removed: {key} {id}\n"));
        }
    }
    output.push_str(&format!("rig: {}\nvar: artifact_root={}/\nvar: requirements_path={}/requirements.md\nvar: plan_path={}/implementation-plan.md\nvar: decomposition_path={}/tasks.md\nvar: interaction_mode=autonomous\nvar: push=true\nvar: open_pr=true\n", part.repository, work.display(), work.display(), work.display(), work.display()));
    Ok(output)
}
