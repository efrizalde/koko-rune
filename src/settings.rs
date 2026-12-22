//! R4 settings + requests, first slice. Recorded from v1
//! `b482d8f` source (rust-anything judge; no v1 reference PNG
//! exists for these surfaces yet, so geometry/tokens/copy are
//! transcribed from `apps/gpuix/src/settings/*` and
//! `requests/*`, and the seeded snaps are judged visually):
//!
//! - Settings page replaces sidebar+content inside the card:
//!   256 nav (`fills.panel`, pad 6/8/12) + content pane
//!   (`fills.content`), heading 28/600 + 14 secondary
//!   description over a centred 680 column, pad 26/34/40.
//! - Nav: "Back to workspace" 28, search field, groups
//!   Personal/Coding/System (33 header, 14/500 secondary),
//!   tab rows 28 + 2 gap, radius 6, 16 glyph, 14/21 label,
//!   selected pill `--sidebar-accent-active`; footer machine
//!   dot + name. 17 tabs in v1 order with v1 descriptions.
//! - Section: 14/600 title (pad-left 2, margin-bottom 12),
//!   card radius 12, 1px border, `--app-settings-card-surface`;
//!   rows pad 18/16, gap 20, title 14/21/500, description
//!   14/21.7 secondary max-width 451; sections stack with
//!   30 bottom pad.
//! - Switch: 32x20 track radius 10, on `#0169cc`/`#3386d6`,
//!   off `#d4d4d4`/`#4a4a4a`, white 16 thumb travelling 12
//!   (kit/Switch.tsx, kit/controls.ts).
//! - Requests: cards that pause a turn (requests/README):
//!   header glyph tile 24 r7 + title + chip + `1 of N` badge,
//!   content well radius 9, numbered choice rows min-height
//!   32 radius 10 (digits follow visible order, Decline
//!   last), titles/rows from requests/model.ts ("Run this
//!   command?", "Run once", "Decline and tell …").
//! - Schedules is a rail page in v1, not a settings tab; the
//!   first slice is the list pane with enable switches.
//!
//! Values are daemon-shaped: every control records the v1
//! `updateSettings({ key: value })` patch it would send in
//! `patches` (local until the settings RPC slice; no daemon
//! write is claimed). Request answers record the v1 decision
//! kind (`allow_once`, …) the same way.

use rune::{Color, El, Icon, ScrollSpec, TextEdit, col, el, icon, row, text_input};

use crate::{
    AGENTS, BELL, CALENDAR, CHEV_D, FOLDER, GEAR, KEYBOARD, Mode, PERMISSION_MODES, PLUS, SEARCH,
    SHIELD, State, Tokens, font, glyph, hue, label,
};

static SUN: Icon = glyph(
    "sun",
    r#"<circle cx="12" cy="12" r="4" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="M12 2.5v2.5M12 19v2.5M2.5 12H5M19 12h2.5M5 5l1.8 1.8M17.2 17.2 19 19M19 5l-1.8 1.8M6.8 17.2 5 19" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
);
static USERS: Icon = glyph(
    "users",
    r#"<circle cx="9" cy="8.5" r="3.5" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="M3 20c.6-3.2 3-5 6-5s5.4 1.8 6 5M16 5.6a3.5 3.5 0 0 1 0 5.9M17.8 15.4c1.7.7 2.8 2.2 3.2 4.6" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
);
static ROBOT: Icon = glyph(
    "robot",
    r#"<rect x="4.5" y="8" width="15" height="11" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="M12 8V4.5M9 4.5h6" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><circle cx="9.5" cy="13" r="1.1" fill="currentColor"/><circle cx="14.5" cy="13" r="1.1" fill="currentColor"/><path d="M9.5 16.5h5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
);
static PLUG: Icon = glyph(
    "plug",
    r#"<path d="M9 3v5M15 3v5M6.5 8h11v3a5.5 5.5 0 0 1-11 0Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><path d="M12 16.5V21" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
);
static PUZZLE: Icon = glyph(
    "puzzle",
    r#"<path d="M10 4.5a2.2 2.2 0 1 1 4 0h4.5v5a2.2 2.2 0 1 0 0 4v5h-5a2.2 2.2 0 1 1-4 0H5v-5a2.2 2.2 0 1 0 0-4v-5Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/>"#,
);
static BOOK: Icon = glyph(
    "book",
    r#"<path d="M12 6c-1.8-1.6-4.2-2.2-7.5-2.2v14c3.3 0 5.7.6 7.5 2.2 1.8-1.6 4.2-2.2 7.5-2.2v-14C16.2 3.8 13.8 4.4 12 6Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><path d="M12 6v13.8" stroke="currentColor" stroke-width="1.7"/>"#,
);
static MOUSE: Icon = glyph(
    "mouse",
    r#"<rect x="7" y="3" width="10" height="18" rx="5" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="M12 7v3.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
);
static SERVER: Icon = glyph(
    "server",
    r#"<rect x="3.5" y="4" width="17" height="7" rx="2" fill="none" stroke="currentColor" stroke-width="1.7"/><rect x="3.5" y="13" width="17" height="7" rx="2" fill="none" stroke="currentColor" stroke-width="1.7"/><circle cx="7" cy="7.5" r="1" fill="currentColor"/><circle cx="7" cy="16.5" r="1" fill="currentColor"/>"#,
);
static PHONE: Icon = glyph(
    "phone",
    r#"<rect x="7" y="2.5" width="10" height="19" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="M10.5 18.8h3" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
);
static TRAY: Icon = glyph(
    "tray",
    r#"<path d="M4 14v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-4M12 3v10M7.5 8.5 12 13l4.5-4.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static DISK: Icon = glyph(
    "disk",
    r#"<path d="M5 3.5h11L20.5 8v12a1.5 1.5 0 0 1-1.5 1.5H5A1.5 1.5 0 0 1 3.5 20V5A1.5 1.5 0 0 1 5 3.5Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><rect x="7" y="3.5" width="9" height="6" fill="none" stroke="currentColor" stroke-width="1.7"/><rect x="7.5" y="14" width="9" height="7.5" fill="none" stroke="currentColor" stroke-width="1.7"/>"#,
);
static INFO: Icon = glyph(
    "info",
    r#"<circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="M12 11v5.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><circle cx="12" cy="7.8" r="1.1" fill="currentColor"/>"#,
);
static TERM: Icon = glyph(
    "term",
    r#"<rect x="3" y="4.5" width="18" height="15" rx="2" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="m7 9.5 3 2.5-3 2.5M12.5 15h4.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
);
static PENCIL: Icon = glyph(
    "pencil",
    r#"<path d="M16.5 4.5a2.1 2.1 0 0 1 3 3L8 19l-4.2 1.2L5 16Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><path d="m14.5 6.5 3 3" stroke="currentColor" stroke-width="1.7"/>"#,
);
static EYE: Icon = glyph(
    "eye",
    r#"<path d="M2.5 12S6 5 12 5s9.5 7 9.5 7-3.5 7-9.5 7-9.5-7-9.5-7Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><circle cx="12" cy="12" r="3" fill="none" stroke="currentColor" stroke-width="1.7"/>"#,
);
static ARROW_L: Icon = glyph(
    "arrow-left",
    r#"<path d="M20 12H4.5M10 5.5 3.5 12l6.5 6.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
);

/// One settings tab (v1 `TABS` order, labels, descriptions).
struct Tab {
    id: &'static str,
    label: &'static str,
    desc: &'static str,
    group: &'static str,
    glyph: &'static Icon,
    keywords: &'static str,
}

