//! Machine update-run model: v1
//! `packages/koko-client/src/updateRun.ts` at `a29d4c6`
//! ported rule for rule, plus the spoken summary from
//! `apps/gpuix/src/settings/machineUpdatesModel.ts`.
//! "Update all machines" begins an optimistic `checking`
//! row per member before the request; the daemon's
//! started/skipped answer accepts into it, and every
//! `network.status` fold reconciles rows against each
//! member's `update` report until they land updated /
//! failed / skipped. Rows persist device-locally
//! (`machine-updates.json`, v1) so a restart mid-update
//! still shows the run; restored rows older than
//! [`RESTORE_MAX_AGE_MS`] are not current. Acceptance
//! never means completion: a legacy member (no
//! `update.progress.v1`) keeps its one-shot
//! "Update started".

use serde_json::{Value, json};

use crate::machines_rpc::UpdateAllResult;

/// Restored runs older than this are not shown as
/// current (v1 `RESTORE_MAX_AGE_MS`).
pub const RESTORE_MAX_AGE_MS: i64 = 15 * 60 * 1000;

/// One member's daemon update report (v1 `DaemonUpdate`,
/// `network.status` `members[].update` and the
/// `daemon_update.run` answer).
#[derive(Debug, Clone, PartialEq)]
pub struct DaemonUpdate {
    /// Attempt identity; absent on older daemons.
    pub update_id: Option<String>,
    /// Version this attempt is reaching for.
    pub target_version: Option<String>,
    /// Download progress 0–100 while downloading.
    pub download_percent: Option<f64>,
    /// Running thread holding the update back.
    pub busy_thread: Option<String>,
    /// Raw status word: not_checked / checking / current /
    /// available / waiting / updating / restarting /
    /// unsupported / failed.
    pub status: String,
    /// The daemon's sentence (unsupported guidance etc.).
    pub message: String,
    /// Version the daemon reports running.
    pub current_version: String,
    /// Newest version the daemon knows of.
    pub latest_version: Option<String>,
}

/// Parses a `DaemonUpdate`; a block naming no status is
/// no report, never an invented phase. Blank optional
/// words read as absent.
pub fn parse_daemon_update(value: &Value) -> Option<DaemonUpdate> {
    let status = value.get("status").and_then(Value::as_str)?.trim();
    if status.is_empty() {
        return None;
    }
    let word = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
    };
    Some(DaemonUpdate {
        update_id: word("update_id"),
        target_version: word("target_version"),
        download_percent: value
            .get("download_percent")
            .and_then(Value::as_f64)
            .filter(|percent| percent.is_finite()),
        busy_thread: word("busy_thread"),
        status: status.to_owned(),
        message: value
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        current_version: word("current_version").unwrap_or_default(),
        latest_version: word("latest_version"),
    })
}

/// Where one machine's update stands (v1 `UpdatePhase`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdatePhase {
    Checking,
    Waiting,
    Downloading,
    Installing,
    Restarting,
    Updated,
    Failed,
    Skipped,
    Legacy,
}

impl UpdatePhase {
    /// Wire/persisted word (v1 phase string).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Checking => "checking",
            Self::Waiting => "waiting",
            Self::Downloading => "downloading",
            Self::Installing => "installing",
            Self::Restarting => "restarting",
            Self::Updated => "updated",
            Self::Failed => "failed",
            Self::Skipped => "skipped",
            Self::Legacy => "legacy",
        }
    }

    fn parse(word: &str) -> Option<Self> {
        Some(match word {
            "checking" => Self::Checking,
            "waiting" => Self::Waiting,
            "downloading" => Self::Downloading,
            "installing" => Self::Installing,
            "restarting" => Self::Restarting,
            "updated" => Self::Updated,
            "failed" => Self::Failed,
            "skipped" => Self::Skipped,
            "legacy" => Self::Legacy,
            _ => return None,
        })
    }

    /// Still moving (v1 `isUpdating`).
    pub fn is_updating(self) -> bool {
        matches!(
            self,
            Self::Checking
                | Self::Waiting
                | Self::Downloading
                | Self::Installing
                | Self::Restarting
        )
    }
}

/// One machine's row in an update run (v1 `UpdateRow`).
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateRunRow {
    pub machine_id: String,
    pub name: String,
    pub phase: UpdatePhase,
    pub current_version: String,
    pub target_version: Option<String>,
    pub update_id: Option<String>,
    pub previous_id: Option<String>,
    /// Run start, epoch milliseconds.
    pub started_at: i64,
    pub text: String,
    pub progress: Option<f64>,
}

/// The member facts the model reads (v1 `MachineCard`
/// subset): identity, presence, version, its update
/// report, and whether it streams progress.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateMachine {
    pub id: String,
    pub name: String,
    pub version: Option<String>,
    /// Presence reads offline (v1 `status === 'offline'`).
    pub offline: bool,
    pub update: Option<DaemonUpdate>,
    /// `update.progress.v1` feature reported.
    pub progress_feature: bool,
}

struct ParsedVersion {
    core: Vec<i64>,
    pre: Vec<PrePart>,
}

