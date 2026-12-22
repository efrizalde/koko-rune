//! Koko on Rune — R1 shell + sidebar, daemon client on
//! `rune::task::serve` (src/daemon.rs).
//! v1 (`b482d8f`) geometry/tokens per docs/r1-sidebar-audit.md:
//! 46 titlebar, 52 rail, 256 sidebar, 8 frame inset, card radius 12.
//! Live runs fold kokod lists/events into state; the audit §7.2
//! seed is the pre-connect placeholder and the seeded scene data.
//! `-- --snap out.png --scene sidebar-selected{,-dark}` renders it
//! headless at 1280x820 for parity capture (no daemon started);
//! `sidebar-connecting` / `sidebar-unavailable` paint the
//! connection states. The reference PNGs predate `b482d8f`, so
//! scores against them are informational.

#![forbid(unsafe_code)]
#![cfg_attr(windows, windows_subsystem = "windows")]

mod daemon;

use rune::{AppSpec, Color, Cx, El, Icon, ScrollSpec, TextStyle, Tx, col, el, icon, row, text};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Mode {
    #[default]
    Light,
    Dark,
}

/// v1 Solid-material tokens (audit §4), resolved values.
#[derive(Debug, Clone, Copy)]
struct Tokens {
    frame: Color,
    sidebar: Color,
    content: Color,
    panel: Color,
    text: Color,
    /// Ink base for alpha washes: light rgb(13,13,13), dark rgb(252,252,252).
    ink: Color,
    card_edge: Color,
    red: Color,
    green: Color,
}

impl Tokens {
    fn of(mode: Mode) -> Self {
        match mode {
            Mode::Light => Self {
                frame: Color::srgb(0x00DE_DDD7),
                sidebar: Color::srgb(0x00E7_E6E1),
                content: Color::srgb(0x00F1_F0EA),
                panel: Color::srgb(0x00F7_F6F1),
                text: Color::srgb(0x0015_1515),
                ink: Color::srgb(0x000D_0D0D),
                card_edge: Color::BLACK.alpha(26.0 / 255.0),
                red: Color::srgb(0x00BA_2623),
                green: Color::srgb(0x0000_A240),
            },
            Mode::Dark => Self {
                frame: Color::srgb(0x002A_2A2A),
                sidebar: Color::srgb(0x001E_1E1E),
                content: Color::srgb(0x0015_1515),
                panel: Color::srgb(0x0022_2222),
                text: Color::srgb(0x00F1_F0EA),
                ink: Color::srgb(0x00FC_FCFC),
                card_edge: Color::WHITE.alpha(20.0 / 255.0),
                red: Color::srgb(0x00FA_423E),
                green: Color::srgb(0x0040_C977),
            },
        }
    }

    /// Alpha wash over the surface (hover/selected/fills).
    fn wash(self, a: f32) -> Color {
        self.ink.alpha(a)
    }

    /// Text/icon ink at a given strength.
    fn dim(self, a: f32) -> Color {
        self.ink.alpha(a)
    }
}

// Claude provider mark #D97757, in linear sRGB.
const CLAUDE: Color = Color {
    r: 0.693,
    g: 0.183,
    b: 0.098,
    a: 1.0,
};

fn font(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight)
}

const fn glyph(name: &'static str, body: &'static str) -> Icon {
    Icon {
        name,
        view: 24.0,
        body,
    }
}

macro_rules! glyphs {
    ($($name:ident = $body:literal;)*) => {$(
        static $name: Icon = glyph(stringify!($name), $body);
    )*};
}

