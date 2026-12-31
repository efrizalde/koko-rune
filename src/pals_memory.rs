//! Pals saved memories + Settings > Memory (v1
//! `44e1640` `pals/SavedMemories.tsx`,
//! `pals/memory.ts`, `settings/Memory.tsx`, and the
//! Memory page of `pals/PalSettings.tsx`): one
//! scope's entries grouped About you / Preferences /
//! Projects / References (a project's own by
//! Preferences / Decisions / Fixes / Finished work)
//! with title + opening line, `memory.search`, and
//! an entry opened in place to read/edit, saving as
//! you type (800ms debounce, `expected_updated_at`
//! conflict -> "Use latest" / "Keep my changes").
//! Settings offers every scope from `memory.scopes`
//! (About you first, then each Pal's, then each
//! project's; #2357), the experimental project
//! memory switch (`settings.project_memory`, absent
//! when the daemon has none), and Delete all for a
//! project scope (`memory.clear`); the Pal drawer
//! shows the Pal's own list plus the shared
//! About-you list. Capture/distill is daemon-side
//! and ships via the bundled kokod.
//!
//! Disjoint from the rest of Pals (other r36 lanes):
//! this module owns the memory state, wire shapes
//! and paint; wiring is one settings tab, one
//! `Call::Memory` variant, and `pal_memory_section`
//! for the drawer lane to mount. `memory.changed`
//! re-reads the named scope's loaded lists + scopes
//! (r37); delete asks the v1 420 AlertDialog over
//! the mounting surface (r50); the scope Select
//! popover takes v1 kit-Select keyboard (r51:
//! highlight clamped, Enter/Space pick, Escape/Tab
//! close, outside-press close, hover highlight and
//! type-ahead r56) and the memory-scope/
//! memory-entries settings-search entries land
//! here; toast paint is owed
//! (docs/pals-memory-r36.md).

use rune::{Color, El, Icon, TextEdit, col, el, icon, row, text_input};
use serde_json::{Value, json};

use crate::settings::{On, button, section, section_title_accessory, select, setting_row, switch};
use crate::{CHECK, SEARCH, State, Tokens, font, glyph, label};

pub(crate) static BRAIN: Icon = glyph(
    "ai-brain-01",
    r#"<path d="M12 4.5v15M12 4.5a3.2 3.2 0 0 0-3.2-3.2H8a3.5 3.5 0 0 0-3.5 3.5v.7A3.8 3.8 0 0 0 3 9.3v.9a3.8 3.8 0 0 0 1.5 3.8v.7A3.5 3.5 0 0 0 8 18.2h.8A3.2 3.2 0 0 0 12 15M12 4.5a3.2 3.2 0 0 1 3.2-3.2H16a3.5 3.5 0 0 1 3.5 3.5v.7A3.8 3.8 0 0 1 21 9.3v.9a3.8 3.8 0 0 1-1.5 3.8v.7A3.5 3.5 0 0 1 16 18.2h-.8A3.2 3.2 0 0 1 12 15" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" transform="translate(0 1.8)"/>"#,
);
static ARROW_L: Icon = glyph(
    "arrow-left",
    r#"<path d="M20 12H5M11 6l-6 6 6 6" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static TRASH: Icon = glyph(
    "trash",
    r#"<path d="M4 7h16M9.5 7V4.8A.8.8 0 0 1 10.3 4h3.4a.8.8 0 0 1 .8.8V7m3 0-.8 12.2a1.8 1.8 0 0 1-1.8 1.8H9.1a1.8 1.8 0 0 1-1.8-1.8L6.5 7" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>"#,
);

/// v1 `MEMORY_TITLE_MAX_CHARS` / `MEMORY_BODY_HARD_BYTES`.
pub const TITLE_MAX_CHARS: usize = 100;
pub const BODY_HARD_BYTES: usize = 8192;
/// v1 `SAVE_DELAY_MS` / `SEARCH_DELAY_MS`.
const SAVE_DELAY_SECS: f64 = 0.8;
const SEARCH_DELAY_SECS: f64 = 0.25;

/// One memory scope (v1 `MemoryScope`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope {
    User,
    Pal(String),
    Project(String),
}

impl Scope {
    /// v1 `memoryScopeKey`.
    pub fn key(&self) -> String {
        match self {
            Self::User => "user".to_owned(),
            Self::Pal(id) => format!("pal:{id}"),
            Self::Project(id) => format!("project:{id}"),
        }
    }

    fn json(&self) -> Value {
        match self {
            Self::User => json!({ "kind": "user" }),
            Self::Pal(id) => json!({ "kind": "pal", "pal_id": id }),
            Self::Project(id) => json!({ "kind": "project", "project_id": id }),
        }
    }

    fn parse(v: &Value) -> Option<Self> {
        match v.get("kind").and_then(Value::as_str) {
            Some("user") => Some(Self::User),
            Some("pal") => v
                .get("pal_id")
                .and_then(Value::as_str)
                .map(|id| Self::Pal(id.to_owned())),
            Some("project") => v
                .get("project_id")
                .and_then(Value::as_str)
                .map(|id| Self::Project(id.to_owned())),
            _ => None,
        }
    }

    /// v1 `READERS`: who reads this scope.
    fn readers(&self) -> &'static str {
        match self {
            Self::User => "Shared by every Pal.",
            Self::Pal(_) => "Only this Pal reads them.",
            Self::Project(_) => "Shared by every agent in this project.",
        }
    }

    /// v1 `FORGETS`: who loses a deleted entry.
    fn forgets(&self) -> &'static str {
        match self {
            Self::User => "Every Pal",
            Self::Pal(_) => "This Pal",
            Self::Project(_) => "Every agent in this project",
        }
    }
}

/// A project entry's provenance (v1
/// `ProjectMemoryDetails`, #2357).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectDetails {
    /// `preference` / `decision` / `fix` / `goal`.
    pub kind: String,
    /// Koko's rules wrote it from a chat.
    pub automatic: bool,
    /// The chat it came from, which may be gone.
    pub thread_id: Option<String>,
    /// How many older versions it replaced.
    pub replaces: u64,
}

impl ProjectDetails {
    fn parse(v: &Value) -> Option<Self> {
        Some(Self {
            kind: v.get("kind").and_then(Value::as_str)?.to_owned(),
            automatic: v.get("automatic").and_then(Value::as_bool).unwrap_or(false),
            thread_id: v
                .get("thread_id")
                .and_then(Value::as_str)
                .map(str::to_owned),
            replaces: v.get("replaces").and_then(Value::as_u64).unwrap_or(0),
        })
    }
}

/// Who wrote a project's entry, and what it replaced
/// (v1 `projectMemorySource`).
pub fn project_source(details: &ProjectDetails) -> String {
    let by = if details.automatic {
        "Koko saved this from a chat."
    } else {
        "Saved by an agent or edited by you."
    };
    match details.replaces {
        0 => by.to_owned(),
        1 => format!("{by} It replaced an older version."),
        n => format!("{by} It replaced {n} older versions."),
    }
}

/// One entry summary (v1 `MemoryEntrySummary`);
/// `body` is filled only by `memory.read`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub kind: String,
    pub title: String,
    pub description: String,
    pub updated_at: String,
    pub body: String,
    /// Only on an entry of a project's memory.
    pub project: Option<ProjectDetails>,
}

impl Entry {
    fn parse(v: &Value) -> Option<Self> {
        let text = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
        let name = text("name");
        if name.is_empty() {
            return None;
        }
        Some(Self {
            name,
            kind: text("type"),
            title: text("title"),
            description: text("description"),
            updated_at: text("updated_at"),
            body: text("body"),
            project: v.get("project").and_then(ProjectDetails::parse),
        })
    }
}

/// One scope Settings offers (v1 `MemoryScopeInfo`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeInfo {
    pub scope: Scope,
    pub label: String,
    pub entries: u64,
    pub index_bytes: u64,
    pub enabled: bool,
}

/// One `memory.search` hit (v1 `MemorySearchHit`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub entry: Entry,
    pub scope: Scope,
    pub snippet: String,
}

/// Which mounted list a call belongs to: the
/// Settings page, or the Pal drawer's two lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Settings,
    Pal,
    User,
    /// Receipt-opened entry sheet (v1
    /// `MemoryEntrySheet`); editor only, no list.
    Receipt,
}

/// A save/delete that replaces a newer entry
/// (v1 `force: true`, only sent when true).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Force {
    No,
    Yes,
}

/// One memory daemon call (v1 `pals/memory.ts`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemCall {
    Scopes,
    List {
        slot: Slot,
        scope: Scope,
    },
    Search {
        slot: Slot,
        scope: Scope,
        query: String,
    },
    Read {
        slot: Slot,
        scope: Scope,
        name: String,
    },
    Update {
        slot: Slot,
        scope: Scope,
        name: String,
        title: String,
        body: String,
        expected: Option<String>,
        force: Force,
    },
    Delete {
        slot: Slot,
        scope: Scope,
        name: String,
        expected: Option<String>,
        force: Force,
    },
    /// Delete everything one scope holds (v1
    /// `clearMemory`, Settings project scope only);
    /// label/count ride along for the toast/dialog.
    Clear {
        scope: Scope,
        label: String,
    },
}

impl MemCall {
    /// Wire method + params, exactly as v1 sends them.
    pub fn rpc(&self) -> (&'static str, Value) {
        match self {
            Self::Scopes => ("memory.scopes", json!({})),
            Self::List { scope, .. } => ("memory.list", json!({ "scope": scope.json() })),
            Self::Search { scope, query, .. } => (
                "memory.search",
                json!({ "scope": scope.json(), "query": query, "limit": 50 }),
            ),
            Self::Read { scope, name, .. } => (
                "memory.read",
                json!({ "scope": scope.json(), "name": name }),
            ),
            Self::Update {
                scope,
                name,
                title,
                body,
                expected,
                force,
                ..
            } => {
                let mut params = json!({
                    "scope": scope.json(), "name": name, "title": title,
                    "body": body, "expected_updated_at": expected,
                });
                if *force == Force::Yes {
                    params["force"] = json!(true);
                }
                ("memory.update", params)
            }
            Self::Delete {
                scope,
                name,
                expected,
                force,
                ..
            } => {
                let mut params = json!({
                    "scope": scope.json(), "name": name,
                    "expected_updated_at": expected,
                });
                if *force == Force::Yes {
                    params["force"] = json!(true);
                }
                ("memory.delete", params)
            }
            Self::Clear { scope, .. } => (
                "memory.clear",
                json!({ "scope": scope.json(), "confirm": true }),
            ),
        }
    }

    /// Reads may drop silently offline; mutations
    /// must settle named (settings `Call` contract).
    pub fn is_mutation(&self) -> bool {
        matches!(
            self,
            Self::Update { .. } | Self::Delete { .. } | Self::Clear { .. }
        )
    }
}