#[derive(PartialEq)]
enum PrePart {
    Num(i64),
    Word(String),
}

fn parse_version(raw: Option<&str>) -> Option<ParsedVersion> {
    let trimmed = raw?.trim();
    let trimmed = trimmed.strip_prefix(['v', 'V']).unwrap_or(trimmed);
    if trimmed.is_empty() {
        return None;
    }
    let (main, pre_raw) = match trimmed.split_once('-') {
        Some((main, rest)) => (main, rest),
        None => (trimmed, ""),
    };
    let mut core = Vec::new();
    for part in main.split('.') {
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        core.push(part.parse::<i64>().ok()?);
    }
    if core.is_empty() {
        return None;
    }
    let pre = if pre_raw.is_empty() {
        Vec::new()
    } else {
        pre_raw
            .split('.')
            .map(|part| {
                if !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()) {
                    part.parse::<i64>()
                        .map_or_else(|_| PrePart::Word(part.to_owned()), PrePart::Num)
                } else {
                    PrePart::Word(part.to_owned())
                }
            })
            .collect()
    };
    Some(ParsedVersion { core, pre })
}

/// Semver precedence (v1 `compareVersions`): positive
/// when `a` is newer, negative when older, zero equal,
/// `None` when either is unparseable.
pub fn compare_versions(a: Option<&str>, b: Option<&str>) -> Option<i64> {
    let (pa, pb) = (parse_version(a)?, parse_version(b)?);
    for i in 0..pa.core.len().max(pb.core.len()) {
        let diff = pa.core.get(i).copied().unwrap_or(0) - pb.core.get(i).copied().unwrap_or(0);
        if diff != 0 {
            return Some(diff);
        }
    }
    match (pa.pre.is_empty(), pb.pre.is_empty()) {
        (true, true) => return Some(0),
        (true, false) => return Some(1),
        (false, true) => return Some(-1),
        (false, false) => {}
    }
    for i in 0..pa.pre.len().max(pb.pre.len()) {
        let (x, y) = (pa.pre.get(i), pb.pre.get(i));
        match (x, y) {
            (None, Some(_)) => return Some(-1),
            (Some(_), None) => return Some(1),
            (Some(PrePart::Num(x)), Some(PrePart::Num(y))) => {
                if x != y {
                    return Some(x - y);
                }
            }
            (Some(PrePart::Num(_)), Some(PrePart::Word(_))) => return Some(-1),
            (Some(PrePart::Word(_)), Some(PrePart::Num(_))) => return Some(1),
            (Some(PrePart::Word(x)), Some(PrePart::Word(y))) => {
                if x != y {
                    return Some(if x < y { -1 } else { 1 });
                }
            }
            (None, None) => {}
        }
    }
    Some(0)
}

fn reached(actual: Option<&str>, target: Option<&str>) -> bool {
    let (Some(actual), Some(target)) = (actual, target) else {
        return false;
    };
    actual == target || compare_versions(Some(actual), Some(target)).is_some_and(|cmp| cmp >= 0)
}

fn is_newer(a: Option<&str>, b: Option<&str>) -> bool {
    compare_versions(a, b).is_some_and(|cmp| cmp > 0)
}

fn newest_known(machines: &[UpdateMachine]) -> Option<String> {
    let mut newest: Option<String> = None;
    for machine in machines {
        let candidates = [
            machine.version.as_deref(),
            machine
                .update
                .as_ref()
                .and_then(|u| u.latest_version.as_deref()),
            machine
                .update
                .as_ref()
                .and_then(|u| u.target_version.as_deref()),
        ];
        for candidate in candidates.into_iter().flatten() {
            if parse_version(Some(candidate)).is_none() {
                continue;
            }
            if newest
                .as_deref()
                .is_none_or(|held| is_newer(Some(candidate), Some(held)))
            {
                newest = Some(candidate.to_owned());
            }
        }
    }
    newest
}

fn put(run: &mut Vec<UpdateRunRow>, row: UpdateRunRow) {
    if let Some(held) = run
        .iter_mut()
        .find(|held| held.machine_id == row.machine_id)
    {
        *held = row;
    } else {
        run.push(row);
    }
}

/// Synchronous optimistic feedback precedes the request
/// on every client (v1 `beginUpdate`): every member
/// reads Checking, following an already-running attempt
/// by identity when it reports one.
pub fn begin_update(run: &mut Vec<UpdateRunRow>, machines: &[UpdateMachine], now: i64) {
    for machine in machines {
        let running = machine.update.as_ref().is_some_and(|update| {
            matches!(
                update.status.as_str(),
                "checking" | "waiting" | "updating" | "restarting"
            )
        });
        put(
            run,
            UpdateRunRow {
                machine_id: machine.id.clone(),
                name: machine.name.clone(),
                phase: UpdatePhase::Checking,
                current_version: machine.version.clone().unwrap_or_default(),
                target_version: None,
                update_id: if running {
                    machine
                        .update
                        .as_ref()
                        .and_then(|update| update.update_id.clone())
                } else {
                    None
                },
                previous_id: machine
                    .update
                    .as_ref()
                    .and_then(|update| update.update_id.clone()),
                started_at: now,
                text: "Checking…".to_owned(),
                progress: None,
            },
        );
    }
}

