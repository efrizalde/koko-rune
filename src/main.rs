//! Koko on Rune — R1 shell + sidebar, daemon client on
//! `rune::task::serve` (src/daemon.rs).
//! v1 (`b482d8f`) geometry/tokens per docs/r1-sidebar-audit.md:
//! 46 titlebar, 52 rail, 256 sidebar, 8 frame inset, card radius 12.
//! Header row + titlebar app-menu follow audit §2.1 (machine filter
//! row; no Create-coordinator rows, project card tint/outline).
//! Composer fill is the measured reference token (white / #2A2A2A).
//! Live runs fold kokod lists/events into state; the audit §7.2
//! seed is the pre-connect placeholder and the seeded scene data.
//! `-- --snap out.png --scene sidebar-selected{,-dark}` renders it
//! headless at 1280x820 for parity capture (no daemon started);
//! `sidebar-connecting` / `sidebar-unavailable` paint the
//! connection states. Reference PNGs are the b482d8f re-capture
//! in parity/sidebar/reference-b482d8f/.

#![forbid(unsafe_code)]
#![cfg_attr(windows, windows_subsystem = "windows")]

mod daemon;
mod transcript;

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
    composer: Color,
    text: Color,
    /// Ink base for alpha washes: light rgb(13,13,13), dark rgb(252,252,252).
    ink: Color,
    card_edge: Color,
    red: Color,
    green: Color,
    /// User bubble (transcript refs #FBFBFA / #2A2A2A).
    bubble: Color,
    /// Code block / inline-code chip / table header bg.
    code_bg: Color,
}