/// v1 `MEMORY_GROUPS` order + labels.
const GROUPS: [(&str, &str); 4] = [
    ("user", "About you"),
    ("feedback", "Preferences"),
    ("project", "Projects"),
    ("reference", "References"),
];

/// v1 `PROJECT_MEMORY_GROUPS`: a project's memory
/// is grouped by what it holds instead.
const PROJECT_GROUPS: [(&str, &str); 4] = [
    ("preference", "Preferences"),
    ("decision", "Decisions"),
    ("fix", "Fixes"),
    ("goal", "Finished work"),
];

/// v1 `groupMemoryEntries`: grouped in `GROUPS`
/// order (or `PROJECT_GROUPS` when any entry carries
/// project details), newest first in each (name
/// breaks ties); empty groups and unknown types are
/// left out.
pub fn group_entries(entries: &[Entry]) -> Vec<(&'static str, Vec<&Entry>)> {
    let groups = if entries.iter().any(|entry| entry.project.is_some()) {
        &PROJECT_GROUPS
    } else {
        &GROUPS
    };
    groups
        .iter()
        .filter_map(|(kind, label)| {
            let mut items: Vec<&Entry> = entries
                .iter()
                .filter(|entry| {
                    entry
                        .project
                        .as_ref()
                        .map_or(entry.kind.as_str(), |project| project.kind.as_str())
                        == *kind
                })
                .collect();
            items.sort_by(|a, b| {
                b.updated_at
                    .cmp(&a.updated_at)
                    .then_with(|| a.name.cmp(&b.name))
            });
            (!items.is_empty()).then_some((*label, items))
        })
        .collect()
}

/// v1 `memoryPreview`: the description, else the
/// body's first non-empty line.
pub fn preview(entry: &Entry) -> &str {
    let source = if entry.description.trim().is_empty() {
        &entry.body
    } else {
        &entry.description
    };
    source
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("")
}

/// v1 `useMemoryScopes` order: About you first,
/// then each Pal's, then each project's, by label
/// within a kind.
pub fn sort_scopes(scopes: &mut [ScopeInfo]) {
    fn rank(scope: &Scope) -> u8 {
        match scope {
            Scope::User => 0,
            Scope::Pal(_) => 1,
            Scope::Project(_) => 2,
        }
    }
    scopes.sort_by(|a, b| {
        rank(&a.scope)
            .cmp(&rank(&b.scope))
            .then_with(|| a.label.cmp(&b.label))
    });
}

/// v1 title validation (`palCharCount` = code points).
pub fn title_problem(title: &str) -> Option<String> {
    let count = title.chars().count();
    if title.trim().is_empty() {
        Some("Add a title".to_owned())
    } else if count > TITLE_MAX_CHARS {
        Some(format!("Title is {count} of {TITLE_MAX_CHARS} characters"))
    } else {
        None
    }
}

/// v1 body validation (hard byte cap).
pub fn body_problem(body: &str) -> Option<&'static str> {
    (body.len() > BODY_HARD_BYTES).then_some("Too long to save. Keep a memory under 8 KB.")
}

/// The daemon error code is lost on the settings
/// call path (message string only), so v1's
/// `isConflict` / `isMethodNotFound` match on the
/// message text until the code is carried through.
fn is_conflict(reason: &str) -> bool {
    let lower = reason.to_lowercase();
    lower.contains("conflict") || lower.contains("-32004")
}

fn is_unsupported(reason: &str) -> bool {
    let lower = reason.to_lowercase();
    lower.contains("method not found") || lower.contains("-32601")
}

