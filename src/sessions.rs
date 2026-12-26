//! Resume-session picker (v1 `nav/Sessions.tsx` +
//! `nav/sessionPickerModel.ts` at 141fec4, incl. 24be23d:
//! rows whose shown title collides name the agent in the
//! secondary line and in the accessible label). The dialog
//! lists saved sessions from every provider
//! (`sessions.list`, server-side search debounced 180ms)
//! and resumes through `sessions.resume`. Cursor paging
//! (v1 `SessionPager`) and the refresh button are ported
//! (docs/termfind-r36.md); agent/project filter chips,
//! provider availability and machine scope are not yet.

use std::collections::HashMap;

use rune::{Color, El, ScrollSpec, TextEdit, col, el, icon, row, text_input};
use serde_json::{Value, json};

use crate::{REFRESH, SEARCH, State, Tokens, font, label};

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
        cursor: Option<String>,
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
                cursor,
                ..
            } => (
                "sessions.list",
                json!({
                    "provider": provider,
                    "project_id": project_id,
                    "query": query,
                    "cursor": cursor,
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

/// Fetches per load before giving the page back short
/// (v1 `FETCHES_PER_LOAD`).
const FETCHES_PER_LOAD: usize = 4;

/// One provider's paging stream (v1 `Stream`): the last
/// fetched batch, how much of it the pages have consumed,
/// and the cursor for the next batch.
#[derive(Debug, Default)]
struct Stream {
    kind: String,
    cursor: Option<String>,
    done: bool,
    buffer: Vec<SessionRow>,
    offset: usize,
    cursors: Vec<String>,
    inflight: bool,
}

/// Picker state (v1 SessionPicker + SessionPager subset).
/// `rows` mirrors the shown page; `pages` keeps every
/// loaded page so Previous/Next revisit without refetch.
#[derive(Debug, Default)]
pub struct Picker {
    pub open: bool,
    pub query: TextEdit,
    pub rows: Vec<SessionRow>,
    /// Per-provider failures, provider order.
    pub errors: Vec<(String, String)>,
    /// A page load is in flight (v1 `listLoading`).
    pub loading: bool,
    /// Row key being resumed.
    pub opening: Option<String>,
    pub resume_error: Option<String>,
    pub selected: usize,
    pub project_id: Option<String>,
    pub outbox: Vec<Call>,
    /// Shown page index.
    pub page: usize,
    pages: Vec<Vec<SessionRow>>,
    streams: Vec<Stream>,
    seen: Vec<String>,
    additions: Vec<SessionRow>,
    room: usize,
    rounds: usize,
    target_page: usize,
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
        self.pages.clear();
        self.page = 0;
        self.errors.clear();
        self.selected = 0;
        self.seen.clear();
        self.streams = SESSION_PROVIDERS
            .iter()
            .map(|kind| Stream {
                kind: (*kind).to_owned(),
                ..Stream::default()
            })
            .collect();
        self.searched = self.query.text.clone();
        self.load(0);
    }

    /// Refresh button (v1 `sessions-refresh`): drop every
    /// page/cursor and re-ask from the first batch.
    pub fn refresh(&mut self) {
        if self.open && self.opening.is_none() {
            self.search();
        }
    }

    /// More rows may exist: a buffered batch is not fully
    /// consumed, or a provider has a next cursor (v1
    /// `SessionPager.hasMore`).
    pub fn has_more(&self) -> bool {
        self.streams
            .iter()
            .any(|stream| stream.offset < stream.buffer.len() || !stream.done)
    }

    /// Loaded page count (v1 `SessionPager.lastPage + 1`).
    pub fn pages_len(&self) -> usize {
        self.pages.len()
    }

    /// Previous/Next/Load-more (v1 `navigate`): a loaded
    /// page shows at once; past the last loaded page a new
    /// load fills it.
    pub fn navigate(&mut self, page: usize) {
        if self.loading || self.opening.is_some() {
            return;
        }
        if page < self.pages.len() {
            self.page = page;
            self.rows = self.pages[page].clone();
            self.selected = 0;
        } else if self.has_more() {
            self.load(page);
        }
    }

    /// Start filling the tail page (or a fresh page when
    /// the tail is full) up to `SESSION_PAGE_SIZE` rows
    /// (v1 `SessionPager.load`).
    fn load(&mut self, target: usize) {
        if self.loading {
            return;
        }
        self.loading = true;
        self.target_page = target;
        self.rounds = 0;
        self.additions.clear();
        self.room = match self.pages.last() {
            Some(tail) if tail.len() < SESSION_PAGE_SIZE => SESSION_PAGE_SIZE - tail.len(),
            _ => SESSION_PAGE_SIZE,
        };
        self.pump();
    }

    /// Drive the current load: refill exhausted streams
    /// (an unfetched head might outrank every buffered
    /// row), else merge the newest buffered row, until the
    /// page is full, nothing is left, or the fetch-round
    /// cap gives the page back short.
    fn pump(&mut self) {
        loop {
            if self.additions.len() >= self.room {
                break;
            }
            let refill: Vec<usize> = self
                .streams
                .iter()
                .enumerate()
                .filter(|(_, stream)| {
                    !stream.done && !stream.inflight && stream.offset == stream.buffer.len()
                })
                .map(|(at, _)| at)
                .collect();
            if !refill.is_empty() {
                if self.rounds >= FETCHES_PER_LOAD {
                    break;
                }
                self.rounds += 1;
                for at in refill {
                    let stream = &mut self.streams[at];
                    stream.inflight = true;
                    self.outbox.push(Call::List {
                        provider: stream.kind.clone(),
                        query: self.query.text.trim().to_owned(),
                        project_id: self.project_id.clone(),
                        cursor: stream.cursor.clone(),
                        generation: self.generation,
                    });
                }
                return;
            }
            if self.streams.iter().any(|stream| stream.inflight) {
                return;
            }
            // Newest buffered head wins, key tiebreak.
            let best = self
                .streams
                .iter()
                .enumerate()
                .filter_map(|(at, stream)| stream.buffer.get(stream.offset).map(|row| (at, row)))
                .min_by(|(_, a), (_, b)| {
                    b.session
                        .updated_at
                        .cmp(&a.session.updated_at)
                        .then_with(|| a.key.cmp(&b.key))
                })
                .map(|(at, _)| at);
            let Some(at) = best else { break };
            let stream = &mut self.streams[at];
            let row = stream.buffer[stream.offset].clone();
            stream.offset += 1;
            if !self.seen.contains(&row.key) {
                self.seen.push(row.key.clone());
                self.additions.push(row);
            }
        }
        self.commit();
    }

    /// Settle a load: additions top up a short tail page
    /// or become a new page; the target page (clamped to
    /// the last loaded) shows, selection back to the top.
    fn commit(&mut self) {
        self.loading = false;
        if !self.additions.is_empty() {
            let additions = std::mem::take(&mut self.additions);
            match self.pages.last_mut() {
                Some(tail) if tail.len() < SESSION_PAGE_SIZE => tail.extend(additions),
                _ => self.pages.push(additions),
            }
        }
        self.page = self.target_page.min(self.pages.len().saturating_sub(1));
        self.rows = self.pages.get(self.page).cloned().unwrap_or_default();
        self.selected = 0;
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
                let Some(at) = self
                    .streams
                    .iter()
                    .position(|stream| &stream.kind == provider)
                else {
                    return None;
                };
                self.streams[at].inflight = false;
                match result {
                    Ok(value) => {
                        let mut rows = parse_sessions(&value, projects);
                        // Newest first, key tiebreak (v1 pager).
                        rows.sort_by(|a, b| {
                            b.session
                                .updated_at
                                .cmp(&a.session.updated_at)
                                .then_with(|| a.key.cmp(&b.key))
                        });
                        let next = value
                            .get("next_cursor")
                            .and_then(Value::as_str)
                            .map(str::to_owned);
                        let stream = &mut self.streams[at];
                        stream.buffer = rows;
                        stream.offset = 0;
                        match next {
                            Some(cursor) if stream.cursors.contains(&cursor) => {
                                // v1 repeated-page guard.
                                stream.done = true;
                                self.errors.push((
                                    provider.clone(),
                                    "The agent repeated a session page. Refresh to try again."
                                        .to_owned(),
                                ));
                            }
                            Some(cursor) => {
                                stream.cursors.push(cursor.clone());
                                stream.cursor = Some(cursor);
                            }
                            None => {
                                stream.cursor = None;
                                stream.done = true;
                            }
                        }
                    }
                    Err(reason) => {
                        self.streams[at].done = true;
                        if !self.errors.iter().any(|(kind, _)| kind == provider) {
                            self.errors.push((provider.clone(), reason));
                        }
                    }
                }
                if self.loading {
                    self.pump();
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
    if picker.loading || picker.rows.is_empty() {
        let (head, sub) = if picker.loading {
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
        } else if picker.has_more() {
            // v1: an empty batch with a next cursor.
            (
                "No matches in this batch",
                "Load more sessions to keep looking.",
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

    // Previous / Next / Load more (v1 pager row): shown
    // past the first page or while more may exist.
    let has_next = picker.has_more() || picker.page + 1 < picker.pages_len();
    if picker.page > 0 || has_next {
        let busy = picker.loading || picker.opening.is_some();
        let ghost = |key: &str, text: &str, target: usize| {
            let mut button = row()
                .key(key.to_owned())
                .role("button")
                .label(text.to_owned())
                .h(32.0)
                .items_center()
                .px(12.0)
                .radius(8.0)
                .hover(t.wash(0.05))
                .child(label(
                    text,
                    13.0,
                    500.0,
                    if busy { t.dim(0.45) } else { t.text },
                ));
            if !busy {
                button = button.on_press(move |s: &mut State| s.sessions.navigate(target));
            }
            button
        };
        let mut pager = row().justify_center().gap(12.0).py(8.0);
        if picker.page > 0 {
            pager = pager.child(ghost(
                "sessions-previous",
                "Previous sessions",
                picker.page - 1,
            ));
        }
        if has_next {
            pager = pager.child(ghost(
                "sessions-next",
                if picker.rows.len() == SESSION_PAGE_SIZE {
                    "Next sessions"
                } else {
                    "Load more sessions"
                },
                picker.page + 1,
            ));
        }
        list = list.child(pager);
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
                    el().key("sessions-refresh")
                        .role("button")
                        .label("Refresh sessions")
                        .size(28.0, 28.0)
                        .radius(7.0)
                        .center()
                        .hover(t.wash(0.05))
                        .on_press(|s: &mut State| s.sessions.refresh())
                        .child(icon(&REFRESH, 14.0).color(t.dim(0.62))),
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
                let enabled = selected.is_some() && !picker.loading && picker.opening.is_none();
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
        let calls: Vec<Call> = picker.outbox.drain(..).collect();
        let projects = vec![("koko".to_owned(), "/work/koko".to_owned())];
        // The page commits once every provider settles
        // (v1 pager refill waits for the whole round).
        for call in &calls[1..] {
            picker.apply(
                call,
                Ok(json!({"sessions": [], "next_cursor": null})),
                &projects,
            );
        }
        assert!(picker.loading);
        assert!(picker.rows.is_empty());
        picker.apply(
            &calls[0],
            Ok(json!({"sessions": [{
                "provider": "claude-code", "id": "a", "title": "Fix",
                "cwd": "/work/koko/src", "updated_at": "2026-12-23T00:00:00Z",
                "thread_id": null,
            }], "next_cursor": null})),
            &projects,
        );
        assert!(!picker.loading);
        assert!(!picker.has_more());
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

    fn session_json(provider: &str, id: &str, updated_at: &str) -> Value {
        json!({
            "provider": provider, "id": id, "title": id,
            "cwd": "/work/koko", "updated_at": updated_at,
            "thread_id": null,
        })
    }

    /// Settle every queued list call: `answer` for the
    /// named provider, empty/done for the rest.
    fn settle(picker: &mut Picker, provider: &str, answer: Value) {
        let calls: Vec<Call> = picker.outbox.drain(..).collect();
        for call in &calls {
            let mine = matches!(call, Call::List { provider: kind, .. } if kind == provider);
            picker.apply(
                call,
                Ok(if mine {
                    answer.clone()
                } else {
                    json!({"sessions": [], "next_cursor": null})
                }),
                &[],
            );
        }
    }

    #[test]
    fn pager_follows_cursors_and_tops_up_the_tail_page() {
        let mut picker = Picker::default();
        picker.open(None);
        settle(
            &mut picker,
            "claude-code",
            json!({"sessions": [session_json("claude-code", "a", "2026-12-23T02:00:00Z")],
                   "next_cursor": "c1"}),
        );
        assert_eq!(picker.rows.len(), 1);
        assert!(picker.has_more());
        // Load more asks only the provider with a cursor,
        // carrying it; the new row tops up the same page.
        picker.navigate(1);
        assert_eq!(picker.outbox.len(), 1);
        assert_eq!(
            picker.outbox[0].rpc().1,
            json!({"provider": "claude-code", "project_id": null, "query": "", "cursor": "c1"})
        );
        settle(
            &mut picker,
            "claude-code",
            json!({"sessions": [session_json("claude-code", "b", "2026-12-23T01:00:00Z"),
                                session_json("claude-code", "a", "2026-12-23T02:00:00Z")],
                   "next_cursor": null}),
        );
        assert_eq!(picker.page, 0);
        assert_eq!(picker.rows.len(), 2, "duplicate key seen once");
        assert!(!picker.has_more());
    }

    #[test]
    fn pager_pages_past_a_full_page_and_back() {
        let mut picker = Picker::default();
        picker.open(None);
        let sessions: Vec<Value> = (0..=SESSION_PAGE_SIZE)
            .map(|at| {
                session_json(
                    "codex",
                    &format!("s{at}"),
                    &format!("2026-12-23T00:{:02}:{:02}Z", at / 60, at % 60),
                )
            })
            .collect();
        settle(
            &mut picker,
            "codex",
            json!({"sessions": sessions, "next_cursor": null}),
        );
        assert_eq!(picker.rows.len(), SESSION_PAGE_SIZE);
        assert!(picker.has_more(), "one buffered row left");
        picker.navigate(1);
        assert!(picker.outbox.is_empty(), "buffered, no refetch");
        assert_eq!(picker.page, 1);
        assert_eq!(picker.rows.len(), 1);
        assert!(!picker.has_more());
        picker.navigate(0);
        assert_eq!(picker.page, 0);
        assert_eq!(picker.rows.len(), SESSION_PAGE_SIZE);
    }

    #[test]
    fn pager_repeated_cursor_errors_and_refresh_reasks() {
        let mut picker = Picker::default();
        picker.open(None);
        settle(
            &mut picker,
            "pi",
            json!({"sessions": [], "next_cursor": "same"}),
        );
        assert!(picker.rows.is_empty());
        assert!(picker.has_more());
        picker.navigate(1);
        settle(
            &mut picker,
            "pi",
            json!({"sessions": [], "next_cursor": "same"}),
        );
        assert!(!picker.has_more());
        assert_eq!(
            picker.errors,
            [(
                "pi".to_owned(),
                "The agent repeated a session page. Refresh to try again.".to_owned()
            )]
        );
        // Refresh drops pages/cursors/errors and re-asks
        // every provider from a null cursor.
        picker.refresh();
        assert!(picker.errors.is_empty());
        assert!(picker.loading);
        assert_eq!(picker.outbox.len(), SESSION_PROVIDERS.len());
        assert_eq!(picker.outbox[0].rpc().1["cursor"], Value::Null);
    }
}
