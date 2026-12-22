//! R3 dock: v1 (`b482d8f`) right panel — tab strip over the
//! chosen pane, inline inside the content card at the default
//! 538px width (`dock/store.ts`: min 416, overlay only when the
//! chat would drop under 320). Panes ported here: Changes
//! (environment + file list, Commit source = commit history),
//! Explorer, file editor tab, PRs & issues, Artifacts, Notes.
//! Other v1 panels (Lineage, Activity, Tasks, Devices, Review,
//! side chat, browser/terminal documents) are not claimed.
//!
//! Seeded data mirrors the fakedaemon R3 dock seed
//! (scripts/refs/fakedaemon.py, docs/refs-dock-b482d8f.md):
//! one Alpha workspace behind the transcript fixture thread.
//! Daemon wiring for dock RPCs (git.status, threads.diff,
//! files.list, ...) is a later slice; tab switching, source
//! switching, tree expansion and editors are real local state.

use rune::{Color, El, Icon, ScrollSpec, Span, TextEdit, col, el, icon, rich, row, text_input};

use crate::{State, Tokens, font, glyph, hue, label};

/// Dock width at the 1280x820 parity size (v1 default 538,
/// geometry clamp in `dockGeometry`).
pub const WIDTH: f32 = 538.0;

macro_rules! glyphs {
    ($($name:ident = $body:literal;)*) => {$(
        static $name: Icon = glyph(stringify!($name), $body);
    )*};
}

glyphs! {
    DIFF = r#"<path d="M12 3v18M5 8l7-5 7 5M5 16l7 5 7-5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    FOLDER = r#"<path d="M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/>"#;
    FOLDER_OPEN = r#"<path d="M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2l-1.6 7.5A2 2 0 0 1 17.5 18.5h-12A2 2 0 0 1 3.6 16L3 7Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/>"#;
    NOTE = r#"<path d="M6 2.5h8L19 7.5V20a1.5 1.5 0 0 1-1.5 1.5h-11A1.5 1.5 0 0 1 5 20V4A1.5 1.5 0 0 1 6.5 2.5Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><path d="M13.5 2.5v5.5H19" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/>"#;
    FEATHER = r#"<path d="M12.67 19a2 2 0 0 0 1.42-.59l6.15-6.15a6 6 0 0 0-8.49-8.49L5.6 9.92A2 2 0 0 0 5 11.34V18a1 1 0 0 0 1 1Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><path d="M16 8 2 22M17.5 15H9" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    PR = r#"<circle cx="6" cy="5.5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.7"/><circle cx="6" cy="18.5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.7"/><circle cx="18" cy="18.5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="M6 8.1v7.8M18 15.9v-3.4a3.5 3.5 0 0 0-3.5-3.5H9" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    CUBE = r#"<path d="m12 2.8 8.5 4.7v9L12 21.2l-8.5-4.7v-9Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><path d="M3.5 7.5 12 12l8.5-4.5M12 12v9.2" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/>"#;
    PLUS = r#"<path d="M12 5v14M5 12h14" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#;
    X = r#"<path d="m6 6 12 12M18 6 6 18" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#;
    PANEL_R = r#"<rect x="3" y="4" width="18" height="16" rx="2" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><path d="M14.5 4v16" stroke="currentColor" stroke-width="1.7"/>"#;
    CHEV_R = r#"<path d="m9.5 5.5 6.5 6.5-6.5 6.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    CHEV_D = r#"<path d="m5.5 9.5 6.5 6.5 6.5-6.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    SEARCH = r#"<circle cx="11" cy="11" r="6.5" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="m20 20-4.3-4.3" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#;
    LAPTOP = r#"<rect x="5" y="5" width="14" height="10" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="M3 19h18l-1.5-3h-15Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/>"#;
    BRANCH = r#"<circle cx="6" cy="5.5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.7"/><circle cx="6" cy="18.5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.7"/><circle cx="18" cy="18.5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="M6 8.1v7.8M18 15.9v-3.4a3.5 3.5 0 0 0-3.5-3.5H9" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    COMMIT = r#"<circle cx="12" cy="12" r="3.2" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="M3 12h5.8M15.2 12H21" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#;
    ARROW_UP = r#"<path d="M12 19V5M5.5 11.5 12 5l6.5 6.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    SLIDERS = r#"<path d="M5 7h9M18 7h1M5 12h3M12 12h7M5 17h11M20 17h-1" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><circle cx="16" cy="7" r="2" fill="none" stroke="currentColor" stroke-width="1.7"/><circle cx="10" cy="12" r="2" fill="none" stroke="currentColor" stroke-width="1.7"/><circle cx="18" cy="17" r="2" fill="none" stroke="currentColor" stroke-width="1.7"/>"#;
    REFRESH = r#"<path d="M20 12a8 8 0 1 1-2.3-5.6M20 3.5V8h-4.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    DOTS = r#"<circle cx="5" cy="12" r="1.6" fill="currentColor"/><circle cx="12" cy="12" r="1.6" fill="currentColor"/><circle cx="19" cy="12" r="1.6" fill="currentColor"/>"#;
    PENCIL = r#"<path d="M16.5 4.5a2.1 2.1 0 0 1 3 3L8 19l-4 1 1-4Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/>"#;
    CLOCK = r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="M12 7v5l3.5 2" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#;
    CHECK_CIRCLE = r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="m8.5 12.5 2.5 2.5 4.5-5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    X_CIRCLE = r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="m9.5 9.5 5 5m0-5-5 5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#;
    FOLDER_FILL = r#"<path d="M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" fill="currentColor"/>"#;
    RUST = r#"<circle cx="12" cy="12" r="8" fill="currentColor" opacity="0.55"/><circle cx="12" cy="12" r="3.2" fill="none" stroke="currentColor" stroke-width="1.8"/>"#;
    MD = r#"<rect x="3" y="6" width="18" height="12" rx="2" fill="currentColor" opacity="0.75"/><path d="M7 15V9l2.5 3L12 9v6M15 9v6m0 0 2-2m-2 2-2-2" stroke="white" stroke-width="1.4" fill="none" stroke-linecap="round" stroke-linejoin="round"/>"#;
    WARN = r#"<path d="M12 4 21 20H3Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><path d="M12 10v4.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><circle cx="12" cy="17.2" r="0.9" fill="currentColor"/>"#;
}

/// One dock tab. `File` is the seeded webhook.rs document tab
/// (v1 `file:project:src/payments/webhook.rs`, preview tab).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Changes,
    Explorer,
    File,
    Links,
    Artifacts,
    Notes,
}

impl Tab {
    fn label(self) -> &'static str {
        match self {
            Self::Changes => "Changes",
            Self::Explorer => "Explorer",
            Self::File => "webhook.rs",
            Self::Links => "PRs & issues",
            Self::Artifacts => "Artifacts",
            Self::Notes => "Notes",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Changes => "changes",
            Self::Explorer => "explorer",
            Self::File => "file",
            Self::Links => "links",
            Self::Artifacts => "artifacts",
            Self::Notes => "notes",
        }
    }

    fn icon(self) -> &'static Icon {
        match self {
            Self::Changes => &DIFF,
            Self::Explorer | Self::File => &FOLDER,
            Self::Links => &PR,
            Self::Artifacts => &CUBE,
            Self::Notes => &FEATHER,
        }
    }
}