// Stroke glyphs (24 viewBox), drawn at 12-18px like v1's icon set.
glyphs! {
    HOME = r#"<path d="M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6h-6v6H4a1 1 0 0 1-1-1Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/>"#;
    TASKS = r#"<rect x="5" y="4" width="14" height="17" rx="2" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="m9 12 2 2 4-4" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#;
    SLIDERS = r#"<path d="M4 7h9M17 7h3M4 17h3M11 17h9" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/><circle cx="15" cy="7" r="2.2" fill="none" stroke="currentColor" stroke-width="1.8"/><circle cx="9" cy="17" r="2.2" fill="none" stroke="currentColor" stroke-width="1.8"/>"#;
    CLOCK = r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M12 7.5V12l3 2" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#;
    BRANCH = r#"<circle cx="6" cy="6" r="2.5" fill="none" stroke="currentColor" stroke-width="1.8"/><circle cx="6" cy="18" r="2.5" fill="none" stroke="currentColor" stroke-width="1.8"/><circle cx="18" cy="8" r="2.5" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M6 8.5v7M18 10.5c0 4-5 3.5-8 5" fill="none" stroke="currentColor" stroke-width="1.8"/>"#;
    CHART = r#"<path d="M4 20V10M10 20V4M16 20v-8M22 20H2" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#;
    PLUS = r#"<path d="M12 5v14M5 12h14" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#;
    GEAR = r#"<circle cx="12" cy="12" r="3.2" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M12 2.8v3M12 18.2v3M2.8 12h3M18.2 12h3M5.5 5.5l2.1 2.1M16.4 16.4l2.1 2.1M18.5 5.5l-2.1 2.1M7.6 16.4l-2.1 2.1" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#;
    PANEL = r#"<rect x="3" y="4" width="18" height="16" rx="2" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M9.5 4v16" stroke="currentColor" stroke-width="1.8"/>"#;
    CHEV_L = r#"<path d="m14.5 5.5-6.5 6.5 6.5 6.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#;
    CHEV_R = r#"<path d="m9.5 5.5 6.5 6.5-6.5 6.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#;
    CHEV_D = r#"<path d="m5.5 9.5 6.5 6.5 6.5-6.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#;
    SEARCH = r#"<circle cx="11" cy="11" r="6.5" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="m20 20-4.3-4.3" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#;
    BELL = r#"<path d="M6 16v-5a6 6 0 0 1 12 0v5l1.5 3h-15Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/><path d="M10 21a2.2 2.2 0 0 0 4 0" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#;
    LAPTOP = r#"<rect x="5" y="5" width="14" height="10" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M3 19h18l-1.5-3h-15Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/>"#;
    EDIT = r#"<path d="M12 20h9" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/><path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/>"#;
    HISTORY = r#"<path d="M3.5 12a8.5 8.5 0 1 1 2.5 6" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/><path d="M3.5 21v-5h5M12 8v4.5l3 2" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#;
    CHECKS = r#"<path d="m3 12.5 4 4L15 8M11 16.5l1.5 1.5L20.5 9.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#;
    FILTER = r#"<path d="M3 5h18l-7 8v5.5l-4 2V13Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/>"#;
    FOLDER = r#"<path d="M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/>"#;
    ARCHIVE = r#"<rect x="3" y="4" width="18" height="5" rx="1" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M5 9v10a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V9M10 13h4" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#;
    PIN = r#"<path d="M9 4h6l-1 7 3.5 3.5H6.5L10 11Z" fill="currentColor"/><path d="M12 14.5V21" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#;
    OCTAGON = r#"<path d="M8 3h8l5 5v8l-5 5H8l-5-5V8Z" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"/><path d="M12 8v5M12 16.5v.5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#;
    MARK = r#"<path d="M12 2.5v19M2.5 12h19M5.3 5.3l13.4 13.4M18.7 5.3 5.3 18.7" stroke="currentColor" stroke-width="2.6" stroke-linecap="round"/>"#;
    DOTS = r#"<circle cx="5" cy="12" r="1.6" fill="currentColor"/><circle cx="12" cy="12" r="1.6" fill="currentColor"/><circle cx="19" cy="12" r="1.6" fill="currentColor"/>"#;
    SWAP = r#"<path d="M4 7h13M13.5 3.5 17 7l-3.5 3.5M20 17H7M10.5 13.5 7 17l3.5 3.5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#;
    HAND = r#"<path d="M8 12V5.5a1.5 1.5 0 0 1 3 0V11m0-6.5v-1a1.5 1.5 0 0 1 3 0V11m0-7a1.5 1.5 0 0 1 3 0v7m0-5a1.5 1.5 0 0 1 3 0v6a7 7 0 0 1-7 7h-1c-2.8 0-4.5-1.2-6-4L4 12.5c-.5-1.2.8-2.3 1.9-1.6L8 12" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#;
    SPINNER = r#"<path d="M12 3a9 9 0 1 0 9 9" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/>"#;
    ARROW_UP = r#"<path d="M12 19V5M5.5 11.5 12 5l6.5 6.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Idle,
    Pinned,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Thread {
    title: String,
    status: Status,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Project {
    name: String,
    threads: Vec<Thread>,
    archived: bool,
}

#[derive(Debug, Clone, Copy)]
struct SeedThread {
    title: &'static str,
    status: Status,
}

#[derive(Debug, Clone, Copy)]
struct SeedProject {
    name: &'static str,
    threads: &'static [SeedThread],
    archived: bool,
}

const fn thread(title: &'static str, status: Status) -> SeedThread {
    SeedThread { title, status }
}

impl From<&SeedThread> for Thread {
    fn from(seed: &SeedThread) -> Self {
        Self {
            title: seed.title.to_owned(),
            status: seed.status,
        }
    }
}

/// Audit §7.2 seed: 3 projects, 8 project threads + 2 recents.
const SEED_PROJECTS: &[SeedProject] = &[
    SeedProject {
        name: "Alpha Service",
        archived: true,
        threads: &[
            thread("Investigate p99 latency", Status::Pinned),
            thread(
                "Add retry backoff to the payment webhook handler and cover it with tests",
                Status::Idle,
            ),
            thread("Fix the flaky checkout test", Status::Idle),
        ],
    },
    SeedProject {
        name: "Beta Mobile",
        archived: false,
        threads: &[
            thread("Turn that will fail without a provider", Status::Failed),
            thread("Offline queue for uploads", Status::Idle),
            thread("Crash on rotation in the photo picker", Status::Idle),
        ],
    },
    SeedProject {
        name: "Gamma Experiments With A Long Project Name",
        archived: false,
        threads: &[
            thread("Spike: on-device summarization", Status::Idle),
            thread("Prototype the new onboarding flow", Status::Idle),
        ],
    },
];

const SEED_RECENTS: &[SeedThread] = &[
    thread("Brainstorm names for the release", Status::Idle),
    thread("Quick question about lifetimes", Status::Idle),
];

/// Flat thread index of the seeded selection.
const SELECTED: usize = 2;

#[derive(Debug)]
struct State {
    mode: Mode,
    selected: usize,
    projects: Vec<Project>,
    recents: Vec<Thread>,
    conn: daemon::Conn,
    hostname: String,
    last_seq: i64,
    events_seen: u64,
    /// v1 spinner delay: shown only after 400ms connecting.
    show_spinner: bool,
    spinner_angle: f32,
    connecting_since: Option<f64>,
    client: Option<daemon::Handle>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            mode: Mode::Light,
            selected: SELECTED,
            projects: SEED_PROJECTS
                .iter()
                .map(|p| Project {
                    name: p.name.to_owned(),
                    threads: p.threads.iter().map(Thread::from).collect(),
                    archived: p.archived,
                })
                .collect(),
            recents: SEED_RECENTS.iter().map(Thread::from).collect(),
            conn: daemon::Conn::Connecting,
            hostname: String::new(),
            last_seq: 0,
            events_seen: 0,
            show_spinner: false,
            spinner_angle: 0.0,
            connecting_since: None,
            client: None,
        }
    }
}