const TABS: &[Tab] = &[
    Tab {
        id: "general",
        label: "General",
        desc: "Defaults for new threads and workspace behavior.",
        group: "Personal",
        glyph: &GEAR,
        keywords: "defaults workspace behavior",
    },
    Tab {
        id: "appearance",
        label: "Appearance",
        desc: "Make Koko feel at home on your desktop.",
        group: "Personal",
        glyph: &SUN,
        keywords: "look feel theme icons privacy",
    },
    Tab {
        id: "notifications",
        label: "Notifications",
        desc: "Choose when Koko gets your attention.",
        group: "Personal",
        glyph: &BELL,
        keywords: "alerts badge sound",
    },
    Tab {
        id: "keyboard",
        label: "Keyboard",
        desc: "Record, unassign, and reset keyboard shortcuts.",
        group: "Personal",
        glyph: &KEYBOARD,
        keywords: "shortcuts keybindings hotkeys",
    },
    Tab {
        id: "agents",
        label: "Agent providers",
        desc: "Manage the coding agents on your connected machine.",
        group: "Coding",
        glyph: &ROBOT,
        keywords: "providers harness delegation",
    },
    Tab {
        id: "accounts",
        label: "Accounts",
        desc: "",
        group: "Coding",
        glyph: &USERS,
        keywords: "login sign in email plan",
    },
    Tab {
        id: "integrations",
        label: "Integrations",
        desc: "Plugins and connectors for your agents.",
        group: "Coding",
        glyph: &PLUG,
        keywords: "tools mcp skills authentication",
    },
    Tab {
        id: "tools",
        label: "Tools",
        desc: "MCP servers set up once on this machine and offered to the threads you choose.",
        group: "Coding",
        glyph: &PUZZLE,
        keywords: "mcp gateway servers connectors",
    },
    Tab {
        id: "skills",
        label: "Skills",
        desc: "Your skills on every machine, in the folders each agent reads. Copy one where it’s missing; nothing copies by itself.",
        group: "Coding",
        glyph: &BOOK,
        keywords: "skill.md copy sync",
    },
    Tab {
        id: "plugins",
        label: "Plugins",
        desc: "Your agents’ plugins and marketplaces across machines. Review what they bring, then choose where to install them.",
        group: "Coding",
        glyph: &PUZZLE,
        keywords: "packages marketplaces extensions",
    },
    Tab {
        id: "projects",
        label: "Projects",
        desc: "What happens when a project’s threads settle, and the space its worktrees take.",
        group: "Coding",
        glyph: &FOLDER,
        keywords: "settle worktree disk",
    },
    Tab {
        id: "computer",
        label: "Computer use",
        desc: "Let agents read and use apps on your computer.",
        group: "Coding",
        glyph: &MOUSE,
        keywords: "cursor keyboard apps permission",
    },
    Tab {
        id: "machines",
        label: "Machines",
        desc: "Your network: the machines you code on, and which ones can run agents for you.",
        group: "System",
        glyph: &SERVER,
        keywords: "tailscale network remote",
    },
    Tab {
        id: "devices",
        label: "Paired devices",
        desc: "Phones and other devices that reach all your machines.",
        group: "System",
        glyph: &PHONE,
        keywords: "phone pair qr",
    },
    Tab {
        id: "background",
        label: "Background activity",
        desc: "Manage idle agents, terminals, and power use.",
        group: "System",
        glyph: &TRAY,
        keywords: "idle power battery",
    },
    Tab {
        id: "storage",
        label: "Storage",
        desc: "The space Koko’s threads and files use on this computer.",
        group: "System",
        glyph: &DISK,
        keywords: "disk database reclaim",
    },
    Tab {
        id: "about",
        label: "About",
        desc: "App version, updates, and connected machine.",
        group: "System",
        glyph: &INFO,
        keywords: "version update cli",
    },
];

/// One queued request card (v1 approval/question shapes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub title: String,
    /// Thread the request pauses (chip).
    pub thread: String,
    /// Content-well body (command / path / question detail).
    pub well: String,
    pub mono_well: bool,
    /// (row label, daemon decision kind); Decline is last.
    pub options: Vec<(String, String)>,
}

/// Seeded queue: command approval, edit approval, question —
/// the three card families the tray stacks (1 of 3 badge).
pub fn seed_requests() -> Vec<Request> {
    vec![
        Request {
            title: "Run this command?".to_owned(),
            thread: "Fix the flaky checkout test".to_owned(),
            well: "cargo test --test checkout -- --nocapture".to_owned(),
            mono_well: true,
            options: vec![
                ("Run once".to_owned(), "allow_once".to_owned()),
                (
                    "Allow cargo test for this session".to_owned(),
                    "allow_always".to_owned(),
                ),
                (
                    "Decline and tell Claude what to do instead".to_owned(),
                    "decline".to_owned(),
                ),
            ],
        },
        Request {
            title: "Apply this edit?".to_owned(),
            thread: "Fix the flaky checkout test".to_owned(),
            well: "src/checkout.rs · +12 −4".to_owned(),
            mono_well: true,
            options: vec![
                ("Allow once".to_owned(), "allow_once".to_owned()),
                (
                    "Allow edits for this session".to_owned(),
                    "allow_always".to_owned(),
                ),
                (
                    "Decline and tell Claude what to do instead".to_owned(),
                    "decline".to_owned(),
                ),
            ],
        },
        Request {
            title: "Which retry budget should the webhook use?".to_owned(),
            thread: "Add retry backoff to the payment webhook handler".to_owned(),
            well: "The handler currently retries three times with a fixed delay.".to_owned(),
            mono_well: false,
            options: vec![
                (
                    "Three attempts, exponential backoff".to_owned(),
                    "answer:0".to_owned(),
                ),
                (
                    "Five attempts, exponential backoff".to_owned(),
                    "answer:1".to_owned(),
                ),
                (
                    "Decline and tell Claude what to do instead".to_owned(),
                    "decline".to_owned(),
                ),
            ],
        },
    ]
}

/// Settings + requests + schedules state. Field names track
/// the v1 daemon settings keys they patch.
pub struct Settings {
    pub open: bool,
    pub schedules_open: bool,
    pub requests_open: bool,
    pub tab: usize,
    pub query: TextEdit,
    // General
    pub default_provider: usize,
    pub default_permission: usize,
    pub worktrees_default: bool,
    pub fetch_base_branch: bool,
    pub automatic_worktree_cleanup: bool,
    pub generate_titles: bool,
    pub tell_agents_about_koko: bool,
    pub ask_before_close: bool,
    pub wrap_lines: bool,
    // Appearance
    pub theme: usize, // 0 Light, 1 Dark, 2 System
    pub icon_pack: usize,
    pub mask_sensitive: bool,
    pub typeset_math: bool,
    pub autosave: bool,
    pub composer_style: usize,
    // Notifications
    pub notifications: bool,
    pub badge_count: bool,
    pub terminal_notifications: bool,
    // Agents
    pub auto_update_harnesses: bool,
    pub check_harness_versions: bool,
    pub ask_deadlines: bool,
    pub max_active_children: usize,
    // Accounts / sharing
    pub share_codex: bool,
    pub share_opencode: bool,
    // Background
    pub save_power_on_battery: bool,
    pub keep_awake_while_working: bool,
    /// Generic switch rows on the remaining panes, by table index.
    pub extra: Vec<bool>,
    pub schedule_enabled: Vec<bool>,
    /// Daemon-shaped patch log: `key=value` per control change.
    pub patches: Vec<String>,
    pub requests: Vec<Request>,
    /// Decision kinds answered, in order.
    pub answered: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            open: false,
            schedules_open: false,
            requests_open: false,
            tab: 0,
            query: TextEdit::default(),
            default_provider: 1, // Claude Code, v1 fresh-install default
            default_permission: 0,
            worktrees_default: false,
            fetch_base_branch: true,
            automatic_worktree_cleanup: false,
            generate_titles: true,
            tell_agents_about_koko: true,
            ask_before_close: true,
            wrap_lines: true,
            theme: 0,
            icon_pack: 0,
            mask_sensitive: false,
            typeset_math: true,
            autosave: false,
            composer_style: 0,
            notifications: false,
            badge_count: true,
            terminal_notifications: true,
            auto_update_harnesses: false,
            check_harness_versions: true,
            ask_deadlines: true,
            max_active_children: 4,
            share_codex: true,
            share_opencode: false,
            save_power_on_battery: false,
            keep_awake_while_working: true,
            extra: vec![true; 24],
            schedule_enabled: vec![true, true, false],
            patches: Vec::new(),
            requests: Vec::new(),
            answered: Vec::new(),
        }
    }
}