fn parse_scopes(v: &Value) -> Vec<ScopeInfo> {
    let mut scopes: Vec<ScopeInfo> = v
        .get("scopes")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    Some(ScopeInfo {
                        scope: Scope::parse(row.get("scope")?)?,
                        label: row
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_owned(),
                        entries: row.get("entries").and_then(Value::as_u64).unwrap_or(0),
                        index_bytes: row.get("index_bytes").and_then(Value::as_u64).unwrap_or(0),
                        enabled: row.get("enabled").and_then(Value::as_bool).unwrap_or(true),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    sort_scopes(&mut scopes);
    scopes
}

fn parse_entries(v: &Value) -> Vec<Entry> {
    v.get("entries")
        .and_then(Value::as_array)
        .map(|rows| rows.iter().filter_map(Entry::parse).collect())
        .unwrap_or_default()
}

fn parse_hits(v: &Value) -> Vec<Hit> {
    v.get("hits")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    Some(Hit {
                        entry: Entry::parse(row)?,
                        scope: row
                            .get("scope")
                            .and_then(Scope::parse)
                            .unwrap_or(Scope::User),
                        // v1 strips the ** highlight marks.
                        snippet: row
                            .get("snippet")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .replace("**", ""),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Editor save state (v1 `SaveState`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveState {
    Idle,
    Saving,
    Saved,
    Conflict,
    Error(String),
}

/// One entry open in place (v1 `MemoryEntryEditor`).
pub struct Editor {
    pub name: String,
    pub entry: Option<Entry>,
    pub load_error: Option<String>,
    pub title: TextEdit,
    pub body: TextEdit,
    saved_title: String,
    saved_body: String,
    /// `updated_at` when opened/last saved: a save
    /// expects it unchanged since (v1 `expected`).
    expected: Option<String>,
    pub save: SaveState,
    pub confirm_delete: bool,
    /// When the text last diverged (autosave clock).
    dirty_since: Option<f64>,
}

impl Editor {
    fn new(name: String) -> Self {
        Self {
            name,
            entry: None,
            load_error: None,
            title: TextEdit::default(),
            body: TextEdit::default(),
            saved_title: String::new(),
            saved_body: String::new(),
            expected: None,
            save: SaveState::Idle,
            confirm_delete: false,
            dirty_since: None,
        }
    }

    fn load(&mut self, entry: Entry) {
        self.title = TextEdit::new(&entry.title);
        self.body = TextEdit::new(&entry.body);
        self.saved_title.clone_from(&entry.title);
        self.saved_body.clone_from(&entry.body);
        self.expected = Some(entry.updated_at.clone());
        self.entry = Some(entry);
        self.load_error = None;
        self.save = SaveState::Idle;
        self.dirty_since = None;
    }

    fn dirty(&self) -> bool {
        self.entry.is_some()
            && (self.title.text != self.saved_title || self.body.text != self.saved_body)
    }

    fn saveable(&self) -> bool {
        self.dirty()
            && title_problem(&self.title.text).is_none()
            && body_problem(&self.body.text).is_none()
            && !matches!(self.save, SaveState::Conflict | SaveState::Saving)
    }
}

/// One scope's list + search + open entry
/// (v1 `SavedMemories` + `useMemoryEntries`).
pub struct Saved {
    pub scope: Scope,
    pub entries: Vec<Entry>,
    pub loaded: bool,
    /// The daemon has no saved memories (older Koko).
    pub unsupported: bool,
    pub error: Option<String>,
    pub query: TextEdit,
    pub hits: Option<Vec<Hit>>,
    pub open: Option<Editor>,
    requested: bool,
    search_due: Option<f64>,
    sent_query: String,
}

impl Saved {
    fn new(scope: Scope) -> Self {
        Self {
            scope,
            entries: Vec::new(),
            loaded: false,
            unsupported: false,
            error: None,
            query: TextEdit::default(),
            hits: None,
            open: None,
            requested: false,
            search_due: None,
            sent_query: String::new(),
        }
    }

    /// Point at another scope (v1 remounts on
    /// `scopeKey`): list, query and editor reset.
    fn retarget(&mut self, scope: Scope) {
        *self = Self::new(scope);
    }
}

/// All memory surfaces' state, held on `Settings`.
pub struct MemoryState {
    pub scopes: Vec<ScopeInfo>,
    pub scopes_loaded: bool,
    pub scopes_unsupported: bool,
    scopes_requested: bool,
    /// Chosen scope key (v1 `chosen`; empty until
    /// picked, so the first scope holding something
    /// shows instead of an empty "About you").
    pub chosen: String,
    /// Scope key last shown with entries (v1
    /// `shown`): stays shown when another scope gets
    /// its first memory meanwhile.
    shown: Option<String>,
    /// Delete-all confirm open (v1 `DeleteAll`
    /// AlertDialog, project scope only).
    pub confirm_clear: bool,
    pub settings: Saved,
    /// Pal drawer lists (scope set by the drawer
    /// via `open_pal`); user list is the shared one.
    pub pal: Saved,
    pub user: Saved,
    /// Receipt sheet editor (scope set per open).
    pub receipt: Saved,
    /// Receipt sheet shown (v1 `PalsUi.entry`).
    pub receipt_open: bool,
    /// Last delete/conflict note (v1 toast text;
    /// painted inline until toasts are wired here).
    pub notice: Option<String>,
    /// Scope picker menu open (Settings > Memory).
    pub scope_menu_open: bool,
    /// Highlighted scope row while the picker is open
    /// (v1 kit Select `active`); seeded scenes open
    /// the menu directly with the current scope (0).
    pub scope_active: usize,
    /// Window origin of the zero-height anchor under
    /// the scope card, captured on layout; the root
    /// overlay menu hangs off it (scroll/resize
    /// follow). Default is the seeded 1280x820
    /// geometry so the seeded scene paints in place
    /// on its first frame.
    pub scope_anchor: (f32, f32),
}

impl Default for MemoryState {
    fn default() -> Self {
        Self {
            scopes: Vec::new(),
            scopes_loaded: false,
            scopes_unsupported: false,
            scopes_requested: false,
            chosen: String::new(),
            shown: None,
            confirm_clear: false,
            settings: Saved::new(Scope::User),
            pal: Saved::new(Scope::Pal(String::new())),
            user: Saved::new(Scope::User),
            receipt: Saved::new(Scope::User),
            receipt_open: false,
            notice: None,
            scope_menu_open: false,
            scope_active: 0,
            scope_anchor: (449.5, 316.9),
        }
    }
}

impl MemoryState {
    fn slot(&mut self, slot: Slot) -> &mut Saved {
        match slot {
            Slot::Settings => &mut self.settings,
            Slot::Pal => &mut self.pal,
            Slot::User => &mut self.user,
            Slot::Receipt => &mut self.receipt,
        }
    }

    fn slot_ref(&self, slot: Slot) -> &Saved {
        match slot {
            Slot::Settings => &self.settings,
            Slot::Pal => &self.pal,
            Slot::User => &self.user,
            Slot::Receipt => &self.receipt,
        }
    }

    /// Escape on the delete AlertDialog (v1 innermost
    /// layer): close the confirm, keep the editor.
    pub fn close_delete_confirm(&mut self) -> bool {
        if self.confirm_clear {
            self.confirm_clear = false;
            return true;
        }
        for slot in [Slot::Receipt, Slot::Pal, Slot::User, Slot::Settings] {
            if let Some(editor) = &mut self.slot(slot).open
                && editor.confirm_delete
            {
                editor.confirm_delete = false;
                return true;
            }
        }
        false
    }

    /// The scope Settings paints (v1 `current`): the
    /// chosen one, else the one last shown holding
    /// something, else the first that holds
    /// something, else the first.
    pub fn current(&self) -> Option<&ScopeInfo> {
        let by_key = |key: Option<&str>| {
            key.and_then(|key| self.scopes.iter().find(|info| info.scope.key() == key))
        };
        by_key(Some(&self.chosen))
            .or_else(|| by_key(self.shown.as_deref()))
            .or_else(|| self.scopes.iter().find(|info| info.entries > 0))
            .or_else(|| self.scopes.first())
    }

    /// Settings tab entered (connected): read the
    /// scopes once, then the current scope's list.
    pub fn enter_settings(&mut self) -> Vec<MemCall> {
        let mut calls = Vec::new();
        if !self.scopes_requested && !self.scopes_loaded {
            self.scopes_requested = true;
            calls.push(MemCall::Scopes);
        }
        if !self.settings.requested && !self.settings.loaded {
            self.settings.requested = true;
            calls.push(MemCall::List {
                slot: Slot::Settings,
                scope: self.settings.scope.clone(),
            });
        }
        calls
    }

    /// Pal drawer Memory page opened for `pal_id`:
    /// point both lists at their scopes and read.
    pub fn open_pal(&mut self, pal_id: &str) -> Vec<MemCall> {
        let mut calls = Vec::new();
        if self.pal.scope != Scope::Pal(pal_id.to_owned()) {
            self.pal.retarget(Scope::Pal(pal_id.to_owned()));
        }
        for slot in [Slot::Pal, Slot::User] {
            let saved = self.slot(slot);
            if !saved.requested {
                saved.requested = true;
                calls.push(MemCall::List {
                    slot,
                    scope: saved.scope.clone(),
                });
            }
        }
        calls
    }

    /// Scope trigger press (v1 Select onClick): opens
    /// the popover highlighting the shown scope, or
    /// closes it when already open.
    pub fn toggle_scope_menu(&mut self) {
        if self.scope_menu_open {
            self.scope_menu_open = false;
            return;
        }
        self.scope_active = self
            .current()
            .and_then(|current| {
                self.scopes
                    .iter()
                    .position(|info| info.scope == current.scope)
            })
            .unwrap_or(0);
        self.scope_menu_open = true;
    }

    /// Scope row titles in menu order (v1 Select
    /// option labels): the user scope paints "About
    /// you", a Pal scope its label. Type-ahead
    /// matches these, exactly what the rows paint.
    pub fn scope_labels(&self) -> Vec<String> {
        self.scopes.iter().map(scope_title).collect()
    }

    /// Highlight move (v1 Select `move`): clamps at
    /// both ends, never wraps; Home/End arrive as
    /// `isize::MIN/MAX` sentinels folded by the clamp.
    pub fn move_scope_active(&mut self, step: isize) {
        if !self.scope_menu_open {
            return;
        }
        let last = self.scopes.len().saturating_sub(1);
        self.scope_active = self
            .scope_active
            .saturating_add_signed(step.clamp(-64, 64))
            .min(last);
    }

    /// Highlighted row picked (v1 Select Enter/Space
    /// `pick`): same commit as a row press; a stale
    /// highlight past the scopes only closes.
    pub fn pick_scope_active(&mut self) -> Vec<MemCall> {
        let Some(info) = self.scopes.get(self.scope_active) else {
            self.scope_menu_open = false;
            return Vec::new();
        };
        let key = info.scope.key();
        self.choose_scope(&key)
    }

    /// Scope picker row picked (v1 Select onChange):
    /// close the menu, remount the list on that scope
    /// and read it. Picking the scope already shown
    /// (or an unknown key) only closes the menu — the
    /// loaded list and any open editor stay put.
    pub fn choose_scope(&mut self, key: &str) -> Vec<MemCall> {
        self.scope_menu_open = false;
        let Some(info) = self.scopes.iter().find(|info| info.scope.key() == key) else {
            return Vec::new();
        };
        if info.scope == self.settings.scope {
            // Already shown (v1: same `scopeKey`, no
            // remount); the pick still sticks.
            self.chosen = info.scope.key();
            return Vec::new();
        }
        self.chosen = info.scope.key();
        self.settings.retarget(info.scope.clone());
        self.settings.requested = true;
        vec![MemCall::List {
            slot: Slot::Settings,
            scope: info.scope.clone(),
        }]
    }

    /// Open one entry in place (v1 row press).
    pub fn open_entry(&mut self, slot: Slot, name: &str) -> Vec<MemCall> {
        let saved = self.slot(slot);
        saved.open = Some(Editor::new(name.to_owned()));
        vec![MemCall::Read {
            slot,
            scope: saved.scope.clone(),
            name: name.to_owned(),
        }]
    }

    /// Receipt press (v1 `openMemoryEntry`): point the
    /// sheet editor at the entry's scope and read it.
    pub fn open_receipt(&mut self, scope: Scope, name: &str) -> Vec<MemCall> {
        if self.receipt.scope != scope {
            self.receipt.retarget(scope);
        }
        self.receipt_open = true;
        self.open_entry(Slot::Receipt, name)
    }

    /// Sheet closed (v1 `closeMemoryEntry`); the editor
    /// state stays for the slide-out / next open.
    pub fn close_receipt(&mut self) {
        self.receipt_open = false;
    }

    /// `memory.changed` (v1 `pals/memory.ts`): re-read
    /// every loaded list on the named scope (all loaded
    /// lists when the scope is absent) plus the scope
    /// counts once scopes are known. Lists never
    /// opened stay unread; their first open reads.
    pub fn changed(&mut self, scope: Option<&crate::pals_rpc::MemoryScope>) -> Vec<MemCall> {
        let wanted = scope.map(|scope| match scope {
            crate::pals_rpc::MemoryScope::User => Scope::User,
            crate::pals_rpc::MemoryScope::Pal { pal_id } => Scope::Pal(pal_id.clone()),
            crate::pals_rpc::MemoryScope::Project { project_id } => {
                Scope::Project(project_id.clone())
            }
        });
        let mut calls = Vec::new();
        if self.scopes_loaded && !self.scopes_unsupported {
            calls.push(MemCall::Scopes);
        }
        for slot in [Slot::Settings, Slot::Pal, Slot::User, Slot::Receipt] {
            let saved = self.slot(slot);
            let matches = wanted.as_ref().is_none_or(|scope| &saved.scope == scope);
            if matches && (saved.loaded || saved.requested) {
                calls.push(MemCall::List {
                    slot,
                    scope: saved.scope.clone(),
                });
            }
            // An open, unedited entry follows the
            // change; a dirty one keeps the user's
            // text and meets it as a save conflict.
            if matches
                && let Some(editor) = &saved.open
                && editor.entry.is_some()
                && !editor.dirty()
                && !matches!(editor.save, SaveState::Saving | SaveState::Conflict)
            {
                calls.push(MemCall::Read {
                    slot,
                    scope: saved.scope.clone(),
                    name: editor.name.clone(),
                });
            }
        }
        calls
    }

    /// Debounced search + autosave (v1 timers),
    /// driven from the settings tick.
    pub fn tick(&mut self, now: f64) -> Vec<MemCall> {
        let mut calls = Vec::new();
        for slot in [Slot::Settings, Slot::Pal, Slot::User, Slot::Receipt] {
            let saved = self.slot(slot);
            let query = saved.query.text.trim().to_owned();
            if query != saved.sent_query {
                // v1: empty query clears hits at once,
                // otherwise search after 250ms quiet.
                if query.is_empty() {
                    saved.hits = None;
                    saved.sent_query.clone_from(&query);
                    saved.search_due = None;
                } else if saved.search_due.is_none() {
                    saved.search_due = Some(now + SEARCH_DELAY_SECS);
                }
            }
            if saved.search_due.is_some_and(|due| now >= due) {
                saved.search_due = None;
                saved.sent_query.clone_from(&query);
                if !query.is_empty() {
                    calls.push(MemCall::Search {
                        slot,
                        scope: saved.scope.clone(),
                        query,
                    });
                }
            }
            if let Some(editor) = &mut saved.open {
                if editor.saveable() {
                    let since = *editor.dirty_since.get_or_insert(now);
                    if now - since >= SAVE_DELAY_SECS {
                        editor.dirty_since = None;
                        editor.save = SaveState::Saving;
                        calls.push(MemCall::Update {
                            slot,
                            scope: saved.scope.clone(),
                            name: editor.name.clone(),
                            title: editor.title.text.trim().to_owned(),
                            body: editor.body.text.clone(),
                            expected: editor.expected.clone(),
                            force: Force::No,
                        });
                    }
                } else if !editor.dirty() {
                    editor.dirty_since = None;
                }
            }
        }
        calls
    }

    /// Settle one call; returns follow-up reads
    /// (v1 `memory.changed` re-read, approximated by
    /// re-reading after our own writes).
    pub fn apply(&mut self, call: &MemCall, result: Result<Value, String>) -> Vec<MemCall> {
        match (call, result) {
            (MemCall::Scopes, Ok(value)) => {
                self.scopes = parse_scopes(&value);
                self.scopes_loaded = true;
                self.scopes_unsupported = false;
                // v1 render: a shown scope holding
                // something stays the shown one.
                if let Some(info) = self.current()
                    && info.entries > 0
                {
                    self.shown = Some(info.scope.key());
                }
                // Keep the painted list on the chosen
                // scope once scopes are known.
                if let Some(info) = self.current()
                    && self.settings.scope != info.scope
                {
                    let scope = info.scope.clone();
                    self.settings.retarget(scope.clone());
                    self.settings.requested = true;
                    return vec![MemCall::List {
                        slot: Slot::Settings,
                        scope,
                    }];
                }
                Vec::new()
            }
            (MemCall::Scopes, Err(reason)) => {
                self.scopes_loaded = true;
                self.scopes_unsupported = is_unsupported(&reason);
                self.scopes_requested = false;
                Vec::new()
            }
            (MemCall::List { slot, .. }, Ok(value)) => {
                let saved = self.slot(*slot);
                saved.entries = parse_entries(&value);
                saved.loaded = true;
                saved.unsupported = false;
                saved.error = None;
                Vec::new()
            }
            (MemCall::List { slot, .. }, Err(reason)) => {
                let saved = self.slot(*slot);
                saved.loaded = true;
                saved.unsupported = is_unsupported(&reason);
                saved.error = Some(reason);
                saved.requested = false;
                Vec::new()
            }
            (MemCall::Search { slot, query, .. }, Ok(value)) => {
                let saved = self.slot(*slot);
                if saved.sent_query == *query {
                    saved.hits = Some(parse_hits(&value));
                }
                Vec::new()
            }
            (MemCall::Search { slot, .. }, Err(_)) => {
                // v1: a failed search reads as no matches.
                self.slot(*slot).hits = Some(Vec::new());
                Vec::new()
            }
            (MemCall::Read { slot, name, .. }, Ok(value)) => {
                let saved = self.slot(*slot);
                if let Some(editor) = &mut saved.open
                    && editor.name == *name
                    && let Some(entry) = Entry::parse(&value)
                {
                    editor.load(entry);
                }
                Vec::new()
            }
            (MemCall::Read { slot, name, .. }, Err(reason)) => {
                let saved = self.slot(*slot);
                if let Some(editor) = &mut saved.open
                    && editor.name == *name
                {
                    editor.load_error = Some(reason);
                }
                Vec::new()
            }
            (
                MemCall::Update {
                    slot,
                    name,
                    title,
                    body,
                    ..
                },
                Ok(value),
            ) => {
                let saved = self.slot(*slot);
                if let Some(editor) = &mut saved.open
                    && editor.name == *name
                {
                    if let Some(entry) = Entry::parse(&value) {
                        editor.expected = Some(entry.updated_at.clone());
                        editor.entry = Some(entry);
                    }
                    editor.saved_title.clone_from(title);
                    editor.saved_body.clone_from(body);
                    editor.save = SaveState::Saved;
                }
                self.refresh(*slot)
            }
            (MemCall::Update { slot, name, .. }, Err(reason)) => {
                let saved = self.slot(*slot);
                if let Some(editor) = &mut saved.open
                    && editor.name == *name
                {
                    editor.save = if is_conflict(&reason) {
                        SaveState::Conflict
                    } else {
                        SaveState::Error(reason)
                    };
                }
                Vec::new()
            }
            (MemCall::Delete { slot, name, .. }, Ok(_)) => {
                let saved = self.slot(*slot);
                let title = saved
                    .open
                    .as_ref()
                    .map(|editor| editor.title.text.clone())
                    .filter(|title| !title.is_empty())
                    .unwrap_or_else(|| name.clone());
                saved.open = None;
                saved.entries.retain(|entry| entry.name != *name);
                if *slot == Slot::Receipt {
                    self.receipt_open = false;
                }
                self.notice = Some(format!("Deleted {title}"));
                self.refresh(*slot)
            }
            (MemCall::Delete { slot, name, .. }, Err(reason)) => {
                let conflict = is_conflict(&reason);
                let scope = {
                    let saved = self.slot(*slot);
                    match &mut saved.open {
                        Some(editor) if editor.name == *name => {
                            editor.confirm_delete = false;
                            Some(saved.scope.clone())
                        }
                        _ => None,
                    }
                };
                if let Some(scope) = scope {
                    if conflict {
                        self.notice = Some(
                            "This memory changed since you opened it. \
                             Check the latest version, then delete it again."
                                .to_owned(),
                        );
                        return vec![MemCall::Read {
                            slot: *slot,
                            scope,
                            name: name.clone(),
                        }];
                    }
                    self.notice = Some(reason);
                }
                Vec::new()
            }
            (MemCall::Clear { scope, label }, Ok(_)) => {
                self.confirm_clear = false;
                if self.settings.scope == *scope {
                    self.settings.entries.clear();
                    self.settings.hits = None;
                    self.settings.open = None;
                }
                self.notice = Some(format!("Deleted the memory of {label}"));
                self.refresh(Slot::Settings)
            }
            (MemCall::Clear { .. }, Err(reason)) => {
                self.confirm_clear = false;
                self.notice = Some(reason);
                Vec::new()
            }
        }
    }

    fn refresh(&mut self, slot: Slot) -> Vec<MemCall> {
        if slot == Slot::Receipt {
            return vec![MemCall::Scopes];
        }
        let scope = self.slot_ref(slot).scope.clone();
        vec![MemCall::List { slot, scope }, MemCall::Scopes]
    }

    /// Seeded scene data (settings-memory snap): the
    /// About-you scope plus one Pal, grouped entries
    /// across all four types. Scene-only.
    pub fn seed(&mut self) {
        let entry = |name: &str, kind: &str, title: &str, desc: &str, at: &str| Entry {
            name: name.to_owned(),
            kind: kind.to_owned(),
            title: title.to_owned(),
            description: desc.to_owned(),
            updated_at: at.to_owned(),
            body: desc.to_owned(),
            project: None,
        };
        self.scopes = vec![
            ScopeInfo {
                scope: Scope::User,
                label: "About you".to_owned(),
                entries: 5,
                index_bytes: 1024,
                enabled: true,
            },
            ScopeInfo {
                scope: Scope::Pal("riri".to_owned()),
                label: "Riri".to_owned(),
                entries: 2,
                index_bytes: 512,
                enabled: true,
            },
        ];
        self.scopes_loaded = true;
        self.scopes_requested = true;
        self.chosen = "user".to_owned();
        self.settings.loaded = true;
        self.settings.requested = true;
        self.pal.scope = Scope::Pal("riri".to_owned());
        self.pal.loaded = true;
        self.pal.requested = true;
        self.pal.entries = vec![
            entry(
                "prefers-short-replies",
                "feedback",
                "Prefers short replies",
                "Keep answers brief unless asked to go deep.",
                "2026-12-25T09:00:00Z",
            ),
            entry(
                "release-050",
                "project",
                "0.5.0 release",
                "Pals shipped in 0.5.0; memory is part of it.",
                "2026-12-26T09:00:00Z",
            ),
        ];
        self.user.loaded = true;
        self.user.requested = true;
        self.user.entries = vec![entry(
            "works-on-koko",
            "user",
            "Works on Koko",
            "Building Koko, a desktop app for coding agents.",
            "2026-12-24T09:00:00Z",
        )];
        self.settings.entries = vec![
            entry(
                "prefers-short-replies",
                "feedback",
                "Prefers short replies",
                "Keep answers brief unless asked to go deep.",
                "2026-12-25T09:00:00Z",
            ),
            entry(
                "works-on-koko",
                "user",
                "Works on Koko",
                "Building Koko, a desktop app for coding agents.",
                "2026-12-24T09:00:00Z",
            ),
            entry(
                "release-050",
                "project",
                "0.5.0 release",
                "Pals shipped in 0.5.0; memory is part of it.",
                "2026-12-26T09:00:00Z",
            ),
            entry(
                "tokyo-time",
                "user",
                "Tokyo time for now",
                "In Japan for now; home base is Jakarta.",
                "2026-12-23T09:00:00Z",
            ),
            entry(
                "design-notes",
                "reference",
                "Design notes",
                "DESIGN.md holds the visual tokens.",
                "2026-12-22T09:00:00Z",
            ),
        ];
    }

    /// Seeded receipt sheet (pal-receipt-entry scene):
    /// the remembered entry open in the sheet editor.
    pub fn seed_receipt(&mut self) {
        self.seed();
        self.receipt.retarget(Scope::Pal("riri".to_owned()));
        let mut editor = Editor::new("feedback_short".to_owned());
        editor.load(Entry {
            name: "feedback_short".to_owned(),
            kind: "feedback".to_owned(),
            title: "Prefers short replies".to_owned(),
            description: "Keep answers brief unless asked to go deep.".to_owned(),
            updated_at: "2026-12-25T09:00:00Z".to_owned(),
            body: "Keep answers brief unless asked to go deep.".to_owned(),
            project: None,
        });
        self.receipt.open = Some(editor);
        self.receipt_open = true;
    }
}

fn queue(s: &mut State, calls: Vec<MemCall>) {
    for call in calls {
        s.settings.queue_call(crate::settings::Call::Memory(call));
    }
}

/// v1 `Intl.NumberFormat()` grouping for counts.
fn format_count(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// v1 `memoryCount`.
fn memory_count(entries: u64) -> String {
    if entries == 1 {
        "1 memory".to_owned()
    } else {
        format!("{} memories", format_count(entries))
    }
}

/// Beside every heading only about project memory
/// (v1 `Experimental`, kit `Badge` info: 18 tall,
/// radius 6, info tint 8% light / 16% dark).
fn experimental_badge(t: Tokens) -> El {
    row()
        .key("memory-experimental")
        .h(18.0)
        .items_center()
        .px(3.0)
        .radius(6.0)
        .fill(t.accent().alpha(if t.dark { 0.16 } else { 0.08 }))
        .child(label("Experimental", 11.0, 500.0, t.accent_fg()))
}

/// The project memory switch (v1
/// `ProjectMemorySwitch`); absent when the
/// machine's Koko has no project memory.
fn project_memory_section(s: &State, t: Tokens) -> Option<El> {
    let enabled = crate::settings::project_memory_doc(s.settings.doc.as_ref())?;
    Some(section_title_accessory(
        "Project memory",
        experimental_badge(t),
        vec![setting_row(
            "Remember what agents learn",
            "Koko saves the rules you give, decisions, fixes and finished work from your chats, and starts every new session in the same project with them, whichever agent runs it. It can still miss or misread things. Memories are kept on this machine.",
            switch(
                "project-memory-enabled",
                On::from(enabled),
                t,
                move |s: &mut State| {
                    crate::settings::patch_project_memory(s, On::from(!enabled));
                },
            ),
            t,
        )],
        t,
    ))
}

/// Settings > Memory pane (v1 `settings/Memory.tsx`):
/// project memory switch, "Whose memories" scope
/// card, then "Saved memories" list for the chosen
/// scope.
pub fn pane(s: &State, t: Tokens) -> Vec<El> {
    let memory = &s.settings.memory;
    if memory.scopes_unsupported {
        return vec![
            label(
                "Saved memories need a newer Koko on this machine.",
                14.0,
                400.0,
                t.dim(0.7),
            )
            .wrap(),
        ];
    }
    let mut sections: Vec<El> = project_memory_section(s, t).into_iter().collect();
    let Some(current) = memory.current() else {
        sections.push(
            label(
                if memory.scopes_loaded {
                    "Nothing saved yet."
                } else {
                    "Reading memories…"
                },
                14.0,
                400.0,
                t.dim(0.7),
            )
            .wrap(),
        );
        return sections;
    };
    let title = scope_title(current);
    // The switch above says whether a project's
    // memory is on: the list was read before a
    // change to it (v1 `enabled`).
    let enabled = if matches!(current.scope, Scope::Project(_)) {
        crate::settings::project_memory_doc(s.settings.doc.as_ref()).unwrap_or(current.enabled)
    } else {
        current.enabled
    };
    let desc = format!(
        "{}. {}{}",
        memory_count(current.entries),
        current.scope.readers(),
        if enabled {
            ""
        } else if matches!(current.scope, Scope::Project(_)) {
            " Project memory is off, so agents don\u{2019}t read them."
        } else {
            " Memory is off for it."
        }
    );
    let mut control = row().items_center().gap(8.0);
    if matches!(current.scope, Scope::Project(_)) {
        control = control.child(ghost_button(
            "memory-delete-all".to_owned(),
            "Delete all",
            None,
            t.red,
            t,
            |s: &mut State| {
                s.settings.memory.confirm_clear = true;
            },
        ));
    }
    control = control.child(select("memory-scope", &title, t, |s: &mut State| {
        s.settings.memory.toggle_scope_menu();
    }));
    sections.push(section(
        "Whose memories",
        vec![setting_row(&title, &desc, control, t)],
        t,
    ));
    // Zero-height anchor at the card's bottom edge,
    // always mounted: its layout origin positions
    // the root-overlay menu (see `scope_overlay`)
    // and keeps the sections' identity stable as
    // the menu opens and closes.
    sections.push(el().key("memory-scope-anchor").h(0.0).on_layout(
        |s: &mut State, rect: [f32; 4]| {
            let origin = (rect[0], rect[1]);
            let anchor = &mut s.settings.memory.scope_anchor;
            if (anchor.0 - origin.0).abs() > 0.5 || (anchor.1 - origin.1).abs() > 0.5 {
                *anchor = origin;
            }
        },
    ));
    if let Some(notice) = &memory.notice {
        sections.push(label(notice, 13.0, 400.0, t.dim(0.75)).wrap().pb(12.0));
    }
    // v1 SectionHeading "Saved memories" (with the
    // Experimental badge on a project scope) +
    // PageBlock list (not a card): header pitch
    // matches section, title accessory gap 10.
    let mut heading = row()
        .h(36.0)
        .pb(10.0)
        .items_center()
        .gap(10.0)
        .child(label("Saved memories", 14.0, 600.0, t.text).pl(2.0));
    if matches!(current.scope, Scope::Project(_)) {
        heading = heading.child(experimental_badge(t));
    }
    sections.push(col().pb(30.0).child(heading).child(saved_view(
        s,
        t,
        Slot::Settings,
        "Nothing saved yet",
    )));
    sections
}

/// One scope row's title (v1 Select option label).
fn scope_title(info: &ScopeInfo) -> String {
    if info.scope == Scope::User {
        "About you".to_owned()
    } else {
        info.label.clone()
    }
}

/// Scope picker menu (v1 Select popover): every
/// scope from `memory.scopes`, About you first, with
/// its count (and memory-off note) and a check on
/// the scope shown. Painted at root over the whole
/// window, right-aligned with the card below it,
/// hanging off the in-pane anchor's layout origin:
/// v1 `onMouseDownOutside` is document-level, so
/// the transparent scrim must cover the sidebar
/// and titlebar too — an in-pane scrim is clipped
/// to the settings pane and presses out there
/// never land. Picking a row closes; any press
/// off the menu (trigger included, which toggles
/// shut anyway) closes without picking.
pub fn scope_overlay(s: &State, t: Tokens) -> Option<El> {
    let memory = &s.settings.memory;
    if !memory.scope_menu_open {
        return None;
    }
    let current = memory.current()?;
    let mut menu = col()
        .key("memory-scope-menu")
        .w(260.0)
        .padding(4.0)
        .radius(10.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.08))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
    for (index, info) in memory.scopes.iter().enumerate() {
        let key = info.scope.key();
        let title = scope_title(info);
        let detail = format!(
            "{}{}",
            if info.entries == 1 {
                "1 memory".to_owned()
            } else {
                format!("{} memories", format_count(info.entries))
            },
            if info.enabled {
                ""
            } else {
                " \u{b7} Memory off"
            }
        );
        let checked = info.scope == current.scope;
        let active = index == memory.scope_active;
        menu = menu.child(
            row()
                .key(format!("memory-scope-option-{key}"))
                .role("menuitem")
                .label(title.clone())
                .a11y_selected(checked)
                .h(30.0)
                .items_center()
                .gap(6.0)
                .px(8.0)
                .radius(6.0)
                .hover(t.wash(0.037))
                .fill(if active {
                    t.wash(0.037)
                } else {
                    Color::TRANSPARENT
                })
                .on_hover_change(move |s: &mut State, hovered: bool, _tx: &mut rune::Tx| {
                    // v1 Select onMouseMove: the hovered
                    // row takes the highlight.
                    if hovered {
                        s.settings.memory.scope_active = index;
                    }
                })
                .on_press(move |s: &mut State| {
                    s.settings.memory.scope_active = index;
                    let calls = s.settings.memory.choose_scope(&key);
                    queue(s, calls);
                })
                .child(if checked {
                    icon(&CHECK, 13.0).color(t.text)
                } else {
                    el().size(13.0, 13.0)
                })
                .child(label(&title, 13.0, 400.0, t.text).grow(1.0).truncate())
                .child(label(&detail, 12.0, 400.0, t.dim(0.55))),
        );
    }
    let (anchor_x, anchor_y) = memory.scope_anchor;
    Some(
        el().key("memory-scope-scrim")
            .w_full()
            .h_full()
            .on_press(|s: &mut State| {
                s.settings.memory.scope_menu_open = false;
            })
            .child(menu.absolute(anchor_x + 680.0 - 260.0, anchor_y - 26.0))
            .absolute(0.0, 0.0),
    )
}

/// Pal settings drawer Memory page body (v1
/// `PalSettings` memory section; Learning & routines
/// rows mount below it from `pals_settings`): the
/// memory-off card, the Pal's list, the shared
/// About-you list.
/// Mounted by the Pal settings drawer (r38).
pub fn pal_memory_section(
    s: &State,
    t: Tokens,
    pal_name: &str,
    memory_on: crate::settings::On,
) -> El {
    let mut body = col().gap(16.0);
    if memory_on == crate::settings::On::No {
        body = body.child(
            row()
                .items_center()
                .gap(12.0)
                .padding(14.0)
                .radius(12.0)
                .fill(t.settings_card)
                .border(1.0, t.wash(if t.dark { 0.082 } else { 0.072 }))
                .child(
                    label(
                        "Memory is off for this Pal. Turn it on to let it remember across chats.",
                        13.0,
                        400.0,
                        t.dim(0.75),
                    )
                    .wrap()
                    .grow(1.0),
                )
                .child(button(
                    "pal-memory-capabilities",
                    "Capabilities",
                    t,
                    |s: &mut State| {
                        if let Some(drawer) = &mut s.pals_settings {
                            drawer.page = crate::pals_settings::Page::Capabilities;
                        }
                    },
                )),
        );
    }
    let name = if pal_name.trim().is_empty() {
        "this Pal"
    } else {
        pal_name.trim()
    };
    body.child(list_block(
        s,
        t,
        Slot::Pal,
        &format!("What {name} remembers"),
    ))
    .child(list_block(
        s,
        t,
        Slot::User,
        "About you, shared by every Pal",
    ))
}

fn list_block(s: &State, t: Tokens, slot: Slot, title: &str) -> El {
    col()
        .gap(8.0)
        .child(label(title, 13.0, 600.0, t.text))
        .child(saved_view(s, t, slot, "Nothing saved yet"))
}

/// One scope's saved memories for the Pal detail Mind
/// tab (v1 `SavedMemories` mount there).
pub fn saved_memories(s: &State, t: Tokens, slot: Slot, empty_text: &str) -> El {
    saved_view(s, t, slot, empty_text)
}

/// One scope's saved memories (v1 `SavedMemories`):
/// search field, grouped rows, or the open editor.
fn saved_view(s: &State, t: Tokens, slot: Slot, empty_text: &str) -> El {
    let saved = s.settings.memory.slot_ref(slot);
    if saved.open.is_some() {
        return editor_view(s, t, slot, "All memories");
    }
    if saved.unsupported {
        return label(
            "Saved memories need a newer Koko on this machine.",
            13.0,
            400.0,
            t.dim(0.7),
        )
        .wrap();
    }
    let mut body = col().gap(10.0);
    if !saved.entries.is_empty() || !saved.query.text.is_empty() {
        body = body.child(search_field(s, t, slot));
    }
    if !saved.loaded {
        body = body.child(label("Reading memories…", 13.0, 400.0, t.dim(0.7)));
    } else if let Some(error) = &saved.error {
        body = body.child(problem_row(
            t,
            "Unable to read the memories",
            error,
            Some(("Try again", slot)),
        ));
    } else if let Some(hits) = &saved.hits {
        if hits.is_empty() {
            body = body.child(label("No memories match", 13.0, 400.0, t.dim(0.7)));
        } else {
            let mut rows = col().gap(2.0);
            for hit in hits {
                rows = rows.child(memory_row(t, slot, &hit.entry, &hit.snippet));
            }
            body = body.child(rows);
        }
    } else if saved.entries.is_empty() {
        body = body.child(label(empty_text, 13.0, 400.0, t.dim(0.7)));
    } else {
        for (group_label, entries) in group_entries(&saved.entries) {
            let mut group = col().gap(2.0).child(
                label(group_label, 12.0, 500.0, t.dim(0.6))
                    .font(font(12.0, 500.0).lh(18.0))
                    .pl(8.0),
            );
            for entry in entries {
                group = group.child(memory_row(t, slot, entry, preview(entry)));
            }
            body = body.child(group);
        }
    }
    body
}

fn search_field(s: &State, t: Tokens, slot: Slot) -> El {
    let saved = s.settings.memory.slot_ref(slot);
    row()
        .key(format!("memory-search-{slot:?}"))
        .h(32.0)
        .items_center()
        .gap(6.0)
        .px(10.0)
        .radius(8.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
        .border(1.0, t.wash(0.09))
        .child(icon(&SEARCH, 14.0).color(t.dim(0.55)))
        .child(
            text_input(&saved.query, font(13.0, 400.0))
                .key(format!("memory-search-input-{slot:?}"))
                .label("Search memories")
                .color(t.text)
                .placeholder("Search memories".to_owned(), t.dim(0.45))
                .single_line()
                .on_edit(move |s: &mut State| &mut s.settings.memory.slot(slot).query)
                .grow(1.0)
                .shrink(),
        )
}

/// One list row (v1 `MemoryRow`): title 13/500,
/// preview 12 secondary, pad 6/8, radius 8, hover.
fn memory_row(t: Tokens, slot: Slot, entry: &Entry, preview_text: &str) -> El {
    let title = if entry.title.is_empty() {
        entry.name.clone()
    } else {
        entry.title.clone()
    };
    let name = entry.name.clone();
    let mut row_el = col()
        .key(format!("memory-row-{slot:?}-{}", entry.name))
        .role("button")
        .label(title.clone())
        .gap(1.0)
        .px(8.0)
        .py(6.0)
        .radius(8.0)
        .hover(t.wash(if t.dark { 0.06 } else { 0.045 }))
        .on_press(move |s: &mut State| {
            let calls = s.settings.memory.open_entry(slot, &name);
            queue(s, calls);
        })
        .child(
            label(&title, 13.0, 500.0, t.text)
                .font(font(13.0, 500.0).lh(18.0))
                .truncate(),
        );
    if !preview_text.is_empty() {
        row_el = row_el.child(
            label(preview_text, 12.0, 400.0, t.dim(0.68))
                .font(font(12.0, 400.0).lh(17.0))
                .truncate(),
        );
    }
    row_el
}

/// Problem card (v1 `ProblemRow` shape): title,
/// body, optional primary retry for the slot.
fn problem_row(t: Tokens, title: &str, body_text: &str, retry: Option<(&str, Slot)>) -> El {
    let mut card = col()
        .gap(6.0)
        .padding(14.0)
        .radius(12.0)
        .fill(t.settings_card)
        .border(1.0, t.wash(if t.dark { 0.082 } else { 0.072 }))
        .child(label(title, 13.0, 600.0, t.text))
        .child(label(body_text, 13.0, 400.0, t.dim(0.75)).wrap());
    if let Some((text, slot)) = retry {
        card = card.child(row().child(button(
            &format!("memory-retry-{slot:?}"),
            text,
            t,
            move |s: &mut State| {
                let saved = s.settings.memory.slot(slot);
                saved.error = None;
                saved.loaded = false;
                saved.requested = true;
                let scope = saved.scope.clone();
                queue(s, vec![MemCall::List { slot, scope }]);
            },
        )));
    }
    card
}

fn ghost_button(
    key: String,
    text: &str,
    glyph: Option<&'static Icon>,
    color: Color,
    t: Tokens,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let on_press = std::rc::Rc::new(on_press);
    let key_press = on_press.clone();
    let mut btn = row()
        .key(key)
        .role("button")
        .label(text.to_owned())
        .focusable(true)
        .h(28.0)
        .items_center()
        .gap(6.0)
        .px(10.0)
        .radius(8.0)
        .hover(t.wash(if t.dark { 0.07 } else { 0.05 }))
        .on_press(move |s: &mut State| on_press(s))
        .on_key(
            move |s: &mut State, ev: &rune::KeyEvent, _tx: &mut rune::Tx| {
                if ev.key == rune::Key::Enter || ev.key == rune::Key::Text(" ".into()) {
                    key_press(s);
                    return true;
                }
                false
            },
        );
    if let Some(glyph) = glyph {
        btn = btn.child(icon(glyph, 14.0).color(color));
    }
    btn.child(label(text, 13.0, 500.0, color))
}

/// Save indicator (v1 `SaveLabel`).
fn save_label(state: &SaveState, t: Tokens) -> El {
    match state {
        SaveState::Saving => label("Saving…", 12.0, 400.0, t.dim(0.65)),
        SaveState::Saved => row()
            .items_center()
            .gap(4.0)
            .child(icon(&CHECK, 12.0).color(t.dim(0.65)))
            .child(label("Saved", 12.0, 400.0, t.dim(0.65))),
        SaveState::Error(_) => label("Not saved", 12.0, 400.0, t.red),
        SaveState::Idle | SaveState::Conflict => el(),
    }
}

/// Receipt sheet body: the entry editor, back label
/// "Close" (v1 `backLabel="Close"`).
pub fn receipt_editor_view(s: &State, t: Tokens) -> El {
    editor_view(s, t, Slot::Receipt, "Close")
}

/// One entry read/edited in place (v1
/// `MemoryEntryEditor`): back + save state + delete,
/// conflict card, Title field, Memory textarea.
fn editor_view(s: &State, t: Tokens, slot: Slot, back_label: &str) -> El {
    let saved = s.settings.memory.slot_ref(slot);
    let Some(editor) = &saved.open else {
        return el();
    };
    let mut body = col().gap(12.0).child(
        row()
            .items_center()
            .gap(8.0)
            .child(ghost_button(
                format!("memory-back-{slot:?}"),
                back_label,
                Some(&ARROW_L),
                t.text,
                t,
                move |s: &mut State| {
                    if slot == Slot::Receipt {
                        s.settings.memory.close_receipt();
                    } else {
                        s.settings.memory.slot(slot).open = None;
                    }
                },
            ))
            .child(el().grow(1.0))
            .child(save_label(&editor.save, t))
            .child(if editor.entry.is_some() {
                ghost_button(
                    format!("memory-delete-{slot:?}"),
                    "Delete",
                    Some(&TRASH),
                    t.red,
                    t,
                    move |s: &mut State| {
                        if let Some(editor) = &mut s.settings.memory.slot(slot).open {
                            editor.confirm_delete = true;
                        }
                    },
                )
            } else {
                el()
            }),
    );
    if let Some(error) = &editor.load_error {
        body = body.child(problem_row(
            t,
            "Unable to read this memory",
            error,
            Some(("Try again", slot)),
        ));
    } else if editor.entry.is_none() {
        body = body.child(label("Reading…", 13.0, 400.0, t.dim(0.7)));
    }
    if editor.save == SaveState::Conflict {
        body = body.child(
            col()
                .gap(6.0)
                .padding(14.0)
                .radius(12.0)
                .fill(t.settings_card)
                .border(1.0, t.wash(if t.dark { 0.082 } else { 0.072 }))
                .child(label(
                    "A conversation changed this memory",
                    13.0,
                    600.0,
                    t.text,
                ))
                .child(
                    label(
                        "It changed after you opened it. Use the latest version, or keep your changes and replace it.",
                        13.0,
                        400.0,
                        t.dim(0.75),
                    )
                    .wrap(),
                )
                .child(
                    row()
                        .gap(8.0)
                        .child(button(
                            &format!("memory-keep-{slot:?}"),
                            "Keep my changes",
                            t,
                            move |s: &mut State| {
                                let saved = s.settings.memory.slot(slot);
                                if let Some(editor) = &mut saved.open {
                                    editor.save = SaveState::Saving;
                                    let call = MemCall::Update {
                                        slot,
                                        scope: saved.scope.clone(),
                                        name: editor.name.clone(),
                                        title: editor.title.text.trim().to_owned(),
                                        body: editor.body.text.clone(),
                                        expected: editor.expected.clone(),
                                        force: Force::Yes,
                                    };
                                    queue(s, vec![call]);
                                }
                            },
                        ))
                        .child(button(
                            &format!("memory-latest-{slot:?}"),
                            "Use latest",
                            t,
                            move |s: &mut State| {
                                let saved = s.settings.memory.slot(slot);
                                if let Some(editor) = &saved.open {
                                    let call = MemCall::Read {
                                        slot,
                                        scope: saved.scope.clone(),
                                        name: editor.name.clone(),
                                    };
                                    queue(s, vec![call]);
                                }
                            },
                        )),
                ),
        );
    }
    if let SaveState::Error(reason) = &editor.save {
        body = body.child(label(reason, 12.0, 400.0, t.red).wrap());
    }
    // Project entry provenance (v1 `entry.project`):
    // who wrote it, and Open chat while that chat
    // still exists.
    if let Some(details) = editor
        .entry
        .as_ref()
        .and_then(|entry| entry.project.as_ref())
    {
        let mut source = row().items_center().gap(8.0).child(
            label(&project_source(details), 12.0, 400.0, t.dim(0.68))
                .wrap()
                .grow(1.0)
                .shrink(),
        );
        if let Some(thread_id) = &details.thread_id
            && s.projects
                .iter()
                .flat_map(|project| project.threads.iter())
                .chain(s.recents.iter())
                .any(|thread| &thread.id == thread_id)
        {
            let thread_id = thread_id.clone();
            source = source.child(ghost_button(
                format!("memory-chat-{slot:?}"),
                "Open chat",
                None,
                t.text,
                t,
                move |s: &mut State| {
                    crate::open_thread_by_id(s, &thread_id);
                },
            ));
        }
        body = body.child(source);
    }
    if editor.entry.is_some() {
        let title_issue = title_problem(&editor.title.text);
        let body_issue = body_problem(&editor.body.text);
        body = body
            .child(field_block(
                t,
                "Title",
                title_issue.as_deref(),
                field_box(
                    t,
                    title_issue.is_some().into(),
                    text_input(&editor.title, font(13.0, 400.0))
                        .key(format!("memory-title-{slot:?}"))
                        .label("Title")
                        .color(t.text)
                        .single_line()
                        .on_edit(move |s: &mut State| {
                            &mut s
                                .settings
                                .memory
                                .slot(slot)
                                .open
                                .get_or_insert_with(|| Editor::new(String::new()))
                                .title
                        })
                        .grow(1.0)
                        .shrink(),
                ),
            ))
            .child(field_block(
                t,
                "Memory",
                body_issue,
                col()
                    .h(150.0)
                    .px(10.0)
                    .py(8.0)
                    .radius(8.0)
                    .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
                    .border(
                        1.0,
                        if body_issue.is_some() {
                            t.red
                        } else {
                            t.wash(0.09)
                        },
                    )
                    .child(
                        text_input(&editor.body, font(13.0, 400.0))
                            .key(format!("memory-body-{slot:?}"))
                            .label("Memory")
                            .color(t.text)
                            .on_edit(move |s: &mut State| {
                                &mut s
                                    .settings
                                    .memory
                                    .slot(slot)
                                    .open
                                    .get_or_insert_with(|| Editor::new(String::new()))
                                    .body
                            })
                            .grow(1.0)
                            .shrink(),
                    ),
            ))
            .child(
                label(
                    "Changes apply to new conversations. Ones already running keep what they read.",
                    12.0,
                    400.0,
                    t.dim(0.65),
                )
                .wrap(),
            );
    }
    body
}

/// Delete-all confirm (v1 `DeleteAll` AlertDialog,
/// 420 wide): every agent in the project forgets
/// all its memories; confirming closes at once and
/// queues `memory.clear`.
fn clear_overlay(s: &State, t: Tokens) -> Option<El> {
    use crate::pals_ui::{DialogKind, dialog_button, dialog_scrim};
    let memory = &s.settings.memory;
    if !memory.confirm_clear {
        return None;
    }
    let current = memory.current()?;
    let scope = current.scope.clone();
    let label_text = current.label.clone();
    let count = if current.entries == 1 {
        "its 1 memory".to_owned()
    } else {
        format!("all {}", memory_count(current.entries))
    };
    let panel = col()
        .key("memory-delete-all-dialog")
        .role("alertdialog")
        .label(format!(
            "Delete everything saved for \u{201c}{label_text}\u{201d}?"
        ))
        .focus_return("memory-delete-all")
        .w(420.0)
        .child(
            col()
                .gap(6.0)
                .px(16.0)
                .pt(16.0)
                .pb(8.0)
                .child(
                    label(
                        &format!(
                            "Delete everything saved for \u{201c}{label_text}\u{201d}?"
                        ),
                        18.0,
                        600.0,
                        t.text,
                    )
                    .wrap(),
                )
                .child(
                    label(
                        &format!(
                            "Every agent in this project forgets {count}. This can\u{2019}t be undone."
                        ),
                        14.0,
                        400.0,
                        t.dim(0.68),
                    )
                    .wrap(),
                ),
        )
        .child(
            row()
                .items_center()
                .justify_end()
                .gap(8.0)
                .px(16.0)
                .pt(8.0)
                .pb(16.0)
                .child(dialog_button(
                    "memory-delete-all-cancel",
                    "Cancel",
                    DialogKind::Ghost,
                    On::No,
                    t,
                    move |s: &mut State, _tx: &mut rune::Tx| {
                        s.settings.memory.confirm_clear = false;
                    },
                ))
                .child(dialog_button(
                    "memory-delete-all-confirm",
                    "Delete all",
                    DialogKind::Destructive,
                    On::No,
                    t,
                    move |s: &mut State, _tx: &mut rune::Tx| {
                        s.settings.memory.confirm_clear = false;
                        queue(
                            s,
                            vec![MemCall::Clear {
                                scope: scope.clone(),
                                label: label_text.clone(),
                            }],
                        );
                    },
                )),
        );
    Some(dialog_scrim("memory-delete-all-scrim", panel, t))
}

/// Delete confirm (v1 `SavedMemories` AlertDialog,
/// 420 wide): scrim over whichever surface mounted
/// the editor (Settings, Pal drawer, receipt sheet);
/// Cancel is the safe press, confirming closes the
/// dialog at once (v1 `AlertDialogClose`) and queues
/// the delete.
pub fn delete_overlay(s: &State, t: Tokens) -> Option<El> {
    use crate::pals_ui::{DialogKind, dialog_button, dialog_scrim};
    if let Some(overlay) = clear_overlay(s, t) {
        return Some(overlay);
    }
    let memory = &s.settings.memory;
    let (slot, saved, editor) = [Slot::Receipt, Slot::Pal, Slot::User, Slot::Settings]
        .into_iter()
        .find_map(|slot| {
            let saved = memory.slot_ref(slot);
            saved
                .open
                .as_ref()
                .filter(|editor| editor.confirm_delete)
                .map(|editor| (slot, saved, editor))
        })?;
    let title = if editor.title.text.is_empty() {
        editor.name.clone()
    } else {
        editor.title.text.clone()
    };
    let replaces = editor
        .entry
        .as_ref()
        .and_then(|entry| entry.project.as_ref())
        .is_some_and(|details| details.replaces > 0);
    let scope_note = format!(
        "{} forgets it{}. This can\u{2019}t be undone.",
        saved.scope.forgets(),
        if replaces {
            ", with the older versions it replaced"
        } else {
            ""
        }
    );
    let panel = col()
        .key(format!("memory-delete-dialog-{slot:?}"))
        .role("alertdialog")
        .label(format!("Delete \u{201c}{title}\u{201d}?"))
        .focus_return(format!("memory-delete-{slot:?}"))
        .w(420.0)
        .child(
            col()
                .gap(6.0)
                .px(16.0)
                .pt(16.0)
                .pb(8.0)
                .child(
                    label(
                        &format!("Delete \u{201c}{title}\u{201d}?"),
                        18.0,
                        600.0,
                        t.text,
                    )
                    .wrap(),
                )
                .child(label(&scope_note, 14.0, 400.0, t.dim(0.68)).wrap()),
        )
        .child(
            row()
                .items_center()
                .justify_end()
                .gap(8.0)
                .px(16.0)
                .pt(8.0)
                .pb(16.0)
                .child(dialog_button(
                    &format!("memory-delete-cancel-{slot:?}"),
                    "Cancel",
                    DialogKind::Ghost,
                    crate::settings::On::No,
                    t,
                    move |s: &mut State, _tx: &mut rune::Tx| {
                        s.settings.memory.close_delete_confirm();
                    },
                ))
                .child(dialog_button(
                    &format!("memory-delete-confirm-{slot:?}"),
                    "Delete memory",
                    DialogKind::Destructive,
                    crate::settings::On::No,
                    t,
                    move |s: &mut State, _tx: &mut rune::Tx| {
                        let saved = s.settings.memory.slot(slot);
                        let scope = saved.scope.clone();
                        if let Some(editor) = &mut saved.open {
                            editor.confirm_delete = false;
                            let call = MemCall::Delete {
                                slot,
                                scope,
                                name: editor.name.clone(),
                                expected: editor.expected.clone(),
                                force: Force::No,
                            };
                            queue(s, vec![call]);
                        }
                    },
                )),
        );
    Some(dialog_scrim(
        &format!("memory-delete-scrim-{slot:?}"),
        panel,
        t,
    ))
}

fn field_block(t: Tokens, title: &str, problem: Option<&str>, field: El) -> El {
    let mut head = row()
        .items_center()
        .gap(8.0)
        .child(label(title, 13.0, 500.0, t.text))
        .child(el().grow(1.0));
    if let Some(problem) = problem {
        head = head.child(label(problem, 12.0, 400.0, t.red));
    }
    col().gap(6.0).child(head).child(field)
}

fn field_box(t: Tokens, invalid: crate::settings::On, input: El) -> El {
    row()
        .h(32.0)
        .items_center()
        .px(10.0)
        .radius(8.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
        .border(
            1.0,
            if invalid == crate::settings::On::Yes {
                t.red
            } else {
                t.wash(0.09)
            },
        )
        .child(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, kind: &str, at: &str) -> Entry {
        Entry {
            name: name.to_owned(),
            kind: kind.to_owned(),
            title: name.to_owned(),
            description: String::new(),
            updated_at: at.to_owned(),
            body: String::new(),
            project: None,
        }
    }

    #[test]
    fn groups_follow_v1_order_newest_first() {
        let entries = vec![
            entry("b", "project", "2026-01-02"),
            entry("a", "user", "2026-01-01"),
            entry("c", "project", "2026-01-03"),
            entry("d", "mystery", "2026-01-04"),
            entry("e", "feedback", "2026-01-01"),
        ];
        let groups = group_entries(&entries);
        let labels: Vec<&str> = groups.iter().map(|(label, _)| *label).collect();
        assert_eq!(labels, ["About you", "Preferences", "Projects"]);
        let projects: Vec<&str> = groups[2].1.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(projects, ["c", "b"]);
    }

    #[test]
    fn project_entries_group_by_kind_and_source() {
        let project = |name: &str, kind: &str, at: &str| {
            let mut e = entry(name, "project", at);
            e.project = Some(ProjectDetails {
                kind: kind.to_owned(),
                automatic: true,
                thread_id: Some("t1".to_owned()),
                replaces: 2,
            });
            e
        };
        let entries = vec![
            project("fix-a", "fix", "2026-01-02"),
            project("pref-a", "preference", "2026-01-01"),
            project("goal-a", "goal", "2026-01-03"),
            project("dec-a", "decision", "2026-01-04"),
            entry("plain", "user", "2026-01-05"),
        ];
        let labels: Vec<&str> = group_entries(&entries)
            .iter()
            .map(|(label, _)| *label)
            .collect();
        assert_eq!(
            labels,
            ["Preferences", "Decisions", "Fixes", "Finished work"]
        );
        let details = entries[0].project.as_ref().expect("details");
        assert_eq!(
            project_source(details),
            "Koko saved this from a chat. It replaced 2 older versions."
        );
        assert_eq!(Scope::Project("p1".into()).key(), "project:p1".to_owned());
        let (method, params) = MemCall::Clear {
            scope: Scope::Project("p1".into()),
            label: "koko".into(),
        }
        .rpc();
        assert_eq!(method, "memory.clear");
        assert_eq!(
            params,
            json!({"scope": {"kind": "project", "project_id": "p1"}, "confirm": true})
        );
    }

    #[test]
    fn current_prefers_first_scope_holding_something() {
        let mut state = MemoryState::default();
        // Empty About you must not hide a project's
        // saved memories (v1 `current`).
        let follow = state.apply(
            &MemCall::Scopes,
            Ok(json!({"scopes": [
                {"scope": {"kind": "user"}, "label": "About you", "entries": 0, "index_bytes": 0, "enabled": true},
                {"scope": {"kind": "project", "project_id": "p1"}, "label": "koko", "entries": 3, "index_bytes": 0, "enabled": false},
                {"scope": {"kind": "pal", "pal_id": "riri"}, "label": "Riri", "entries": 0, "index_bytes": 0, "enabled": true}
            ]})),
        );
        // Sorted user, pal, project; list retargets to
        // the project scope and reads it.
        let labels: Vec<&str> = state.scopes.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(labels, ["About you", "Riri", "koko"]);
        assert_eq!(
            follow,
            [MemCall::List {
                slot: Slot::Settings,
                scope: Scope::Project("p1".into()),
            }]
        );
        // Clear settles: notice names the project,
        // list + scopes re-read.
        state.settings.entries = vec![entry("a", "project", "")];
        let clear = MemCall::Clear {
            scope: Scope::Project("p1".into()),
            label: "koko".into(),
        };
        let follow = state.apply(&clear, Ok(json!({})));
        assert_eq!(follow.len(), 2);
        assert!(state.settings.entries.is_empty());
        assert_eq!(state.notice.as_deref(), Some("Deleted the memory of koko"));
    }

    #[test]
    fn preview_prefers_description_then_first_body_line() {
        let mut e = entry("x", "user", "");
        e.body = "\n  first line\nsecond".to_owned();
        assert_eq!(preview(&e), "first line");
        e.description = "  desc  ".to_owned();
        assert_eq!(preview(&e), "desc");
    }

    #[test]
    fn scopes_sort_user_first_then_label() {
        let info = |scope: Scope, label: &str| ScopeInfo {
            scope,
            label: label.to_owned(),
            entries: 0,
            index_bytes: 0,
            enabled: true,
        };
        let mut scopes = vec![
            info(Scope::Pal("z".into()), "Zed"),
            info(Scope::Pal("a".into()), "Ana"),
            info(Scope::User, "About you"),
        ];
        sort_scopes(&mut scopes);
        let labels: Vec<&str> = scopes.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(labels, ["About you", "Ana", "Zed"]);
        assert_eq!(Scope::Pal("a".into()).key(), "pal:a");
    }

    #[test]
    fn validation_matches_v1_limits() {
        assert_eq!(title_problem("  ").as_deref(), Some("Add a title"));
        assert_eq!(
            title_problem(&"x".repeat(101)).as_deref(),
            Some("Title is 101 of 100 characters")
        );
        assert!(title_problem("ok").is_none());
        assert!(body_problem(&"x".repeat(8193)).is_some());
        assert!(body_problem(&"x".repeat(8192)).is_none());
    }

    #[test]
    fn rpc_shapes_match_v1() {
        let (method, params) = MemCall::Search {
            slot: Slot::Pal,
            scope: Scope::Pal("riri".into()),
            query: "release".into(),
        }
        .rpc();
        assert_eq!(method, "memory.search");
        assert_eq!(
            params,
            json!({"scope": {"kind": "pal", "pal_id": "riri"}, "query": "release", "limit": 50})
        );
        let (_, params) = MemCall::Update {
            slot: Slot::User,
            scope: Scope::User,
            name: "n".into(),
            title: "t".into(),
            body: "b".into(),
            expected: Some("2026-01-01".into()),
            force: Force::No,
        }
        .rpc();
        assert_eq!(params["expected_updated_at"], "2026-01-01");
        assert!(params.get("force").is_none());
        let (_, params) = MemCall::Delete {
            slot: Slot::User,
            scope: Scope::User,
            name: "n".into(),
            expected: None,
            force: Force::Yes,
        }
        .rpc();
        assert_eq!(params["force"], true);
    }

    #[test]
    fn autosave_waits_then_sends_expected() {
        let mut state = MemoryState::default();
        state.seed();
        let calls = state.open_entry(Slot::Settings, "works-on-koko");
        assert!(matches!(calls[0], MemCall::Read { .. }));
        state.apply(
            &calls[0],
            Ok(json!({
                "name": "works-on-koko", "type": "user", "title": "Works on Koko",
                "description": "", "updated_at": "2026-12-24T09:00:00Z", "body": "old"
            })),
        );
        let editor = state.settings.open.as_mut().expect("editor");
        editor.body = TextEdit::new("new body");
        assert!(state.tick(10.0).is_empty(), "debounce starts");
        assert!(state.tick(10.5).is_empty(), "still quiet window");
        let calls = state.tick(10.9);
        assert_eq!(calls.len(), 1);
        match &calls[0] {
            MemCall::Update {
                body,
                expected,
                force,
                ..
            } => {
                assert_eq!(body, "new body");
                assert_eq!(expected.as_deref(), Some("2026-12-24T09:00:00Z"));
                assert_eq!(*force, Force::No);
            }
            other => assert!(matches!(other, MemCall::Update { .. }), "got {other:?}"),
        }
        // Conflict settles into the choice card state.
        state.apply(&calls[0], Err("conflict: changed".to_owned()));
        let editor = state.settings.open.as_ref().expect("editor");
        assert_eq!(editor.save, SaveState::Conflict);
    }

    #[test]
    fn search_debounces_and_clears() {
        let mut state = MemoryState::default();
        state.seed();
        state.settings.query = TextEdit::new("koko");
        assert!(state.tick(0.0).is_empty());
        let calls = state.tick(0.3);
        assert!(matches!(&calls[0], MemCall::Search { query, .. } if query == "koko"));
        state.apply(
            &calls[0],
            Ok(json!({"hits": [{
                "name": "works-on-koko", "type": "user", "title": "Works on Koko",
                "description": "", "updated_at": "", "scope": {"kind": "user"},
                "snippet": "building **Koko**", "score": 1.0
            }]})),
        );
        let hits = state.settings.hits.as_ref().expect("hits");
        assert_eq!(hits[0].snippet, "building Koko");
        state.settings.query = TextEdit::new("");
        state.tick(1.0);
        assert!(state.settings.hits.is_none());
    }

    #[test]
    fn changed_rereads_loaded_scope_only() {
        let mut state = MemoryState::default();
        // Nothing loaded: no reads queued.
        assert!(state.changed(None).is_empty());
        state.seed();
        state.scopes_loaded = true;
        let calls = state.changed(Some(&crate::pals_rpc::MemoryScope::User));
        assert!(matches!(calls[0], MemCall::Scopes));
        assert!(calls.iter().any(|call| matches!(
            call,
            MemCall::List {
                slot: Slot::Settings,
                scope: Scope::User
            }
        )));
        // A Pal scope no loaded list shows queues no list
        // (the seed loads Riri's list, not Milo's).
        let calls = state.changed(Some(&crate::pals_rpc::MemoryScope::Pal {
            pal_id: "milo".into(),
        }));
        assert_eq!(calls, [MemCall::Scopes]);
    }

    #[test]
    fn delete_confirm_escape_keeps_editor() {
        let mut state = MemoryState::default();
        state.seed();
        state.open_entry(Slot::Settings, "works-on-koko");
        assert!(!state.close_delete_confirm(), "nothing asking");
        state.settings.open.as_mut().unwrap().confirm_delete = true;
        assert!(state.close_delete_confirm());
        let editor = state.settings.open.as_ref().expect("editor stays");
        assert!(!editor.confirm_delete);
        assert!(!state.close_delete_confirm(), "already closed");
    }

    #[test]
    fn unsupported_and_delete_settle() {
        let mut state = MemoryState::default();
        state.apply(&MemCall::Scopes, Err("method not found".to_owned()));
        assert!(state.scopes_unsupported && state.scopes_loaded);
        state.seed();
        state.open_entry(Slot::Settings, "tokyo-time");
        let delete = MemCall::Delete {
            slot: Slot::Settings,
            scope: Scope::User,
            name: "tokyo-time".into(),
            expected: None,
            force: Force::No,
        };
        let follow = state.apply(&delete, Ok(json!({})));
        assert_eq!(follow.len(), 2, "list + scopes re-read");
        assert!(state.settings.open.is_none());
        assert!(
            !state
                .settings
                .entries
                .iter()
                .any(|e| e.name == "tokyo-time")
        );
        assert!(
            state
                .notice
                .as_deref()
                .is_some_and(|n| n.starts_with("Deleted"))
        );
    }

    #[test]
    fn receipt_sheet_opens_reads_and_delete_closes() {
        let mut state = MemoryState::default();
        let calls = state.open_receipt(Scope::Pal("riri".into()), "feedback_short");
        assert!(state.receipt_open);
        assert_eq!(
            calls,
            [MemCall::Read {
                slot: Slot::Receipt,
                scope: Scope::Pal("riri".into()),
                name: "feedback_short".into(),
            }]
        );
        // A second receipt on another scope retargets.
        state.open_receipt(Scope::User, "user_lang");
        assert_eq!(state.receipt.scope, Scope::User);
        // Delete settles like v1 onBack: sheet closes,
        // only scope counts re-read (no list held).
        let delete = MemCall::Delete {
            slot: Slot::Receipt,
            scope: Scope::User,
            name: "user_lang".into(),
            expected: None,
            force: Force::No,
        };
        let follow = state.apply(&delete, Ok(json!({})));
        assert_eq!(follow, [MemCall::Scopes]);
        assert!(!state.receipt_open);
        assert!(state.receipt.open.is_none());
    }

    #[test]
    fn scope_picker_picks_directly_and_same_is_noop() {
        let mut state = MemoryState::default();
        state.seed();
        state.scope_menu_open = true;
        // Same scope: menu closes, list/editor untouched.
        assert!(state.choose_scope("user").is_empty());
        assert!(!state.scope_menu_open);
        assert!(state.settings.loaded);
        // Direct pick of the Pal scope remounts + reads.
        state.scope_menu_open = true;
        let calls = state.choose_scope("pal:riri");
        assert_eq!(
            calls,
            [MemCall::List {
                slot: Slot::Settings,
                scope: Scope::Pal("riri".into()),
            }]
        );
        assert_eq!(state.chosen, "pal:riri");
        assert!(!state.settings.loaded);
        // Unknown key only closes.
        state.scope_menu_open = true;
        assert!(state.choose_scope("pal:ghost").is_empty());
        assert!(!state.scope_menu_open);
        assert_eq!(state.chosen, "pal:riri");
        // Trigger toggles, highlighting the shown scope
        // (riri, index 1 in the seed); highlight clamps
        // at both ends and Enter-pick commits it.
        state.toggle_scope_menu();
        assert!(state.scope_menu_open && state.scope_active == 1);
        state.move_scope_active(1);
        assert_eq!(state.scope_active, 1, "clamped at last");
        state.move_scope_active(isize::MIN);
        assert_eq!(state.scope_active, 0, "Home");
        state.move_scope_active(isize::MAX);
        assert_eq!(state.scope_active, 1, "End");
        let calls = state.pick_scope_active();
        assert!(calls.is_empty(), "shown scope pick is a noop");
        assert!(!state.scope_menu_open);
        state.toggle_scope_menu();
        state.move_scope_active(-1);
        let calls = state.pick_scope_active();
        assert_eq!(
            calls,
            [MemCall::List {
                slot: Slot::Settings,
                scope: Scope::User,
            }]
        );
        assert_eq!(state.chosen, "user");
        // Closed menu: moves are inert, trigger reopens
        // on the now-shown scope, second press closes.
        state.move_scope_active(1);
        assert_eq!(state.scope_active, 0);
        state.toggle_scope_menu();
        assert!(state.scope_menu_open && state.scope_active == 0);
        state.toggle_scope_menu();
        assert!(!state.scope_menu_open);
    }

    #[test]
    fn changed_rereads_clean_editor_not_dirty() {
        let mut state = MemoryState::default();
        state.seed();
        let calls = state.open_entry(Slot::Settings, "works-on-koko");
        state.apply(
            &calls[0],
            Ok(json!({
                "name": "works-on-koko", "type": "user", "title": "Works on Koko",
                "description": "", "updated_at": "2026-12-24T09:00:00Z", "body": "old"
            })),
        );
        let user = crate::pals_rpc::MemoryScope::User;
        let calls = state.changed(Some(&user));
        assert!(
            calls.iter().any(|call| matches!(
                call,
                MemCall::Read { slot: Slot::Settings, name, .. } if name == "works-on-koko"
            )),
            "clean editor re-reads: {calls:?}"
        );
        // Dirty editor keeps the user's text; the
        // change surfaces as a save conflict instead.
        state.settings.open.as_mut().expect("editor").body = TextEdit::new("mine");
        let calls = state.changed(Some(&user));
        assert!(
            !calls
                .iter()
                .any(|call| matches!(call, MemCall::Read { .. })),
            "dirty editor not re-read: {calls:?}"
        );
    }
}