impl State {
    fn thread_count(&self) -> usize {
        self.projects.iter().map(|p| p.threads.len()).sum::<usize>() + self.recents.len()
    }

    /// Folds one daemon-client event into app state.
    fn apply(&mut self, event: daemon::Event) {
        match event {
            daemon::Event::Conn(conn) => self.conn = conn,
            daemon::Event::Info { hostname } => self.hostname = hostname,
            daemon::Event::Lists(lists) => self.apply_lists(&lists),
            daemon::Event::DaemonSeq { seq } => {
                self.last_seq = self.last_seq.max(seq);
                self.events_seen += 1;
            }
        }
    }

    /// Replace semantics: daemon order kept (sidebar ordering —
    /// pinned/recency/org — is the view-model slice, not here).
    /// Free chats land in Recents; child/archived threads hide.
    fn apply_lists(&mut self, lists: &daemon::Lists) {
        self.last_seq = self.last_seq.max(lists.head_seq);
        let row = |t: &daemon::ThreadRow| Thread {
            title: t.title.clone(),
            status: if t.failed {
                Status::Failed
            } else if t.pinned {
                Status::Pinned
            } else {
                Status::Idle
            },
        };
        let visible = |t: &daemon::ThreadRow| !t.child && !t.archived;
        self.projects = lists
            .projects
            .iter()
            .map(|p| Project {
                name: p.name.clone(),
                threads: lists
                    .threads
                    .iter()
                    .filter(|t| visible(t) && t.project_id == p.id)
                    .map(row)
                    .collect(),
                archived: lists.archived_projects.contains(&p.id),
            })
            .collect();
        self.recents = lists
            .threads
            .iter()
            .filter(|t| visible(t) && t.project_id == daemon::FREE_CHAT_PROJECT_ID)
            .map(row)
            .collect();
        let count = self.thread_count();
        if count == 0 {
            self.selected = 0;
        } else if self.selected >= count {
            self.selected = count - 1;
        }
    }
}

fn selected_title(s: &State) -> &str {
    s.projects
        .iter()
        .flat_map(|p| p.threads.iter())
        .chain(s.recents.iter())
        .nth(s.selected)
        .map_or("New chat", |t| t.title.as_str())
}

/// Machine-row / banner / unavailable Reconnect: cut the
/// backoff and retry now; a dead client thread is named.
fn reconnect(s: &mut State) {
    if let Some(client) = &s.client
        && client.commands.send(daemon::Command::Reconnect).is_err()
    {
        s.client = None;
        s.conn = daemon::Conn::Unavailable {
            reason: "daemon client stopped".to_owned(),
        };
    }
}

fn label(s: &str, size: f32, weight: f32, color: Color) -> El {
    text(s.to_owned()).font(font(size, weight)).color(color)
}

/// 24px icon-button, glyph 15 (v1 kit `sm` with sidebar glyph override).
fn icon_button(key: &str, glyph: &'static Icon, t: Tokens, color: Color) -> El {
    el().key(key.to_owned())
        .size(24.0, 24.0)
        .radius(6.0)
        .center()
        .hover(t.wash(0.038))
        .child(icon(glyph, 15.0).color(color))
}