impl Settings {
    pub fn tab_label(&self) -> &'static str {
        TABS[self.tab.min(TABS.len() - 1)].label
    }

    fn patch(&mut self, key: &str, value: &str) {
        self.patches.push(format!("{key}={value}"));
    }

    /// Answer the front request with option `i`; the queue
    /// advances and the decision kind is recorded.
    pub fn answer(&mut self, i: usize) {
        if self.requests.is_empty() {
            return;
        }
        let front = self.requests.remove(0);
        let kind = front
            .options
            .get(i)
            .map_or("decline", |(_, kind)| kind.as_str())
            .to_owned();
        self.answered.push(kind);
        if self.requests.is_empty() {
            self.requests_open = false;
        }
    }

    /// Tab indices matching the search query (label + keywords;
    /// v1 also ranks sections/controls — owed).
    pub fn visible_tabs(&self) -> Vec<usize> {
        let q = self.query.text.trim().to_lowercase();
        TABS.iter()
            .enumerate()
            .filter(|(_, tab)| {
                q.is_empty()
                    || tab.label.to_lowercase().contains(&q)
                    || tab.keywords.contains(&q)
                    || tab.desc.to_lowercase().contains(&q)
            })
            .map(|(i, _)| i)
            .collect()
    }
}

fn accent(t: Tokens) -> Color {
    if t.dark {
        hue(0x0033_86D6)
    } else {
        hue(0x0001_69CC)
    }
}

/// v1 kit Switch: 32x20, white 16 thumb, travel 12.
/// Switch position (clippy: no raw bool params in this crate).
#[derive(Clone, Copy, PartialEq, Eq)]
enum On {
    Yes,
    No,
}

impl From<bool> for On {
    fn from(on: bool) -> Self {
        if on { Self::Yes } else { Self::No }
    }
}

fn switch(key: &str, on: On, t: Tokens, on_press: impl Fn(&mut State) + 'static) -> El {
    let on = on == On::Yes;
    let track = if on {
        accent(t)
    } else if t.dark {
        hue(0x004A_4A4A)
    } else {
        hue(0x00D4_D4D4)
    };
    el().key(key.to_owned())
        .role("switch")
        .label(key.to_owned())
        .a11y_selected(on)
        .size(32.0, 20.0)
        .radius(10.0)
        .fill(track)
        .hover(track)
        .on_press(on_press)
        .child(
            el().size(16.0, 16.0)
                .radius(8.0)
                .fill(Color::WHITE)
                .border(0.5, Color::BLACK.alpha(0.12))
                .shadow(1.0, 2.0, Color::BLACK.alpha(0.18))
                .absolute(if on { 14.0 } else { 2.0 }, 2.0),
        )
}

/// Select trigger (v1 SelectTrigger): control fill, 14 label,
/// 12 chevron at 50%. First slice cycles on press; the picker
/// menu popover is owed.
fn select(key: &str, value: &str, t: Tokens, on_press: impl Fn(&mut State) + 'static) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(value.to_owned())
        .h(32.0)
        .items_center()
        .gap(6.0)
        .pl(12.0)
        .pr(8.0)
        .radius(8.0)
        .fill(t.wash(if t.dark { 0.08 } else { 0.05 }))
        .border(1.0, t.wash(0.10))
        .hover(t.wash(0.08))
        .on_press(on_press)
        .child(label(value, 14.0, 400.0, t.text).truncate())
        .child(icon(&CHEV_D, 12.0).color(t.dim(0.5)))
}

/// Small secondary button (v1 kit Button sm, secondary fill).
fn button(key: &str, text: &str, t: Tokens, on_press: impl Fn(&mut State) + 'static) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(28.0)
        .items_center()
        .px(12.0)
        .radius(7.0)
        .fill(t.wash(if t.dark { 0.075 } else { 0.05 }))
        .hover(t.wash(0.09))
        .on_press(on_press)
        .child(label(text, 13.0, 500.0, t.text))
}

/// One settings row: title 14/500 + description 14 secondary
/// (max 451, wraps), control trailing. Pad 18/16, gap 20.
fn setting_row(title: &str, desc: &str, control: El, t: Tokens) -> El {
    let mut text_col = col().grow(1.0).shrink().gap(4.0);
    if !title.is_empty() {
        text_col = text_col.child(label(title, 14.0, 500.0, t.text).wrap());
    }
    if !desc.is_empty() {
        text_col = text_col.child(
            label(desc, 14.0, 400.0, t.dim(0.62))
                .wrap()
                .w(451.0)
                .shrink(),
        );
    }
    row()
        .items_center()
        .gap(20.0)
        .px(18.0)
        .py(16.0)
        .child(text_col)
        .child(control)
}

/// Titled card of rows; divider between rows (v1 draws the
/// card per row, same paint).
fn section(title: &str, rows: Vec<El>, t: Tokens) -> El {
    let mut card = col()
        .radius(12.0)
        .fill(t.card)
        .border(1.0, t.wash(0.09))
        .clip_rounded(12.0);
    for (i, row_el) in rows.into_iter().enumerate() {
        if i > 0 {
            card = card.child(el().h(1.0).mx(18.0).fill(t.wash(0.07)));
        }
        card = card.child(row_el);
    }
    col()
        .pb(30.0)
        .child(label(title, 14.0, 600.0, t.text).pl(2.0).pb(12.0).h(36.0))
        .child(card)
}

/// Switch row bound to a named boolean field via a setter
/// closure index: `field` selects the slot in `apply_toggle`.
fn value_of(st: &Settings, key: &str) -> bool {
    match key {
        "worktrees_default" => st.worktrees_default,
        "fetch_base_branch" => st.fetch_base_branch,
        "automatic_worktree_cleanup" => st.automatic_worktree_cleanup,
        "generate_titles" => st.generate_titles,
        "tell_agents_about_koko" => st.tell_agents_about_koko,
        "ask_before_close" => st.ask_before_close,
        "wrap_lines" => st.wrap_lines,
        "mask_sensitive" => st.mask_sensitive,
        "typeset_math" => st.typeset_math,
        "autosave" => st.autosave,
        "notifications" => st.notifications,
        "badge_count" => st.badge_count,
        "terminal_notifications" => st.terminal_notifications,
        "auto_update_harnesses" => st.auto_update_harnesses,
        "check_harness_versions" => st.check_harness_versions,
        "ask_deadlines" => st.ask_deadlines,
        "share_codex" => st.share_codex,
        "share_opencode" => st.share_opencode,
        "save_power_on_battery" => st.save_power_on_battery,
        "keep_awake_while_working" => st.keep_awake_while_working,
        _ => false,
    }
}

fn switch_row(title: &str, desc: &str, key: &'static str, st: &Settings, t: Tokens) -> El {
    setting_row(
        title,
        desc,
        switch(
            &format!("settings-{key}"),
            value_of(st, key).into(),
            t,
            move |s: &mut State| {
                apply_toggle(&mut s.settings, key);
            },
        ),
        t,
    )
}

