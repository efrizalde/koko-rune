//! Pals saved memories + Settings > Memory (v1
//! `6b5042c` `pals/SavedMemories.tsx`,
//! `pals/memory.ts`, `settings/Memory.tsx`, and the
//! Memory page of `pals/PalSettings.tsx`): one
//! scope's entries grouped About you / Preferences /
//! Projects / References with title + opening line,
//! `memory.search`, and an entry opened in place to
//! read/edit, saving as you type (800ms debounce,
//! `expected_updated_at` conflict -> "Use latest" /
//! "Keep my changes"). Settings offers every scope
//! from `memory.scopes` (About you first, then each
//! Pal's); the Pal drawer shows the Pal's own list
//! plus the shared About-you list.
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

use crate::settings::{button, section, select, setting_row};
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
}

impl Scope {
    /// v1 `memoryScopeKey`.
    pub fn key(&self) -> String {
        match self {
            Self::User => "user".to_owned(),
            Self::Pal(id) => format!("pal:{id}"),
        }
    }

    fn json(&self) -> Value {
        match self {
            Self::User => json!({ "kind": "user" }),
            Self::Pal(id) => json!({ "kind": "pal", "pal_id": id }),
        }
    }

    fn parse(v: &Value) -> Option<Self> {
        match v.get("kind").and_then(Value::as_str) {
            Some("user") => Some(Self::User),
            Some("pal") => v
                .get("pal_id")
                .and_then(Value::as_str)
                .map(|id| Self::Pal(id.to_owned())),
            _ => None,
        }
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
        }
    }

    /// Reads may drop silently offline; mutations
    /// must settle named (settings `Call` contract).
    pub fn is_mutation(&self) -> bool {
        matches!(self, Self::Update { .. } | Self::Delete { .. })
    }
}

/// v1 `MEMORY_GROUPS` order + labels.
const GROUPS: [(&str, &str); 4] = [
    ("user", "About you"),
    ("feedback", "Preferences"),
    ("project", "Projects"),
    ("reference", "References"),
];

