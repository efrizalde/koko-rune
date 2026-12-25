//! Resume-session picker (v1 `nav/Sessions.tsx` +
//! `nav/sessionPickerModel.ts` at 141fec4, incl. 24be23d:
//! rows whose shown title collides name the agent in the
//! secondary line and in the accessible label). The dialog
//! lists saved sessions from every provider
//! (`sessions.list`, server-side search debounced 180ms)
//! and resumes through `sessions.resume`. First page per
//! provider only: v1's cursor paging, agent/project filter
//! chips and machine scope are not ported yet
//! (docs/delta-141-b.md).

use std::collections::HashMap;

use rune::{Color, El, ScrollSpec, TextEdit, col, el, icon, row, text_input};
use serde_json::{Value, json};

use crate::{SEARCH, State, Tokens, font, label};

/// Providers the picker asks (v1 `SESSION_PROVIDERS`).
pub const SESSION_PROVIDERS: [&str; 8] = [
    "claude-code",
    "codex",
    "opencode",
    "pi",
    "omp",
    "cursor",
    "antigravity",
    "acp",
];

/// Rows shown per page (v1 `SESSION_PAGE_SIZE`).
pub const SESSION_PAGE_SIZE: usize = 100;

/// Agent display name (v1 `PROVIDER_DISPLAY_NAME`).
pub fn provider_display_name(kind: &str) -> &str {
    match kind {
        "claude-code" => "Claude Code",
        "codex" => "Codex",
        "opencode" => "OpenCode",
        "pi" => "pi",
        "omp" => "Oh My Pi",
        "cursor" => "Cursor",
        "antigravity" => "Antigravity",
        "grok-build" => "Grok Build",
        "acp" => "ACP agent",
        other => other,
    }
}

/// One saved session (`SavedSession`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedSession {
    pub provider: String,
    pub id: String,
    pub title: String,
    pub cwd: String,
    pub updated_at: String,
    pub thread_id: Option<String>,
}

/// One picker row: session + its folder label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRow {
    pub key: String,
    pub session: SavedSession,
    pub folder: String,
}

/// Agent name + accessible label for a colliding row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionCollisionLabel {
    pub agent: Option<String>,
    pub label: String,
}

/// Agent names for rows whose shown title collides within
/// `rows` only, so a search or filter that leaves one row
/// drops the label with the collision. Unique titles get
/// no entry and render as before. An agent name that
/// repeats the title is left out of both the row text and
/// the accessible label (v1 `collidingSessionLabels`,
/// 24be23d).
pub fn colliding_session_labels(rows: &[SessionRow]) -> HashMap<String, SessionCollisionLabel> {
    let title_of = |row: &SessionRow| {
        let title = row.session.title.trim();
        if title.is_empty() {
            "Untitled session".to_owned()
        } else {
            title.to_owned()
        }
    };
    let mut counts: HashMap<String, usize> = HashMap::new();
    for row in rows {
        *counts.entry(title_of(row).to_lowercase()).or_default() += 1;
    }
    let mut labels = HashMap::new();
    for row in rows {
        let title = title_of(row);
        if counts.get(&title.to_lowercase()).copied().unwrap_or(0) < 2 {
            continue;
        }
        let name = provider_display_name(&row.session.provider);
        let agent = (name.to_lowercase() != title.to_lowercase()).then(|| name.to_owned());
        let mut parts = vec![title];
        if let Some(agent) = &agent {
            parts.push(agent.clone());
        }
        parts.push(row.folder.clone());
        if row.session.thread_id.is_some() {
            parts.push("In Koko".to_owned());
        }
        labels.insert(
            row.key.clone(),
            SessionCollisionLabel {
                agent,
                label: parts.join(", "),
            },
        );
    }
    labels
}