/// Field dispatch for switch rows: one place maps the daemon
/// key to its slot, so rows stay declarative.
fn apply_toggle(st: &mut Settings, key: &str) {
    // Split borrows: take the patch after flipping the slot.
    let value = match key {
        "worktrees_default" => flip(&mut st.worktrees_default),
        "fetch_base_branch" => flip(&mut st.fetch_base_branch),
        "automatic_worktree_cleanup" => flip(&mut st.automatic_worktree_cleanup),
        "generate_titles" => flip(&mut st.generate_titles),
        "tell_agents_about_koko" => flip(&mut st.tell_agents_about_koko),
        "ask_before_close" => flip(&mut st.ask_before_close),
        "wrap_lines" => flip(&mut st.wrap_lines),
        "mask_sensitive" => flip(&mut st.mask_sensitive),
        "typeset_math" => flip(&mut st.typeset_math),
        "autosave" => flip(&mut st.autosave),
        "notifications" => flip(&mut st.notifications),
        "badge_count" => flip(&mut st.badge_count),
        "terminal_notifications" => flip(&mut st.terminal_notifications),
        "auto_update_harnesses" => flip(&mut st.auto_update_harnesses),
        "check_harness_versions" => flip(&mut st.check_harness_versions),
        "ask_deadlines" => flip(&mut st.ask_deadlines),
        "share_codex" => flip(&mut st.share_codex),
        "share_opencode" => flip(&mut st.share_opencode),
        "save_power_on_battery" => flip(&mut st.save_power_on_battery),
        "keep_awake_while_working" => flip(&mut st.keep_awake_while_working),
        _ => return,
    };
    st.patch(key, value);
}

fn flip(slot: &mut bool) -> &'static str {
    *slot = !*slot;
    if *slot { "true" } else { "false" }
}

/// Generic switch row for panes whose daemon wiring is a
/// later slice; still records its patch locally.
fn extra_row(idx: usize, title: &str, desc: &str, st: &Settings, t: Tokens) -> El {
    let on = st.extra.get(idx).copied().unwrap_or(true);
    setting_row(
        title,
        desc,
        switch(
            &format!("settings-extra-{idx}"),
            on.into(),
            t,
            move |s: &mut State| {
                if let Some(slot) = s.settings.extra.get_mut(idx) {
                    let value = flip(slot);
                    s.settings.patch(&format!("extra_{idx}"), value);
                }
            },
        ),
        t,
    )
}

fn value_row(title: &str, desc: &str, value: &str, t: Tokens) -> El {
    setting_row(title, desc, label(value, 14.0, 400.0, t.dim(0.62)), t)
}

/// Settings nav column (256, panel fill).
fn nav(s: &State, t: Tokens) -> El {
    let st = &s.settings;
    let col_ = col()
        .key("settings-nav")
        .w(256.0)
        .h_full()
        .px(6.0)
        .pt(8.0)
        .pb(12.0)
        .fill(t.sidebar)
        .corners([12.0, 0.0, 0.0, 12.0])
        .child(
            row()
                .key("settings-back")
                .role("button")
                .label("Back to workspace")
                .h(28.0)
                .items_center()
                .gap(8.0)
                .pl(8.0)
                .radius(8.0)
                .hover(t.wash(0.037))
                .on_press(|s: &mut State| s.settings.open = false)
                .child(icon(&ARROW_L, 16.0).color(t.dim(0.62)))
                .child(label("Back to workspace", 14.0, 400.0, t.text)),
        )
        .child(
            row()
                .key("settings-search")
                .h(32.0)
                .items_center()
                .gap(6.0)
                .pl(8.0)
                .mt(8.0)
                .mb(8.0)
                .radius(8.0)
                .fill(t.wash(if t.dark { 0.06 } else { 0.045 }))
                .border(1.0, t.wash(0.08))
                .child(icon(&SEARCH, 14.0).color(t.dim(0.5)))
                .child(
                    text_input(&st.query, font(14.0, 400.0))
                        .key("settings-search-input")
                        .label("Search settings")
                        .color(t.text)
                        .placeholder("Search settings…".to_owned(), t.dim(0.5))
                        .on_edit(|s: &mut State| &mut s.settings.query)
                        .grow(1.0)
                        .shrink(),
                ),
        );
    let visible = st.visible_tabs();
    let mut list = col().key("settings-tabs").shrink().min_h(0.0);
    let mut last_group = "";
    for i in visible {
        let tab = &TABS[i];
        if st.query.text.trim().is_empty() && tab.group != last_group {
            last_group = tab.group;
            list = list.child(
                label(tab.group, 14.0, 500.0, t.dim(0.62))
                    .pl(8.0)
                    .pt(if i == 0 { 4.0 } else { 16.0 })
                    .h(if i == 0 { 33.0 } else { 45.0 }),
            );
        }
        let selected = i == st.tab;
        list = list.child(
            row()
                .key(format!("settings-tab-{}", tab.id))
                .role("button")
                .label(tab.label.to_owned())
                .a11y_selected(selected)
                .h(28.0)
                .mb(2.0)
                .items_center()
                .gap(8.0)
                .px(8.0)
                .radius(6.0)
                .fill(if selected {
                    t.wash(if t.dark { 0.10 } else { 0.07 })
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.037))
                .on_press(move |s: &mut State| {
                    s.settings.tab = i;
                    s.settings.query = TextEdit::default();
                })
                .child(icon(tab.glyph, 16.0).color(t.text))
                .child(label(tab.label, 14.0, 400.0, t.text).truncate()),
        );
    }
    if st.visible_tabs().is_empty() {
        list = list.child(
            label(
                &format!("No settings match “{}”.", st.query.text.trim()),
                14.0,
                400.0,
                t.dim(0.62),
            )
            .pl(8.0)
            .pt(8.0)
            .wrap(),
        );
    }
    col_.child(list.scroll(ScrollSpec::default()).shrink().min_h(0.0))
        .child(el().grow(1.0))
        .child(
            row()
                .items_center()
                .gap(8.0)
                .px(8.0)
                .pt(8.0)
                .child(el().size(6.0, 6.0).radius(3.0).fill(t.dim(0.29)))
                .child(label("This computer", 14.0, 400.0, t.dim(0.62))),
        )
}

fn general_pane(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    vec![
        section(
            "New threads",
            vec![
                setting_row(
                    "Default agent",
                    "Used when you start a thread from a project.",
                    select(
                        "settings-default-agent",
                        AGENTS[st.default_provider],
                        t,
                        |s: &mut State| {
                            s.settings.default_provider =
                                (s.settings.default_provider + 1) % AGENTS.len();
                            let name = AGENTS[s.settings.default_provider];
                            s.settings.patch("default_provider", name);
                        },
                    ),
                    t,
                ),
                setting_row(
                    "Default permissions",
                    PERMISSION_MODES[st.default_permission].2,
                    select(
                        "settings-permissions",
                        PERMISSION_MODES[st.default_permission].1,
                        t,
                        |s: &mut State| {
                            s.settings.default_permission =
                                (s.settings.default_permission + 1) % PERMISSION_MODES.len();
                            let name = PERMISSION_MODES[s.settings.default_permission].1;
                            s.settings.patch("default_permission_mode", name);
                        },
                    ),
                    t,
                ),
                switch_row(
                    "Use a worktree for new threads",
                    "Each thread gets its own branch and folder. Projects can override this.",
                    "worktrees_default",
                    st,
                    t,
                ),
            ],
            t,
        ),
        section(
            "Worktrees",
            vec![
                switch_row(
                    "Fetch the base branch for new worktrees",
                    "A new worktree starts from the newest remote commit when the local base branch is only behind it. A slow or unreachable remote never blocks a chat.",
                    "fetch_base_branch",
                    st,
                    t,
                ),
                switch_row(
                    "Remove eligible archived worktrees",
                    "Automatically remove clean, merged worktrees after archiving. Keeps branches and conversation history; continuing restores the folder.",
                    "automatic_worktree_cleanup",
                    st,
                    t,
                ),
            ],
            t,
        ),
        section(
            "Threads",
            vec![
                switch_row(
                    "Generate thread titles",
                    "Names the thread from its first message using the agent.",
                    "generate_titles",
                    st,
                    t,
                ),
                switch_row(
                    "Tell agents about Koko",
                    "Adds a short guide to new agent sessions: how to show images, link notes and tasks, and reach other threads.",
                    "tell_agents_about_koko",
                    st,
                    t,
                ),
                switch_row(
                    "Ask before closing while threads work",
                    "Agents keep going after the window closes. The prompt lists them and offers to stop them.",
                    "ask_before_close",
                    st,
                    t,
                ),
            ],
            t,
        ),
        section(
            "Files",
            vec![switch_row(
                "Wrap lines",
                "Long lines in file tabs wrap at the tab's width. Off, they scroll sideways.",
                "wrap_lines",
                st,
                t,
            )],
            t,
        ),
    ]
}

