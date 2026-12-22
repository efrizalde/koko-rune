//! Koko on Rune — R1 shell + sidebar seeded scene.
//! v1 (`b482d8f`) geometry/tokens per docs/r1-sidebar-audit.md:
//! 46 titlebar, 52 rail, 256 sidebar, 8 frame inset, card radius 12.
//! Header row + titlebar app-menu follow audit §2.1 (machine filter
//! row; no Create-coordinator rows, project card tint/outline).
//! Composer fill is the measured reference token (white / #2A2A2A).
//! Data is the audit §7.2 seed until the daemon-client slice lands;
//! `-- --snap out.png --scene sidebar-selected{,-dark}` renders it
//! headless at 1280x820 for parity capture. The reference PNGs
//! predate `b482d8f`, so scores against them are informational.

#![forbid(unsafe_code)]
#![cfg_attr(windows, windows_subsystem = "windows")]

use rune::{AppSpec, Color, Cx, El, Icon, ScrollSpec, TextStyle, col, el, icon, row, text};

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
    bell: Color,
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
                bell: Color::srgb(0x00FB_2C36),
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
                bell: Color::srgb(0x00FF_6467).alpha(0.9),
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
    HAND = r#"<path d="M8 12V5.5a1.5 1.5 0 0 1 3 0V11m0-6.5v-1a1.5 1.5 0 0 1 3 0V11m0-7a1.5 1.5 0 0 1 3 0v7m0-5a1.5 1.5 0 0 1 3 0v6a7 7 0 0 1-7 7h-1c-2.8 0-4.5-1.2-6-4L4 12.5c-.5-1.2.8-2.3 1.9-1.6L8 12" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
    ARROW_UP = r#"<path d="m5.5 15 6.5-6.5 6.5 6.5" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#;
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

#[derive(Debug, Clone, Copy)]
struct Thread {
    title: &'static str,
    status: Status,
}

#[derive(Debug, Clone, Copy)]
struct Project {
    name: &'static str,
    threads: &'static [Thread],
    archived: bool,
}

const fn thread(title: &'static str, status: Status) -> Thread {
    Thread { title, status }
}

/// Audit §7.2 seed: 3 projects, 8 project threads + 2 recents.
const PROJECTS: &[Project] = &[
    Project {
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
    Project {
        name: "Beta Mobile",
        archived: false,
        threads: &[
            thread("Turn that will fail without a provider", Status::Failed),
            thread("Offline queue for uploads", Status::Idle),
            thread("Crash on rotation in the photo picker", Status::Idle),
        ],
    },
    Project {
        name: "Gamma Experiments With A Long Project Name",
        archived: false,
        threads: &[
            thread("Spike: on-device summarization", Status::Idle),
            thread("Prototype the new onboarding flow", Status::Idle),
        ],
    },
];

const RECENTS: &[Thread] = &[
    thread("Brainstorm names for the release", Status::Idle),
    thread("Quick question about lifetimes", Status::Idle),
];

/// Flat thread index of the seeded selection.
const SELECTED: usize = 2;

#[derive(Debug)]
struct State {
    mode: Mode,
    selected: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            mode: Mode::Light,
            selected: SELECTED,
        }
    }
}