/// Panels the + menu offers (the ported subset of v1 PANELS,
/// in v1 order).
const PANELS: [Tab; 5] = [
    Tab::Changes,
    Tab::Links,
    Tab::Artifacts,
    Tab::Explorer,
    Tab::Notes,
];

/// Changes diff source (v1 `DiffSource` kinds in the strip).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Source {
    #[default]
    Thread,
    Turn,
    Uncommitted,
    Staged,
    Branch,
    Commit,
}

impl Source {
    fn label(self) -> &'static str {
        match self {
            Self::Thread => "Thread changes — everything since this thread started",
            Self::Turn => "Turn 2 — only what that turn changed",
            Self::Uncommitted => {
                "Uncommitted — working tree against HEAD, untracked files included"
            }
            Self::Staged => "Staged — the index against HEAD, unstaged and untracked excluded",
            Self::Branch => "Branch against main — merge-base to working tree",
            Self::Commit => "One commit against its parent",
        }
    }
}

pub struct Dock {
    pub open: bool,
    tabs: Vec<Tab>,
    active: Option<Tab>,
    add_open: bool,
    source: Source,
    commit: usize,
    expanded: Vec<&'static str>,
    tree_selected: &'static str,
    file_search: TextEdit,
    history_search: TextEdit,
    links_search: TextEdit,
    links_kind: usize,
    links_state: usize,
    artifact_path: TextEdit,
    note: TextEdit,
}

impl Default for Dock {
    fn default() -> Self {
        Self {
            open: false,
            tabs: Vec::new(),
            active: None,
            add_open: false,
            source: Source::Thread,
            commit: 0,
            expanded: Vec::new(),
            tree_selected: "",
            file_search: TextEdit::default(),
            history_search: TextEdit::default(),
            links_search: TextEdit::default(),
            links_kind: 0,
            links_state: 0,
            artifact_path: TextEdit::default(),
            note: TextEdit::default(),
        }
    }
}

impl Dock {
    /// Titlebar toggle (v1 `toggleDock`): opening with no tabs
    /// lands on the NoPanels empty state.
    pub fn toggle(&mut self) {
        self.open = !self.open;
        self.add_open = false;
    }

    fn choose(&mut self, tab: Tab) {
        if !self.tabs.contains(&tab) {
            self.tabs.push(tab);
        }
        self.active = Some(tab);
        self.open = true;
        self.add_open = false;
    }

    fn close(&mut self, tab: Tab) {
        let Some(index) = self.tabs.iter().position(|t| *t == tab) else {
            return;
        };
        self.tabs.remove(index);
        if self.active == Some(tab) {
            self.active = self
                .tabs
                .get(index.min(self.tabs.len().saturating_sub(1)))
                .copied();
        }
    }

    /// Seeded scene state matching the v1 reference captures:
    /// one tab (editor: Explorer + file preview), tree expanded
    /// for files/editor, Commit source for history.
    pub fn seeded(scene: &str) -> Self {
        let mut dock = Self {
            open: true,
            ..Self::default()
        };
        match scene {
            "changes" => dock.choose(Tab::Changes),
            "history" => {
                dock.choose(Tab::Changes);
                dock.source = Source::Commit;
            }
            "files" => {
                dock.choose(Tab::Explorer);
                dock.expanded = vec!["src", "src/payments"];
                dock.tree_selected = "src/payments";
            }
            "editor" => {
                dock.choose(Tab::Explorer);
                dock.expanded = vec!["src", "src/payments"];
                dock.tree_selected = "src/payments/webhook.rs";
                dock.choose(Tab::File);
            }
            "pulls" => dock.choose(Tab::Links),
            "previews" => dock.choose(Tab::Artifacts),
            "notes" => dock.choose(Tab::Notes),
            _ => {}
        }
        dock
    }
}

// --- seeded workspace (fakedaemon R3 dock seed) ---------------

struct Change {
    path: &'static str,
    additions: u32,
    deletions: u32,
    generated: bool,
}

const CHANGES: [Change; 4] = [
    Change {
        path: "src/payments/webhook.rs",
        additions: 42,
        deletions: 18,
        generated: false,
    },
    Change {
        path: "src/payments/retry.rs",
        additions: 87,
        deletions: 0,
        generated: false,
    },
    Change {
        path: "tests/webhook_retry.rs",
        additions: 64,
        deletions: 6,
        generated: false,
    },
    Change {
        path: "Cargo.lock",
        additions: 12,
        deletions: 12,
        generated: true,
    },
];

fn changes_for(source: Source) -> &'static [Change] {
    match source {
        Source::Commit => &CHANGES[..2],
        Source::Staged => &CHANGES[..1],
        _ => &CHANGES,
    }
}

struct Commit {
    hash: &'static str,
    subject: &'static str,
    date: &'static str,
    refs: &'static [&'static str],
    head: bool,
    parent: Option<&'static str>,
}

const COMMITS: [Commit; 6] = [
    Commit {
        hash: "a41f9c2e8b7d6c5a4f3e2d1c0b9a8f7e6d5c4b3a",
        subject: "Add retry backoff to the payment webhook handler",
        date: "Dec 9",
        refs: &["main", "origin/main"],
        head: true,
        parent: Some("9f31c2a"),
    },
    Commit {
        hash: "9f31c2a4b5c6d7e8f90a1b2c3d4e5f60718293a4",
        subject: "Make order apply a compare-and-swap",
        date: "Dec 8",
        refs: &[],
        head: false,
        parent: Some("77b0d19"),
    },
    Commit {
        hash: "77b0d19c2e3f4a5b6c7d8e9f0a1b2c3d4e5f6071",
        subject: "Add orders_cas_conflict_total counter",
        date: "Dec 8",
        refs: &[],
        head: false,
        parent: Some("51e8a04"),
    },
    Commit {
        hash: "51e8a04f3b2c1d0e9f8a7b6c5d4e3f2a1b0c9d8e",
        subject: "Nullable rollout column for payments",
        date: "Dec 7",
        refs: &[],
        head: false,
        parent: Some("3c6d92b"),
    },
    Commit {
        hash: "3c6d92b81a0f9e8d7c6b5a4938271605f4e3d2c1",
        subject: "Cover the flaky checkout test with a regression case",
        date: "Dec 7",
        refs: &[],
        head: false,
        parent: Some("18aa47d"),
    },
    Commit {
        hash: "18aa47d5c6b7a8091a2b3c4d5e6f708192a3b4c5",
        subject: "Initial Alpha Service scaffold",
        date: "Dec 5",
        refs: &[],
        head: false,
        parent: None,
    },
];

/// (path, name, depth, is_dir) in tree order; children paint
/// only while their parent is expanded.
const TREE: [(&str, &str, usize, bool); 15] = [
    ("docs", "docs", 0, true),
    ("docs/rollout.md", "rollout.md", 1, false),
    ("src", "src", 0, true),
    ("src/payments", "payments", 1, true),
    ("src/payments/mod.rs", "mod.rs", 2, false),
    ("src/payments/retry.rs", "retry.rs", 2, false),
    ("src/payments/webhook.rs", "webhook.rs", 2, false),
    ("src/lib.rs", "lib.rs", 1, false),
    ("src/main.rs", "main.rs", 1, false),
    ("src/orders.rs", "orders.rs", 1, false),
    ("tests", "tests", 0, true),
    ("tests/webhook_retry.rs", "webhook_retry.rs", 1, false),
    ("Cargo.lock", "Cargo.lock", 0, false),
    ("Cargo.toml", "Cargo.toml", 0, false),
    ("README.md", "README.md", 0, false),
];