fn titlebar(s: &State, t: Tokens) -> El {
    let left = row()
        .key("titlebar-left")
        .w(307.0)
        .h_full()
        .items_center()
        .pl(10.0)
        .gap(2.0)
        .child(icon_button("tb-panel", &PANEL, t, t.dim(0.75)))
        .child(icon_button("tb-back", &CHEV_L, t, t.dim(0.45)))
        .child(icon_button("tb-forward", &CHEV_R, t, t.dim(0.45)));
    let divider = el()
        .key("titlebar-divider")
        .size(1.0, 20.0)
        .fill(t.dim(0.10));
    let title = row()
        .key("titlebar-title")
        .items_center()
        .gap(6.0)
        .pl(16.0)
        .child(icon(&MARK, 13.0).color(CLAUDE))
        .child(label(selected_title(s), 14.0, 500.0, t.text));
    let right = row()
        .key("titlebar-right")
        .items_center()
        .gap(6.0)
        .pr(14.0)
        .child(icon(&SWAP, 15.0).color(t.dim(0.75)))
        .child(label("Hand off", 14.0, 400.0, t.dim(0.85)))
        .child(icon_button("tb-more", &DOTS, t, t.dim(0.75)))
        .child(icon_button("tb-dock", &PANEL, t, t.dim(0.75)));
    row()
        .key("titlebar")
        .h(46.0)
        .w_full()
        .items_center()
        .fill(t.frame)
        .child(left)
        .child(divider)
        .child(title)
        .child(el().grow(1.0))
        .child(right)
}