/// v1 `groupMemoryEntries`: grouped in `GROUPS`
/// order, newest first in each (name breaks ties);
/// empty groups and unknown types are left out.
pub fn group_entries(entries: &[Entry]) -> Vec<(&'static str, Vec<&Entry>)> {
    GROUPS
        .iter()
        .filter_map(|(kind, label)| {
            let mut items: Vec<&Entry> =
                entries.iter().filter(|entry| entry.kind == *kind).collect();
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
/// then each Pal's by label.
pub fn sort_scopes(scopes: &mut [ScopeInfo]) {
    scopes.sort_by(|a, b| match (&a.scope, &b.scope) {
        (Scope::User, Scope::User) => std::cmp::Ordering::Equal,
        (Scope::User, Scope::Pal(_)) => std::cmp::Ordering::Less,
        (Scope::Pal(_), Scope::User) => std::cmp::Ordering::Greater,
        (Scope::Pal(_), Scope::Pal(_)) => a.label.cmp(&b.label),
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
    /// Chosen scope key (v1 `chosen`, default user).
    pub chosen: String,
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
    /// Type-ahead prefix + last key time (v1 kit
    /// Select `typed`: keys within 500ms extend it).
    scope_typed: String,
    scope_typed_at: i64,
}

impl Default for MemoryState {
    fn default() -> Self {
        Self {
            scopes: Vec::new(),
            scopes_loaded: false,
            scopes_unsupported: false,
            scopes_requested: false,
            chosen: "user".to_owned(),
            settings: Saved::new(Scope::User),
            pal: Saved::new(Scope::Pal(String::new())),
            user: Saved::new(Scope::User),
            receipt: Saved::new(Scope::User),
            receipt_open: false,
            notice: None,
            scope_menu_open: false,
            scope_active: 0,
            scope_typed: String::new(),
            scope_typed_at: 0,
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

    /// The scope Settings paints: the chosen one,
    /// else the first (v1 `current`).
    pub fn current(&self) -> Option<&ScopeInfo> {
        self.scopes
            .iter()
            .find(|info| info.scope.key() == self.chosen)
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
        self.scope_typed.clear();
        self.scope_menu_open = true;
    }

    /// Type-ahead in the open scope popover (v1 kit
    /// Select `typeahead`): keys within 500ms extend
    /// the prefix, a lone key jumps to the next label
    /// starting with it (wrapping past the highlight),
    /// a longer prefix matches from the highlight on.
    /// True when a row matched (highlight moved).
    pub fn type_scope(&mut self, ch: char, now_ms: i64) -> bool {
        if !self.scope_menu_open || self.scopes.is_empty() {
            return false;
        }
        if now_ms - self.scope_typed_at < 500 {
            self.scope_typed.push(ch);
        } else {
            self.scope_typed = ch.to_string();
        }
        self.scope_typed_at = now_ms;
        let query = self.scope_typed.to_lowercase();
        let start = self.scope_active.min(self.scopes.len() - 1);
        let skip = usize::from(query.chars().count() == 1);
        let order = (start + skip..self.scopes.len()).chain(0..start + skip);
        for index in order {
            let info = &self.scopes[index];
            let title = if info.scope == Scope::User {
                "About you"
            } else {
                &info.label
            };
            if title.to_lowercase().starts_with(&query) {
                self.scope_active = index;
                return true;
            }
        }
        false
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
        if info.scope == self.settings.scope && self.chosen == key {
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

/// Settings > Memory pane (v1 `settings/Memory.tsx`):
/// "Whose memories" scope card, then "Saved
/// memories" list for the chosen scope.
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
    let Some(current) = memory.current() else {
        return vec![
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
        ];
    };
    let title = if current.scope == Scope::User {
        "About you".to_owned()
    } else {
        current.label.clone()
    };
    let entries = if current.entries == 1 {
        "1 memory".to_owned()
    } else {
        format!("{} memories", format_count(current.entries))
    };
    let desc = format!(
        "{entries}. {}{}",
        if current.scope == Scope::User {
            "Shared by every Pal."
        } else {
            "Only this Pal reads them."
        },
        if current.enabled {
            ""
        } else {
            " Memory is off for it."
        }
    );
    let mut sections = vec![section(
        "Whose memories",
        vec![setting_row(
            &title,
            &desc,
            select("memory-scope", &title, t, |s: &mut State| {
                s.settings.memory.toggle_scope_menu();
            }),
            t,
        )],
        t,
    )];
    if memory.scope_menu_open {
        sections.push(scope_menu(memory, current, t));
    }
    if let Some(notice) = &memory.notice {
        sections.push(label(notice, 13.0, 400.0, t.dim(0.75)).wrap().pb(12.0));
    }
    // v1 SectionHeading "Saved memories" + PageBlock
    // list (not a card): header pitch matches section.
    sections.push(
        col()
            .pb(30.0)
            .child(
                row()
                    .h(36.0)
                    .pb(10.0)
                    .items_center()
                    .child(label("Saved memories", 14.0, 600.0, t.text).pl(2.0)),
            )
            .child(saved_view(s, t, Slot::Settings, "Nothing saved yet")),
    );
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
/// the scope shown. Painted over the pane below the
/// card, right-aligned with it; picking a row or
/// pressing the trigger again closes it.
fn scope_menu(memory: &MemoryState, current: &ScopeInfo, t: Tokens) -> El {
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
    // Zero-height anchor at the card's bottom edge:
    // the menu floats over what follows instead of
    // pushing the saved list down. The transparent
    // scrim under it is v1 Select
    // `onMouseDownOutside`: any press off the menu
    // (trigger included, which toggles shut anyway)
    // closes without picking; rows paint above it.
    el().h(0.0)
        .child(
            el().key("memory-scope-scrim")
                .size(4000.0, 4000.0)
                .on_press(|s: &mut State| {
                    s.settings.memory.scope_menu_open = false;
                })
                .absolute(-2000.0, -2000.0),
        )
        .child(menu.absolute(680.0 - 260.0, -26.0))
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
    let mut btn = row()
        .key(key)
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .gap(6.0)
        .px(10.0)
        .radius(8.0)
        .hover(t.wash(if t.dark { 0.07 } else { 0.05 }))
        .on_press(on_press);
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

/// Delete confirm (v1 `SavedMemories` AlertDialog,
/// 420 wide): scrim over whichever surface mounted
/// the editor (Settings, Pal drawer, receipt sheet);
/// Cancel is the safe press, confirming closes the
/// dialog at once (v1 `AlertDialogClose`) and queues
/// the delete.
pub fn delete_overlay(s: &State, t: Tokens) -> Option<El> {
    use crate::pals_ui::{DialogKind, dialog_button, dialog_scrim};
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
    let scope_note = if saved.scope == Scope::User {
        "Every Pal forgets it. This can\u{2019}t be undone."
    } else {
        "This Pal forgets it. This can\u{2019}t be undone."
    };
    let panel = col()
        .key(format!("memory-delete-dialog-{slot:?}"))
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
                .child(label(scope_note, 14.0, 400.0, t.dim(0.68)).wrap()),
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
    fn scope_typeahead_jumps_wraps_and_extends() {
        let mut state = MemoryState::default();
        state.seed();
        // Closed menu: inert.
        assert!(!state.type_scope('r', 1_000));
        state.toggle_scope_menu();
        assert_eq!(state.scope_active, 0, "About you shown");
        // Lone key jumps past the highlight to Riri.
        assert!(state.type_scope('r', 1_000));
        assert_eq!(state.scope_active, 1);
        // Same key after the window wraps to... only
        // Riri starts with r, so it lands back on her.
        assert!(state.type_scope('r', 2_000));
        assert_eq!(state.scope_active, 1);
        // 'a' wraps around to About you.
        assert!(state.type_scope('a', 3_000));
        assert_eq!(state.scope_active, 0);
        // Keys inside 500ms extend: "ab" still About
        // you, matched from the highlight on.
        assert!(state.type_scope('b', 3_200));
        assert_eq!(state.scope_active, 0);
        // No label starts with the extended prefix.
        assert!(!state.type_scope('z', 3_300));
        assert_eq!(state.scope_active, 0, "miss keeps highlight");
        // Fresh prefix after the window jumps again.
        assert!(state.type_scope('R', 5_000));
        assert_eq!(state.scope_active, 1, "case-insensitive");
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