fn progress(
    row: &UpdateRunRow,
    update: &DaemonUpdate,
    actual_version: &str,
    newest: Option<&str>,
) -> UpdateRunRow {
    let target_version = update.target_version.clone();
    let mut base = UpdateRunRow {
        update_id: update.update_id.clone(),
        current_version: actual_version.to_owned(),
        target_version: target_version
            .clone()
            .or_else(|| row.target_version.clone()),
        progress: None,
        ..row.clone()
    };
    let expected_target = row.target_version.as_deref().or(target_version.as_deref());
    let (phase, text) = match update.status.as_str() {
        "current" => {
            if target_version.is_none() && row.phase != UpdatePhase::Restarting {
                (UpdatePhase::Skipped, format!("Already on {actual_version}"))
            } else {
                let id_matches = row.update_id.is_none()
                    || update.update_id.is_none()
                    || row.update_id == update.update_id;
                let matched = id_matches
                    && expected_target.is_some()
                    && reached(Some(actual_version), expected_target);
                if matched {
                    (UpdatePhase::Updated, "Updated".to_owned())
                } else {
                    (
                        UpdatePhase::Failed,
                        "The requested version did not start. Retry the update.".to_owned(),
                    )
                }
            }
        }
        "failed" => {
            let target_reached =
                expected_target.is_some() && reached(Some(actual_version), expected_target);
            let restart_false_fail = update.latest_version.is_some()
                && reached(Some(actual_version), update.latest_version.as_deref())
                && (update.message.contains("did not start")
                    || (!row.current_version.is_empty()
                        && is_newer(Some(actual_version), Some(row.current_version.as_str()))));
            if target_reached || restart_false_fail {
                (UpdatePhase::Updated, "Updated".to_owned())
            } else {
                (
                    UpdatePhase::Failed,
                    "Unable to finish the update. Retry the update.".to_owned(),
                )
            }
        }
        "unsupported" => {
            if !actual_version.is_empty()
                && newest.is_some()
                && reached(Some(actual_version), newest)
            {
                (UpdatePhase::Skipped, format!("Already on {actual_version}"))
            } else if update.message.is_empty() {
                (UpdatePhase::Skipped, "Update from this machine".to_owned())
            } else {
                (UpdatePhase::Skipped, update.message.clone())
            }
        }
        "waiting" => (
            UpdatePhase::Waiting,
            match &update.busy_thread {
                Some(thread) => format!("Waiting for “{thread}”"),
                None => "Waiting for running work".to_owned(),
            },
        ),
        "restarting" => (UpdatePhase::Restarting, "Restarting…".to_owned()),
        "updating" => {
            let downloading =
                update.download_percent.is_some() || update.message.starts_with("Downloading");
            if downloading {
                base.progress = update.download_percent;
                (UpdatePhase::Downloading, "Downloading".to_owned())
            } else {
                (UpdatePhase::Installing, "Installing".to_owned())
            }
        }
        _ => (UpdatePhase::Checking, "Checking…".to_owned()),
    };
    base.phase = phase;
    base.text = text;
    base
}

/// Presence is authoritative; an offline cached presence
/// never completes or fails a restart (v1
/// `reconcileUpdates`). Stale completed rows drop by age
/// or a superseding version; a later attempt observed
/// after navigation starts a fresh target contract.
pub fn reconcile_updates(run: &mut Vec<UpdateRunRow>, machines: &[UpdateMachine], now: i64) {
    let newest = newest_known(machines);
    for machine in machines {
        if let Some(old) = run.iter().find(|row| row.machine_id == machine.id).cloned()
            && !old.phase.is_updating()
        {
            let expired = now - old.started_at > RESTORE_MAX_AGE_MS;
            let superseded = machine
                .version
                .as_deref()
                .is_some_and(|version| is_newer(Some(version), Some(old.current_version.as_str())));
            if expired || superseded {
                run.retain(|row| row.machine_id != machine.id);
            }
        }
        let current = run.iter().find(|row| row.machine_id == machine.id).cloned();
        if machine.offline {
            if current.is_some_and(|row| !row.phase.is_updating()) {
                run.retain(|row| row.machine_id != machine.id);
            }
            continue;
        }
        let update = machine.update.as_ref();
        let actual_version = machine
            .version
            .clone()
            .filter(|version| !version.is_empty())
            .or_else(|| {
                update
                    .map(|update| update.current_version.clone())
                    .filter(|version| !version.is_empty())
            })
            .or_else(|| current.as_ref().map(|row| row.current_version.clone()))
            .unwrap_or_default();
        // A machine that reached its target (e.g. upgraded
        // from a pre-0.23 daemon without update_id) reads
        // as updated.
        if update.is_none_or(|update| update.update_id.is_none()) {
            if let (Some(current), Some(update)) = (&current, update)
                && matches!(update.status.as_str(), "unsupported" | "current" | "failed")
            {
                let row = progress(current, update, &actual_version, newest.as_deref());
                put(run, row);
            } else if let Some(current) = &current
                && current.phase.is_updating()
                && current.target_version.is_some()
                && reached(
                    Some(actual_version.as_str()),
                    current.target_version.as_deref(),
                )
            {
                let mut row = current.clone();
                row.current_version = actual_version;
                row.phase = UpdatePhase::Updated;
                row.text = "Updated".to_owned();
                row.progress = None;
                put(run, row);
            }
            continue;
        }
        let Some(update) = update else { continue };
        if current
            .as_ref()
            .is_some_and(|row| row.previous_id == update.update_id && row.update_id.is_none())
        {
            continue;
        }
        if current.as_ref().is_some_and(|row| {
            row.phase == UpdatePhase::Restarting && row.update_id != update.update_id
        }) {
            continue;
        }
        let same_attempt = current
            .as_ref()
            .is_some_and(|row| row.update_id.is_none() || row.update_id == update.update_id);
        let row = if same_attempt {
            current.unwrap_or_else(|| unreachable_row(machine, &actual_version, now))
        } else {
            unreachable_row(machine, &actual_version, now)
        };
        let row = progress(&row, update, &actual_version, newest.as_deref());
        put(run, row);
    }
}

