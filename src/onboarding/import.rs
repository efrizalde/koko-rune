//! Onboarding scan/import engine: v1 `projectsStore.ts`
//! and `projects.ts` at 04b022b. Record in
//! `docs/onboarding-import-r30.md`.

use crate::State;

// ── Scan/import engine (v1 `projectsStore.ts` +
// `projects.ts` at 04b022b) ─────────────────────────
// Module-level like v1's store: the scan keeps running
// when the user goes Back, the import after Continue.
// Calls ride the drained sessions seam
// (`sessions::Call` scan/import variants, settled back
// here); progress polls `sessions.scan_get` /
// `sessions.import_get` from `tick` until the daemon
// notifications (`sessions.scan.changed`,
// `sessions.import.progress/finished`) get a seam in
// `daemon.rs`. Seeded scenes hold no client, the
// engine stays idle, and the scene paints as before.

/// Daemon cap on one `sessions.import_all` (v1
/// `MAX_IMPORT_ROOTS`); selection stops there too.
pub(crate) const MAX_IMPORT_ROOTS: usize = 500;
/// v1 `LATEST_CHATS`: Recent mode's per-root limit.
pub(crate) const LATEST_CHATS: u64 = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ScanStatus {
    #[default]
    Idle,
    Scanning,
    Done,
    Failed,
}

/// One scanned (or hand-added) project row (v1 `Row`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ScanRow {
    pub(crate) root: String,
    pub(crate) name: String,
    pub(crate) project_id: Option<String>,
    pub(crate) session_count: u64,
    pub(crate) imported_count: u64,
    pub(crate) last_activity: String,
    pub(crate) suggested: bool,
    pub(crate) added: bool,
}

/// Per-root import fold (v1 `RootImport`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RootImport {
    pub(crate) root: String,
    pub(crate) state: String,
    pub(crate) total: u64,
    pub(crate) done: u64,
    pub(crate) imported: u64,
    pub(crate) already_imported: u64,
    pub(crate) skipped_count: u64,
    pub(crate) error: Option<String>,
    pub(crate) expected: u64,
}

#[derive(Debug, Default)]
pub(crate) struct Engine {
    pub(crate) started: bool,
    pub(crate) status: ScanStatus,
    pub(crate) scan_error: Option<String>,
    pub(crate) scan_id: Option<String>,
    pub(crate) scan_running: bool,
    /// Hand-added folders, newest first (v1 `added`).
    pub(crate) added: Vec<ScanRow>,
    pub(crate) suggested: Vec<ScanRow>,
    pub(crate) others: Vec<ScanRow>,
    pub(crate) hidden: usize,
    pub(crate) selected: std::collections::HashSet<String>,
    pub(crate) seen: std::collections::HashSet<String>,
    /// Harness failure line (v1 `failureLine`), if any.
    pub(crate) failure: Option<String>,
    pub(crate) sessions_found: u64,
    /// Import job: `(job_id once known, done)`.
    pub(crate) job: Option<(Option<String>, bool)>,
    pub(crate) import_error: Option<String>,
    pub(crate) imports: Vec<RootImport>,
    /// Seconds since the last progress poll queued.
    pub(crate) poll_wait: f32,
    /// A get-poll is out; don't queue another.
    pub(crate) poll_out: bool,
}

static ENGINE: std::sync::LazyLock<std::sync::Mutex<Engine>> =
    std::sync::LazyLock::new(|| std::sync::Mutex::new(Engine::default()));