/// Segmented control (v1 kit Segmented): track wash, thumb
/// accent wash + accent-fg label.
fn segmented(
    key: &str,
    options: &[&'static str],
    selected: usize,
    t: Tokens,
    pick: fn(&mut State, usize),
) -> El {
    let mut track = row()
        .key(key.to_owned())
        .h(32.0)
        .items_center()
        .padding(3.0)
        .gap(2.0)
        .radius(9.0)
        .fill(t.wash(if t.dark { 0.06 } else { 0.05 }));
    for (i, name) in options.iter().enumerate() {
        let on = i == selected;
        track = track.child(
            row()
                .key(format!("{key}-{i}"))
                .role("button")
                .label((*name).to_owned())
                .a11y_selected(on)
                .h(26.0)
                .items_center()
                .px(14.0)
                .radius(6.0)
                .fill(if on {
                    accent(t).alpha(if t.dark { 0.26 } else { 0.12 })
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| pick(s, i))
                .child(label(
                    name,
                    13.0,
                    500.0,
                    if on {
                        if t.dark {
                            hue(0x008C_C1F4)
                        } else {
                            hue(0x0001_60BD)
                        }
                    } else {
                        t.dim(0.68)
                    },
                )),
        );
    }
    track
}

fn appearance_pane(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    // Icon pack cards: Anime (default) / Kubai / downloadable.
    let packs: [(&str, &str); 3] = [
        ("Anime", "Default set · 347 glyphs"),
        ("Kubai", "Installed · 347 glyphs"),
        ("More icon packs", "Downloadable sets"),
    ];
    let mut pack_row = row().gap(12.0).px(18.0).py(16.0);
    for (i, (name, note)) in packs.iter().enumerate() {
        let on = i == st.icon_pack;
        pack_row = pack_row.child(
            col()
                .key(format!("icon-pack-{i}"))
                .role("button")
                .label((*name).to_owned())
                .a11y_selected(on)
                .grow(1.0)
                .gap(8.0)
                .padding(14.0)
                .radius(10.0)
                .fill(t.wash(if on { 0.05 } else { 0.025 }))
                .border(
                    1.0,
                    if on {
                        accent(t).alpha(0.55)
                    } else {
                        t.wash(0.09)
                    },
                )
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| {
                    s.settings.icon_pack = i;
                    s.settings.patch("icon_set", ["anime", "kubai", "more"][i]);
                })
                .child(
                    row()
                        .gap(10.0)
                        .child(icon(&GEAR, 18.0).color(hue(0x003B_82F6)))
                        .child(icon(&BELL, 18.0).color(hue(0x00E8_8A2B)))
                        .child(icon(&FOLDER, 18.0).color(hue(0x00D9_9A2B)))
                        .child(icon(&SHIELD, 18.0).color(hue(0x0022_9E6B))),
                )
                .child(label(name, 14.0, 500.0, t.text))
                .child(label(note, 12.5, 400.0, t.dim(0.58))),
        );
    }
    vec![
        section(
            "Theme",
            vec![setting_row(
                "Appearance",
                "Light, dark, or follow your system.",
                segmented(
                    "settings-theme",
                    &["Light", "Dark", "System"],
                    st.theme,
                    t,
                    |s, i| {
                        s.settings.theme = i;
                        s.mode = if i == 1 { Mode::Dark } else { Mode::Light };
                        s.settings
                            .patch("appearance", ["light", "dark", "system"][i]);
                    },
                ),
                t,
            )],
            t,
        ),
        section("Icons", vec![pack_row], t),
        section(
            "Privacy",
            vec![switch_row(
                "Mask sensitive details",
                "Hide detected keys, tokens, emails, and pairing codes in drafts, replies, and settings while you share or record your screen. Stored, sent, and copied text is unchanged.",
                "mask_sensitive",
                st,
                t,
            )],
            t,
        ),
        section(
            "Reading",
            vec![switch_row(
                "Typeset math",
                "Render formulas in replies and Markdown previews as math. Off shows the TeX source as plain text.",
                "typeset_math",
                st,
                t,
            )],
            t,
        ),
        section(
            "Composer style",
            vec![setting_row(
                "Composer shape",
                "Attached sits on the thread; flat is the legacy bar.",
                segmented(
                    "settings-composer-style",
                    &["Attached", "Flat"],
                    st.composer_style,
                    t,
                    |s, i| {
                        s.settings.composer_style = i;
                        s.settings.patch("composer_style", ["attached", "flat"][i]);
                    },
                ),
                t,
            )],
            t,
        ),
        section(
            "Editor",
            vec![switch_row(
                "Autosave",
                "Save a file after you stop typing, on this device. A file that changed on disk is never overwritten.",
                "autosave",
                st,
                t,
            )],
            t,
        ),
    ]
}

fn notifications_pane(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    vec![
        section(
            "Agent activity",
            vec![
                switch_row(
                    "Show agent notifications",
                    "When work finishes, fails, or needs your input.",
                    "notifications",
                    st,
                    t,
                ),
                switch_row(
                    "Show badge count",
                    "Unread threads on the app icon.",
                    "badge_count",
                    st,
                    t,
                ),
            ],
            t,
        ),
        section(
            "Terminal",
            vec![switch_row(
                "Show terminal notifications",
                "When a long command finishes or fails, a program exits, or output stops.",
                "terminal_notifications",
                st,
                t,
            )],
            t,
        ),
        section(
            "System notifications",
            vec![setting_row(
                "Notification access",
                "Koko can ask the system for permission to notify you.",
                button(
                    "settings-notification-access",
                    "Send test notification",
                    t,
                    |s: &mut State| {
                        s.settings.patch("notification_test", "sent");
                    },
                ),
                t,
            )],
            t,
        ),
    ]
}

fn keyboard_pane(_s: &State, t: Tokens) -> Vec<El> {
    let chords: [(&str, &str); 6] = [
        ("New chat", "Ctrl N"),
        ("Search threads", "Ctrl K"),
        ("Open settings", "Ctrl ,"),
        ("Toggle sidebar", "Ctrl B"),
        ("Quote selection", "Ctrl Shift Q"),
        ("Save selection to notes", "Ctrl Shift S"),
    ];
    let rows = chords
        .iter()
        .map(|(name, chord)| {
            setting_row(
                name,
                "",
                row()
                    .h(24.0)
                    .items_center()
                    .px(8.0)
                    .radius(6.0)
                    .fill(t.wash(0.05))
                    .border(1.0, t.wash(0.12))
                    .child(label(chord, 12.0, 500.0, t.dim(0.75))),
                t,
            )
        })
        .collect();
    vec![
        section("Shortcuts", rows, t),
        section(
            "Built-in shortcuts",
            vec![setting_row(
                "",
                "These chords are fixed for now. A custom binding above shadows one while its command's surface is showing; the last matching rule wins.",
                el().size(0.0, 0.0),
                t,
            )],
            t,
        ),
    ]
}

fn agents_pane(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    let mut installed = Vec::new();
    for (i, name) in AGENTS.iter().enumerate() {
        let note = if i == st.default_provider {
            "Installed · default agent"
        } else {
            "Installed"
        };
        installed.push(setting_row(
            name,
            note,
            button(
                &format!("agent-check-{i}"),
                "Check for updates",
                t,
                move |s: &mut State| {
                    s.settings.patch("harness_check", AGENTS[i]);
                },
            ),
            t,
        ));
    }
    vec![
        section(
            "Updates",
            vec![
                switch_row(
                    "Update harnesses automatically",
                    "Check daily on this machine. Install when the agent's turns and background work are finished.",
                    "auto_update_harnesses",
                    st,
                    t,
                ),
                switch_row(
                    "Show when a harness has a new version",
                    "Ask each harness's release feed once a day. Nothing about you is sent.",
                    "check_harness_versions",
                    st,
                    t,
                ),
            ],
            t,
        ),
        section("Installed agents", installed, t),
        section(
            "Delegation",
            vec![setting_row(
                "Active agents per thread",
                "How many delegated agents one thread can have working at once. At the limit, the thread waits for one to finish before delegating again.",
                select(
                    "settings-max-agents",
                    &format!("{} agents", st.max_active_children),
                    t,
                    |s: &mut State| {
                        s.settings.max_active_children = s.settings.max_active_children % 16 + 1;
                        let n = s.settings.max_active_children;
                        s.settings.patch("max_active_children", &n.to_string());
                    },
                ),
                t,
            )],
            t,
        ),
        section(
            "Questions",
            vec![switch_row(
                "Let agents answer for you after a deadline",
                "An agent may set a default and a wait. Koko shows the countdown and picks the default when it ends. Off, questions wait for you.",
                "ask_deadlines",
                st,
                t,
            )],
            t,
        ),
    ]
}

fn accounts_pane(s: &State, t: Tokens) -> Vec<El> {
    let st = &s.settings;
    let account =
        |name: &'static str, detail: &'static str, badge: Option<&'static str>, color: u32| {
            let mut title_row = row().items_center().gap(8.0).child(
                el().size(28.0, 28.0)
                    .radius(8.0)
                    .center()
                    .fill(hue(color).alpha(0.14))
                    .child(icon(&USERS, 15.0).color(hue(color))),
            );
            title_row = title_row.child(
                col()
                    .gap(1.0)
                    .child(label(name, 14.0, 500.0, t.text))
                    .child(label(detail, 12.5, 400.0, t.dim(0.58))),
            );
            if let Some(badge) = badge {
                title_row = title_row.child(
                    row()
                        .h(20.0)
                        .items_center()
                        .px(8.0)
                        .radius(10.0)
                        .fill(accent(t).alpha(if t.dark { 0.24 } else { 0.11 }))
                        .child(label(badge, 11.5, 600.0, accent(t))),
                );
            }
            row()
                .items_center()
                .gap(12.0)
                .px(18.0)
                .py(14.0)
                .child(title_row.grow(1.0))
                .child(button(
                    &format!("account-manage-{name}"),
                    "Manage",
                    t,
                    |s: &mut State| s.settings.patch("account_manage", "open"),
                ))
        };
    vec![
        section(
            "Signed in",
            vec![
                account(
                    "Claude Code",
                    "Max plan · This computer",
                    Some("Default"),
                    0x00D9_7757,
                ),
                account("Codex", "Plus plan · This computer", None, 0x0022_9E6B),
                setting_row(
                    "Add account",
                    "Sign in to another agent account on this machine.",
                    button("account-add", "Add account", t, |s: &mut State| {
                        s.settings.patch("account_add", "open");
                    }),
                    t,
                ),
            ],
            t,
        ),
        section(
            "Shared sign-ins",
            vec![
                switch_row(
                    "Share Codex sign-in",
                    "A machine without its own sign-in uses the one you choose. Claude Code is never shared: sign in to it on each machine.",
                    "share_codex",
                    st,
                    t,
                ),
                switch_row(
                    "Share OpenCode sign-in",
                    "Offer this machine's OpenCode sign-in to your other machines.",
                    "share_opencode",
                    st,
                    t,
                ),
            ],
            t,
        ),
    ]
}