const WEBHOOK_RS: &str = "\
//! Payment webhook handler: verify, deduplicate, apply.

use crate::payments::retry::{backoff, RetryPolicy};
use crate::store::Orders;

pub struct Webhook {
    orders: Orders,
    policy: RetryPolicy,
}

impl Webhook {
    pub fn new(orders: Orders) -> Self {
        Self { orders, policy: RetryPolicy::default() }
    }

    /// Applies one delivery. A lost compare-and-swap means the
    /// order is already terminal, so the caller answers 200.
    pub async fn handle(&self, event: Event) -> Result<Ack, Error> {
        let order = self.orders.get(event.order_id).await?;
        if order.state.is_terminal() {
            return Ok(Ack::AlreadyApplied);
        }
        match self.orders.apply(event.id, event.kind).await {
            Ok(()) => Ok(Ack::Applied),
            Err(Error::Conflict) => Ok(Ack::AlreadyApplied),
            Err(err) if err.is_transient() => {
                let delay = backoff(self.policy, event.attempt);
                Err(Error::RetryAfter(delay))
            }
            Err(err) => Err(err),
        }
    }
}
";

struct Pull {
    number: u32,
    title: &'static str,
    reason: &'static str,
    additions: u32,
    deletions: u32,
}

const PULLS: [Pull; 4] = [
    Pull {
        number: 128,
        title: "Add retry backoff to the payment webhook handler",
        reason: "Needs review",
        additions: 193,
        deletions: 24,
    },
    Pull {
        number: 127,
        title: "Nullable rollout column for payments",
        reason: "Ready",
        additions: 86,
        deletions: 12,
    },
    Pull {
        number: 126,
        title: "Spike: on-device summarization for order notes",
        reason: "Draft",
        additions: 412,
        deletions: 30,
    },
    Pull {
        number: 124,
        title: "Fix the flaky checkout test",
        reason: "2 failing",
        additions: 58,
        deletions: 41,
    },
];

struct Note {
    title: &'static str,
    preview: &'static str,
    when: &'static str,
    checklist: Option<(u32, u32)>,
}

const PINNED_NOTES: [Note; 1] = [Note {
    title: "Rollout order",
    preview: "Nullable column first, then the compare-and-swap, then the backfill.",
    when: "2w",
    checklist: None,
}];

const RECENT_NOTES: [Note; 3] = [
    Note {
        title: "Webhook retry budget",
        preview: "Five attempts over two minutes; a lost CAS is a 200, not a retry.",
        when: "2w",
        checklist: Some((2, 3)),
    },
    Note {
        title: "Backfill timings",
        preview: "11 minutes for 2.1M rows at 500 per batch with the 50 ms pause.",
        when: "2w",
        checklist: None,
    },
    Note {
        title: "Conflict counter watch",
        preview: "orders_cas_conflict_total should stay near zero after rollout.",
        when: "2w",
        checklist: None,
    },
];

// --- shared kit pieces (v1 kit geometry) ----------------------

fn accent(t: Tokens) -> Color {
    // kit tab accent: light rgba(1,105,204) dark rgba(51,134,214)
    if t.dark {
        hue(0x0033_86D6)
    } else {
        hue(0x0001_69CC)
    }
}