/// Fresh row for an attempt first observed here (v1's
/// inline fallback in `reconcileUpdates`).
fn unreachable_row(machine: &UpdateMachine, actual_version: &str, now: i64) -> UpdateRunRow {
    UpdateRunRow {
        machine_id: machine.id.clone(),
        name: machine.name.clone(),
        phase: UpdatePhase::Checking,
        current_version: actual_version.to_owned(),
        target_version: None,
        update_id: None,
        previous_id: None,
        started_at: now,
        text: "Checking…".to_owned(),
        progress: None,
    }
}

/// Older members keep their honest one-shot answer;
/// acceptance never means completion (v1
/// `acceptUpdates`).
pub fn accept_updates(
    run: &mut [UpdateRunRow],
    result: &UpdateAllResult,
    machines: &[UpdateMachine],
) {
    for id in &result.started {
        let Some(row) = run.iter_mut().find(|row| &row.machine_id == id) else {
            continue;
        };
        if row.phase != UpdatePhase::Checking || row.update_id.is_some() {
            continue;
        }
        let live = machines
            .iter()
            .find(|machine| &machine.id == id)
            .is_some_and(|machine| machine.progress_feature);
        row.phase = if live {
            UpdatePhase::Checking
        } else {
            UpdatePhase::Legacy
        };
        row.text = if live {
            "Checking…".to_owned()
        } else {
            "Update started".to_owned()
        };
    }
    for skip in &result.skipped {
        let version = machines
            .iter()
            .find(|machine| machine.id == skip.machine_id)
            .and_then(|machine| machine.version.clone());
        let Some(row) = run.iter_mut().find(|row| row.machine_id == skip.machine_id) else {
            continue;
        };
        if row.phase != UpdatePhase::Checking || row.update_id.is_some() {
            continue;
        }
        row.phase = UpdatePhase::Skipped;
        row.text = if skip.reason == "Already up to date"
            && let Some(version) = version
        {
            format!("Already on {version}")
        } else {
            skip.reason.clone()
        };
    }
}

/// The request itself failed (v1 `UpdateRunStore.fail`):
/// rows still only checking, with no attempt identity,
/// read failed and actionable.
pub fn fail_updates(run: &mut [UpdateRunRow], ids: &[String]) {
    for row in run.iter_mut() {
        if ids.contains(&row.machine_id)
            && row.phase == UpdatePhase::Checking
            && row.update_id.is_none()
        {
            row.phase = UpdatePhase::Failed;
            row.text = "Unable to start the update. Check the connection and retry.".to_owned();
        }
    }
}

/// The line above the rows (v1 `updateRunSummary`).
pub fn update_run_summary(rows: &[UpdateRunRow], now: i64) -> String {
    let busy: Vec<&UpdateRunRow> = rows.iter().filter(|row| row.phase.is_updating()).collect();
    let failed = rows
        .iter()
        .filter(|row| row.phase == UpdatePhase::Failed)
        .count();
    if !busy.is_empty() {
        let slowest = busy
            .iter()
            .min_by_key(|row| row.started_at)
            .copied()
            .unwrap_or(busy[0]);
        if now - slowest.started_at >= 180_000 {
            return format!("Waiting for {}…", slowest.name);
        }
        let noun = if busy.len() == 1 {
            "machine"
        } else {
            "machines"
        };
        return if failed > 0 {
            format!("Updating {} {noun} · {failed} needs a retry", busy.len())
        } else {
            format!("Updating {} {noun}…", busy.len())
        };
    }
    if failed > 0 {
        return if failed == 1 {
            "1 machine needs a retry".to_owned()
        } else {
            format!("{failed} machines need a retry")
        };
    }
    if let Some(first) = rows.first() {
        let version = &first.current_version;
        if !version.is_empty()
            && rows.iter().all(|row| {
                &row.current_version == version
                    && (row.phase == UpdatePhase::Updated
                        || row.text == format!("Already on {version}"))
            })
        {
            return format!("All machines on {version}");
        }
    }
    if rows.iter().any(|row| row.phase == UpdatePhase::Legacy) {
        return "Updates started".to_owned();
    }
    if rows.iter().any(|row| row.phase == UpdatePhase::Updated) {
        "Updates finished".to_owned()
    } else {
        "No updates needed".to_owned()
    }
}