fn selected_title(selected: usize) -> &'static str {
    PROJECTS
        .iter()
        .flat_map(|p| p.threads.iter())
        .chain(RECENTS.iter())
        .nth(selected)
        .map_or("New chat", |t| t.title)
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
        .child(chrome_button("tb-panel", &PANEL, t, t.dim(0.62)))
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
                .child(icon(&CHEV_D, 12.0).color(t.dim(0.65))),
        )
        .child(chrome_button("tb-back", &ARROW_L, t, t.dim(0.25)))
        .child(chrome_button("tb-forward", &ARROW_R, t, t.dim(0.25)));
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
        .child(label(selected_title(s.selected), 14.0, 400.0, t.text));
    let right = row()
        .key("titlebar-right")
        .items_center()
        .gap(13.0)
        .pr(22.0)
        .child(
            row()
                .items_center()
                .gap(9.0)
                .child(icon(&SWAP, 15.0).color(t.dim(0.60)))
                .child(label("Hand off", 14.0, 400.0, t.dim(0.68))),
        )
        .child(chrome_button("tb-more", &DOTS, t, t.dim(0.62)))
        .child(chrome_button("tb-dock", &PANEL_R, t, t.dim(0.62)))
        .child(chrome_button("tb-window", &WINDOW, t, t.dim(0.62)));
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
        ("notes", &FEATHER),
        ("schedules", &CALENDAR),
        ("pulls", &BRANCH),
        ("usage", &CHART),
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
                    t.wash(0.105)
                } else {
                    Color::TRANSPARENT
                })
                .hover(t.wash(0.037))
                .child(icon(glyph, 18.0).color(t.dim(if active { 0.95 } else { 0.62 }))),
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
                .child(icon(&PLUS, 18.0).color(t.dim(0.62))),
        )
        .child(el().grow(1.0))
        .child(
            el().key("rail-settings")
                .size(36.0, 36.0)
                .radius(10.0)
                .center()
                .mb(12.0)
                .hover(t.wash(0.037))
                .child(icon(&GEAR, 18.0).color(t.dim(0.62))),
        )
}