fn accent_fg(t: Tokens) -> Color {
    if t.dark {
        hue(0x008C_C1F4)
    } else {
        hue(0x0001_60BD)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tone {
    Accent,
    Neutral,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ButtonKind {
    Secondary,
    Ghost,
}

/// 28px icon button (kit md icon-only), glyph 16.
fn icon_btn(
    key: &str,
    glyph: &'static Icon,
    t: Tokens,
    color: Color,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    el().key(key.to_owned())
        .role("button")
        .size(28.0, 28.0)
        .radius(9.0)
        .center()
        .hover(t.wash(0.06))
        .press_fill(t.wash(0.09))
        .on_press(on_press)
        .child(icon(glyph, 16.0).color(color))
}

/// Kit sm button: h24, padX 8, 12px label, radius 8.
fn button(
    key: &str,
    text: &str,
    t: Tokens,
    kind: ButtonKind,
    on_press: impl Fn(&mut State) + 'static,
) -> El {
    let ghost = kind == ButtonKind::Ghost;
    row()
        .key(key.to_owned())
        .role("button")
        .label(text.to_owned())
        .h(24.0)
        .items_center()
        .px(8.0)
        .radius(8.0)
        .fill(if ghost {
            Color::TRANSPARENT
        } else {
            t.wash(0.05)
        })
        .hover(t.wash(0.08))
        .press_fill(t.wash(0.10))
        .on_press(on_press)
        .child(label(
            text,
            12.0,
            500.0,
            if ghost { t.dim(0.68) } else { t.text },
        ))
}

/// Segmented sm: h24 track radius 11 (thumb radius 9), 12px
/// labels, segmentPadX per caller; accent or neutral tone.
fn segmented(
    key: &str,
    options: &[&str],
    selected: usize,
    pad_x: f32,
    tone: Tone,
    t: Tokens,
    on_pick: impl Fn(&mut State, usize) + Copy + 'static,
) -> El {
    let neutral = tone == Tone::Neutral;
    let mut track = row()
        .key(key.to_owned())
        .h(24.0)
        .items_center()
        .padding(2.0)
        .radius(11.0)
        .fill(t.wash(0.05));
    for (i, option) in options.iter().enumerate() {
        let active = i == selected;
        let thumb = if neutral {
            if t.dark { t.wash(0.12) } else { Color::WHITE }
        } else {
            accent(t).alpha(0.12)
        };
        track = track.child(
            row()
                .key(format!("{key}-{i}"))
                .role("button")
                .label((*option).to_owned())
                .a11y_selected(active)
                .h(20.0)
                .items_center()
                .px(pad_x)
                .radius(9.0)
                .fill(if active { thumb } else { Color::TRANSPARENT })
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| on_pick(s, i))
                .child(label(
                    option,
                    12.0,
                    500.0,
                    if active {
                        if neutral { t.text } else { accent_fg(t) }
                    } else {
                        t.dim(0.62)
                    },
                )),
        );
    }
    track
}

/// Search field: h28 (md) / h24 (sm), field wash, 14 glyph.
fn search(
    key: &str,
    edit: &TextEdit,
    placeholder: &str,
    height: f32,
    t: Tokens,
    on_edit: impl Fn(&mut State) -> &mut TextEdit + 'static,
) -> El {
    let small = height < 28.0;
    row()
        .key(key.to_owned())
        .grow(1.0)
        .shrink()
        .h(height)
        .items_center()
        .gap(6.0)
        .pl(8.0)
        .pr(8.0)
        .radius(9.0)
        .fill(t.wash(0.04))
        .child(icon(&SEARCH, 14.0).color(t.dim(0.45)))
        .child(
            text_input(edit, font(if small { 12.0 } else { 13.0 }, 400.0))
                .key(format!("{key}-input"))
                .label(placeholder.to_owned())
                .color(t.text)
                .placeholder(placeholder.to_owned(), t.dim(0.45))
                .on_edit(on_edit)
                .grow(1.0)
                .shrink(),
        )
}

fn divider(t: Tokens) -> El {
    el().h(1.0).mx(6.0).fill(t.dim(0.08))
}

// --- tab strip -------------------------------------------------

fn tab_el(tab: Tab, dock: &Dock, t: Tokens) -> El {
    let active = dock.active == Some(tab);
    let mut content = row()
        .key(format!("dock-tab-{}", tab.key()))
        .role("button")
        .label(tab.label())
        .a11y_selected(active)
        .h(28.0)
        .items_center()
        .gap(6.0)
        .pl(8.0)
        .pr(4.0)
        .radius(8.0)
        .hover(t.wash(0.05))
        .on_press(move |s: &mut State| s.dock.choose(tab))
        .child(icon(tab.icon(), 14.0).color(if active { t.text } else { t.dim(0.62) }))
        .child(label(
            tab.label(),
            13.0,
            500.0,
            if active { t.text } else { t.dim(0.62) },
        ));
    if tab == Tab::Changes {
        let adds: u32 = CHANGES.iter().map(|c| c.additions).sum();
        let dels: u32 = CHANGES.iter().map(|c| c.deletions).sum();
        content = content
            .child(label(&format!("+{adds}"), 10.0, 400.0, t.green))
            .child(label(&format!("−{dels}"), 10.0, 400.0, t.red));
    }
    content = content.child(
        el().key(format!("dock-tab-close-{}", tab.key()))
            .role("button")
            .label(format!("Close {}", tab.label()))
            .size(16.0, 16.0)
            .radius(5.0)
            .center()
            .hover(t.wash(0.10))
            .on_press(move |s: &mut State| s.dock.close(tab))
            .child(if active {
                icon(&X, 11.0).color(t.dim(0.62))
            } else {
                el().size(11.0, 11.0)
            }),
    );
    // Underline sits on the strip's bottom edge, tab width − 16.
    col()
        .key(format!("dock-tab-wrap-{}", tab.key()))
        .h(46.0)
        .justify_center()
        .child(content)
        .child(
            el().key(format!("dock-tab-line-{}", tab.key()))
                .h(2.0)
                .mx(8.0)
                .fill(if active {
                    accent(t)
                } else {
                    Color::TRANSPARENT
                })
                .absolute(0.0, 44.0),
        )
}

fn tab_strip(dock: &Dock, t: Tokens) -> El {
    let mut strip = row()
        .key("dock-tabs")
        .w_full()
        .h(46.0)
        .items_center()
        .gap(4.0)
        .pl(6.0)
        .pr(6.0)
        .fill(t.content)
        .corners([0.0, 12.0, 0.0, 0.0])
        .border_sides([0.0, 0.0, 1.0, 0.0], t.dim(0.08));
    for tab in &dock.tabs {
        strip = strip.child(tab_el(*tab, dock, t));
    }
    strip = strip
        .child(icon_btn("dock-add", &PLUS, t, t.dim(0.68), |s| {
            s.dock.add_open = !s.dock.add_open;
        }))
        .child(el().grow(1.0))
        .child(icon_btn("dock-collapse", &PANEL_R, t, t.dim(0.68), |s| {
            s.dock.open = false;
            s.dock.add_open = false;
        }));
    strip
}

/// + menu: ported panels, v1 menu geometry (196 wide).
fn add_menu(dock: &Dock, t: Tokens) -> El {
    let mut menu = col()
        .key("dock-add-menu")
        .w(196.0)
        .padding(6.0)
        .gap(2.0)
        .radius(12.0)
        .fill(t.popover)
        .border(1.0, t.wash(0.10))
        .shadow(4.0, 24.0, Color::BLACK.alpha(0.14));
    for panel in PANELS {
        let open = dock.tabs.contains(&panel);
        menu = menu.child(
            row()
                .key(format!("dock-add-{}", panel.key()))
                .role("button")
                .label(panel.label())
                .h(28.0)
                .items_center()
                .gap(8.0)
                .pl(8.0)
                .pr(8.0)
                .radius(6.0)
                .hover(t.wash(0.05))
                .on_press(move |s: &mut State| s.dock.choose(panel))
                .child(icon(panel.icon(), 14.0).color(t.dim(0.68)))
                .child(label(panel.label(), 13.0, 400.0, t.text).grow(1.0))
                .child(if open {
                    label("Open", 12.0, 400.0, t.dim(0.45))
                } else {
                    el().size(0.0, 0.0)
                }),
        );
    }
    menu.absolute(40.0, 50.0)
}

/// NoPanels empty state (kit Empty + panel quick actions).
fn empty_pane(t: Tokens) -> El {
    let mut chips = row()
        .key("dock-empty-chips")
        .w_full()
        .center()
        .gap(6.0)
        .px(24.0);
    for panel in PANELS {
        chips = chips.child(
            row()
                .key(format!("dock-empty-{}", panel.key()))
                .role("button")
                .label(panel.label())
                .h(28.0)
                .items_center()
                .gap(6.0)
                .px(10.0)
                .radius(14.0)
                .fill(t.wash(0.045))
                .hover(t.wash(0.075))
                .on_press(move |s: &mut State| s.dock.choose(panel))
                .child(icon(panel.icon(), 14.0).color(t.dim(0.68)))
                .child(label(panel.label(), 13.0, 400.0, t.dim(0.9))),
        );
    }
    col()
        .key("dock-empty")
        .grow(1.0)
        .w_full()
        .items_center()
        .center()
        .gap(8.0)
        .px(24.0)
        .child(icon(&PANEL_R, 20.0).color(t.dim(0.5)))
        .child(label("No panels open", 13.0, 500.0, t.text))
        .child(
            label(
                "Panels show a thread's activity, changes, files and more.",
                12.0,
                400.0,
                t.dim(0.65),
            )
            .wrap()
            .center(),
        )
        .child(el().h(6.0))
        .child(chips)
}

// --- Changes (+ commit history) --------------------------------

fn env_row(key: &str, glyph: &'static Icon, text: &str, trailing: Option<&str>, t: Tokens) -> El {
    let mut row_ = row()
        .key(key.to_owned())
        .h(36.0)
        .items_center()
        .gap(8.0)
        .px(8.0)
        .radius(8.0)
        .hover(t.wash(0.08))
        .child(icon(glyph, 16.0).color(t.text))
        .child(
            label(text, 14.0, 400.0, t.text)
                .grow(1.0)
                .shrink()
                .truncate(),
        );
    if let Some(trailing) = trailing {
        row_ = row_.child(label(trailing, 14.0, 400.0, t.dim(0.62)));
    }
    row_
}

fn section_label(text: &str, size: f32, t: Tokens) -> El {
    label(text, size, 400.0, t.dim(0.38))
        .pl(8.0)
        .pt(2.0)
        .pb(2.0)
}

fn change_row(change: &Change, t: Tokens) -> El {
    let (name, folder) = match change.path.rsplit_once('/') {
        Some((folder, name)) => (name, folder),
        None => (change.path, ""),
    };
    let mut row_ = row()
        .key(format!("dock-change-{}", change.path))
        .role("button")
        .label(change.path)
        .h(30.0)
        .items_center()
        .gap(8.0)
        .mx(6.0)
        .px(8.0)
        .radius(6.0)
        .hover(t.wash(0.08))
        .on_press(|s: &mut State| s.dock.choose(Tab::File))
        .child(icon(&NOTE, 14.0).color(t.dim(0.62)))
        .child(label(name, 13.0, 400.0, t.text).shrink().truncate());
    if !folder.is_empty() {
        row_ = row_.child(label(folder, 12.0, 400.0, t.dim(0.45)).shrink().truncate());
    }
    if change.generated {
        row_ = row_.child(
            row()
                .h(16.0)
                .items_center()
                .px(6.0)
                .radius(8.0)
                .fill(t.wash(0.06))
                .child(label("generated", 10.0, 400.0, t.dim(0.62))),
        );
    }
    row_ = row_.child(el().grow(1.0));
    if change.additions > 0 {
        row_ = row_.child(label(
            &format!("+{}", change.additions),
            11.0,
            400.0,
            t.green,
        ));
    }
    if change.deletions > 0 {
        row_ = row_.child(label(&format!("−{}", change.deletions), 11.0, 400.0, t.red));
    }
    row_
}

fn history_pane(dock: &Dock, t: Tokens) -> El {
    let mut list = col()
        .key("history-list")
        .w_full()
        .h(220.0)
        .scroll(ScrollSpec::default());
    for (i, commit) in COMMITS.iter().enumerate() {
        let selected = i == dock.commit;
        let mut title = row().items_center().gap(5.0).child(
            label(
                commit.subject,
                13.0,
                if selected { 500.0 } else { 400.0 },
                t.text,
            )
            .shrink()
            .truncate(),
        );
        if commit.head {
            title = title.child(
                row()
                    .h(16.0)
                    .items_center()
                    .px(6.0)
                    .radius(8.0)
                    .fill(accent(t).alpha(0.12))
                    .child(label("HEAD", 10.0, 600.0, accent(t))),
            );
        }
        for reference in commit.refs {
            title = title.child(
                row()
                    .h(16.0)
                    .items_center()
                    .px(6.0)
                    .radius(8.0)
                    .fill(t.wash(0.06))
                    .child(label(reference, 10.0, 400.0, t.dim(0.62))),
            );
        }
        // Graph lane: line through, node at centre (HEAD filled).
        let node_color = if selected { accent(t) } else { t.dim(0.45) };
        let lane = col()
            .w(14.0)
            .h(44.0)
            .items_center()
            .child(el().w(1.4).h(17.0).fill(node_color.alpha(0.7)))
            .child(
                el().size(7.0, 7.0)
                    .radius(3.5)
                    .fill(if commit.head {
                        node_color
                    } else {
                        Color::TRANSPARENT
                    })
                    .border(1.6, node_color),
            )
            .child(el().w(1.4).h(20.0).fill(node_color.alpha(0.7)));
        list = list.child(
            row()
                .key(format!("history-commit-{}", &commit.hash[..7]))
                .role("button")
                .label(commit.subject)
                .a11y_selected(selected)
                .h(44.0)
                .items_center()
                .gap(6.0)
                .pl(4.0)
                .pr(8.0)
                .radius(6.0)
                .fill(if selected {
                    accent(t).alpha(0.10)
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.08))
                .on_press(move |s: &mut State| s.dock.commit = i)
                .child(lane)
                .child(
                    col().grow(1.0).shrink().gap(1.0).child(title).child(
                        label(
                            &format!("Grope · {} · {}", commit.date, &commit.hash[..7]),
                            11.0,
                            400.0,
                            t.dim(0.45),
                        )
                        .truncate(),
                    ),
                ),
        );
    }
    let selected = &COMMITS[dock.commit.min(COMMITS.len() - 1)];
    let detail = match selected.parent {
        Some(parent) => {
            let mut text = format!("Parent {parent}");
            for reference in selected.refs {
                text.push_str(" · ");
                text.push_str(reference);
            }
            text
        }
        None => "Root commit".to_owned(),
    };
    col()
        .key("commit-history")
        .px(8.0)
        .pt(4.0)
        .gap(4.0)
        .child(
            row()
                .items_center()
                .gap(6.0)
                .child(search(
                    "history-search",
                    &dock.history_search,
                    "Message, author, or hash",
                    24.0,
                    t,
                    |s: &mut State| &mut s.dock.history_search,
                ))
                .child(segmented(
                    "history-scope",
                    &["Current", "All"],
                    0,
                    7.0,
                    Tone::Accent,
                    t,
                    |_, _| {},
                )),
        )
        .child(list)
        .child(
            label(&detail, 11.0, 400.0, t.dim(0.45))
                .key("history-detail")
                .px(8.0)
                .truncate(),
        )
}

fn changes_pane(dock: &Dock, project: &str, t: Tokens) -> El {
    let sources = [
        Source::Thread,
        Source::Turn,
        Source::Uncommitted,
        Source::Staged,
        Source::Branch,
        Source::Commit,
    ];
    let selected = sources.iter().position(|s| *s == dock.source).unwrap_or(0);
    let files = changes_for(dock.source);
    let adds: u32 = files.iter().map(|c| c.additions).sum();
    let dels: u32 = files.iter().map(|c| c.deletions).sum();

    let env = col()
        .key("dock-environment")
        .w_full()
        .gap(2.0)
        .padding(6.0)
        .child(section_label("Environment", 14.0, t))
        .child(env_row("env-project", &LAPTOP, project, Some("Local"), t))
        .child(env_row("env-branch", &BRANCH, "main", Some("↑1"), t))
        .child(env_row("dock-commit", &COMMIT, "Commit", Some("3"), t))
        .child(env_row("dock-push", &ARROW_UP, "Push", Some("↑1"), t))
        .child(el().h(1.0).my(4.0).fill(t.dim(0.08)))
        .child(section_label("Repository", 13.0, t))
        .child(env_row(
            "env-repo",
            &BRANCH,
            "efrizalde/alpha-service",
            None,
            t,
        ))
        .child(el().h(1.0).my(4.0).fill(t.dim(0.08)))
        .child(section_label("Pull request", 13.0, t))
        .child(env_row(
            "dock-create-pr",
            &PR,
            "Create pull request",
            None,
            t,
        ));

    let mut pane = col()
        .key("dock-changes")
        .grow(1.0)
        .w_full()
        .min_h(0.0)
        .child(env)
        .child(divider(t))
        .child(
            col()
                .px(8.0)
                .pt(4.0)
                .gap(4.0)
                .child(
                    row()
                        .items_center()
                        .gap(6.0)
                        .child(segmented(
                            "diff-source",
                            &[
                                "Thread",
                                "Turn",
                                "Uncommitted",
                                "Staged",
                                "Branch",
                                "Commit",
                            ],
                            selected,
                            7.0,
                            Tone::Accent,
                            t,
                            move |s: &mut State, i: usize| {
                                s.dock.source = sources[i];
                            },
                        ))
                        .child(el().grow(1.0))
                        .child(icon_btn("diff-display", &SLIDERS, t, t.dim(0.68), |_| {})),
                )
                .child(label(dock.source.label(), 11.0, 400.0, t.dim(0.45)).truncate()),
        );
    if dock.source == Source::Commit {
        pane = pane.child(history_pane(dock, t));
    }
    let mut list = col().key("dock-diff-list").w_full();
    for change in files {
        list = list.child(change_row(change, t));
    }
    pane.child(
        row()
            .h(38.0)
            .items_center()
            .gap(6.0)
            .pl(14.0)
            .pr(6.0)
            .child(icon(&PENCIL, 14.0).color(t.text))
            .child(
                label(
                    &format!(
                        "{} {} changed",
                        files.len(),
                        if files.len() == 1 { "file" } else { "files" }
                    ),
                    14.0,
                    400.0,
                    t.text,
                )
                .grow(1.0),
            )
            .child(label(&format!("+{adds}"), 11.0, 400.0, t.green))
            .child(label(&format!("−{dels}"), 11.0, 400.0, t.red))
            .child(button(
                "dock-diff-open-all",
                "Open all",
                t,
                ButtonKind::Ghost,
                |s| {
                    s.dock.choose(Tab::File);
                },
            )),
    )
    .child(list.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0))
}

// --- Explorer + editor ------------------------------------------

fn tree_visible(dock: &Dock, path: &str, depth: usize) -> bool {
    // A row paints when every ancestor directory is expanded.
    let mut rest = path;
    for _ in 0..depth {
        let Some((parent, _)) = rest.rsplit_once('/') else {
            return false;
        };
        if !dock.expanded.contains(&parent) {
            return false;
        }
        rest = parent;
    }
    true
}

fn explorer_pane(dock: &Dock, t: Tokens) -> El {
    let query = dock.file_search.text.to_lowercase();
    let mut tree = col().key("dock-file-tree").w_full();
    for (path, name, depth, is_dir) in TREE {
        if !query.is_empty() && !path.to_lowercase().contains(&query) {
            continue;
        }
        if query.is_empty() && !tree_visible(dock, path, depth) {
            continue;
        }
        let open = dock.expanded.contains(&path);
        let selected = path == dock.tree_selected;
        let (glyph, glyph_color) = if is_dir {
            (&FOLDER_FILL, hue(0x00E3_B95C))
        } else if name.ends_with(".md") {
            (&MD, hue(0x005B_8DEF))
        } else {
            (&RUST, hue(0x00C9_6A45))
        };
        tree = tree.child(
            row()
                .key(format!("dock-file-{path}"))
                .role("button")
                .label(name)
                .a11y_selected(selected)
                .h(32.0)
                .items_center()
                .gap(6.0)
                .mx(6.0)
                .pl(match depth {
                    0 => 6.0,
                    1 => 20.0,
                    _ => 34.0,
                })
                .pr(8.0)
                .radius(6.0)
                .fill(if selected {
                    t.wash(0.06)
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.08))
                .on_press(move |s: &mut State| {
                    s.dock.tree_selected = path;
                    if is_dir {
                        if let Some(i) = s.dock.expanded.iter().position(|p| *p == path) {
                            s.dock.expanded.remove(i);
                        } else {
                            s.dock.expanded.push(path);
                        }
                    } else if path == "src/payments/webhook.rs" {
                        s.dock.choose(Tab::File);
                    }
                })
                .child(el().size(16.0, 16.0).center().child(if is_dir {
                    icon(&CHEV_R, 14.0).color(hue(0x005B_8DEF).alpha(0.85))
                } else {
                    el().size(14.0, 14.0)
                }))
                .child(
                    el().size(16.0, 16.0)
                        .center()
                        .child(icon(glyph, 16.0).color(glyph_color)),
                )
                .child(
                    label(
                        if query.is_empty() { name } else { path },
                        12.0,
                        400.0,
                        if selected { t.text } else { t.dim(0.85) },
                    )
                    .grow(1.0)
                    .shrink()
                    .truncate(),
                ),
        );
    }
    col()
        .key("dock-explorer")
        .grow(1.0)
        .w_full()
        .min_h(0.0)
        .child(row().h(44.0).items_center().padding(8.0).child(search(
            "dock-file-search",
            &dock.file_search,
            "Search files…",
            28.0,
            t,
            |s: &mut State| &mut s.dock.file_search,
        )))
        .child(tree.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0))
}