/// Remaining panes from v1 section titles (sections.ts) with
/// their first rows; deep editors are later slices.
fn generic_pane(s: &State, t: Tokens, id: &str) -> Vec<El> {
    let st = &s.settings;
    match id {
        "integrations" => vec![section(
            "Connectors",
            vec![
                extra_row(
                    0,
                    "Offer connectors to agents",
                    "Signed-in connectors are available to threads you choose.",
                    st,
                    t,
                ),
                value_row("GitHub", "Connected · This computer", "Connected", t),
                value_row("Linear", "Not connected", "Connect", t),
            ],
            t,
        )],
        "tools" => vec![
            section(
                "MCP gateway",
                vec![extra_row(
                    1,
                    "Offer MCP servers to agents",
                    "Servers set up once on this machine, offered to the threads you choose.",
                    st,
                    t,
                )],
                t,
            ),
            section(
                "Servers",
                vec![
                    value_row("filesystem", "Local command · 14 tools", "On", t),
                    setting_row(
                        "Add server",
                        "A command or address, with its token and headers.",
                        button("tools-add-server", "Add server", t, |s: &mut State| {
                            s.settings.patch("mcp_add", "open")
                        }),
                        t,
                    ),
                ],
                t,
            ),
        ],
        "skills" => vec![section(
            "Skills",
            vec![
                value_row("ohmyrust", "This computer · in sync", "Synced", t),
                value_row("ponytail", "This computer · in sync", "Synced", t),
                extra_row(
                    2,
                    "Copy missing skills",
                    "Copy a skill where it is missing; nothing copies by itself.",
                    st,
                    t,
                ),
            ],
            t,
        )],
        "plugins" => vec![section(
            "Plugins and sources",
            vec![
                value_row(
                    "Marketplaces",
                    "Sources your agents read plugins from.",
                    "2 sources",
                    t,
                ),
                extra_row(
                    3,
                    "Review before installing",
                    "Review what a plugin brings, then choose where to install it.",
                    st,
                    t,
                ),
            ],
            t,
        )],
        "projects" => vec![
            section(
                "When a thread settles",
                vec![
                    extra_row(
                        4,
                        "Stop dev servers",
                        "Stop the thread's dev server and free its port when it settles.",
                        st,
                        t,
                    ),
                    extra_row(
                        5,
                        "Clean build output",
                        "Remove target and node_modules from settled worktrees.",
                        st,
                        t,
                    ),
                ],
                t,
            ),
            section(
                "Worktrees",
                vec![value_row(
                    "Worktree disk space",
                    "Across every project on this machine.",
                    "—",
                    t,
                )],
                t,
            ),
        ],
        "computer" => vec![
            section(
                "Access",
                vec![
                    extra_row(
                        6,
                        "Ask before using an app",
                        "Agents ask first; apps you allow are used without asking.",
                        st,
                        t,
                    ),
                    value_row(
                        "Allowed apps",
                        "Apps agents may use without asking.",
                        "None yet",
                        t,
                    ),
                ],
                t,
            ),
            section(
                "Setup",
                vec![value_row(
                    "Driver",
                    "Accessibility and screen recording for agent control.",
                    "Ready",
                    t,
                )],
                t,
            ),
        ],
        "machines" => vec![
            section(
                "Your network",
                vec![
                    value_row("This computer", "Runs agents for you.", "Online", t),
                    extra_row(
                        7,
                        "Find each other on Tailscale",
                        "Keep network data in sync over your tailnet.",
                        st,
                        t,
                    ),
                ],
                t,
            ),
            section(
                "Connect your other machines",
                vec![setting_row(
                    "Add by code",
                    "Pair a machine with a code, an SSH address, or a shown code.",
                    button("machines-add", "Add machine", t, |s: &mut State| {
                        s.settings.patch("machine_add", "open")
                    }),
                    t,
                )],
                t,
            ),
        ],
        "devices" => vec![section(
            "Paired devices",
            vec![
                value_row(
                    "No paired devices",
                    "Pair a phone to reach all your machines.",
                    "",
                    t,
                ),
                setting_row(
                    "Pair a device",
                    "Show a QR code for the phone app.",
                    button("devices-pair", "Pair device", t, |s: &mut State| {
                        s.settings.patch("device_pair", "open")
                    }),
                    t,
                ),
            ],
            t,
        )],
        "background" => vec![section(
            "Background",
            vec![
                switch_row(
                    "Save power on battery",
                    "Releases idle agents after a minute and holds harness updates until you plug in.",
                    "save_power_on_battery",
                    st,
                    t,
                ),
                switch_row(
                    "Keep awake while working",
                    "Running and approval-bound threads are never released.",
                    "keep_awake_while_working",
                    st,
                    t,
                ),
            ],
            t,
        )],
        "storage" => vec![
            section(
                "Storage",
                vec![
                    value_row("Database", "Threads, their history and settings.", "—", t),
                    value_row("Images and files", "Attachments threads keep.", "—", t),
                    setting_row(
                        "Reclaim space",
                        "Vacuum the database and drop unreferenced files.",
                        button("storage-reclaim", "Reclaim", t, |s: &mut State| {
                            s.settings.patch("storage_reclaim", "run")
                        }),
                        t,
                    ),
                ],
                t,
            ),
            section(
                "Terminal command history",
                vec![extra_row(
                    8,
                    "Record terminal commands",
                    "Recorded commands stay on this machine.",
                    st,
                    t,
                )],
                t,
            ),
        ],
        _ => vec![
            // About
            section(
                "About",
                vec![
                    value_row("Koko", "App version and update status.", "0.3.2", t),
                    value_row(
                        "Daemon",
                        "Bundled with the app and updated with it.",
                        "kokod",
                        t,
                    ),
                    setting_row(
                        "Update track",
                        "Dev gets new features first and may have rough edges. Stable gets them once they have settled.",
                        select("settings-update-track", "Stable", t, |s: &mut State| {
                            s.settings.patch("update_track", "dev")
                        }),
                        t,
                    ),
                ],
                t,
            ),
            section(
                "Command line",
                vec![value_row(
                    "Terminal command",
                    "The koko command in your terminal.",
                    "Installed",
                    t,
                )],
                t,
            ),
        ],
    }
}