/// Custom thread row (kit defaults don't match v1): 28 tall, radius 8,
/// 16 mark slot + 4 gap, 14px truncated title, status glyph trailing.
fn thread_row(idx: usize, th: &Thread, depth: f32, s: &State, t: Tokens) -> El {
    let selected = idx == s.selected;
    let trailing = match th.status {
        Status::Pinned => icon(&PIN, 12.0).color(t.dim(0.34)),
        Status::Failed => icon(&OCTAGON, 13.0).color(t.red),
        Status::Idle => el().size(0.0, 0.0),
    };
    row()
        .key(format!("thread-{idx}"))
        .role("button")
        .label(th.title.to_owned())
        .a11y_selected(selected)
        .h(28.0)
        .w_full()
        .items_center()
        .gap(4.0)
        .pl(8.0 + depth * 20.0)
        .pr(if th.status == Status::Idle { 4.0 } else { 8.0 })
        .radius(8.0)
        .fill(if selected {
            t.wash(0.037)
        } else {
            Color::TRANSPARENT
        })
        .hover(t.wash(0.037))
        .press_fill(t.wash(0.06))
        .on_press(move |s: &mut State| s.selected = idx)
        .child(
            el().size(16.0, 16.0)
                .center()
                .child(icon(&MARK, 12.0).color(CLAUDE)),
        )
        .child(
            label(
                th.title,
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
        .label(p.name.to_owned())
        .h(28.0)
        .w_full()
        .items_center()
        .gap(4.0)
        .pl(7.0)
        .pr(77.0)
        .corners([8.0, 8.0, 0.0, 0.0])
        .fill(t.wash(0.04))
        .hover(t.wash(0.075))
        .child(
            el().size(16.0, 16.0)
                .center()
                .child(icon(&FOLDER, 16.0).color(t.dim(0.95))),
        )
        .child(
            label(p.name, 14.0, 600.0, t.text)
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
                .items_center()
                .gap(4.0)
                .pl(28.0)
                .pr(8.0)
                .radius(8.0)
                .hover(t.wash(0.037))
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
        .hover(t.wash(0.037))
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
        .hover(t.wash(0.037))
        .child(icon(&BELL, 15.0).color(t.dim(0.60)))
        .child(
            el().key("bell-dot")
                .size(6.0, 6.0)
                .radius(3.0)
                .fill(t.bell)
                .absolute(16.0, 2.0),
        );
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
        .child(
            el().size(16.0, 16.0)
                .center()
                .child(icon(&LAPTOP, 14.0).color(t.dim(0.95))),
        )
        .child(
            label("This computer", 14.0, 400.0, t.text)
                .grow(1.0)
                .shrink()
                .truncate(),
        )
        .child(el().size(6.0, 6.0).radius(3.0).fill(t.green))
        .child(icon(&CHEV_D, 12.0).color(t.dim(0.65)));
    let header = row()
        .key("sidebar-header")
        .w_full()
        .items_center()
        .gap(4.0)
        .pl(6.0)
        .pr(8.0)
        .pt(8.0)
        .pb(4.0)
        .child(machine)
        .child(icon_button("search", &SEARCH, t, t.dim(0.60)))
        .child(bell);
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
    for (pi, p) in PROJECTS.iter().enumerate() {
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
        .hover(t.wash(0.037))
        .child(label("Recents", 14.0, 400.0, t.dim(0.58)))
        .child(icon(&CHEV_D, 12.0).color(t.dim(0.58)));
    list = list.child(recents_header);
    for th in RECENTS {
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

/// Static empty-thread content + composer placeholder (R2 surface);
/// painted so the seeded frame is whole, not a working editor.
fn content(t: Tokens) -> El {
    let composer = col()
        .key("composer")
        .w_full()
        .h(107.0)
        .radius(18.0)
        .fill(t.composer)
        .border(1.0, t.wash(0.08))
        .shadow(1.0, 6.0, Color::BLACK.alpha(0.03))
        .px(16.0)
        .pt(15.0)
        .pb(15.0)
        .child(label(
            "Ask anything, @ to mention, $ skills, or / commands",
            14.0,
            400.0,
            t.dim(0.24),
        ))
        .child(el().grow(1.0))
        .child(
            row()
                .items_center()
                .gap(6.0)
                .child(icon(&PLUS, 16.0).color(t.dim(0.60)))
                .child(el().w(8.0))
                .child(icon(&HAND, 15.0).color(t.dim(0.60)))
                .child(label("Ask for approval", 14.0, 400.0, t.dim(0.9)))
                .child(icon(&CHEV_D, 12.0).color(t.dim(0.65)))
                .child(el().grow(1.0))
                .child(icon(&MARK, 13.0).color(CLAUDE))
                .child(label("Claude Code", 14.0, 400.0, t.dim(0.9)))
                .child(icon(&CHEV_D, 12.0).color(t.dim(0.65)))
                .child(el().w(12.0))
                .child(
                    el().key("send")
                        .size(32.0, 32.0)
                        .radius(16.0)
                        .center()
                        .fill(t.wash(0.037))
                        .child(icon(&ARROW_UP, 16.0).color(t.dim(0.55))),
                ),
        );
    col()
        .key("content")
        .grow(1.0)
        .h_full()
        .items_center()
        .px(114.0)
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
        .child(composer)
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
        .child(content(t));
    col()
        .w_full()
        .h_full()
        .fill(t.frame)
        .child(titlebar(s, t))
        .child(row().grow(1.0).w_full().child(rail(t)).child(card))
}

fn main() {
    rune::run(AppSpec::<State> {
        scenes: &[
            ("sidebar-selected", |s: &mut State| {
                s.mode = Mode::Light;
                s.selected = SELECTED;
            }),
            ("sidebar-selected-dark", |s: &mut State| {
                s.mode = Mode::Dark;
                s.selected = SELECTED;
            }),
        ],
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
        let threads: usize = PROJECTS.iter().map(|p| p.threads.len()).sum();
        assert_eq!(PROJECTS.len(), 3);
        assert_eq!(threads + RECENTS.len(), 10);
        assert_eq!(selected_title(SELECTED), "Fix the flaky checkout test");
    }

    #[test]
    fn seeded_scene_renders_and_thread_selects() {
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };
        let mut rt = Runtime::new(State::default(), view, (1280.0, 820.0), env);
        rt.frame(0.0);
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
    }
}