/// Tiny Rust tint for the editor (keyword/string/type/fn),
/// same hues as the transcript code block.
fn highlight(line: &str) -> Vec<Span> {
    const KEYWORDS: &[&str] = &[
        "use", "pub", "struct", "impl", "fn", "let", "mut", "match", "if", "else", "return",
        "async", "await", "crate", "self", "Self",
    ];
    let mut spans = Vec::new();
    if line.trim_start().starts_with("//") {
        let start = line.len() - line.trim_start().len();
        spans.push(Span::new(start, line.len()).color(hue(0x006A_737D)));
        return spans;
    }
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let mut i = 0;
    while i < chars.len() {
        let (pos, ch) = chars[i];
        if ch.is_ascii_alphabetic() || ch == '_' {
            let mut j = i;
            while j < chars.len() && (chars[j].1.is_ascii_alphanumeric() || chars[j].1 == '_') {
                j += 1;
            }
            let end = if j < chars.len() {
                chars[j].0
            } else {
                line.len()
            };
            let word = &line[pos..end];
            let next = line[end..].trim_start();
            if KEYWORDS.contains(&word) {
                spans.push(Span::new(pos, end).color(hue(0x00D7_3A49)));
            } else if next.starts_with('(') {
                spans.push(Span::new(pos, end).color(hue(0x006F_42C1)));
            } else if word.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                spans.push(Span::new(pos, end).color(hue(0x0000_5CC5)));
            }
            i = j;
        } else if ch.is_ascii_digit() {
            let mut j = i;
            while j < chars.len() && chars[j].1.is_ascii_alphanumeric() {
                j += 1;
            }
            let end = if j < chars.len() {
                chars[j].0
            } else {
                line.len()
            };
            spans.push(Span::new(pos, end).color(hue(0x0000_5CC5)));
            i = j;
        } else {
            i += 1;
        }
    }
    spans
}