fn pane(s: &State, t: Tokens) -> Vec<El> {
    match TABS[s.settings.tab.min(TABS.len() - 1)].id {
        "general" => general_pane(s, t),
        "appearance" => appearance_pane(s, t),
        "notifications" => notifications_pane(s, t),
        "keyboard" => keyboard_pane(s, t),
        "agents" => agents_pane(s, t),
        "accounts" => accounts_pane(s, t),
        id => generic_pane(s, t, id),
    }
}

/// Whole settings page inside the card (nav + content pane).
pub fn view(s: &State, t: Tokens) -> El {
    let tab = &TABS[s.settings.tab.min(TABS.len() - 1)];
    let mut column = col().w(680.0).pt(26.0);
    let mut heading = col()
        .gap(9.0)
        .pb(34.0)
        .child(label(tab.label, 28.0, 600.0, t.text));
    if !tab.desc.is_empty() {
        heading = heading.child(label(tab.desc, 14.0, 400.0, t.dim(0.62)).wrap());
    }
    column = column.child(heading);
    for section_el in pane(s, t) {
        column = column.child(section_el);
    }
    column = column.child(el().h(64.0));
    let content = col()
        .key("settings-content")
        .grow(1.0)
        .h_full()
        .min_h(0.0)
        .items_center()
        .fill(t.content)
        .corners([0.0, 12.0, 12.0, 0.0])
        .child(column.scroll(ScrollSpec::default()).shrink().min_h(0.0));
    row()
        .key("page-settings")
        .grow(1.0)
        .h_full()
        .child(nav(s, t))
        .child(content)
}