impl Tokens {
    fn of(mode: Mode) -> Self {
        match mode {
            Mode::Light => Self {
                frame: Color::srgb(0x00DE_DDD7),
                sidebar: Color::srgb(0x00E7_E6E1),
                content: Color::srgb(0x00F1_F0EA),
                composer: Color::WHITE,
                text: Color::srgb(0x0015_1515),
                ink: Color::srgb(0x000D_0D0D),
                card_edge: Color::BLACK.alpha(26.0 / 255.0),
                red: Color::srgb(0x00BA_2623),
                green: Color::srgb(0x0000_BC7D),
                bubble: Color::srgb(0x00FB_FBFA),
                code_bg: Color::srgb(0x00E9_E8E2),
            },
            Mode::Dark => Self {
                frame: Color::srgb(0x002A_2A2A),
                sidebar: Color::srgb(0x001E_1E1E),
                content: Color::srgb(0x0015_1515),
                composer: Color::srgb(0x002A_2A2A),
                text: Color::srgb(0x00F1_F0EA),
                ink: Color::srgb(0x00FC_FCFC),
                card_edge: Color::WHITE.alpha(20.0 / 255.0),
                red: Color::srgb(0x00FA_423E),
                green: Color::srgb(0x0000_BC7D),
                bubble: Color::srgb(0x002A_2A2A),
                code_bg: Color::srgb(0x001B_1B1A),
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

/// v1 glyph colours (b482d8f refs: icons paint in colour, not ink).
fn hue(rgb: u32) -> Color {
    Color::srgb(rgb)
}

/// Twin-K logo (v1 brand mark, 120 viewBox, stroke 9).
static LOGO: Icon = Icon {
    name: "logo",
    view: 120.0,
    body: r#"<path d="M28 27V93M28 60L60 27M28 60L60 93M60 27V93M60 60L92 27M60 60L92 93" fill="none" stroke="currentColor" stroke-width="9" stroke-linecap="round" stroke-linejoin="round"/>"#,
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
    HOME = r#"<path d="M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6h-6v6H4a1 1 0 0 1-1-1Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/>"#;
    TASKS = r#"<path d="m3.5 6 1.6 1.6L8 4.7M3.5 12l1.6 1.6L8 10.7M3.5 18l1.6 1.6L8 16.7M11.5 5.5H21M11.5 11.5H21M11.5 17.5H21" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    FEATHER = r#"<path d="M12.67 19a2 2 0 0 0 1.42-.59l6.15-6.15a6 6 0 0 0-8.49-8.49L5.6 9.92A2 2 0 0 0 5 11.34V18a1 1 0 0 0 1 1Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><path d="M16 8 2 22M17.5 15H9" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    CALENDAR = r#"<rect x="3.5" y="5" width="17" height="15.5" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><path d="M3.5 10h17M8 3v4M16 3v4" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    BRANCH = r#"<circle cx="6" cy="5.5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><circle cx="6" cy="18.5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><circle cx="18" cy="18.5" r="2.6" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><path d="M6 8.1v7.8M18 15.9v-3.4a3.5 3.5 0 0 0-3.5-3.5H9" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    CHART = r#"<path d="M4 20h17" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><path d="M7 20v-5M12 20V9M17 20V4.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    PLUS = r#"<path d="M12 5v14M5 12h14" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#;
    GEAR = r#"<path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><circle cx="12" cy="12" r="3" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    PANEL = r#"<rect x="3" y="4" width="18" height="16" rx="2" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="M9.5 4v16" stroke="currentColor" stroke-width="1.7"/>"#;
    CHEV_D = r#"<path d="m5.5 9.5 6.5 6.5 6.5-6.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    SEARCH = r#"<circle cx="11" cy="11" r="6.5" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="m20 20-4.3-4.3" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#;
    BELL = r#"<path d="M6 16v-5a6 6 0 0 1 12 0v5l1.5 3h-15Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><path d="M10 21a2.2 2.2 0 0 0 4 0" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#;
    LAPTOP = r#"<rect x="5" y="5" width="14" height="10" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="M3 19h18l-1.5-3h-15Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/>"#;
    EDIT = r#"<path d="M21 11.5a8.5 8.5 0 0 1-12.4 7.5L3 21l2-5.6A8.5 8.5 0 1 1 21 11.5Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><path d="M12 8v7M8.5 11.5h7" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    HISTORY = r#"<path d="M6 5v14" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><path d="M19 5.5v13L9.5 12Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    CHECKS = r#"<path d="m3 12.5 4 4L15 8M11 16.5l1.5 1.5L20.5 9.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    FILTER = r#"<path d="M3 5h18l-7 8v5.5l-4 2V13Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/>"#;
    FOLDER = r#"<path d="M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/>"#;
    ARCHIVE = r#"<rect x="3" y="4" width="18" height="5" rx="1" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="M5 9v10a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V9M10 13h4" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#;
    PIN = r#"<path d="M9 4h6l-1 7 3.5 3.5H6.5L10 11Z" fill="currentColor"/><path d="M12 14.5V21" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#;
    OCTAGON = r#"<path d="M8 3h8l5 5v8l-5 5H8l-5-5V8Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><path d="m9.5 9.5 5 5m0-5-5 5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    MARK = r#"<path d="M12 2.5v19M2.5 12h19M4.8 7.2l14.4 9.6M19.2 7.2 4.8 16.8M7.2 4.8l9.6 14.4M16.8 4.8 7.2 19.2" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"/>"#;
    DOTS = r#"<circle cx="5" cy="12" r="1.6" fill="currentColor"/><circle cx="12" cy="12" r="1.6" fill="currentColor"/><circle cx="19" cy="12" r="1.6" fill="currentColor"/>"#;
    SWAP = r#"<path d="M4 7h13M13.5 3.5 17 7l-3.5 3.5M20 17H7M10.5 13.5 7 17l3.5 3.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    SPINNER = r#"<path d="M12 3a9 9 0 1 0 9 9" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"/>"#;
    ARROW_UP = r#"<path d="M12 19V5M5.5 11.5 12 5l6.5 6.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#;
    CHEV_R = r#"<path d="m9.5 5.5 6.5 6.5-6.5 6.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    FLAG = r#"<path d="M5 21V4m0 1h11l-2.5 3.5L16 12H5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    KEYBOARD = r#"<rect x="2.5" y="6" width="19" height="12" rx="2" fill="none" stroke="currentColor" stroke-width="1.7"/><path d="M6 10h.01M10 10h.01M14 10h.01M18 10h.01M6 14h.01M18 14h.01M9 14h6" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#;
    SPARKLE = r#"<path d="M12 3l1.9 6.1L20 11l-6.1 1.9L12 19l-1.9-6.1L4 11l6.1-1.9Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/>"#;
    SHIELD = r#"<path d="M12 3l7 2.5V11c0 4.6-3 8.1-7 10-4-1.9-7-5.4-7-10V5.5Z" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/><path d="m9 11.5 2.2 2.2L15.5 9.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    ARROW_L = r#"<path d="M20 12H4.5M10 5.5 3.5 12l6.5 6.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    ARROW_R = r#"<path d="M4 12h15.5M14 5.5l6.5 6.5-6.5 6.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    PANEL_R = r#"<rect x="3" y="4" width="18" height="16" rx="2" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><path d="M14.5 4v16" stroke="currentColor" stroke-width="1.7"/>"#;
    WINDOW = r#"<rect x="3" y="5" width="18" height="15" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/><path d="M3 9.5h18" stroke="currentColor" stroke-width="1.7"/><circle cx="6.2" cy="7.2" r=".9" fill="currentColor"/><circle cx="9.2" cy="7.2" r=".9" fill="currentColor"/>"#;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Idle,
    Pinned,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Thread {
    id: String,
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
            id: String::new(),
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
    /// Open thread's transcript (seeded scene or daemon fold).
    transcript: Vec<transcript::Turn>,
    /// Seeded slice framing / live rendering.
    slice: transcript::Slice,
    /// Turn whose user footer hover overlay paints.
    hover_turn: Option<usize>,
    /// Daemon thread id the transcript belongs to.
    open_thread: String,
    /// Thread id to fetch via the client on the next poll.
    pending_open: Option<String>,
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
            transcript: Vec::new(),
            slice: transcript::Slice::Live,
            hover_turn: None,
            open_thread: String::new(),
            pending_open: None,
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
            daemon::Event::Transcript { thread_id, turns } => {
                if thread_id == self.open_thread {
                    self.transcript = turns;
                    self.slice = transcript::Slice::Live;
                    self.hover_turn = None;
                }
            }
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
            id: t.id.clone(),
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
        self.request_open();
    }

    /// Asks the daemon client for the selected thread's
    /// transcript (no-op for seed rows without an id).
    fn request_open(&mut self) {
        let id = self
            .projects
            .iter()
            .flat_map(|p| p.threads.iter())
            .chain(self.recents.iter())
            .nth(self.selected)
            .map(|t| t.id.clone())
            .unwrap_or_default();
        if !id.is_empty() && id != self.open_thread {
            self.open_thread = id.clone();
            self.pending_open = Some(id);
            self.transcript.clear();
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
        .hover(t.wash(0.037))
        .child(icon(glyph, 15.0).color(color))
}

/// 28px titlebar chrome button, glyph 16 (v1 ChromeIcon).
fn chrome_button(key: &str, glyph: &'static Icon, t: Tokens, color: Color) -> El {
    el().key(key.to_owned())
        .size(28.0, 28.0)
        .radius(7.0)
        .center()
        .hover(t.wash(0.037))
        .child(icon(glyph, 16.0).color(color))
}

fn titlebar(s: &State, t: Tokens) -> El {
    // v1 order: sidebar toggle, app menu (88 wide, logo + 17/700
    // wordmark + chevron), back/forward arrows (disabled: dimmed).
    let left = row()
        .key("titlebar-left")
        .w(307.0)
        .h_full()
        .items_center()
        .pl(8.0)
        .child(chrome_button("tb-panel", &PANEL, t, hue(0x005B_8DEF)))
        .child(
            row()
                .key("app-menu")
                .role("button")
                .label("Koko")
                .w(88.0)
                .h(28.0)
                .items_center()
                .gap(4.0)
                .pl(4.0)
                .pr(4.0)
                .radius(7.0)
                .hover(t.wash(0.037))
                .child(icon(&LOGO, 16.0).color(t.text))
                .child(label("Koko", 17.0, 700.0, t.text))
                .child(icon(&CHEV_D, 12.0).color(hue(0x003B_82F6))),
        )
        .child(chrome_button("tb-back", &ARROW_L, t, hue(0x005B_8DEF)))
        .child(chrome_button("tb-forward", &ARROW_R, t, hue(0x009A_B8D0)));
    let divider = el()
        .key("titlebar-divider")
        .size(1.0, 20.0)
        .fill(t.dim(0.10));
    let title = row()
        .key("titlebar-title")
        .items_center()
        .gap(8.0)
        .pl(20.0)
        .child(icon(&MARK, 13.0).color(CLAUDE))
        .child(label(selected_title(s), 14.0, 400.0, t.text));
    let right = row()
        .key("titlebar-right")
        .items_center()
        .gap(13.0)
        .pr(22.0)
        .child(
            row()
                .items_center()
                .gap(9.0)
                .child(icon(&SWAP, 15.0).color(hue(0x003B_82F6)))
                .child(label("Hand off", 14.0, 400.0, t.dim(0.68))),
        )
        .child(chrome_button("tb-more", &DOTS, t, hue(0x00D9_9A2B)))
        .child(chrome_button("tb-dock", &PANEL_R, t, hue(0x0022_9E6B)))
        .child(chrome_button("tb-window", &WINDOW, t, hue(0x005B_8DEF)));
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
    let destinations: [(&str, &'static Icon, u32); 6] = [
        ("home", &HOME, 0x003B_82F6),
        ("tasks", &TASKS, 0x0022_9E6B),
        ("notes", &FEATHER, 0x00E8_8A2B),
        ("schedules", &CALENDAR, 0x00E5_6B9A),
        ("pulls", &BRANCH, 0x002E_8B8B),
        ("usage", &CHART, 0x003B_82F6),
    ];
    let mut col_ = col()
        .key("rail")
        .w(52.0)
        .h_full()
        .items_center()
        .pt(6.0)
        .gap(6.0)
        .fill(t.frame);
    for (i, (name, glyph, color)) in destinations.iter().enumerate() {
        let active = i == 0;
        col_ = col_.child(
            el().key(format!("rail-{name}"))
                .size(36.0, 36.0)
                .radius(10.0)
                .center()
                .fill(if active {
                    t.wash(0.105)
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.037))
                .child(icon(glyph, 15.0).color(hue(*color))),
        );
    }
    col_.child(el().h(12.0))
        .child(
            el().key("rail-plus")
                .size(36.0, 36.0)
                .radius(10.0)
                .center()
                .fill(t.wash(0.06))
                .hover(t.wash(0.08))
                .child(icon(&PLUS, 15.0).color(hue(0x003B_82F6))),
        )
        .child(el().grow(1.0))
        .child(
            el().key("rail-settings")
                .size(36.0, 36.0)
                .radius(10.0)
                .center()
                .mb(12.0)
                .hover(t.wash(0.037))
                .child(icon(&GEAR, 15.0).color(hue(0x003B_82F6))),
        )
}

/// Custom thread row (kit defaults don't match v1): 28 tall, radius 8,
/// 16 mark slot + 4 gap, 14px truncated title, status glyph trailing.
fn thread_row(idx: usize, th: &Thread, depth: f32, s: &State, t: Tokens) -> El {
    let selected = idx == s.selected;
    let trailing = match th.status {
        Status::Pinned => icon(&PIN, 12.0).color(hue(0x00E5_6B9A)),
        Status::Failed => icon(&OCTAGON, 13.0).color(t.red),
        Status::Idle => el().size(0.0, 0.0),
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
        .pl(2.0 + depth * 8.0)
        .pr(if th.status == Status::Idle { 14.0 } else { 8.0 })
        .radius(8.0)
        .fill(if selected {
            t.wash(0.037)
        } else {
            Color::TRANSPARENT
        })
        .hover(t.wash(0.037))
        .press_fill(t.wash(0.06))
        .on_press(move |s: &mut State| {
            s.selected = idx;
            s.request_open();
        })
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
        .h(30.0)
        .w_full()
        .items_center()
        .gap(4.0)
        .pl(9.0)
        .pr(3.0)
        .corners([8.0, 8.0, 0.0, 0.0])
        .fill(t.wash(0.04))
        .hover(t.wash(0.075))
        .child(
            el().size(16.0, 16.0)
                .center()
                .child(icon(&FOLDER, 16.0).color(hue(0x00D9_9A2B))),
        )
        .child(
            label(&p.name, 14.0, 600.0, t.text)
                .grow(1.0)
                .shrink()
                .truncate(),
        )
        .child(icon_button(
            &format!("project-{pi}-coordinator"),
            &BRANCH,
            t,
            hue(0x008E_7CC3),
        ))
        .child(icon_button(
            &format!("project-{pi}-new"),
            &EDIT,
            t,
            hue(0x005B_8DEF),
        ))
        .child(icon_button(
            &format!("project-{pi}-open"),
            &CHEV_R,
            t,
            hue(0x003B_82F6),
        ));
    let mut block = col()
        .key(format!("project-block-{pi}"))
        .mx(6.0)
        .pb(2.0)
        .corners([8.0, 8.0, 12.0, 12.0])
        .border(1.0, t.wash(0.12))
        .child(header)
        .child(el().h(3.0));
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
                .items_center()
                .gap(4.0)
                .pl(10.0)
                .pr(8.0)
                .radius(8.0)
                .hover(t.wash(0.037))
                .child(
                    el().size(16.0, 16.0)
                        .center()
                        .child(icon(&ARCHIVE, 12.0).color(hue(0x005B_8DEF))),
                )
                .child(label("Archived", 14.0, 400.0, t.dim(0.58))),
        );
    }
    block
}

fn action_row(key: &str, glyph: &'static Icon, name: &str, t: Tokens, color: u32) -> El {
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
        .hover(t.wash(0.037))
        .child(
            el().size(16.0, 16.0)
                .center()
                .child(icon(glyph, 14.0).color(hue(color))),
        )
        .child(label(name, 14.0, 400.0, t.dim(0.95)))
}

fn sidebar(s: &State, t: Tokens) -> El {
    let bell = el()
        .key("bell")
        .size(24.0, 24.0)
        .radius(6.0)
        .center()
        .hover(t.wash(0.037))
        .child(icon(&BELL, 15.0).color(hue(0x00E8_8A2B)));
    // Audit 2.1 header row: machine filter (flex-grow) + search + bell,
    // padding 8/4/6/8. App-menu lives in the titlebar (see titlebar()).
    let machine = row()
        .key("machine")
        .role("button")
        .label("This computer")
        .h(28.0)
        .grow(1.0)
        .items_center()
        .gap(4.0)
        .pl(8.0)
        .pr(2.0)
        .radius(10.0)
        .hover(t.wash(0.037))
        .on_press(reconnect)
        .child(
            el().size(16.0, 16.0)
                .center()
                .child(icon(&LAPTOP, 14.0).color(hue(0x002E_8B8B)))
                .child(
                    el().key("machine-dot")
                        .size(6.0, 6.0)
                        .radius(3.0)
                        .fill(match s.conn {
                            daemon::Conn::Connected => t.green,
                            daemon::Conn::Connecting | daemon::Conn::Reconnecting { .. } => {
                                t.dim(0.45)
                            }
                            daemon::Conn::Unavailable { .. } | daemon::Conn::NeedsPairing => t.red,
                        })
                        .absolute(1.0, 10.0),
                ),
        )
        .child(
            label("This computer", 14.0, 400.0, t.text)
                .grow(1.0)
                .shrink()
                .truncate(),
        )
        .child(icon(&CHEV_D, 12.0).color(hue(0x003B_82F6)));
    let header = row()
        .key("sidebar-header")
        .w_full()
        .items_center()
        .gap(4.0)
        .pl(6.0)
        .pr(8.0)
        .pt(10.0)
        .pb(5.0)
        .child(machine)
        .child(icon_button("search", &SEARCH, t, hue(0x00B4_7A2B)))
        .child(bell);
    let actions = col()
        .key("actions")
        .px(6.0)
        .pt(6.0)
        .pb(5.0)
        .gap(3.0)
        .child(action_row("new-chat", &EDIT, "New chat", t, 0x00E5_6B9A))
        .child(action_row(
            "resume",
            &HISTORY,
            "Resume session",
            t,
            0x00E5_6B9A,
        ));
    let section = row()
        .key("section")
        .h(28.0)
        .mx(6.0)
        .mt(10.0)
        .mb(4.0)
        .items_center()
        .gap(4.0)
        .pl(10.0)
        .pr(2.0)
        .child(label("Projects", 14.0, 500.0, t.dim(0.78)))
        .child(icon(&CHEV_D, 12.0).color(hue(0x003B_82F6)))
        .child(el().grow(1.0))
        .child(icon_button("mark-all-read", &CHECKS, t, hue(0x0022_9E6B)))
        .child(icon_button("filter", &FILTER, t, hue(0x003B_82F6)))
        .child(icon_button("add-project", &FOLDER, t, hue(0x00D9_9A2B)));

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
        .mt(13.0)
        .items_center()
        .gap(4.0)
        .pl(10.0)
        .radius(8.0)
        .hover(t.wash(0.037))
        .child(label("Recents", 14.0, 400.0, t.dim(0.58)))
        .child(icon(&CHEV_R, 12.0).color(hue(0x003B_82F6)));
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
        .child(header)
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
            .fill(t.composer)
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
            .fill(t.composer)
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
    if !s.transcript.is_empty() {
        let body = col()
            .key("content")
            .grow(1.0)
            .h_full()
            .min_h(0.0)
            .fill(t.content)
            .corners([0.0, 12.0, 12.0, 0.0])
            .border(0.6, t.card_edge)
            .child(transcript::view(s, t));
        return match banner(s, t) {
            Some(pill) => body.child(pill),
            None => body,
        };
    }
    // b482d8f empty-thread composer: single-line pill
    // ("Type / for commands") over a strip with flag/keyboard
    // left and the Ask / Claude Code pill right.
    let composer = col()
        .key("composer")
        .w_full()
        .child(
            row()
                .key("composer-pill")
                .h(44.0)
                .items_center()
                .gap(10.0)
                .pl(14.0)
                .pr(8.0)
                .radius(14.0)
                .fill(t.composer)
                .border(1.0, t.wash(0.08))
                .shadow(1.0, 6.0, Color::BLACK.alpha(0.03))
                .child(icon(&SPARKLE, 15.0).color(hue(0x005B_8DEF)))
                .child(label("Type / for commands", 14.0, 400.0, t.dim(0.34)))
                .child(el().grow(1.0))
                .child(
                    el().key("send")
                        .size(32.0, 32.0)
                        .radius(16.0)
                        .center()
                        .fill(t.wash(0.037))
                        .child(icon(&ARROW_UP, 16.0).color(t.dim(0.55))),
                ),
        )
        .child(
            row()
                .key("composer-strip")
                .h(35.0)
                .items_center()
                .gap(14.0)
                .pl(14.0)
                .child(icon(&FLAG, 15.0).color(hue(0x00E5_6B9A)))
                .child(icon(&KEYBOARD, 16.0).color(t.dim(0.55)))
                .child(el().grow(1.0))
                .child(
                    row()
                        .key("composer-modes")
                        .h(35.0)
                        .items_center()
                        .gap(7.0)
                        .pl(14.0)
                        .pr(14.0)
                        .corners([0.0, 0.0, 14.0, 14.0])
                        .fill(t.composer)
                        .border(1.0, t.wash(0.08))
                        .child(el().size(13.0, 13.0).radius(6.5).border(1.5, t.dim(0.25)))
                        .child(el().w(3.0))
                        .child(icon(&SHIELD, 14.0).color(hue(0x0022_9E6B)))
                        .child(label("Ask", 14.0, 400.0, t.dim(0.9)))
                        .child(icon(&CHEV_D, 12.0).color(hue(0x003B_82F6)))
                        .child(el().w(6.0))
                        .child(icon(&MARK, 13.0).color(CLAUDE))
                        .child(label("Claude Code", 14.0, 400.0, t.dim(0.9)))
                        .child(icon(&CHEV_D, 12.0).color(hue(0x003B_82F6))),
                ),
        );
    let body = col()
        .key("content")
        .grow(1.0)
        .h_full()
        .items_center()
        .px(118.0)
        .pb(18.0)
        .fill(t.content)
        .corners([0.0, 12.0, 12.0, 0.0])
        .border(0.6, t.card_edge)
        .child(
            label(
                "Send a message to start the conversation.",
                14.0,
                400.0,
                t.dim(0.20),
            )
            .mt(18.0),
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
    if let Some(id) = s.pending_open.take()
        && let Some(client) = &s.client
        && client
            .commands
            .send(daemon::Command::OpenThread(id))
            .is_err()
    {
        s.client = None;
        s.conn = daemon::Conn::Unavailable {
            reason: "daemon client stopped".to_owned(),
        };
        changed = true;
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

/// Seeded transcript scene: fixture title in the titlebar,
/// hover footer on the CAS turn like rich-bottom.
fn seed_transcript(s: &mut State, mode: Mode, slice: transcript::Slice) {
    s.mode = mode;
    s.selected = SELECTED;
    s.conn = daemon::Conn::Connected;
    if let Some(thread) = s.projects[0].threads.get_mut(SELECTED) {
        thread.title = "Transcript parity fixture".to_owned();
    }
    s.slice = slice;
    s.transcript = match slice {
        transcript::Slice::Tail => transcript::seed_tail(),
        transcript::Slice::Top => transcript::seed_top(),
        transcript::Slice::Work | transcript::Slice::Live => transcript::seed_work(),
    };
    s.hover_turn = match slice {
        transcript::Slice::Tail => Some(3),
        _ => None,
    };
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
            ("transcript", |s: &mut State| {
                seed_transcript(s, Mode::Light, transcript::Slice::Tail)
            }),
            ("transcript-dark", |s: &mut State| {
                seed_transcript(s, Mode::Dark, transcript::Slice::Tail);
            }),
            ("transcript-top", |s: &mut State| {
                seed_transcript(s, Mode::Light, transcript::Slice::Top);
            }),
            ("transcript-top-dark", |s: &mut State| {
                seed_transcript(s, Mode::Dark, transcript::Slice::Top);
            }),
            ("transcript-work", |s: &mut State| {
                seed_transcript(s, Mode::Light, transcript::Slice::Work);
            }),
            ("transcript-work-dark", |s: &mut State| {
                seed_transcript(s, Mode::Dark, transcript::Slice::Work);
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
                    id: "t1".to_owned(),
                    project_id: "p1".to_owned(),
                    title: "Live thread".to_owned(),
                    pinned: true,
                    failed: false,
                    archived: false,
                    child: false,
                },
                daemon::ThreadRow {
                    id: "t2".to_owned(),
                    project_id: daemon::FREE_CHAT_PROJECT_ID.to_owned(),
                    title: "Free chat".to_owned(),
                    pinned: false,
                    failed: true,
                    archived: false,
                    child: false,
                },
                daemon::ThreadRow {
                    id: "t3".to_owned(),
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
    fn transcript_scenes_paint_turns_and_work_fold_toggles() {
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut state = State::default();
        seed_transcript(&mut state, Mode::Light, transcript::Slice::Tail);
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        assert!(rt.find("transcript-column").is_some());
        assert!(rt.find("user-3").is_some());
        assert!(rt.find("user-footer").is_some(), "hover footer seeded");
        assert!(rt.find("footer-4").is_some());
        assert!(rt.find("thread-composer").is_some());
        let mut state = State::default();
        seed_transcript(&mut state, Mode::Light, transcript::Slice::Top);
        let mut rt = Runtime::new(state, view, (1280.0, 820.0), env);
        rt.frame(0.0);
        let (x, y) = rt.find("work-head-0").expect("work fold head");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(rt.state.transcript[0].work_open, "fold toggles open");
        assert!(rt.find("diff").is_some(), "tool diff paints when open");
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
        // Sidebar geometry: rail 52 + sidebar 256 => content starts 308.
        let (cx, _) = rt.find("content").expect("content present");
        assert!(cx > 308.0, "content centre right of sidebar seam: {cx}");
        assert!(rt.find("app-menu").is_some(), "titlebar app-menu present");
        assert!(rt.find("machine").is_some(), "machine filter present");
        let (x, y) = rt.find("thread-4").expect("thread row present");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.selected, 4);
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