fn editor_pane(t: Tokens) -> El {
    let mut code = col().key("dock-file-content").w_full().pt(8.0);
    for (i, line) in WEBHOOK_RS.lines().enumerate() {
        code = code.child(
            row()
                .h(20.0)
                .items_center()
                .child(
                    label(&format!("{}", i + 1), 11.0, 400.0, t.dim(0.35))
                        .w(44.0)
                        .pr(12.0),
                )
                .child(
                    rich(line.to_owned(), highlight(line))
                        .font(font(12.5, 400.0).mono().lh(20.0))
                        .color(t.text)
                        .truncate(),
                ),
        );
    }
    col()
        .key("dock-editor")
        .grow(1.0)
        .w_full()
        .min_h(0.0)
        .child(
            row()
                .h(36.0)
                .items_center()
                .gap(6.0)
                .pl(10.0)
                .pr(4.0)
                .border_sides([0.0, 0.0, 0.6, 0.0], t.dim(0.08))
                .child(
                    label("src › payments › webhook.rs", 11.0, 400.0, t.dim(0.62))
                        .grow(1.0)
                        .shrink()
                        .truncate(),
                )
                .child(icon_btn("dock-file-actions", &DOTS, t, t.dim(0.68), |_| {})),
        )
        .child(code.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0))
}