/// Requests queue surface: the front card over the composer
/// column (v1 tray arrangement), queue badge `1 of N`.
/// Answering advances the queue; empty queue closes the tray.
pub fn requests_view(s: &State, t: Tokens) -> El {
    let st = &s.settings;
    let mut column = col().key("requests-column").w(735.0).gap(10.0);
    if let Some(front) = st.requests.first() {
        let mut card = col()
            .key("request-card")
            .radius(14.0)
            .fill(t.card)
            .border(1.0, t.wash(0.10))
            .shadow(2.0, 12.0, Color::BLACK.alpha(0.10))
            .px(16.0)
            .pt(14.0)
            .pb(12.0)
            .child(
                row()
                    .items_center()
                    .gap(10.0)
                    .child(
                        el().size(24.0, 24.0)
                            .radius(7.0)
                            .center()
                            .fill(t.wash(0.06))
                            .child(
                                icon(
                                    if front.title.contains("edit") {
                                        &PENCIL
                                    } else if front.mono_well {
                                        &TERM
                                    } else {
                                        &EYE
                                    },
                                    14.0,
                                )
                                .color(hue(0x00E8_8A2B)),
                            ),
                    )
                    .child(
                        label(&front.title, 15.0, 600.0, t.text)
                            .grow(1.0)
                            .shrink()
                            .truncate(),
                    )
                    .child(
                        row()
                            .h(22.0)
                            .items_center()
                            .px(9.0)
                            .radius(11.0)
                            .fill(t.wash(0.05))
                            .child(label(&front.thread, 12.0, 500.0, t.dim(0.68)).truncate()),
                    )
                    .child(
                        row()
                            .h(20.0)
                            .items_center()
                            .px(7.0)
                            .radius(10.0)
                            .fill(accent(t).alpha(if t.dark { 0.20 } else { 0.10 }))
                            .child(label(
                                &format!("1 of {}", st.requests.len()),
                                11.5,
                                600.0,
                                accent(t),
                            )),
                    ),
            )
            .child(
                row()
                    .key("request-well")
                    .mt(10.0)
                    .px(12.0)
                    .py(9.0)
                    .radius(9.0)
                    .fill(t.code_bg)
                    .child(
                        label(&front.well, 13.0, 400.0, t.dim(0.88))
                            .font(if front.mono_well {
                                font(13.0, 400.0).mono()
                            } else {
                                font(13.0, 400.0)
                            })
                            .wrap()
                            .grow(1.0)
                            .shrink(),
                    ),
            );
        for (i, (name, _kind)) in front.options.iter().enumerate() {
            let decline = i + 1 == front.options.len();
            card = card.child(
                row()
                    .key(format!("request-option-{i}"))
                    .role("button")
                    .label(name.clone())
                    .min_h(32.0)
                    .mt(4.0)
                    .items_center()
                    .gap(10.0)
                    .px(8.0)
                    .py(7.0)
                    .radius(10.0)
                    .fill(if i == 0 {
                        accent(t).alpha(if t.dark { 0.16 } else { 0.09 })
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover(t.wash(0.045))
                    .on_press(move |s: &mut State| s.settings.answer(i))
                    .child(
                        el().size(18.0, 18.0)
                            .radius(5.0)
                            .center()
                            .border(1.0, t.wash(0.14))
                            .child(label(
                                &format!("{}", i + 1),
                                11.0,
                                600.0,
                                if i == 0 { accent(t) } else { t.dim(0.55) },
                            )),
                    )
                    .child(
                        label(
                            name,
                            13.5,
                            if i == 0 { 500.0 } else { 400.0 },
                            if decline { t.dim(0.68) } else { t.text },
                        )
                        .grow(1.0)
                        .shrink()
                        .truncate(),
                    )
                    .child(if i == 0 {
                        label("↵", 13.0, 400.0, accent(t))
                    } else {
                        el().size(13.0, 13.0)
                    }),
            );
        }
        card = card.child(
            label(
                "Press a number to choose · Esc cancels the turn",
                12.0,
                400.0,
                t.dim(0.45),
            )
            .pt(8.0)
            .pl(8.0),
        );
        column = column.child(card);
        // Queued behind the front card, collapsed to one line each.
        for (i, queued) in st.requests.iter().skip(1).enumerate() {
            column = column.child(
                row()
                    .key(format!("request-queued-{i}"))
                    .h(36.0)
                    .items_center()
                    .gap(10.0)
                    .px(16.0)
                    .radius(12.0)
                    .fill(t.card)
                    .border(1.0, t.wash(0.08))
                    .child(
                        icon(
                            if queued.title.contains("edit") {
                                &PENCIL
                            } else if queued.mono_well {
                                &TERM
                            } else {
                                &EYE
                            },
                            14.0,
                        )
                        .color(t.dim(0.5)),
                    )
                    .child(
                        label(&queued.title, 13.5, 500.0, t.dim(0.75))
                            .grow(1.0)
                            .shrink()
                            .truncate(),
                    )
                    .child(label(&queued.thread, 12.0, 400.0, t.dim(0.45)).truncate()),
            );
        }
    }
    column
}

/// Schedules rail page, first slice: list pane in the
/// settings frame (nav list + detail column of schedule rows
/// with enable switches).
pub fn schedules_view(s: &State, t: Tokens) -> El {
    let st = &s.settings;
    let schedules: [(&str, &str, &str); 3] = [
        (
            "Morning triage",
            "Weekdays · 9:00 AM",
            "Next run tomorrow 9:00 AM",
        ),
        (
            "Dependency sweep",
            "Mondays · 10:00 AM",
            "Next run Monday 10:00 AM",
        ),
        ("Release notes draft", "Fridays · 4:00 PM", "Paused"),
    ];
    let nav_col = col()
        .key("schedules-nav")
        .w(256.0)
        .h_full()
        .px(6.0)
        .pt(8.0)
        .pb(12.0)
        .fill(t.sidebar)
        .corners([12.0, 0.0, 0.0, 12.0])
        .child(
            row()
                .key("schedules-back")
                .role("button")
                .label("Back to workspace")
                .h(28.0)
                .items_center()
                .gap(8.0)
                .pl(8.0)
                .radius(8.0)
                .hover(t.wash(0.037))
                .on_press(|s: &mut State| s.settings.schedules_open = false)
                .child(icon(&ARROW_L, 16.0).color(t.dim(0.62)))
                .child(label("Back to workspace", 14.0, 400.0, t.text)),
        )
        .child(
            label("Schedules", 14.0, 500.0, t.dim(0.62))
                .pl(8.0)
                .pt(16.0)
                .h(33.0),
        )
        .child(
            row()
                .key("schedules-all")
                .h(28.0)
                .items_center()
                .gap(8.0)
                .px(8.0)
                .radius(6.0)
                .fill(t.wash(if t.dark { 0.10 } else { 0.07 }))
                .child(icon(&CALENDAR, 16.0).color(hue(0x00E5_6B9A)))
                .child(label("All schedules", 14.0, 400.0, t.text)),
        )
        .child(el().grow(1.0))
        .child(
            row()
                .key("schedules-new")
                .role("button")
                .label("New schedule")
                .h(32.0)
                .items_center()
                .gap(8.0)
                .px(10.0)
                .radius(8.0)
                .fill(t.wash(0.05))
                .hover(t.wash(0.08))
                .on_press(|s: &mut State| s.settings.patch("schedule_new", "open"))
                .child(icon(&PLUS, 14.0).color(accent(t)))
                .child(label("New schedule", 13.5, 500.0, t.text)),
        );
    let mut rows = Vec::new();
    for (i, (name, cadence, next)) in schedules.iter().enumerate() {
        let on = st.schedule_enabled.get(i).copied().unwrap_or(false);
        rows.push(
            row()
                .items_center()
                .gap(14.0)
                .px(18.0)
                .py(16.0)
                .child(
                    el().size(32.0, 32.0)
                        .radius(9.0)
                        .center()
                        .fill(hue(0x00E5_6B9A).alpha(0.12))
                        .child(icon(&CALENDAR, 16.0).color(hue(0x00E5_6B9A))),
                )
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(2.0)
                        .child(label(name, 14.0, 500.0, t.text))
                        .child(label(
                            &format!("{cadence} · {next}"),
                            13.0,
                            400.0,
                            t.dim(0.58),
                        )),
                )
                .child(switch(
                    &format!("schedule-{i}"),
                    on.into(),
                    t,
                    move |s: &mut State| {
                        if let Some(slot) = s.settings.schedule_enabled.get_mut(i) {
                            let value = flip(slot);
                            s.settings.patch(&format!("schedule_{i}_enabled"), value);
                        }
                    },
                )),
        );
    }
    let column = col()
        .w(680.0)
        .pt(26.0)
        .child(
            col()
                .gap(9.0)
                .pb(34.0)
                .child(label("Schedules", 28.0, 600.0, t.text))
                .child(
                    label(
                        "Threads Koko starts on a cadence, on the machine you choose.",
                        14.0,
                        400.0,
                        t.dim(0.62),
                    )
                    .wrap(),
                ),
        )
        .child(section("Your schedules", rows, t));
    let content = col()
        .key("schedules-content")
        .grow(1.0)
        .h_full()
        .min_h(0.0)
        .items_center()
        .fill(t.content)
        .corners([0.0, 12.0, 12.0, 0.0])
        .child(column.scroll(ScrollSpec::default()).shrink().min_h(0.0));
    row()
        .key("page-schedules")
        .grow(1.0)
        .h_full()
        .child(nav_col)
        .child(content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_answers_in_order_decline_last() {
        let mut st = Settings {
            requests: seed_requests(),
            requests_open: true,
            ..Settings::default()
        };
        assert_eq!(st.requests.len(), 3);
        for req in &st.requests {
            assert_eq!(req.options.last().map(|(_, k)| k.as_str()), Some("decline"));
        }
        st.answer(0);
        assert_eq!(st.answered, vec!["allow_once".to_owned()]);
        assert_eq!(st.requests.len(), 2);
        st.answer(2);
        st.answer(1);
        assert_eq!(st.answered.len(), 3);
        assert!(st.requests.is_empty());
        assert!(!st.requests_open, "empty queue closes the tray");
    }

    #[test]
    fn toggles_record_daemon_shaped_patches() {
        let mut st = Settings::default();
        apply_toggle(&mut st, "worktrees_default");
        assert!(st.worktrees_default);
        apply_toggle(&mut st, "fetch_base_branch");
        assert!(!st.fetch_base_branch);
        assert_eq!(
            st.patches,
            vec![
                "worktrees_default=true".to_owned(),
                "fetch_base_branch=false".to_owned()
            ]
        );
    }

    #[test]
    fn search_filters_tabs_by_label_and_keywords() {
        let mut st = Settings::default();
        assert_eq!(st.visible_tabs().len(), TABS.len());
        st.query = TextEdit::new("privacy");
        let visible = st.visible_tabs();
        assert!(visible.iter().any(|&i| TABS[i].id == "appearance"));
        st.query = TextEdit::new("zzzz");
        assert!(st.visible_tabs().is_empty());
    }
}