fn rail(t: Tokens) -> El {
    let destinations: [(&str, &'static Icon); 6] = [
        ("home", &HOME),
        ("tasks", &TASKS),
        ("sliders", &SLIDERS),
        ("clock", &CLOCK),
        ("branch", &BRANCH),
        ("chart", &CHART),
    ];
    let mut col_ = col()
        .key("rail")
        .w(52.0)
        .h_full()
        .items_center()
        .pt(6.0)
        .gap(6.0)
        .fill(t.frame);
    for (i, (name, glyph)) in destinations.iter().enumerate() {
        let active = i == 0;
        col_ = col_.child(
            el().key(format!("rail-{name}"))
                .size(36.0, 36.0)
                .radius(10.0)
                .center()
                .fill(if active {
                    t.wash(0.07)
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.038))
                .child(icon(glyph, 18.0).color(t.dim(if active { 0.95 } else { 0.70 }))),
        );
    }
    col_.child(el().h(12.0))
        .child(
            el().key("rail-plus")
                .size(36.0, 36.0)
                .radius(10.0)
                .center()
                .fill(t.wash(0.05))
                .hover(t.wash(0.08))
                .child(icon(&PLUS, 18.0).color(t.dim(0.70))),
        )
        .child(el().grow(1.0))
        .child(
            el().key("rail-settings")
                .size(36.0, 36.0)
                .radius(10.0)
                .center()
                .mb(12.0)
                .hover(t.wash(0.038))
                .child(icon(&GEAR, 18.0).color(t.dim(0.70))),
        )
}

/// Custom thread row (kit defaults don't match v1): 28 tall, radius 8,
/// 16 mark slot + 4 gap, 14px truncated title, status glyph trailing.
fn thread_row(idx: usize, th: &Thread, depth: f32, s: &State, t: Tokens) -> El {
    let selected = idx == s.selected;
    let trailing = match th.status {
        Status::Pinned => icon(&PIN, 12.0).color(t.dim(0.34)),
        Status::Failed => icon(&OCTAGON, 13.0).color(t.red),
        Status::Idle => el().size(0.0, 15.0),
    };
    row()
        .key(format!("thread-{idx}"))
        .role("button")
        .label(th.title.clone())
        .a11y_selected(selected)
        .h(28.0)
        .w_full()
        .items_center()
        .gap(4.0)
        .pl(8.0 + depth * 20.0)
        .pr(8.0)
        .radius(8.0)
        .fill(if selected {
            t.wash(0.038)
        } else {
            Color::TRANSPARENT
        })
        .hover(t.wash(0.038))
        .press_fill(t.wash(0.06))
        .on_press(move |s: &mut State| s.selected = idx)
        .child(
            el().size(16.0, 16.0)
                .center()
                .child(icon(&MARK, 12.0).color(CLAUDE)),
        )
        .child(
            label(
                &th.title,
                14.0,
                400.0,
                if selected { t.text } else { t.dim(0.95) },
            )
            .grow(1.0)
            .shrink()
            .truncate(),
        )
        .child(el().center().child(trailing))
}

fn project_block(pi: usize, p: &Project, first_idx: usize, s: &State, t: Tokens) -> El {
    let header = row()
        .key(format!("project-{pi}"))
        .role("button")
        .label(p.name.clone())
        .h(28.0)
        .w_full()
        .items_center()
        .gap(4.0)
        .pl(7.0)
        .pr(8.0)
        .corners([8.0, 8.0, 0.0, 0.0])
        .fill(t.wash(0.04))
        .hover(t.wash(0.075))
        .child(
            el().size(16.0, 16.0)
                .center()
                .child(icon(&FOLDER, 16.0).color(t.dim(0.95))),
        )
        .child(
            label(&p.name, 14.0, 600.0, t.text)
                .grow(1.0)
                .shrink()
                .truncate(),
        );
    let mut block = col()
        .key(format!("project-block-{pi}"))
        .mx(6.0)
        .pb(3.0)
        .corners([8.0, 8.0, 12.0, 12.0])
        .border(1.0, t.wash(0.12))
        .child(header)
        .child(el().h(2.0));
    for (i, th) in p.threads.iter().enumerate() {
        block = block
            .child(thread_row(first_idx + i, th, 1.0, s, t))
            .child(el().h(2.0));
    }
    if p.archived {
        block = block.child(
            row()
                .key(format!("archived-{pi}"))
                .role("button")
                .label("Archived")
                .h(28.0)
                .w_full()
                .items_center()
                .gap(4.0)
                .pl(28.0)
                .pr(8.0)
                .radius(8.0)
                .hover(t.wash(0.038))
                .child(
                    el().size(16.0, 16.0)
                        .center()
                        .child(icon(&ARCHIVE, 12.0).color(t.dim(0.58))),
                )
                .child(label("Archived", 14.0, 400.0, t.dim(0.58))),
        );
    }
    block
}

fn action_row(key: &str, glyph: &'static Icon, name: &str, t: Tokens) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(name.to_owned())
        .h(28.0)
        .w_full()
        .items_center()
        .gap(4.0)
        .pl(8.0)
        .pr(8.0)
        .radius(8.0)
        .hover(t.wash(0.038))
        .child(
            el().size(16.0, 16.0)
                .center()
                .child(icon(glyph, 14.0).color(t.dim(0.95))),
        )
        .child(label(name, 14.0, 400.0, t.dim(0.95)))
}

fn sidebar(s: &State, t: Tokens) -> El {
    let bell = el()
        .key("bell")
        .size(24.0, 24.0)
        .radius(6.0)
        .center()
        .hover(t.wash(0.038))
        .child(icon(&BELL, 15.0).color(t.dim(0.75)))
        .child(
            el().key("bell-dot")
                .size(6.0, 6.0)
                .radius(3.0)
                .fill(t.red)
                .absolute(16.0, 2.0),
        );
    let app_row = row()
        .key("app-row")
        .h(38.0)
        .w_full()
        .items_center()
        .pl(14.0)
        .pr(8.0)
        .gap(4.0)
        .child(label("K", 15.0, 700.0, t.text))
        .child(label("Koko", 16.0, 600.0, t.text))
        .child(icon(&CHEV_D, 12.0).color(t.dim(0.65)))
        .child(el().grow(1.0))
        .child(icon_button("search", &SEARCH, t, t.dim(0.75)))
        .child(bell);
    let machine = row()
        .key("machine")
        .role("button")
        .label("This computer")
        .h(28.0)
        .mx(6.0)
        .items_center()
        .gap(4.0)
        .pl(8.0)
        .pr(8.0)
        .radius(10.0)
        .hover(t.wash(0.038))
        .on_press(reconnect)
        .child(
            el().size(16.0, 16.0)
                .center()
                .child(icon(&LAPTOP, 14.0).color(t.dim(0.95))),
        )
        .child(label("This computer", 14.0, 400.0, t.text).grow(1.0))
        .child(
            el().key("machine-dot")
                .size(6.0, 6.0)
                .radius(3.0)
                .fill(match s.conn {
                    daemon::Conn::Connected => t.green,
                    daemon::Conn::Connecting | daemon::Conn::Reconnecting { .. } => t.dim(0.45),
                    daemon::Conn::Unavailable { .. } | daemon::Conn::NeedsPairing => t.red,
                }),
        )
        .child(icon(&CHEV_D, 12.0).color(t.dim(0.65)));
    let actions = col()
        .key("actions")
        .px(6.0)
        .pt(4.0)
        .pb(6.0)
        .gap(2.0)
        .child(action_row("new-chat", &EDIT, "New chat", t))
        .child(action_row("resume", &HISTORY, "Resume session", t));
    let section = row()
        .key("section")
        .h(28.0)
        .mx(6.0)
        .mt(10.0)
        .mb(4.0)
        .items_center()
        .gap(4.0)
        .pl(8.0)
        .pr(2.0)
        .child(label("Projects", 14.0, 500.0, t.dim(0.78)))
        .child(icon(&CHEV_D, 12.0).color(t.dim(0.65)))
        .child(el().grow(1.0))
        .child(icon_button("mark-all-read", &CHECKS, t, t.dim(0.35)))
        .child(icon_button("filter", &FILTER, t, t.dim(0.65)))
        .child(icon_button("add-project", &PLUS, t, t.dim(0.65)));

    let mut list = col().key("row-list").w_full();
    let mut idx = 0;
    for (pi, p) in s.projects.iter().enumerate() {
        if pi > 0 {
            list = list.child(el().h(12.0));
        }
        list = list.child(project_block(pi, p, idx, s, t));
        idx += p.threads.len();
    }
    let recents_header = row()
        .key("recents")
        .role("button")
        .label("Recents")
        .h(28.0)
        .mx(6.0)
        .mt(12.0)
        .items_center()
        .gap(4.0)
        .pl(8.0)
        .radius(8.0)
        .hover(t.wash(0.038))
        .child(label("Recents", 14.0, 400.0, t.dim(0.58)))
        .child(icon(&CHEV_D, 12.0).color(t.dim(0.58)));
    list = list.child(recents_header);
    for th in &s.recents {
        list = list
            .child(el().h(2.0))
            .child(col().px(6.0).child(thread_row(idx, th, 0.0, s, t)));
        idx += 1;
    }
    list = list.child(el().h(6.0));

    col()
        .key("sidebar")
        .w(256.0)
        .h_full()
        .fill(t.sidebar)
        .corners([12.0, 0.0, 0.0, 12.0])
        .border_sides([0.6, 0.0, 0.6, 0.6], t.card_edge)
        .child(app_row)
        .child(machine)
        .child(actions)
        .child(section)
        .child(list.scroll(ScrollSpec::default()).shrink().min_h(0.0))
}

fn spinner(s: &State, t: Tokens, size: f32) -> El {
    icon(&SPINNER, size)
        .color(t.dim(0.65))
        .rotate(s.spinner_angle)
        .rotate_motion(rune::Anim::INSTANT)
}

fn reconnect_button(t: Tokens) -> El {
    row()
        .key("reconnect")
        .role("button")
        .label("Reconnect")
        .h(32.0)
        .px(14.0)
        .items_center()
        .radius(8.0)
        .fill(t.wash(0.06))
        .hover(t.wash(0.09))
        .press_fill(t.wash(0.12))
        .on_press(reconnect)
        .child(label("Reconnect", 14.0, 500.0, t.text))
}

/// Floating connection banner pill over the content card (v1):
/// spinner + "Reconnecting to {env}…" while an attempt is in
/// flight; red dot + failure line + Reconnect while backing off.
fn banner(s: &State, t: Tokens) -> Option<El> {
    let daemon::Conn::Reconnecting { reason, .. } = &s.conn else {
        return None;
    };
    let pill = match reason {
        None => row()
            .key("conn-banner")
            .role("status")
            .label("Reconnecting")
            .h(36.0)
            .px(14.0)
            .items_center()
            .gap(8.0)
            .radius(18.0)
            .fill(t.panel)
            .border(1.0, t.wash(0.10))
            .shadow(2.0, 12.0, Color::BLACK.alpha(0.08))
            .child(spinner(s, t, 14.0))
            .child(label(
                &format!("Reconnecting to {}…", env_name(s)),
                14.0,
                400.0,
                t.dim(0.9),
            )),
        Some(reason) => row()
            .key("conn-banner")
            .role("status")
            .label(reason.clone())
            .h(36.0)
            .pl(14.0)
            .pr(6.0)
            .items_center()
            .gap(8.0)
            .radius(18.0)
            .fill(t.panel)
            .border(1.0, t.wash(0.10))
            .shadow(2.0, 12.0, Color::BLACK.alpha(0.08))
            .child(el().size(7.0, 7.0).radius(3.5).fill(t.red))
            .child(label(reason, 14.0, 400.0, t.dim(0.9)).shrink().truncate())
            .child(reconnect_button(t)),
    };
    Some(
        row()
            .key("conn-banner-row")
            .w_full()
            .center()
            .absolute(0.0, 12.0)
            .child(pill),
    )
}

fn env_name(s: &State) -> &str {
    if s.hostname.is_empty() {
        "This computer"
    } else {
        &s.hostname
    }
}

/// v1 connecting phase: logo + spinner (after 400ms) +
/// "Connecting to {env}".
fn connecting(s: &State, t: Tokens) -> El {
    let mut status = row().items_center().gap(8.0);
    if s.show_spinner {
        status = status.child(spinner(s, t, 14.0));
    }
    status = status.child(label(
        &format!("Connecting to {}", env_name(s)),
        14.0,
        400.0,
        t.dim(0.78),
    ));
    col()
        .key("conn-connecting")
        .grow(1.0)
        .h_full()
        .items_center()
        .center()
        .gap(16.0)
        .child(icon(&MARK, 30.0).color(CLAUDE))
        .child(status)
}

/// v1 unavailable phase: first load failed (or pairing).
fn unavailable(t: Tokens, reason: &str) -> El {
    col()
        .key("conn-unavailable")
        .grow(1.0)
        .h_full()
        .items_center()
        .center()
        .gap(10.0)
        .child(icon(&MARK, 30.0).color(CLAUDE))
        .child(el().h(6.0))
        .child(label(
            "This environment is unavailable.",
            16.0,
            600.0,
            t.text,
        ))
        .child(label(
            "Reconnect or choose another machine.",
            14.0,
            400.0,
            t.dim(0.78),
        ))
        .child(label(reason, 12.5, 400.0, t.dim(0.58)))
        .child(el().h(6.0))
        .child(reconnect_button(t))
}

/// Static empty-thread content + composer placeholder (R2 surface);
/// painted so the seeded frame is whole, not a working editor.
/// Connection phases replace/overlay it per the v1 shell.
fn content(s: &State, t: Tokens) -> El {
    match &s.conn {
        daemon::Conn::Connecting => {
            return col()
                .key("content")
                .grow(1.0)
                .h_full()
                .fill(t.content)
                .corners([0.0, 12.0, 12.0, 0.0])
                .border(0.6, t.card_edge)
                .child(connecting(s, t));
        }
        daemon::Conn::Unavailable { reason } => {
            return col()
                .key("content")
                .grow(1.0)
                .h_full()
                .fill(t.content)
                .corners([0.0, 12.0, 12.0, 0.0])
                .border(0.6, t.card_edge)
                .child(unavailable(t, reason));
        }
        daemon::Conn::NeedsPairing => {
            return col()
                .key("content")
                .grow(1.0)
                .h_full()
                .fill(t.content)
                .corners([0.0, 12.0, 12.0, 0.0])
                .border(0.6, t.card_edge)
                .child(unavailable(t, "This device is not paired with the daemon."));
        }
        daemon::Conn::Connected | daemon::Conn::Reconnecting { .. } => {}
    }
    let composer = col()
        .key("composer")
        .w_full()
        .h(110.0)
        .radius(16.0)
        .fill(t.panel)
        .border(1.0, t.wash(0.08))
        .shadow(2.0, 12.0, Color::BLACK.alpha(0.06))
        .px(16.0)
        .pt(14.0)
        .pb(12.0)
        .child(label(
            "Ask anything, @ to mention, $ skills, or / commands",
            14.0,
            400.0,
            t.dim(0.45),
        ))
        .child(el().grow(1.0))
        .child(
            row()
                .items_center()
                .gap(6.0)
                .child(icon(&PLUS, 16.0).color(t.dim(0.75)))
                .child(icon(&HAND, 15.0).color(t.dim(0.75)))
                .child(label("Ask for approval", 14.0, 400.0, t.dim(0.9)))
                .child(icon(&CHEV_D, 12.0).color(t.dim(0.65)))
                .child(el().grow(1.0))
                .child(icon(&MARK, 13.0).color(CLAUDE))
                .child(label("Claude Code", 14.0, 400.0, t.dim(0.9)))
                .child(icon(&CHEV_D, 12.0).color(t.dim(0.65)))
                .child(
                    el().key("send")
                        .size(32.0, 32.0)
                        .radius(16.0)
                        .center()
                        .fill(t.wash(0.06))
                        .child(icon(&ARROW_UP, 16.0).color(t.dim(0.55))),
                ),
        );
    let body = col()
        .key("content")
        .grow(1.0)
        .h_full()
        .items_center()
        .px(114.0)
        .pb(20.0)
        .fill(t.content)
        .corners([0.0, 12.0, 12.0, 0.0])
        .border(0.6, t.card_edge)
        .child(
            label(
                "Send a message to start the conversation.",
                14.0,
                400.0,
                t.dim(0.45),
            )
            .mt(12.0),
        )
        .child(el().grow(1.0))
        .child(composer);
    match banner(s, t) {
        Some(pill) => body.child(pill),
        None => body,
    }
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let t = Tokens::of(s.mode);
    let card = row()
        .key("card")
        .grow(1.0)
        .h_full()
        .mr(8.0)
        .mb(8.0)
        .clip_rounded(12.0)
        .child(sidebar(s, t))
        .child(content(s, t));
    col()
        .w_full()
        .h_full()
        .fill(t.frame)
        .child(titlebar(s, t))
        .child(row().grow(1.0).w_full().child(rail(t)).child(card))
}

/// Starts the daemon client once at startup. Headless snap runs
/// never dial kokod: seeded scenes stay deterministic.
fn setup(s: &mut State, waker: rune::Waker) {
    if rune::is_headless() || s.client.is_some() {
        return;
    }
    s.client = Some(daemon::start(waker));
}

/// Drains daemon-client events into state before each frame;
/// drives the 400ms spinner delay + rotation while a connect
/// or reconnect attempt is in flight.
#[expect(
    clippy::cast_possible_truncation,
    reason = "spinner angle in [0, TAU); f32 paint precision is enough"
)]
fn poll(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    let events: Vec<daemon::Event> = match &s.client {
        Some(client) => std::iter::from_fn(|| client.events.try_recv().ok()).collect(),
        None => return false,
    };
    let mut changed = !events.is_empty();
    for event in events {
        s.apply(event);
    }
    let spinning = matches!(s.conn, daemon::Conn::Connecting)
        || matches!(s.conn, daemon::Conn::Reconnecting { reason: None, .. });
    if spinning {
        let since = *s.connecting_since.get_or_insert(now);
        let show = now - since >= 0.4;
        if show != s.show_spinner {
            s.show_spinner = show;
            changed = true;
        }
        if show {
            // One revolution per 0.9s, from the frame clock.
            s.spinner_angle = ((now / 0.9).fract() * std::f64::consts::TAU) as f32;
            changed = true;
        }
        tx.request_poll();
    } else if s.connecting_since.is_some() {
        s.connecting_since = None;
        s.show_spinner = false;
        changed = true;
    }
    changed
}