// --- PRs & issues ------------------------------------------------

fn reason_style(reason: &str, t: Tokens) -> (&'static Icon, Color) {
    match reason {
        "Ready" | "Approved" => (&CHECK_CIRCLE, t.green),
        "2 failing" => (&X_CIRCLE, t.red),
        "Draft" => (&PENCIL, t.dim(0.45)),
        "Needs review" => (&CLOCK, t.dim(0.45)),
        _ => (&WARN, hue(0x00D9_7A2B)),
    }
}

fn links_pane(dock: &Dock, project: &str, t: Tokens) -> El {
    let query = dock.links_search.text.to_lowercase();
    let mut list = col().key("dock-links-list").w_full();
    if dock.links_kind == 1 {
        list = list.child(col().px(20.0).pt(20.0).gap(8.0).child(label(
            "No open issues",
            14.0,
            500.0,
            t.text,
        )));
    }
    for pull in PULLS {
        if dock.links_kind != 0
            || (!query.is_empty() && !pull.title.to_lowercase().contains(&query))
        {
            continue;
        }
        let (glyph, color) = reason_style(pull.reason, t);
        list = list.child(
            row()
                .key(format!("pr-row-{}", pull.number))
                .role("button")
                .label(pull.title)
                .mx(8.0)
                .px(10.0)
                .pt(8.0)
                .pb(9.0)
                .gap(8.0)
                .radius(9.0)
                .hover(t.wash(0.05))
                .child(
                    col()
                        .grow(1.0)
                        .shrink()
                        .gap(5.0)
                        .child(label(pull.title, 13.0, 500.0, t.text).truncate())
                        .child(
                            row()
                                .items_center()
                                .gap(6.0)
                                .child(
                                    row()
                                        .h(18.0)
                                        .items_center()
                                        .gap(5.0)
                                        .pl(5.0)
                                        .pr(6.0)
                                        .radius(5.0)
                                        .fill(t.wash(0.06))
                                        .child(
                                            el().size(6.0, 6.0).radius(3.0).fill(hue(0x005B_8DEF)),
                                        )
                                        .child(label(project, 11.5, 500.0, t.dim(0.62))),
                                )
                                .child(
                                    row()
                                        .items_center()
                                        .gap(4.0)
                                        .child(icon(glyph, 12.0).color(color))
                                        .child(label(pull.reason, 11.5, 400.0, color)),
                                ),
                        ),
                )
                .child(
                    col()
                        .items_end()
                        .gap(5.0)
                        .child(label(
                            &format!("#{}", pull.number),
                            12.0,
                            400.0,
                            t.dim(0.45),
                        ))
                        .child(
                            row()
                                .gap(6.0)
                                .child(label(&format!("+{}", pull.additions), 11.5, 400.0, t.green))
                                .child(label(&format!("−{}", pull.deletions), 11.5, 400.0, t.red)),
                        ),
                ),
        );
    }
    col()
        .key("dock-links")
        .grow(1.0)
        .w_full()
        .min_h(0.0)
        .child(
            col()
                .padding(12.0)
                .gap(8.0)
                .child(
                    row()
                        .items_center()
                        .gap(8.0)
                        .child(segmented(
                            "dock-links-kind",
                            &["Pull requests", "Issues"],
                            dock.links_kind,
                            9.0,
                            Tone::Neutral,
                            t,
                            |s: &mut State, i: usize| s.dock.links_kind = i,
                        ))
                        .child(
                            label(project, 12.0, 400.0, t.dim(0.62))
                                .grow(1.0)
                                .shrink()
                                .truncate(),
                        )
                        .child(icon_btn(
                            "dock-links-refresh",
                            &REFRESH,
                            t,
                            t.dim(0.68),
                            |_| {},
                        )),
                )
                .child(
                    row()
                        .items_center()
                        .gap(8.0)
                        .child(segmented(
                            "dock-links-state",
                            &["Open", "Closed", "All"],
                            dock.links_state,
                            9.0,
                            Tone::Neutral,
                            t,
                            |s: &mut State, i: usize| s.dock.links_state = i,
                        ))
                        .child(button(
                            "dock-links-sort",
                            "Sort",
                            t,
                            ButtonKind::Secondary,
                            |_| {},
                        ))
                        .child(search(
                            "dock-links-search",
                            &dock.links_search,
                            if dock.links_kind == 0 {
                                "Search pull requests"
                            } else {
                                "Search issues"
                            },
                            24.0,
                            t,
                            |s: &mut State| &mut s.dock.links_search,
                        )),
                ),
        )
        .child(list.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0))
}

// --- Artifacts ---------------------------------------------------

struct Artifact {
    key: &'static str,
    title: &'static str,
    status: &'static str,
    published: bool,
}

fn artifact_card(artifact: &Artifact, t: Tokens) -> El {
    let (key, title, status, published) = (
        artifact.key,
        artifact.title,
        artifact.status,
        artifact.published,
    );
    let mut actions = row().gap(8.0).mt(12.0).child(button(
        &format!("{key}-preview"),
        "Preview",
        t,
        ButtonKind::Secondary,
        |_| {},
    ));
    if published {
        actions = actions
            .child(button(
                &format!("{key}-open"),
                "Open in Claude",
                t,
                ButtonKind::Secondary,
                |_| {},
            ))
            .child(button(
                &format!("{key}-share"),
                "Share and versions",
                t,
                ButtonKind::Ghost,
                |_| {},
            ))
            .child(button(
                &format!("{key}-update"),
                "Ask to update publication",
                t,
                ButtonKind::Ghost,
                |_| {},
            ));
    } else {
        actions = actions.child(button(
            &format!("{key}-publish"),
            "Check publishing options",
            t,
            ButtonKind::Ghost,
            |_| {},
        ));
    }
    col()
        .key(key.to_owned())
        .mx(12.0)
        .mb(12.0)
        .padding(12.0)
        .radius(14.0)
        .fill(t.wash(0.05))
        .border(1.0, t.wash(0.10))
        .child(label(title, 14.0, 500.0, t.text).truncate())
        .child(label(status, 12.0, 400.0, t.dim(0.62)).mt(4.0))
        .child(actions)
}