/// Persisted shape (v1 `saveUpdateRun`):
/// `{version: 1, rows: [...]}` with v1 field names, so
/// the file reads the same whichever client wrote it.
pub fn save_update_run(rows: &[UpdateRunRow]) -> String {
    let rows: Vec<Value> = rows
        .iter()
        .map(|row| {
            let mut value = json!({
                "machineId": row.machine_id,
                "name": row.name,
                "phase": row.phase.as_str(),
                "currentVersion": row.current_version,
                "startedAt": row.started_at,
                "text": row.text,
            });
            if let Some(target) = &row.target_version {
                value["targetVersion"] = json!(target);
            }
            if let Some(id) = &row.update_id {
                value["updateId"] = json!(id);
            }
            if let Some(id) = &row.previous_id {
                value["previousId"] = json!(id);
            }
            if let Some(progress) = row.progress {
                value["progress"] = json!(progress);
            }
            value
        })
        .collect();
    json!({ "version": 1, "rows": rows }).to_string()
}

/// Restores a saved run (v1 `restoreUpdateRun`): any
/// damaged row discards the whole file; rows older than
/// [`RESTORE_MAX_AGE_MS`] (or implausibly future) drop
/// alone.
pub fn restore_update_run(serialized: Option<&str>, now: i64) -> Vec<UpdateRunRow> {
    let Some(text) = serialized else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        return Vec::new();
    };
    if value.get("version").and_then(Value::as_i64) != Some(1) {
        return Vec::new();
    }
    let Some(rows) = value.get("rows").and_then(Value::as_array) else {
        return Vec::new();
    };
    if rows.len() > 256 {
        return Vec::new();
    }
    let mut run: Vec<UpdateRunRow> = Vec::new();
    for row in rows {
        let word = |key: &str| row.get(key).and_then(Value::as_str);
        let (Some(machine_id), Some(name), Some(text), Some(current_version)) = (
            word("machineId"),
            word("name"),
            word("text"),
            word("currentVersion"),
        ) else {
            return Vec::new();
        };
        let Some(started_at) = row.get("startedAt").and_then(Value::as_f64) else {
            return Vec::new();
        };
        if !started_at.is_finite() {
            return Vec::new();
        }
        let Some(phase) = word("phase").and_then(UpdatePhase::parse) else {
            return Vec::new();
        };
        let optional = |key: &str| -> Option<Option<String>> {
            match row.get(key) {
                None => Some(None),
                Some(Value::String(word)) => Some(Some(word.clone())),
                Some(_) => None,
            }
        };
        let (Some(target_version), Some(update_id), Some(previous_id)) = (
            optional("targetVersion"),
            optional("updateId"),
            optional("previousId"),
        ) else {
            return Vec::new();
        };
        let progress = match row.get("progress") {
            None => None,
            Some(value) => match value.as_f64() {
                Some(progress) if progress.is_finite() && (0.0..=100.0).contains(&progress) => {
                    Some(progress)
                }
                _ => return Vec::new(),
            },
        };
        if machine_id == "__proto__" || machine_id == "constructor" {
            return Vec::new();
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "v1 startedAt is epoch ms; a fractional or huge value only ages the row out below"
        )]
        let started_at = started_at as i64;
        if now - started_at > RESTORE_MAX_AGE_MS || started_at > now + 60_000 {
            continue;
        }
        put(
            &mut run,
            UpdateRunRow {
                machine_id: machine_id.to_owned(),
                name: name.to_owned(),
                phase,
                current_version: current_version.to_owned(),
                target_version,
                update_id,
                previous_id,
                started_at,
                text: text.to_owned(),
                progress,
            },
        );
    }
    run
}

fn spoken_names(list: &[&str]) -> String {
    match list.len() {
        0 => String::new(),
        1 => list[0].to_owned(),
        _ => format!(
            "{} and {}",
            list[..list.len() - 1].join(", "),
            list[list.len() - 1]
        ),
    }
}

fn spoken_sentence(text: &str) -> String {
    let trimmed = text.trim().strip_suffix('…').unwrap_or(text.trim());
    if trimmed.is_empty() || trimmed.ends_with(['.', '!', '?']) {
        trimmed.to_owned()
    } else {
        format!("{trimmed}.")
    }
}