fn main() {
    rune::run(AppSpec::<State> {
        scenes: &[
            ("sidebar-selected", |s: &mut State| {
                s.mode = Mode::Light;
                s.selected = SELECTED;
                s.conn = daemon::Conn::Connected;
            }),
            ("sidebar-selected-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.selected = SELECTED;
                s.conn = daemon::Conn::Connected;
            }),
            ("sidebar-connecting", |s: &mut State| {
                s.mode = Mode::Light;
                s.selected = SELECTED;
                s.conn = daemon::Conn::Connecting;
                s.show_spinner = true;
                s.spinner_angle = 0.8;
            }),
            ("sidebar-reconnecting", |s: &mut State| {
                s.mode = Mode::Light;
                s.selected = SELECTED;
                s.conn = daemon::Conn::Reconnecting {
                    delay_ms: 0,
                    reason: None,
                };
                s.show_spinner = true;
                s.spinner_angle = 0.8;
            }),
            ("sidebar-unavailable", |s: &mut State| {
                s.mode = Mode::Light;
                s.selected = SELECTED;
                s.conn = daemon::Conn::Unavailable {
                    reason: "no daemon.token in ~/.koko (is kokod running?)".to_owned(),
                };
            }),
        ],
        setup: Some(setup),
        poll: Some(poll),
        fonts: &[
            include_bytes!("../assets/fonts/Geist-Regular.ttf"),
            include_bytes!("../assets/fonts/Geist-Medium.ttf"),
            include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
            include_bytes!("../assets/fonts/Geist-Bold.ttf"),
            include_bytes!("../assets/fonts/GeistMono-Regular.ttf"),
        ],
        families: ("Geist", "Geist Mono"),
        ..AppSpec::new("Koko", (1280.0, 820.0), State::default, view)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    #[test]
    fn seed_is_three_projects_ten_threads_selected_checkout() {
        let s = State {
            conn: daemon::Conn::Connected,
            ..State::default()
        };
        assert_eq!(s.projects.len(), 3);
        assert_eq!(s.thread_count(), 10);
        assert_eq!(selected_title(&s), "Fix the flaky checkout test");
    }

    #[test]
    fn daemon_lists_replace_seed_and_clamp_selection() {
        let mut s = State::default();
        s.apply(daemon::Event::Lists(Box::new(daemon::Lists {
            projects: vec![daemon::ProjectRow {
                id: "p1".to_owned(),
                name: "Live".to_owned(),
            }],
            threads: vec![
                daemon::ThreadRow {
                    project_id: "p1".to_owned(),
                    title: "Live thread".to_owned(),
                    pinned: true,
                    failed: false,
                    archived: false,
                    child: false,
                },
                daemon::ThreadRow {
                    project_id: daemon::FREE_CHAT_PROJECT_ID.to_owned(),
                    title: "Free chat".to_owned(),
                    pinned: false,
                    failed: true,
                    archived: false,
                    child: false,
                },
                daemon::ThreadRow {
                    project_id: "p1".to_owned(),
                    title: "Hidden child".to_owned(),
                    pinned: false,
                    failed: false,
                    archived: false,
                    child: true,
                },
            ],
            archived_projects: vec!["p1".to_owned()],
            head_seq: 41,
        })));
        assert_eq!(s.projects.len(), 1);
        assert!(s.projects[0].archived);
        assert_eq!(s.thread_count(), 2);
        assert_eq!(s.selected, 1, "seed selection clamped into live rows");
        assert_eq!(selected_title(&s), "Free chat");
        assert_eq!(s.last_seq, 41);
        s.apply(daemon::Event::DaemonSeq { seq: 42 });
        assert_eq!(s.last_seq, 42);
        assert_eq!(s.events_seen, 1);
    }

    #[test]
    fn connection_surfaces_paint_only_when_not_connected() {
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let connected = State {
            conn: daemon::Conn::Connected,
            ..State::default()
        };
        let mut rt = Runtime::new(connected, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("conn-banner").is_none(), "seeded scene unchanged");
        assert!(rt.find("conn-unavailable").is_none());
        assert!(rt.find("conn-connecting").is_none());
        // Connecting phase replaces content; machine dot paints.
        let mut rt = Runtime::new(State::default(), view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("conn-connecting").is_some());
        assert!(rt.find("machine-dot").is_some());
        // Reconnecting keeps content under the floating pill,
        // centred over the content card (x 308..1272).
        let reconnecting = State {
            conn: daemon::Conn::Reconnecting {
                delay_ms: 0,
                reason: None,
            },
            show_spinner: true,
            ..State::default()
        };
        let mut rt = Runtime::new(reconnecting, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        let (bx, by) = rt.find("conn-banner").expect("banner pill");
        assert!((bx - 790.0).abs() < 40.0, "pill centred on content: {bx}");
        assert!(by < 140.0, "pill floats at content top: {by}");
        assert!(rt.find("composer").is_some(), "content kept under pill");
        // Unavailable phase with a working Reconnect button.
        let unavailable = State {
            conn: daemon::Conn::Unavailable {
                reason: "no daemon.token".to_owned(),
            },
            ..State::default()
        };
        let mut rt = Runtime::new(unavailable, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("conn-unavailable").is_some());
        assert!(rt.find("reconnect").is_some());
    }
}