fn artifacts_pane(dock: &Dock, t: Tokens) -> El {
    col()
        .key("dock-artifacts")
        .grow(1.0)
        .w_full()
        .min_h(0.0)
        .child(
            row()
                .items_center()
                .gap(8.0)
                .px(12.0)
                .pt(12.0)
                .mb(12.0)
                .child(label("Artifacts", 14.0, 500.0, t.text).grow(1.0))
                .child(button(
                    "artifacts-refresh",
                    "Refresh",
                    t,
                    ButtonKind::Ghost,
                    |_| {},
                )),
        )
        .child(
            col()
                .px(12.0)
                .pb(16.0)
                .gap(8.0)
                .child(
                    row()
                        .h(28.0)
                        .items_center()
                        .px(8.0)
                        .radius(9.0)
                        .fill(t.wash(0.04))
                        .child(
                            text_input(&dock.artifact_path, font(13.0, 400.0))
                                .key("artifact-path")
                                .label("Artifact file path")
                                .color(t.text)
                                .placeholder("artifacts/dashboard.html", t.dim(0.45))
                                .on_edit(|s: &mut State| &mut s.dock.artifact_path)
                                .grow(1.0)
                                .shrink(),
                        ),
                )
                .child(
                    row()
                        .gap(8.0)
                        .child(button(
                            "artifact-preview",
                            "Preview file",
                            t,
                            ButtonKind::Secondary,
                            |_| {},
                        ))
                        .child(button(
                            "artifact-publish",
                            "Check publishing options",
                            t,
                            ButtonKind::Secondary,
                            |_| {},
                        )),
                ),
        )
        .child(
            col()
                .key("artifacts-list")
                .w_full()
                .scroll(ScrollSpec::default())
                .grow(1.0)
                .min_h(0.0)
                .child(artifact_card(
                    &Artifact {
                        key: "artifact-41",
                        title: "Webhook retry dashboard",
                        status: "Published on Claude",
                        published: true,
                    },
                    t,
                ))
                .child(artifact_card(
                    &Artifact {
                        key: "artifact-38",
                        title: "Rollout checklist",
                        status: "Check Claude’s publication result",
                        published: false,
                    },
                    t,
                )),
        )
}

// --- Notes ---------------------------------------------------------

fn note_row(note: &Note, t: Tokens) -> El {
    let mut title = row().items_center().gap(8.0).child(
        label(note.title, 14.0, 400.0, t.text)
            .grow(1.0)
            .shrink()
            .truncate(),
    );
    if note.checklist.is_some() {
        title = title.child(
            row()
                .items_center()
                .gap(4.0)
                .child(el().size(12.0, 12.0).radius(6.0).border(1.5, t.dim(0.45))),
        );
    }
    title = title.child(label(note.when, 13.0, 400.0, t.dim(0.55)));
    col()
        .key(format!("dock-note-{}", note.title))
        .role("button")
        .label(note.title)
        .h(54.0)
        .justify_center()
        .gap(2.0)
        .mx(6.0)
        .px(8.0)
        .radius(6.0)
        .hover(t.wash(0.05))
        .child(title)
        .child(label(note.preview, 13.0, 400.0, t.dim(0.6)).truncate())
}

fn notes_section(text: &str, top_pad: f32, t: Tokens) -> El {
    row()
        .h(28.0 + top_pad)
        .items_center()
        .pl(14.0)
        .pr(6.0)
        .pt(top_pad)
        .child(label(text, 13.0, 400.0, t.dim(0.58)))
}

fn notes_pane(dock: &Dock, project: &str, t: Tokens) -> El {
    let mut list = col().key("dock-notes-list").w_full();
    list = list.child(notes_section("Pinned", 0.0, t));
    for note in &PINNED_NOTES {
        list = list.child(note_row(note, t));
    }
    list = list.child(notes_section("Recent", 8.0, t));
    for note in &RECENT_NOTES {
        list = list.child(note_row(note, t));
    }
    list = list.child(row().h(40.0).items_center().justify_center().child(button(
        "dock-all-notes",
        "Show all in Notes",
        t,
        ButtonKind::Ghost,
        |_| {},
    )));
    col()
        .key("dock-notes")
        .grow(1.0)
        .w_full()
        .min_h(0.0)
        .child(
            row()
                .h(36.0)
                .items_center()
                .gap(8.0)
                .pl(14.0)
                .pr(6.0)
                .child(
                    el().size(14.0, 14.0)
                        .center()
                        .child(el().size(7.0, 7.0).radius(3.5).fill(hue(0x005B_8DEF))),
                )
                .child(
                    label(project, 14.0, 500.0, t.dim(0.85))
                        .grow(1.0)
                        .shrink()
                        .truncate(),
                )
                .child(icon_btn("dock-new-note", &PLUS, t, t.dim(0.68), |_| {})),
        )
        .child(notes_section("This thread", 0.0, t))
        .child(
            col().px(8.0).pb(16.0).child(
                col()
                    .h(96.0)
                    .padding(10.0)
                    .radius(10.0)
                    .fill(t.wash(0.05))
                    .child(
                        text_input(&dock.note, font(14.0, 400.0).lh(20.0))
                            .key("thread-note-new")
                            .label("Thread note")
                            .color(t.text)
                            .placeholder(
                                "Ideas, reminders, to-dos. Type / for formatting",
                                t.dim(0.45),
                            )
                            .on_edit(|s: &mut State| &mut s.dock.note)
                            .grow(1.0),
                    ),
            ),
        )
        .child(list.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0))
}

// --- dock shell ----------------------------------------------------

/// The dock column: tab strip + active pane, 538 wide, content
/// fill, left hairline, right card radius (v1 DockShell).
pub fn view(dock: &Dock, project: &str, t: Tokens) -> El {
    let pane = match dock.active {
        None => empty_pane(t),
        Some(Tab::Changes) => changes_pane(dock, project, t),
        Some(Tab::Explorer) => explorer_pane(dock, t),
        Some(Tab::File) => editor_pane(t),
        Some(Tab::Links) => links_pane(dock, project, t),
        Some(Tab::Artifacts) => artifacts_pane(dock, t),
        Some(Tab::Notes) => notes_pane(dock, project, t),
    };
    let mut shell = col()
        .key("right-dock")
        .w(WIDTH)
        .h_full()
        .min_h(0.0)
        .fill(t.content)
        .corners([0.0, 12.0, 12.0, 0.0])
        .border_sides([0.0, 0.0, 0.0, 0.6], t.dim(0.08))
        .clip_rounded(12.0)
        .child(tab_strip(dock, t))
        .child(pane);
    if dock.add_open {
        shell = shell.child(add_menu(dock, t));
    }
    shell
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_choose_close_and_empty_state() {
        let mut dock = Dock::default();
        assert!(!dock.open);
        dock.toggle();
        assert!(dock.open);
        assert_eq!(dock.active, None, "opens on NoPanels");
        dock.choose(Tab::Changes);
        dock.choose(Tab::Explorer);
        dock.choose(Tab::Changes);
        assert_eq!(dock.tabs.len(), 2, "choose dedupes");
        assert_eq!(dock.active, Some(Tab::Changes));
        dock.close(Tab::Changes);
        assert_eq!(dock.active, Some(Tab::Explorer));
        dock.close(Tab::Explorer);
        assert_eq!(dock.active, None);
    }

    #[test]
    fn seeded_scenes_match_reference_tabs() {
        let editor = Dock::seeded("editor");
        assert_eq!(editor.tabs, vec![Tab::Explorer, Tab::File]);
        assert_eq!(editor.active, Some(Tab::File));
        let history = Dock::seeded("history");
        assert_eq!(history.active, Some(Tab::Changes));
        assert_eq!(history.source, Source::Commit);
        assert_eq!(changes_for(Source::Commit).len(), 2);
        assert_eq!(changes_for(Source::Thread).len(), 4);
    }

    #[test]
    fn tree_rows_need_expanded_ancestors() {
        let mut dock = Dock::seeded("files");
        assert!(tree_visible(&dock, "src/payments/webhook.rs", 2));
        dock.expanded.retain(|p| *p != "src");
        assert!(!tree_visible(&dock, "src/payments/webhook.rs", 2));
        assert!(tree_visible(&dock, "Cargo.toml", 0));
    }
}