pub(crate) fn engine() -> std::sync::MutexGuard<'static, Engine> {
    ENGINE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Engine {
    pub(crate) fn locked(&self) -> bool {
        self.job.is_some()
    }

    pub(crate) fn rows(&self) -> impl Iterator<Item = &ScanRow> {
        self.suggested.iter().chain(&self.others)
    }

    /// Fold one `SessionsScan` (v1 `applyScan` +
    /// `commitRows`/`splitRows`/`newSuggested`): missing
    /// folders counted and dropped, duplicate roots
    /// folded, suggested newest first with added folders
    /// on top, fresh suggested rows arrive pre-checked
    /// unless an import locked the selection.
    pub(crate) fn apply_scan(&mut self, scan: &serde_json::Value) {
        let scan_id = scan["scan_id"].as_str().unwrap_or_default().to_owned();
        if let Some(known) = &self.scan_id
            && *known != scan_id
        {
            return;
        }
        self.scan_id = Some(scan_id);
        self.scan_running = scan["state"].as_str() == Some("running");
        self.status = if self.scan_running {
            ScanStatus::Scanning
        } else {
            ScanStatus::Done
        };
        self.scan_error = None;
        self.sessions_found = scan["sessions_found"].as_u64().unwrap_or(0);
        self.failure = failure_line(scan);
        let mut merged: Vec<ScanRow> = Vec::new();
        let mut missing: Vec<String> = Vec::new();
        for project in scan["projects"].as_array().into_iter().flatten() {
            let row = ScanRow {
                root: project["root"].as_str().unwrap_or_default().to_owned(),
                name: project["name"].as_str().unwrap_or_default().to_owned(),
                project_id: project["project_id"].as_str().map(str::to_owned),
                session_count: project["session_count"].as_u64().unwrap_or(0),
                imported_count: project["imported_count"].as_u64().unwrap_or(0),
                last_activity: project["last_activity"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
                suggested: project["suggested"].as_bool().unwrap_or(false),
                added: false,
            };
            if row.root.is_empty() {
                continue;
            }
            if project["folder_missing"].as_bool().unwrap_or(false) {
                if !missing.contains(&row.root) {
                    missing.push(row.root);
                }
                continue;
            }
            match merged.iter_mut().find(|held| held.root == row.root) {
                Some(held) => {
                    held.session_count += row.session_count;
                    held.imported_count += row.imported_count;
                    held.suggested |= row.suggested;
                    if row.last_activity > held.last_activity {
                        held.last_activity = row.last_activity;
                    }
                    if held.project_id.is_none() {
                        held.project_id = row.project_id;
                    }
                }
                None => merged.push(row),
            }
        }
        self.hidden = missing
            .iter()
            .filter(|root| !merged.iter().any(|row| &row.root == *root))
            .count();
        let recent = |a: &ScanRow, b: &ScanRow| {
            b.last_activity
                .cmp(&a.last_activity)
                .then_with(|| a.name.cmp(&b.name))
                .then_with(|| a.root.cmp(&b.root))
        };
        let mut suggested: Vec<ScanRow> = self
            .added
            .iter()
            .filter(|row| !merged.iter().any(|held| held.root == row.root))
            .cloned()
            .collect();
        let mut scanned_suggested: Vec<ScanRow> =
            merged.iter().filter(|row| row.suggested).cloned().collect();
        scanned_suggested.sort_by(recent);
        suggested.extend(scanned_suggested);
        let mut others: Vec<ScanRow> = merged.into_iter().filter(|row| !row.suggested).collect();
        others.sort_by(recent);
        if !self.locked() {
            for row in &suggested {
                if self.seen.insert(row.root.clone()) && self.selected.len() < MAX_IMPORT_ROOTS {
                    self.selected.insert(row.root.clone());
                }
            }
        } else {
            for row in &suggested {
                self.seen.insert(row.root.clone());
            }
        }
        self.suggested = suggested;
        self.others = others;
    }

    /// Insert a hand-picked folder at the top of
    /// Suggested, checked (v1 `addFolder`): no past
    /// chats, imported with limit 0 so it still becomes
    /// a project. An existing row just gets checked.
    pub(crate) fn add_folder(&mut self, path: &str) {
        if self.locked() {
            return;
        }
        let root = if path.len() > 1 {
            path.trim_end_matches(['/', '\\']).to_owned()
        } else {
            path.to_owned()
        };
        if root.is_empty() {
            return;
        }
        if self.rows().any(|row| row.root == root) {
            if self.selected.len() < MAX_IMPORT_ROOTS {
                self.selected.insert(root);
            }
            return;
        }
        if self.added.iter().any(|row| row.root == root) {
            return;
        }
        let name = root
            .rsplit(['/', '\\'])
            .find(|part| !part.is_empty())
            .unwrap_or(&root)
            .to_owned();
        self.added.insert(
            0,
            ScanRow {
                root: root.clone(),
                name,
                project_id: None,
                session_count: 0,
                imported_count: 0,
                last_activity: String::new(),
                suggested: true,
                added: true,
            },
        );
        self.seen.insert(root.clone());
        if self.selected.len() < MAX_IMPORT_ROOTS {
            self.selected.insert(root);
        }
        // Re-split without a scan answer: added rows lead
        // Suggested exactly as `apply_scan` would place
        // them; scanned rows keep their order.
        let added: Vec<ScanRow> = self
            .added
            .iter()
            .filter(|row| {
                !self
                    .suggested
                    .iter()
                    .chain(&self.others)
                    .any(|held| held.root == row.root && !held.added)
            })
            .cloned()
            .collect();
        self.suggested.retain(|row| !row.added);
        let mut suggested = added;
        suggested.append(&mut self.suggested);
        self.suggested = suggested;
    }

    pub(crate) fn toggle(&mut self, root: &str) {
        if self.locked() {
            return;
        }
        if !self.selected.remove(root) && self.selected.len() < MAX_IMPORT_ROOTS {
            self.selected.insert(root.to_owned());
        }
    }

    /// Checked rows as import roots, newest first (v1
    /// `importRoots`): added folders always limit 0,
    /// the rest take the mode limit.
    pub(crate) fn plan(&self, mode: usize) -> Vec<(ScanRow, Option<u64>, u64)> {
        let mut rows: Vec<&ScanRow> = self
            .rows()
            .filter(|row| self.selected.contains(&row.root))
            .collect();
        rows.sort_by(|a, b| {
            b.last_activity
                .cmp(&a.last_activity)
                .then_with(|| a.name.cmp(&b.name))
                .then_with(|| a.root.cmp(&b.root))
        });
        rows.truncate(MAX_IMPORT_ROOTS);
        rows.into_iter()
            .map(|row| {
                let limit = if row.added {
                    Some(0)
                } else {
                    match mode {
                        1 => Some(LATEST_CHATS),
                        2 => Some(0),
                        _ => None,
                    }
                };
                let expected = limit.map_or(row.session_count, |cap| row.session_count.min(cap));
                (row.clone(), limit, expected)
            })
            .collect()
    }

    /// Fold one `SessionsImportJob` (v1 `applyJob` +
    /// `onJobReply`): a finished job never goes back to
    /// running; unplanned roots are dropped.
    pub(crate) fn apply_job(&mut self, job: &serde_json::Value) {
        let Some((known, done)) = &self.job else {
            return;
        };
        let job_id = job["job_id"].as_str().unwrap_or_default().to_owned();
        if *done || known.as_deref().is_some_and(|id| id != job_id) {
            return;
        }
        let ended = job["state"].as_str() != Some("running");
        self.job = Some((Some(job_id), ended));
        for project in job["projects"].as_array().into_iter().flatten() {
            let root = project["root"].as_str().unwrap_or_default();
            if let Some(held) = self.imports.iter_mut().find(|held| held.root == root) {
                held.state = project["state"].as_str().unwrap_or_default().to_owned();
                held.total = project["total"].as_u64().unwrap_or(0);
                held.done = project["done"].as_u64().unwrap_or(0);
                held.imported = project["imported"].as_u64().unwrap_or(0);
                held.already_imported = project["already_imported"].as_u64().unwrap_or(0);
                held.skipped_count = project["skipped_count"].as_u64().unwrap_or(0);
                held.error = project["error"].as_str().map(str::to_owned);
            }
        }
    }

    /// Overall progress 0..=1 in chats (v1
    /// `overallProgress`): a project with none counts
    /// as one unit.
    pub(crate) fn progress(&self) -> f32 {
        let (mut weight, mut done) = (0u64, 0u64);
        for held in &self.imports {
            let unit = if held.total > 0 {
                held.total
            } else {
                held.expected
            }
            .max(1);
            weight += unit;
            done += if held.state == "done" || held.state == "failed" {
                unit
            } else {
                held.done.min(unit)
            };
        }
        if weight == 0 {
            0.0
        } else {
            #[expect(clippy::cast_precision_loss, reason = "progress fraction")]
            let fraction = done as f32 / weight as f32;
            fraction.min(1.0)
        }
    }
}

/// Harness failure line from scan provider statuses
/// (v1 `chipsFor` + `failureLine`): a harness counts
/// failed when every installed instance failed.
pub(crate) fn failure_line(scan: &serde_json::Value) -> Option<String> {
    let mut providers: Vec<(String, bool, bool)> = Vec::new();
    for status in scan["providers"].as_array().into_iter().flatten() {
        let kind = status["provider"].as_str().unwrap_or_default();
        let state = status["state"].as_str().unwrap_or_default();
        if kind.is_empty() || state == "unavailable" {
            continue;
        }
        match providers.iter_mut().find(|(held, ..)| held == kind) {
            Some((_, any_done, any_live)) => {
                *any_done |= state == "done";
                *any_live |= state == "scanning" || state == "pending";
            }
            None => providers.push((
                kind.to_owned(),
                state == "done",
                state == "scanning" || state == "pending",
            )),
        }
    }
    let failed: Vec<String> = providers
        .into_iter()
        .filter(|(_, done, live)| !done && !live)
        .map(|(kind, ..)| crate::sessions::provider_display_name(&kind).to_owned())
        .collect();
    match failed.len() {
        0 => None,
        1 => Some(format!("{} history couldn’t be read.", failed[0])),
        _ => failed.split_last().map(|(last, rest)| {
            format!("{} and {last} histories couldn’t be read.", rest.join(", "))
        }),
    }
}

/// Settle one scan/import call from the sessions seam
/// (called by `sessions::Picker::apply`). Errors name
/// themselves in the scene; nothing is faked started.
pub(crate) fn settle(call: &crate::sessions::Call, result: Result<serde_json::Value, String>) {
    use crate::sessions::Call;
    let mut engine = engine();
    match call {
        Call::ScanProjects => match result {
            Ok(scan) => engine.apply_scan(&scan),
            Err(reason) => {
                engine.status = ScanStatus::Failed;
                engine.scan_running = false;
                engine.scan_error = Some(reason);
            }
        },
        Call::ScanGet { .. } => {
            engine.poll_out = false;
            if let Ok(scan) = result {
                engine.apply_scan(&scan);
            }
        }
        Call::ScanCancel { .. } => {}
        Call::ImportAll { .. } => match result {
            Ok(job) => engine.apply_job(&job),
            Err(reason) => {
                // Nothing started: unlock and say so (v1).
                engine.job = None;
                engine.imports.clear();
                engine.import_error = Some(reason);
            }
        },
        Call::ImportGet { .. } => {
            engine.poll_out = false;
            if let Ok(job) = result {
                engine.apply_job(&job);
            }
        }
        Call::List { .. } | Call::Resume { .. } => {}
    }
}

/// Queue the scan once per flow run when live (v1
/// `startScan` on Projects mount; Agents may start it
/// early). Seeded/offline: never queued.
pub(crate) fn engine_maybe_start(s: &mut State) {
    if s.client.is_none() || !matches!(s.rest.onboard, Some(1 | 2)) {
        return;
    }
    let mut engine = engine();
    if engine.started {
        return;
    }
    engine.started = true;
    engine.status = ScanStatus::Scanning;
    engine.scan_error = None;
    drop(engine);
    s.sessions.outbox.push(crate::sessions::Call::ScanProjects);
}

/// "Scan again" (v1 `rescan`): selection and added
/// folders stay.
pub(crate) fn engine_rescan(s: &mut State) {
    if s.client.is_none() {
        return;
    }
    let mut engine = engine();
    if engine.locked() {
        return;
    }
    engine.started = true;
    engine.status = ScanStatus::Scanning;
    engine.scan_error = None;
    engine.scan_id = None;
    drop(engine);
    s.sessions.outbox.push(crate::sessions::Call::ScanProjects);
}

/// Stop a running scan (v1 `cancelScan`: free-chat and
/// finishing the flow).
pub(crate) fn engine_cancel_scan(s: &mut State) {
    let mut engine = engine();
    if engine.status != ScanStatus::Scanning {
        return;
    }
    engine.status = ScanStatus::Done;
    engine.scan_running = false;
    if let Some(scan_id) = engine.scan_id.clone() {
        drop(engine);
        s.sessions
            .outbox
            .push(crate::sessions::Call::ScanCancel { scan_id });
    }
}

/// Start the import for the checked scan rows (v1
/// `startImport`). Returns whether a real import was
/// queued; false leaves the caller its seeded intent.
pub(crate) fn engine_start_import(s: &mut State) -> bool {
    let mut engine = engine();
    if engine.locked() || s.client.is_none() {
        return engine.locked();
    }
    let plan = engine.plan(s.rest.onboard_import_mode);
    if plan.is_empty() {
        return false;
    }
    let roots: Vec<serde_json::Value> = plan
        .iter()
        .map(|(row, limit, _)| {
            let mut root = serde_json::json!({ "root": row.root, "limit": limit });
            if let Some(project_id) = &row.project_id {
                root["project_id"] = serde_json::Value::String(project_id.clone());
            }
            root
        })
        .collect();
    // v1: no scan id while its scan still runs.
    let scan_id = if engine.scan_running {
        serde_json::Value::Null
    } else {
        engine
            .scan_id
            .clone()
            .map_or(serde_json::Value::Null, serde_json::Value::String)
    };
    let params = serde_json::json!({ "roots": roots, "scan_id": scan_id });
    engine.imports = plan
        .iter()
        .map(|(row, _, expected)| RootImport {
            root: row.root.clone(),
            state: "queued".to_owned(),
            total: 0,
            done: 0,
            imported: 0,
            already_imported: 0,
            skipped_count: 0,
            error: None,
            expected: *expected,
        })
        .collect();
    engine.job = Some((None, false));
    engine.import_error = None;
    engine.poll_wait = 0.0;
    drop(engine);
    s.sessions.outbox.push(crate::sessions::Call::ImportAll {
        params: params.to_string(),
    });
    true
}

/// Progress polling from `tick`: while a scan or import
/// runs, ask the daemon for its state twice a second.
/// Returns whether poll must keep running.
pub(crate) fn engine_tick(s: &mut State, dt: f32) -> bool {
    engine_maybe_start(s);
    if s.client.is_none() {
        return false;
    }
    let mut engine = engine();
    let scan_poll = engine
        .scan_running
        .then(|| engine.scan_id.clone())
        .flatten();
    let import_poll = match &engine.job {
        Some((Some(job_id), false)) => Some(job_id.clone()),
        _ => None,
    };
    let waiting_job_id = matches!(&engine.job, Some((None, false)));
    if scan_poll.is_none() && import_poll.is_none() && !waiting_job_id {
        return false;
    }
    engine.poll_wait += dt;
    if engine.poll_wait < 0.5 || engine.poll_out {
        return true;
    }
    engine.poll_wait = 0.0;
    if let Some(scan_id) = scan_poll {
        engine.poll_out = true;
        drop(engine);
        s.sessions
            .outbox
            .push(crate::sessions::Call::ScanGet { scan_id });
    } else if let Some(job_id) = import_poll {
        engine.poll_out = true;
        drop(engine);
        s.sessions
            .outbox
            .push(crate::sessions::Call::ImportGet { job_id });
    }
    true
}

/// Fresh flow run (v1 `resetProjects` on reopen).
pub(crate) fn engine_reset() {
    *engine() = Engine::default();
}