/// Spoken summary for the Updates section (v1
/// `machineUpdatesSpoken`): the summary line and row
/// status lines are plain text with no live role, so
/// the announcer is their single spoken source.
/// Download progress stays out, so the status poll
/// cannot re-announce it.
pub fn machine_updates_spoken(rows: &[UpdateRunRow], summary: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    let head = spoken_sentence(summary);
    if !head.is_empty() {
        parts.push(head);
    }
    let mut checking = Vec::new();
    let mut downloading = Vec::new();
    let mut installing = Vec::new();
    let mut restarting = Vec::new();
    let mut ready = Vec::new();
    let mut offline = Vec::new();
    let mut events = Vec::new();
    for row in rows {
        match row.phase {
            UpdatePhase::Checking => checking.push(row.name.as_str()),
            UpdatePhase::Downloading => downloading.push(row.name.as_str()),
            UpdatePhase::Installing => installing.push(row.name.as_str()),
            UpdatePhase::Restarting => restarting.push(row.name.as_str()),
            UpdatePhase::Waiting => {
                let mut chars = row.text.chars();
                let lowered = match chars.next() {
                    Some(first) => first.to_lowercase().collect::<String>() + chars.as_str(),
                    None => String::new(),
                };
                events.push(format!("{} is {lowered}.", row.name));
            }
            UpdatePhase::Legacy => {
                events.push(format!("Update started on {}.", row.name));
            }
            UpdatePhase::Updated => events.push(if row.current_version.is_empty() {
                format!("{} updated.", row.name)
            } else {
                format!("{} updated to {}.", row.name, row.current_version)
            }),
            UpdatePhase::Failed => events.push(format!(
                "{} failed. {}",
                row.name,
                spoken_sentence(&row.text)
            )),
            UpdatePhase::Skipped => {
                if row.text == "Ready to update" {
                    ready.push(row.name.as_str());
                } else if row.text == "Offline" {
                    offline.push(row.name.as_str());
                } else if row.text != "Check for updates" && !row.text.starts_with("Already on ") {
                    events.push(format!("{}: {}", row.name, spoken_sentence(&row.text)));
                }
            }
        }
    }
    if !checking.is_empty() {
        parts.push(format!("Checking {} for updates.", spoken_names(&checking)));
    }
    if !downloading.is_empty() {
        parts.push(format!("Downloading on {}.", spoken_names(&downloading)));
    }
    if !installing.is_empty() {
        parts.push(format!("Installing on {}.", spoken_names(&installing)));
    }
    if !restarting.is_empty() {
        parts.push(format!("Restarting {}.", spoken_names(&restarting)));
    }
    parts.extend(events);
    if !ready.is_empty() {
        parts.push(format!("Ready to update: {}.", spoken_names(&ready)));
    }
    if !offline.is_empty() {
        parts.push(format!(
            "{} {} offline.",
            spoken_names(&offline),
            if offline.len() == 1 { "is" } else { "are" }
        ));
    }
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machines_rpc::UpdateSkipped;

    fn update(status: &str) -> DaemonUpdate {
        DaemonUpdate {
            update_id: Some("attempt".into()),
            target_version: Some("0.23.0".into()),
            download_percent: None,
            busy_thread: None,
            status: status.into(),
            message: String::new(),
            current_version: "0.22.1".into(),
            latest_version: Some("0.23.0".into()),
        }
    }

    fn machine(update: Option<DaemonUpdate>) -> UpdateMachine {
        let version = update
            .as_ref()
            .map(|update| update.current_version.clone())
            .unwrap_or_else(|| "0.22.1".into());
        UpdateMachine {
            id: "a".into(),
            name: "Studio".into(),
            version: Some(version),
            offline: false,
            update,
            progress_feature: true,
        }
    }

    fn row(run: &[UpdateRunRow], id: &str) -> UpdateRunRow {
        run.iter()
            .find(|row| row.machine_id == id)
            .cloned()
            .expect("row present")
    }

    #[test]
    fn optimistic_checking_is_synchronous_for_every_member() {
        let mut b = machine(None);
        b.id = "b".into();
        let mut run = Vec::new();
        begin_update(&mut run, &[machine(None), b], 0);
        assert_eq!(
            run.iter().map(|row| row.phase).collect::<Vec<_>>(),
            [UpdatePhase::Checking, UpdatePhase::Checking]
        );
    }

    #[test]
    fn restart_stays_visible_while_offline_and_survives_serialization() {
        let mut run = Vec::new();
        begin_update(&mut run, &[machine(None)], 0);
        reconcile_updates(&mut run, &[machine(Some(update("restarting")))], 0);
        let mut run = restore_update_run(Some(&save_update_run(&run)), 1_000);
        let mut offline = machine(Some(update("failed")));
        offline.offline = true;
        reconcile_updates(&mut run, &[offline], 2_000);
        assert_eq!(row(&run, "a").phase, UpdatePhase::Restarting);
        assert_eq!(row(&run, "a").update_id.as_deref(), Some("attempt"));
        assert_eq!(update_run_summary(&run, 180_000), "Waiting for Studio…");
    }

    #[test]
    fn completion_requires_matching_attempt_and_target() {
        let mut run = Vec::new();
        begin_update(&mut run, &[machine(None)], 0);
        reconcile_updates(&mut run, &[machine(Some(update("restarting")))], 0);
        let mut old = update("current");
        old.update_id = Some("old".into());
        old.current_version = "0.23.0".into();
        let mut probe = run.clone();
        reconcile_updates(&mut probe, &[machine(Some(old))], 1);
        assert_eq!(row(&probe, "a").phase, UpdatePhase::Restarting);
        let mut done = update("current");
        done.current_version = "0.23.0".into();
        let mut probe = run.clone();
        reconcile_updates(&mut probe, &[machine(Some(done))], 1);
        assert_eq!(row(&probe, "a").phase, UpdatePhase::Updated);
        assert_eq!(update_run_summary(&probe, 1), "All machines on 0.23.0");
        let mut probe = run;
        reconcile_updates(&mut probe, &[machine(Some(update("current")))], 1);
        assert_eq!(row(&probe, "a").phase, UpdatePhase::Failed);
    }

    #[test]
    fn old_terminal_presence_does_not_finish_a_newly_clicked_run() {
        let mut done = update("current");
        done.current_version = "0.23.0".into();
        let m = machine(Some(done));
        let mut run = Vec::new();
        begin_update(&mut run, std::slice::from_ref(&m), 0);
        reconcile_updates(&mut run, &[m], 1);
        assert_eq!(row(&run, "a").phase, UpdatePhase::Checking);
    }

    #[test]
    fn legacy_answers_remain_one_shot_and_skips_explain_versions() {
        let mut m = machine(None);
        m.progress_feature = false;
        let mut run = Vec::new();
        begin_update(&mut run, std::slice::from_ref(&m), 0);
        accept_updates(
            &mut run,
            &UpdateAllResult {
                started: vec!["a".into()],
                skipped: Vec::new(),
            },
            std::slice::from_ref(&m),
        );
        assert_eq!(row(&run, "a").phase, UpdatePhase::Legacy);
        let mut run = Vec::new();
        begin_update(&mut run, std::slice::from_ref(&m), 0);
        accept_updates(
            &mut run,
            &UpdateAllResult {
                started: Vec::new(),
                skipped: vec![UpdateSkipped {
                    machine_id: "a".into(),
                    reason: "Already up to date".into(),
                }],
            },
            &[m],
        );
        assert_eq!(row(&run, "a").text, "Already on 0.22.1");
    }

    #[test]
    fn waiting_names_the_thread_and_download_has_progress() {
        let mut run = Vec::new();
        begin_update(&mut run, &[machine(None)], 0);
        let mut waiting = update("waiting");
        waiting.busy_thread = Some("Review PR".into());
        let mut probe = run.clone();
        reconcile_updates(&mut probe, &[machine(Some(waiting))], 1);
        assert_eq!(row(&probe, "a").text, "Waiting for “Review PR”");
        let mut downloading = update("updating");
        downloading.download_percent = Some(64.0);
        reconcile_updates(&mut run, &[machine(Some(downloading))], 1);
        assert_eq!(row(&run, "a").progress, Some(64.0));
        assert_eq!(row(&run, "a").text, "Downloading");
    }

    #[test]
    fn damaged_persistence_is_discarded() {
        for input in ["no", "{}", "{\"version\":1,\"rows\":[{}]}"] {
            assert!(restore_update_run(Some(input), 0).is_empty(), "{input}");
        }
    }

    #[test]
    fn running_the_target_reads_updated_even_if_daemon_reported_failed() {
        let mut run = Vec::new();
        begin_update(&mut run, &[machine(None)], 0);
        reconcile_updates(&mut run, &[machine(Some(update("restarting")))], 0);
        let mut newer = update("current");
        newer.target_version = Some("0.24.0".into());
        newer.current_version = "0.24.0".into();
        reconcile_updates(&mut run, &[machine(Some(newer))], 1);
        assert_eq!(row(&run, "a").phase, UpdatePhase::Updated);
        // Peer upgraded whose daemon falsely persisted failed.
        let mut false_fail = update("failed");
        false_fail.update_id = Some("legacy-1".into());
        false_fail.target_version = None;
        false_fail.current_version = "0.27.1".into();
        false_fail.latest_version = Some("0.27.1".into());
        false_fail.message = "The requested version did not start. Retry the update.".into();
        let mut run = Vec::new();
        reconcile_updates(&mut run, &[machine(Some(false_fail))], 1);
        assert_eq!(row(&run, "a").phase, UpdatePhase::Updated);
        assert_eq!(row(&run, "a").current_version, "0.27.1");
    }

    #[test]
    fn stale_restored_runs_drop_by_age_supersede_and_offline() {
        let mut m = machine(None);
        m.version = Some("0.25.3".into());
        let mut run = Vec::new();
        begin_update(&mut run, std::slice::from_ref(&m), 0);
        let mut current = update("current");
        current.target_version = None;
        current.current_version = "0.25.3".into();
        reconcile_updates(&mut run, &[machine(Some(current))], 0);
        let saved = save_update_run(&run);
        assert!(restore_update_run(Some(&saved), RESTORE_MAX_AGE_MS + 1).is_empty());
        let mut restored = restore_update_run(Some(&saved), 1_000);
        let mut upgraded = machine(None);
        upgraded.version = Some("0.27.1".into());
        reconcile_updates(&mut restored, &[upgraded], 2_000);
        assert!(restored.is_empty());
        // Offline drops a prior completed row.
        let mut m = machine(None);
        m.version = Some("0.26.0".into());
        let mut run = Vec::new();
        begin_update(&mut run, std::slice::from_ref(&m), 0);
        let mut current = update("current");
        current.target_version = Some("0.26.0".into());
        current.current_version = "0.26.0".into();
        reconcile_updates(&mut run, &[machine(Some(current))], 1);
        assert_eq!(row(&run, "a").phase, UpdatePhase::Updated);
        let mut offline = machine(None);
        offline.version = Some("0.26.0".into());
        offline.offline = true;
        reconcile_updates(&mut run, &[offline], 2);
        assert!(run.is_empty());
    }

    #[test]
    fn card_version_wins_and_unsupported_on_newest_reads_up_to_date() {
        let mut unsupported = update("unsupported");
        unsupported.update_id = None;
        unsupported.target_version = None;
        unsupported.current_version = "0.25.3".into();
        unsupported.latest_version = None;
        unsupported.message =
            "Managed by the Koko desktop app on this machine; updating the app updates it.".into();
        let mut desktop = machine(Some(unsupported));
        desktop.version = Some("0.27.1".into());
        let mut peer_update = update("current");
        peer_update.update_id = Some("peer-new".into());
        peer_update.target_version = Some("0.27.1".into());
        peer_update.current_version = "0.27.1".into();
        peer_update.latest_version = Some("0.27.1".into());
        let mut peer = machine(Some(peer_update));
        peer.id = "b".into();
        peer.name = "fedora".into();
        let mut peer_before = peer.clone();
        peer_before.update = None;
        let mut run = Vec::new();
        begin_update(&mut run, &[desktop.clone(), peer_before], 100);
        reconcile_updates(&mut run, &[desktop.clone(), peer.clone()], 101);
        assert_eq!(row(&run, "a").current_version, "0.27.1");
        assert_eq!(row(&run, "a").phase, UpdatePhase::Skipped);
        assert_eq!(row(&run, "a").text, "Already on 0.27.1");
        assert_eq!(update_run_summary(&run, 102), "All machines on 0.27.1");
        // A behind unsupported desktop machine keeps guidance.
        desktop.version = Some("0.26.0".into());
        let mut peer_before = peer.clone();
        peer_before.update = None;
        let mut run = Vec::new();
        begin_update(&mut run, &[desktop.clone(), peer_before], 100);
        reconcile_updates(&mut run, &[desktop, peer], 101);
        assert_eq!(row(&run, "a").current_version, "0.26.0");
        assert!(row(&run, "a").text.contains("desktop app"));
    }

    #[test]
    fn later_attempt_uses_its_own_target_and_mixed_summary_counts_retry() {
        let mut done = update("current");
        done.current_version = "0.23.0".into();
        let mut run = Vec::new();
        reconcile_updates(&mut run, &[machine(Some(done))], 0);
        let mut next = update("current");
        next.update_id = Some("next-attempt".into());
        next.target_version = Some("0.24.0".into());
        next.current_version = "0.24.0".into();
        reconcile_updates(&mut run, &[machine(Some(next))], 1);
        assert_eq!(row(&run, "a").phase, UpdatePhase::Updated);
        assert_eq!(row(&run, "a").target_version.as_deref(), Some("0.24.0"));
        assert_eq!(row(&run, "a").started_at, 1);
        let mut failed = row(&run, "a");
        failed.machine_id = "b".into();
        failed.phase = UpdatePhase::Checking;
        let mut run = vec![failed];
        let mut other = run[0].clone();
        other.machine_id = "c".into();
        other.phase = UpdatePhase::Failed;
        run.push(other);
        assert_eq!(
            update_run_summary(&run, 1),
            "Updating 1 machine · 1 needs a retry"
        );
    }

    #[test]
    fn failed_request_is_actionable_and_retry_changes_only_that_machine() {
        let mut b = machine(None);
        b.id = "b".into();
        let mut run = Vec::new();
        begin_update(&mut run, &[machine(None), b], 0);
        fail_updates(&mut run, &["a".into()]);
        assert_eq!(row(&run, "a").phase, UpdatePhase::Failed);
        assert!(row(&run, "a").text.contains("retry"));
        let other = row(&run, "b");
        begin_update(&mut run, &[machine(None)], 1);
        assert_eq!(row(&run, "a").phase, UpdatePhase::Checking);
        assert_eq!(row(&run, "b"), other);
    }

    #[test]
    fn spoken_groups_phases_and_skips_progress() {
        let mut run = Vec::new();
        begin_update(&mut run, &[machine(None)], 0);
        assert_eq!(
            machine_updates_spoken(&run, "Updating 1 machine…"),
            "Updating 1 machine. Checking Studio for updates."
        );
        let mut downloading = update("updating");
        downloading.download_percent = Some(64.0);
        reconcile_updates(&mut run, &[machine(Some(downloading))], 1);
        let spoken = machine_updates_spoken(&run, "Updating 1 machine…");
        assert_eq!(spoken, "Updating 1 machine. Downloading on Studio.");
        assert!(!spoken.contains("64"));
    }
}