/// Folder label for a session cwd: the owning project's
/// name when the cwd sits inside a known project folder,
/// else the cwd's last segment (v1 `SessionProjectIndex`
/// row, space filter aside).
pub fn folder_label(cwd: &str, projects: &[(String, String)]) -> String {
    let norm = |path: &str| path.replace('\\', "/").trim_end_matches('/').to_owned();
    let cwd_norm = norm(cwd);
    let owner = projects
        .iter()
        .filter(|(_, path)| {
            let path = norm(path);
            !path.is_empty() && (cwd_norm == path || cwd_norm.starts_with(&format!("{path}/")))
        })
        .max_by_key(|(_, path)| norm(path).len());
    if let Some((name, _)) = owner {
        return name.clone();
    }
    let tail = cwd.trim_end_matches(['/', '\\']);
    tail.rsplit(['/', '\\'])
        .next()
        .filter(|part| !part.is_empty())
        .unwrap_or(cwd)
        .to_owned()
}

/// Parse one `sessions.list` answer into rows (folder
/// labels from the known projects).
pub fn parse_sessions(value: &Value, projects: &[(String, String)]) -> Vec<SessionRow> {
    let text = |row: &Value, key: &str| {
        row.get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    value
        .get("sessions")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(|row| {
                    let session = SavedSession {
                        provider: text(row, "provider"),
                        id: text(row, "id"),
                        title: text(row, "title"),
                        cwd: text(row, "cwd"),
                        updated_at: text(row, "updated_at"),
                        thread_id: row
                            .get("thread_id")
                            .and_then(Value::as_str)
                            .filter(|id| !id.is_empty())
                            .map(str::to_owned),
                    };
                    SessionRow {
                        key: format!("{}:{}", session.provider, session.id),
                        folder: folder_label(&session.cwd, projects),
                        session,
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

/// One picker daemon call; `generation` drops stale list
/// answers after a newer search/open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Call {
    List {
        provider: String,
        query: String,
        project_id: Option<String>,
        generation: u64,
    },
    Resume {
        provider: String,
        session_id: String,
        project_id: Option<String>,
        key: String,
    },
    /// Onboarding scan/import (v1 `projectsStore.ts`):
    /// `sessions.scan_projects {}` starts the chat-history
    /// scan; settles fold in `crate::onboarding`, not the
    /// picker. Progress is polled with the `*_get` calls
    /// until the daemon notifications get a seam
    /// (`sessions.scan.changed` / `sessions.import.*`).
    ScanProjects,
    /// `sessions.scan_get {scan_id}`: scan progress poll.
    ScanGet { scan_id: String },
    /// `sessions.scan_cancel {scan_id}` (free-chat/finish).
    ScanCancel { scan_id: String },
    /// `sessions.import_all` with the exact params JSON
    /// text (`Call` stays `Eq`).
    ImportAll { params: String },
    /// `sessions.import_get {job_id}`: import poll.
    ImportGet { job_id: String },
}

impl Call {
    /// Wire method + params (v1 types.ts shapes).
    pub fn rpc(&self) -> (&'static str, Value) {
        match self {
            Self::List {
                provider,
                query,
                project_id,
                ..
            } => (
                "sessions.list",
                json!({
                    "provider": provider,
                    "project_id": project_id,
                    "query": query,
                    "cursor": Value::Null,
                }),
            ),
            Self::Resume {
                provider,
                session_id,
                project_id,
                ..
            } => (
                "sessions.resume",
                json!({
                    "provider": provider,
                    "session_id": session_id,
                    "project_id": project_id,
                }),
            ),
            Self::ScanProjects => ("sessions.scan_projects", json!({})),
            Self::ScanGet { scan_id } => ("sessions.scan_get", json!({ "scan_id": scan_id })),
            Self::ScanCancel { scan_id } => ("sessions.scan_cancel", json!({ "scan_id": scan_id })),
            Self::ImportAll { params } => (
                "sessions.import_all",
                serde_json::from_str(params).unwrap_or_else(|_| json!({ "roots": [] })),
            ),
            Self::ImportGet { job_id } => ("sessions.import_get", json!({ "job_id": job_id })),
        }
    }
}

/// Picker state (v1 SessionPicker subset).
#[derive(Debug, Default)]
pub struct Picker {
    pub open: bool,
    pub query: TextEdit,
    pub rows: Vec<SessionRow>,
    /// Per-provider failures, provider order.
    pub errors: Vec<(String, String)>,
    /// List calls still out for the current generation.
    pub loading: usize,
    /// Row key being resumed.
    pub opening: Option<String>,
    pub resume_error: Option<String>,
    pub selected: usize,
    pub project_id: Option<String>,
    pub outbox: Vec<Call>,
    generation: u64,
    searched: String,
    query_changed_at: Option<f64>,
}

impl Picker {
    /// Open fresh (v1 mounts per open) and ask every
    /// provider for its saved sessions.
    pub fn open(&mut self, project_id: Option<String>) {
        self.open = true;
        self.query = TextEdit::default();
        self.searched = String::new();
        self.query_changed_at = None;
        self.project_id = project_id;
        self.resume_error = None;
        self.opening = None;
        self.search();
    }

    pub fn close(&mut self) {
        self.open = false;
        self.opening = None;
    }

    fn search(&mut self) {
        self.generation += 1;
        self.rows.clear();
        self.errors.clear();
        self.selected = 0;
        self.loading = SESSION_PROVIDERS.len();
        for provider in SESSION_PROVIDERS {
            self.outbox.push(Call::List {
                provider: provider.to_owned(),
                query: self.query.text.trim().to_owned(),
                project_id: self.project_id.clone(),
                generation: self.generation,
            });
        }
        self.searched = self.query.text.clone();
    }

    /// Query differs from the last searched one: poll must
    /// keep running so the debounce lands, including when
    /// the query was cleared back to empty.
    pub fn search_pending(&self) -> bool {
        self.open && self.query.text != self.searched
    }

    /// Debounced server-side search (v1 180ms): a changed
    /// query re-asks once it settles. Returns changed.
    pub fn tick(&mut self, now: f64) -> bool {
        if !self.open || self.query.text == self.searched {
            self.query_changed_at = None;
            return false;
        }
        match self.query_changed_at {
            None => {
                self.query_changed_at = Some(now);
                false
            }
            Some(at) if now - at >= 0.18 => {
                self.query_changed_at = None;
                self.search();
                true
            }
            Some(_) => false,
        }
    }

    /// Fold one settled call. Returns the resumed thread id
    /// when a resume lands.
    pub fn apply(
        &mut self,
        call: &Call,
        result: Result<Value, String>,
        projects: &[(String, String)],
    ) -> Option<String> {
        match call {
            Call::List {
                provider,
                generation,
                ..
            } => {
                if *generation != self.generation || !self.open {
                    return None;
                }
                self.loading = self.loading.saturating_sub(1);
                match result {
                    Ok(value) => {
                        for row in parse_sessions(&value, projects) {
                            if !self.rows.iter().any(|held| held.key == row.key) {
                                self.rows.push(row);
                            }
                        }
                        // Newest first, key tiebreak (v1 pager).
                        self.rows.sort_by(|a, b| {
                            b.session
                                .updated_at
                                .cmp(&a.session.updated_at)
                                .then_with(|| a.key.cmp(&b.key))
                        });
                        self.rows.truncate(SESSION_PAGE_SIZE);
                    }
                    Err(reason) => self.errors.push((provider.clone(), reason)),
                }
                None
            }
            Call::ScanProjects
            | Call::ScanGet { .. }
            | Call::ScanCancel { .. }
            | Call::ImportAll { .. }
            | Call::ImportGet { .. } => {
                crate::onboarding::settle(call, result);
                None
            }
            Call::Resume { key, .. } => {
                if self.opening.as_deref() != Some(key.as_str()) {
                    return None;
                }
                self.opening = None;
                match result {
                    Ok(value) => {
                        let id = value
                            .get("id")
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_owned();
                        if id.is_empty() {
                            self.resume_error =
                                Some("sessions.resume answered without a thread id".to_owned());
                            None
                        } else {
                            self.close();
                            Some(id)
                        }
                    }
                    Err(reason) => {
                        self.resume_error = Some(reason);
                        None
                    }
                }
            }
        }
    }

    /// Resume one row (v1 `resumeSession` local arm).
    pub fn resume(&mut self, at: usize) {
        if self.opening.is_some() {
            return;
        }
        let Some(row) = self.rows.get(at) else {
            return;
        };
        self.selected = at;
        self.resume_error = None;
        self.opening = Some(row.key.clone());
        self.outbox.push(Call::Resume {
            provider: row.session.provider.clone(),
            session_id: row.session.id.clone(),
            project_id: self.project_id.clone(),
            key: row.key.clone(),
        });
    }

    pub fn move_selection(&mut self, delta: i64) {
        if self.rows.is_empty() {
            return;
        }
        let len = i64::try_from(self.rows.len()).unwrap_or(1);
        let at = i64::try_from(self.selected).unwrap_or(0);
        self.selected = usize::try_from((at + delta).clamp(0, len - 1)).unwrap_or(0);
    }
}

/// Picker dialog (v1 Dialog 672 + DialogHeader + search +
/// rows + footer). Rows name the agent only on a title
/// collision (24be23d).
pub fn view(s: &State, t: Tokens) -> El {
    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| i64::try_from(elapsed.as_secs()).unwrap_or(0));
    let picker = &s.sessions;
    let collisions = colliding_session_labels(&picker.rows);
    let mut list = col().key("sessions-list").px(12.0).py(4.0).gap(2.0);
    for (at, entry) in picker.rows.iter().enumerate() {
        let collision = collisions.get(&entry.key);
        let active = at == picker.selected;
        let opening = picker.opening.is_some();
        let mut secondary = row().items_center().gap(8.0).shrink();
        if let Some(agent) = collision.and_then(|label| label.agent.as_ref()) {
            secondary = secondary.child(label(agent, 13.0, 500.0, t.dim(0.62)).truncate());
        }
        secondary = secondary
            .child(label(&entry.folder, 13.0, 500.0, t.dim(0.62)).truncate())
            .child(
                label(&entry.session.cwd, 13.0, 400.0, t.dim(0.45))
                    .truncate()
                    .shrink(),
            );
        let title = if entry.session.title.trim().is_empty() {
            "Untitled session"
        } else {
            entry.session.title.trim()
        };
        let mut right = col().items_end().gap(4.0).pt(2.0).child(label(
            &crate::dock_rpc::relative_time(&entry.session.updated_at, now_secs),
            13.0,
            400.0,
            t.dim(0.62),
        ));
        if entry.session.thread_id.is_some() {
            right = right.child(label("In Koko", 13.0, 400.0, t.dim(0.62)));
        }
        let mut row_el = row()
            .key(format!("session-{at}"))
            .role("button")
            .label(collision.map_or_else(|| title.to_owned(), |label| label.label.clone()))
            .a11y_selected(active)
            .items_center()
            .gap(12.0)
            .px(12.0)
            .py(10.0)
            .radius(14.0)
            .fill(if active {
                t.wash(0.06)
            } else {
                Color::TRANSPARENT
            })
            .hover(t.wash(0.05))
            .opacity(
                if opening && picker.opening.as_deref() != Some(entry.key.as_str()) {
                    0.64
                } else {
                    1.0
                },
            )
            .child(
                col()
                    .grow(1.0)
                    .shrink()
                    .gap(4.0)
                    .child(label(title, 14.0, 500.0, t.text).truncate())
                    .child(secondary),
            )
            .child(right);
        if !opening {
            row_el = row_el.on_press(move |s: &mut State| s.sessions.resume(at));
        }
        list = list.child(row_el);
    }
    if picker.loading > 0 || picker.rows.is_empty() {
        let (head, sub) = if picker.loading > 0 {
            (
                if picker.query.text.trim().is_empty() {
                    "Finding saved sessions…"
                } else {
                    "Searching sessions…"
                },
                "",
            )
        } else if !picker.errors.is_empty() {
            (
                "Sessions couldn’t be loaded",
                "Check the agent details below and refresh to retry.",
            )
        } else if !picker.query.text.trim().is_empty() {
            ("", "Try another title, folder, or session ID.")
        } else {
            (
                "No saved sessions here",
                "Start a conversation in an installed agent, then refresh this list.",
            )
        };
        let head = if head.is_empty() && !picker.query.text.trim().is_empty() {
            format!("No sessions match “{}”", picker.query.text.trim())
        } else {
            head.to_owned()
        };
        list = list.child(
            col()
                .items_center()
                .gap(8.0)
                .py(24.0)
                .child(label(&head, 14.0, 500.0, t.text).wrap())
                .child(label(sub, 13.0, 400.0, t.dim(0.62)).wrap()),
        );
    }
    let mut panel = col()
        .key("sessions-dialog")
        .w(672.0)
        .radius(22.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(8.0, 40.0, Color::BLACK.alpha(0.25))
        .clip_rounded(22.0)
        .child(
            row()
                .items_center()
                .gap(12.0)
                .px(20.0)
                .pt(16.0)
                .pb(8.0)
                .child(
                    col()
                        .grow(1.0)
                        .gap(6.0)
                        .child(label("Resume session", 18.0, 600.0, t.text))
                        .child(label(
                            "Pick a conversation and continue where you left off.",
                            14.0,
                            400.0,
                            t.dim(0.68),
                        )),
                )
                .child(
                    el().key("sessions-close")
                        .role("button")
                        .label("Close")
                        .size(28.0, 28.0)
                        .radius(7.0)
                        .center()
                        .hover(t.wash(0.05))
                        .on_press(|s: &mut State| s.sessions.close())
                        .child(label("×", 18.0, 400.0, t.dim(0.62))),
                ),
        )
        .child(
            label("Search sessions", 13.0, 400.0, t.dim(0.62))
                .px(20.0)
                .pb(4.0),
        )
        .child(
            row()
                .mx(20.0)
                .h(36.0)
                .items_center()
                .gap(6.0)
                .pl(10.0)
                .pr(8.0)
                .radius(9.0)
                .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
                .child(icon(&SEARCH, 14.0).color(t.dim(0.62)))
                .child(
                    text_input(&picker.query, font(14.0, 400.0))
                        .key("sessions-input")
                        .label("Search sessions")
                        .color(t.text)
                        .placeholder("Title, folder, or session ID".to_owned(), t.dim(0.5))
                        .on_edit(|s: &mut State| &mut s.sessions.query)
                        .grow(1.0)
                        .shrink(),
                ),
        )
        .child(
            list.scroll(ScrollSpec::default())
                .max_h(368.0)
                .shrink()
                .min_h(0.0),
        );
    if !picker.errors.is_empty() {
        let mut errors = col().gap(6.0).px(20.0).py(8.0);
        for (kind, error) in &picker.errors {
            errors = errors.child(
                label(
                    &format!("{}: {error}", provider_display_name(kind)),
                    13.0,
                    400.0,
                    t.dim(0.62),
                )
                .wrap(),
            );
        }
        panel = panel.child(errors);
    }
    let selected = picker.rows.get(picker.selected);
    let resume_label = if picker.opening.is_some() {
        "Opening…"
    } else if selected.is_some_and(|row| row.session.thread_id.is_some()) {
        "Open thread"
    } else {
        "Resume session"
    };
    let mut footer = col()
        .gap(12.0)
        .px(20.0)
        .py(16.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], t.wash(0.10));
    if let Some(error) = &picker.resume_error {
        footer = footer.child(label(error, 14.0, 400.0, t.red).wrap());
    }
    footer = footer.child(
        row()
            .items_center()
            .gap(16.0)
            .child(label(
                if picker.opening.is_some() {
                    "Opening the saved conversation…"
                } else {
                    "↑ ↓ to browse · ↵ to resume"
                },
                13.0,
                400.0,
                t.dim(0.62),
            ))
            .child(el().grow(1.0))
            .child({
                let enabled = selected.is_some() && picker.loading == 0 && picker.opening.is_none();
                let at = picker.selected;
                let mut button = row()
                    .key("sessions-resume")
                    .role("button")
                    .label(resume_label)
                    .h(36.0)
                    .items_center()
                    .px(16.0)
                    .radius(9.0)
                    .fill(if enabled { t.text } else { t.wash(0.06) })
                    .child(label(
                        resume_label,
                        14.0,
                        500.0,
                        if enabled { t.popover } else { t.dim(0.45) },
                    ));
                if enabled {
                    button = button.on_press(move |s: &mut State| s.sessions.resume(at));
                }
                button
            }),
    );
    panel = panel.child(footer);
    col()
        .key("sessions-scrim")
        .w_full()
        .h_full()
        .center()
        .fill(Color::BLACK.alpha(0.6))
        .child(panel)
        .absolute(0.0, 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(
        provider: &str,
        id: &str,
        title: &str,
        folder: &str,
        thread_id: Option<&str>,
    ) -> SessionRow {
        SessionRow {
            key: format!("{provider}:{id}"),
            session: SavedSession {
                provider: provider.to_owned(),
                id: id.to_owned(),
                title: title.to_owned(),
                cwd: format!("/work/{folder}"),
                updated_at: "2026-12-23T00:00:00Z".to_owned(),
                thread_id: thread_id.map(str::to_owned),
            },
            folder: folder.to_owned(),
        }
    }

    #[test]
    fn names_the_agent_only_for_titles_colliding_in_the_shown_rows() {
        // v1 sessionPickerModel.test.ts (24be23d).
        let claude = row(
            "claude-code",
            "a",
            "Fix the picker",
            "koko",
            Some("thread-1"),
        );
        let codex = row("codex", "b", "fix the picker", "koko", None);
        let unique = row("pi", "c", "Write release notes", "koko", None);
        let labels = colliding_session_labels(&[claude.clone(), codex.clone(), unique]);
        assert_eq!(
            labels.get(&claude.key),
            Some(&SessionCollisionLabel {
                agent: Some("Claude Code".to_owned()),
                label: "Fix the picker, Claude Code, koko, In Koko".to_owned(),
            })
        );
        assert_eq!(
            labels.get(&codex.key),
            Some(&SessionCollisionLabel {
                agent: Some("Codex".to_owned()),
                label: "fix the picker, Codex, koko".to_owned(),
            })
        );
        assert_eq!(labels.len(), 2);
        // A search leaving one shown row drops the label.
        assert!(colliding_session_labels(std::slice::from_ref(&claude)).is_empty());
        assert_eq!(colliding_session_labels(&[claude, codex]).len(), 2);
    }

    #[test]
    fn does_not_repeat_an_agent_name_that_is_already_the_title() {
        let labels = colliding_session_labels(&[
            row("codex", "a", "Codex", "koko", None),
            row("claude-code", "b", "Codex", "koko", None),
        ]);
        assert_eq!(
            labels.get("codex:a"),
            Some(&SessionCollisionLabel {
                agent: None,
                label: "Codex, koko".to_owned(),
            })
        );
        assert_eq!(
            labels.get("claude-code:b"),
            Some(&SessionCollisionLabel {
                agent: Some("Claude Code".to_owned()),
                label: "Codex, Claude Code, koko".to_owned(),
            })
        );
    }

    #[test]
    fn picker_asks_every_provider_and_resume_settles() {
        let mut picker = Picker::default();
        picker.open(Some("p1".to_owned()));
        assert_eq!(picker.outbox.len(), SESSION_PROVIDERS.len());
        assert_eq!(
            picker.outbox[0].rpc(),
            (
                "sessions.list",
                json!({"provider": "claude-code", "project_id": "p1", "query": "", "cursor": null})
            )
        );
        let call = picker.outbox[0].clone();
        let projects = vec![("koko".to_owned(), "/work/koko".to_owned())];
        picker.apply(
            &call,
            Ok(json!({"sessions": [{
                "provider": "claude-code", "id": "a", "title": "Fix",
                "cwd": "/work/koko/src", "updated_at": "2026-12-23T00:00:00Z",
                "thread_id": null,
            }], "next_cursor": null})),
            &projects,
        );
        assert_eq!(picker.rows.len(), 1);
        assert_eq!(picker.rows[0].folder, "koko");
        picker.resume(0);
        let resume = picker.outbox.last().unwrap().clone();
        assert_eq!(resume.rpc().0, "sessions.resume");
        assert_eq!(
            picker.apply(&resume, Ok(json!({"id": "t9"})), &projects),
            Some("t9".to_owned())
        );
        assert!(!picker.open);
    }
}
